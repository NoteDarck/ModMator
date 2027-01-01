use anyhow::{Context, Result};
use image::GenericImageView;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

use crate::{find_jars, Block};

#[derive(Serialize)]
struct Model {
    name: String,
    texture: String,
    texture_size: [u32; 2],
    parts: [Part; 1],
}

#[derive(Serialize)]
struct Part {
    name: String,
    position: [i32; 3],
    shapes: [Shape; 1],
}

#[derive(Serialize)]
struct Shape {
    #[serde(rename = "type")]
    shape_type: &'static str,
    from: [i32; 3],
    to: [i32; 3],
    uv: [i32; 2],
}

#[derive(Serialize)]
struct Manifest {
    note: &'static str,
    exported_models: Vec<ExportedModel>,
    unresolved_blocks: Vec<String>,
}

#[derive(Serialize)]
struct ExportedModel {
    block: String,
    model: String,
    texture: String,
}

/// Creates standalone Mine-imator custom block models and textures next to the schematic.
/// Mine-imator schematics do not embed/register custom block models, so these are
/// separate reusable assets and the manifest states that explicitly.
pub(crate) fn export_for_blocks(
    output_schematic: &Path,
    blocks: &[Block],
    mods: &Path,
) -> Result<(usize, usize)> {
    let jars = find_jars(mods)?;
    let mut block_ids = blocks
        .iter()
        .filter(|block| !block.id.starts_with("minecraft:"))
        .map(|block| block.id.clone())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    block_ids.sort();

    let output_dir = output_schematic
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let stem = output_schematic
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("terrain");
    let asset_dir = output_dir.join(format!("{stem}_mod_models"));
    let mut exported = Vec::new();
    let mut unresolved = Vec::new();

    for block_id in block_ids {
        let Some(texture) = find_block_texture(&jars, &block_id) else {
            unresolved.push(block_id);
            continue;
        };
        let size = image::load_from_memory(&texture)
            .with_context(|| format!("decodificando a textura para {block_id}"))?
            .dimensions();
        let safe_name = safe_name(&block_id);
        let model_name = format!("{safe_name}.mimodel");
        let texture_name = format!("{safe_name}.png");
        let model_path = asset_dir.join(&model_name);
        let texture_path = asset_dir.join(&texture_name);
        fs::create_dir_all(&asset_dir)?;
        fs::write(&texture_path, texture)?;

        let model = Model {
            name: block_id.clone(),
            texture: texture_name.clone(),
            texture_size: [size.0, size.1],
            parts: [Part {
                name: "block".into(),
                position: [0, 0, 0],
                shapes: [Shape {
                    shape_type: "block",
                    from: [0, 0, 0],
                    to: [16, 16, 16],
                    uv: [0, 0],
                }],
            }],
        };
        fs::write(&model_path, serde_json::to_vec_pretty(&model)?)?;
        exported.push(ExportedModel {
            block: block_id,
            model: model_path.display().to_string(),
            texture: texture_path.display().to_string(),
        });
    }

    let exported_count = exported.len();
    let unresolved_count = unresolved.len();
    if exported_count > 0 || unresolved_count > 0 {
        let manifest_path = output_dir.join(format!("{stem}_mod_models.json"));
        let manifest = Manifest {
            note: "Os .mimodel são assets separados. O Mine-imator não associa automaticamente modelos modded às entradas da paleta do .schematic; importe os modelos individualmente ou instale os assets correspondentes no Mine-imator.",
            exported_models: exported,
            unresolved_blocks: unresolved,
        };
        fs::write(manifest_path, serde_json::to_vec_pretty(&manifest)?)?;
    }

    Ok((exported_count, unresolved_count))
}

fn find_block_texture(jars: &[PathBuf], block_id: &str) -> Option<Vec<u8>> {
    let (namespace, name) = block_id.split_once(':').unwrap_or(("minecraft", block_id));
    let blockstate_entry = format!("assets/{namespace}/blockstates/{name}.json");
    for jar in jars {
        let Ok(file) = fs::File::open(jar) else {
            continue;
        };
        let Ok(mut archive) = ZipArchive::new(file) else {
            continue;
        };
        let Some(blockstate) = read_json(&mut archive, &blockstate_entry) else {
            continue;
        };
        let (model_namespace, model_path) = model_from_blockstate(&blockstate, namespace)?;
        let textures = model_textures(&mut archive, &model_namespace, &model_path);
        if let Some(bytes) = texture_bytes(&mut archive, &model_namespace, &textures) {
            return Some(bytes);
        }
    }
    None
}

