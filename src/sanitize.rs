//! Camada de segurança do fluxo de importação: backup do projeto base antes de
//! escrever a saída e rotação Y derivada do estado `facing` dos blocos.

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Cria um backup seguro do projeto base antes de qualquer escrita.
pub fn backup_base_project(base_project: &Path, backup_dir: &Path) -> Result<PathBuf> {
    fs::create_dir_all(backup_dir)
        .with_context(|| format!("Falha ao criar pasta de backup: {}", backup_dir.display()))?;
    let file_name = base_project
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("base.miproject");
    let backup_path = backup_dir.join(format!("backup_{file_name}"));
    fs::copy(base_project, &backup_path)
        .with_context(|| format!("Falha ao copiar backup para {}", backup_path.display()))?;
    Ok(backup_path)
}

/// Ângulo em graus no eixo Y para um `facing` horizontal do Minecraft.
pub fn facing_rotation_y(facing: Option<&str>) -> Option<f64> {
    match facing? {
        "north" => Some(0.0),
        "east" => Some(90.0),
        "south" => Some(180.0),
        "west" => Some(270.0),
        _ => None,
    }
}

/// Normaliza a rotação Y a partir de `facing` e de um offset do sistema de coordenadas.
pub fn normalize_rotation_y(facing: Option<&str>, coordinate_offset_deg: f64) -> (f64, bool) {
    match facing_rotation_y(facing) {
        Some(deg) => (wrap_deg(deg + coordinate_offset_deg), true),
        None => (wrap_deg(coordinate_offset_deg), false),
    }
}

fn wrap_deg(deg: f64) -> f64 {
    let mut result = deg % 360.0;
    if result < 0.0 {
        result += 360.0;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_facing_and_wraps_degrees() {
        assert_eq!(facing_rotation_y(Some("east")), Some(90.0));
        assert_eq!(facing_rotation_y(Some("up")), None);
        assert_eq!(facing_rotation_y(None), None);
        assert_eq!(normalize_rotation_y(Some("west"), 180.0), (90.0, true));
        assert_eq!(normalize_rotation_y(None, -90.0), (270.0, false));
    }

    #[test]
    fn backup_copies_the_base_project() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("base.miproject");
        fs::write(&base, "{\"ok\": true}").unwrap();
        let backup_dir = dir.path().join(".modmator_backups");
        let backup = backup_base_project(&base, &backup_dir).unwrap();
        assert_eq!(backup, backup_dir.join("backup_base.miproject"));
        assert_eq!(fs::read_to_string(backup).unwrap(), "{\"ok\": true}");
    }
}
