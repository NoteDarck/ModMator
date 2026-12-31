use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockInstance {
    pub block_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub facing: Option<String>,
    pub rot_y_override: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MissingModelEntry {
    pub block_id: String,
    pub occurrences: usize,
    pub sample_coords: Vec<[f64; 3]>,
    pub reason: String,
}

#[derive(Debug, Default)]
pub struct SanitizeReport {
    pub backup_path: Option<PathBuf>,
    pub fixed_rotations: usize,
    pub missing_textures: Vec<String>,
    pub quarantined: Vec<MissingModelEntry>,
    pub high_density_warning: Option<String>,
}

/// Cria um backup seguro do projeto base antes de qualquer escrita.
pub fn backup_base_project(base_project: &Path, backup_dir: &Path) -> Result<PathBuf> {
    fs::create_dir_all(backup_dir)
        .with_context(|| format!("Falha ao criar pasta de backup: {}", backup_dir.display()))?;
    let file_name = base_project
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("base.miproject");
    let backup_path = backup_dir.join(format!("backup_{file_name}"));
    fs::copy(base_project, &backup_path)
        .with_context(|| format!("Falha ao copiar backup para {}", backup_path.display()))?;
    Ok(backup_path)
}

/// Normaliza a rotação Y a partir de facing e de um offset do sistema de coordenadas.
pub fn normalize_rotation_y(block: &BlockInstance, coordinate_offset_deg: f64) -> (f64, bool) {
    if let Some(custom) = block.rot_y_override {
        return (wrap_deg(custom), true);
    }
    let base_deg = match block.facing.as_deref() {
        Some("north") => 0.0,
        Some("east") => 90.0,
        Some("south") => 180.0,
        Some("west") => 270.0,
        _ => 0.0,
    };
    (
        wrap_deg(base_deg + coordinate_offset_deg),
        block.facing.is_some(),
    )
}

fn wrap_deg(deg: f64) -> f64 {
    let mut result = deg % 360.0;
    if result < 0.0 {
        result += 360.0;
    }
    result
}

/// Valida se um asset existe dentro do JAR.
pub fn jar_has_asset(jar_path: &Path, asset_zip_path: &str) -> Result<bool> {
    let file = fs::File::open(jar_path)?;
    let mut archive = ZipArchive::new(file)?;
    let normalized = asset_zip_path.trim_start_matches('/').replace('\\', "/");
    let found = archive.by_name(&normalized).is_ok();
    Ok(found)
}

/// Separa blocos válidos dos blocos em quarentena e registra as pendências.
pub fn quarantine_blocks(
    instances: &[BlockInstance],
    mods_dir: &Path,
    resolved_assets: &HashMap<String, (String, String)>,
    report: &mut SanitizeReport,
) -> Vec<BlockInstance> {
    let mut valid = Vec::new();
    let mut grouped_missing: HashMap<String, (usize, Vec<[f64; 3]>, String)> = HashMap::new();

    for instance in instances {
        match resolved_assets.get(&instance.block_id) {
            Some((jar_name, texture_path)) => {
                let jar_path = mods_dir.join(jar_name);
                if !jar_path.exists() || !jar_has_asset(&jar_path, texture_path).unwrap_or(false) {
                    report.missing_textures.push(format!(
                        "{} -> {} ({})",
                        instance.block_id, jar_name, texture_path
                    ));
                }
                valid.push(instance.clone());
            }
            None => {
                let entry = grouped_missing
                    .entry(instance.block_id.clone())
                    .or_insert_with(|| {
                        (
                            0,
                            Vec::new(),
                            "Modelo JSON ou textura não encontrada no .jar (possível BER/Java)"
                                .to_string(),
                        )
                    });
                entry.0 += 1;
                if entry.1.len() < 5 {
                    entry.1.push([instance.x, instance.y, instance.z]);
                }
            }
        }
    }

    report.missing_textures.sort();
    report.missing_textures.dedup();
    report.quarantined.extend(grouped_missing.into_iter().map(
        |(block_id, (occurrences, sample_coords, reason))| MissingModelEntry {
            block_id,
            occurrences,
            sample_coords,
            reason,
        },
    ));
    if valid.len() > 500 {
        report.high_density_warning = Some(format!(
            "Detectados {} objetos individuais; agrupe estáticos em clusters para evitar queda de FPS.",
            valid.len()
        ));
    }
    valid
}

/// Injeta instâncias no timeline preservando IDs existentes e criando IDs únicos.
pub fn patch_miproject_safely(
    base_project: &Path,
    output_project: &Path,
    instances: &[BlockInstance],
    coordinate_offset_deg: f64,
    report: &mut SanitizeReport,
) -> Result<()> {
    let raw = fs::read_to_string(base_project)
        .with_context(|| format!("Falha ao ler {}", base_project.display()))?;
    let mut root: Value = serde_json::from_str(&raw)
        .with_context(|| "JSON do .miproject base inválido ou corrompido")?;
    let root_obj = root
        .as_object_mut()
        .context("Raiz do .miproject precisa ser um objeto JSON")?;
    let timeline = root_obj
        .entry("timeline".to_string())
        .or_insert_with(|| Value::Array(Vec::new()));
    let timeline_arr = timeline
        .as_array_mut()
        .context("Campo 'timeline' do .miproject não é um array")?;
    let mut used_ids: HashSet<String> = timeline_arr
        .iter()
        .filter_map(|item| item.get("id").and_then(Value::as_str).map(str::to_string))
        .collect();

    for (index, instance) in instances.iter().enumerate() {
        let base_id = format!("modmator_{}_{}", instance.block_id.replace(':', "_"), index);
        let mut id = base_id.clone();
        let mut duplicate = 1;
        while used_ids.contains(&id) {
            id = format!("{base_id}_dup{duplicate}");
            duplicate += 1;
        }
        used_ids.insert(id.clone());
        let (rot_y, changed) = normalize_rotation_y(instance, coordinate_offset_deg);
        if changed {
            report.fixed_rotations += 1;
        }
        let mut node = Map::new();
        node.insert("id".to_string(), Value::String(id));
        node.insert("name".to_string(), Value::String(instance.block_id.clone()));
        node.insert("type".to_string(), Value::String("model".to_string()));
        node.insert(
            "position".to_string(),
            serde_json::json!([instance.x, instance.y, instance.z]),
        );
        node.insert("rotation".to_string(), serde_json::json!([0.0, rot_y, 0.0]));
        node.insert("locked".to_string(), Value::Bool(true));
        timeline_arr.push(Value::Object(node));
    }
    if let Some(parent) = output_project.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(output_project, serde_json::to_string_pretty(&root)?)
        .with_context(|| format!("Falha ao gravar {}", output_project.display()))?;
    Ok(())
}

/// Salva o relatório de quarentena para revisão no Blockbench/Modelbench.
pub fn write_missing_models_report(path: &Path, report: &SanitizeReport) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let payload = serde_json::json!({
        "backup_path": report.backup_path,
        "fixed_rotations": report.fixed_rotations,
        "high_density_warning": report.high_density_warning,
        "missing_textures": report.missing_textures,
        "quarantined_blocks": report.quarantined,
    });
    fs::write(path, serde_json::to_string_pretty(&payload)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_facing_and_wraps_degrees() {
        let instance = BlockInstance {
            block_id: "demo:block".into(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
            facing: Some("west".into()),
            rot_y_override: None,
        };
        assert_eq!(normalize_rotation_y(&instance, 180.0), (90.0, true));
    }

    #[test]
    fn quarantines_missing_models_and_keeps_valid_instances() {
        let instances = vec![
            BlockInstance {
                block_id: "demo:missing".into(),
                x: 1.0,
                y: 2.0,
                z: 3.0,
                facing: None,
                rot_y_override: None,
            },
            BlockInstance {
                block_id: "demo:missing".into(),
                x: 4.0,
                y: 5.0,
                z: 6.0,
                facing: None,
                rot_y_override: None,
            },
        ];
        let mut report = SanitizeReport::default();
        let valid = quarantine_blocks(&instances, Path::new("/tmp"), &HashMap::new(), &mut report);
        assert!(valid.is_empty());
        assert_eq!(report.quarantined[0].occurrences, 2);
    }
}