fn read_json(archive: &mut ZipArchive<fs::File>, entry: &str) -> Option<Value> {
    let mut file = archive.by_name(entry).ok()?;
    let mut raw = String::new();
    file.read_to_string(&mut raw).ok()?;
    serde_json::from_str(&raw).ok()
}

fn model_from_blockstate(state: &Value, default_namespace: &str) -> Option<(String, String)> {
    let raw = state
        .get("variants")
        .and_then(Value::as_object)
        .and_then(|variants| {
            variants.values().find_map(|entry| {
                if let Some(items) = entry.as_array() {
                    items.first().and_then(|item| item.get("model"))
                } else {
                    entry.get("model")
                }
            })
        })
        .or_else(|| {
            state
                .get("multipart")
                .and_then(Value::as_array)
                .and_then(|parts| parts.first())
                .and_then(|part| part.get("apply"))
                .and_then(|apply| {
                    if let Some(items) = apply.as_array() {
                        items.first().and_then(|item| item.get("model"))
                    } else {
                        apply.get("model")
                    }
                })
        })?
        .as_str()?;
    Some(split_resource(raw, default_namespace))
}

fn model_textures(
    archive: &mut ZipArchive<fs::File>,
    namespace: &str,
    path: &str,
) -> BTreeMap<String, String> {
    let mut textures = BTreeMap::new();
    let mut current = Some((namespace.to_string(), path.to_string()));
    for _ in 0..8 {
        let Some((ns, model_path)) = current.take() else {
            break;
        };
        let entry = format!("assets/{ns}/models/{model_path}.json");
        let Some(model) = read_json(archive, &entry) else {
            break;
        };
        if let Some(map) = model.get("textures").and_then(Value::as_object) {
            for (key, value) in map {
                if let Some(value) = value.as_str() {
                    textures
                        .entry(key.clone())
                        .or_insert_with(|| value.to_string());
                }
            }
        }
        current = model
            .get("parent")
            .and_then(Value::as_str)
            .map(|parent| split_resource(parent, &ns));
    }
    textures
}

fn texture_bytes(
    archive: &mut ZipArchive<fs::File>,
    namespace: &str,
    textures: &BTreeMap<String, String>,
) -> Option<Vec<u8>> {
    let order = ["all", "top", "side", "texture", "front", "particle"];
    let mut candidates = order
        .iter()
        .filter_map(|key| textures.get(*key))
        .cloned()
        .collect::<Vec<_>>();
    candidates.extend(textures.values().cloned());
    let mut seen = HashSet::new();
    for candidate in candidates {
        let mut value = candidate;
        for _ in 0..8 {
            if !value.starts_with('#') {
                break;
            }
            let Some(next) = textures.get(&value[1..]) else {
                value.clear();
                break;
            };
            value = next.clone();
        }
        if value.is_empty() || value.starts_with('#') || !seen.insert(value.clone()) {
            continue;
        }
        let (ns, path) = split_resource(&value, namespace);
        let path = path.trim_end_matches(".png");
        let entry = format!("assets/{ns}/textures/{path}.png");
        let Ok(mut file) = archive.by_name(&entry) else {
            continue;
        };
        let mut bytes = Vec::new();
        if file.read_to_end(&mut bytes).is_ok() && image::load_from_memory(&bytes).is_ok() {
            return Some(bytes);
        }
    }
    None
}

fn split_resource(resource: &str, default_namespace: &str) -> (String, String) {
    resource
        .split_once(':')
        .map(|(namespace, path)| (namespace.to_string(), path.to_string()))
        .unwrap_or_else(|| (default_namespace.to_string(), resource.to_string()))
}

fn safe_name(block_id: &str) -> String {
    block_id
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
                character
            } else {
                '_'
            }
        })
        .collect()
}
