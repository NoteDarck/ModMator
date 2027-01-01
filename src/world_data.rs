use anyhow::{Context, Result};
use fastnbt::Value;
use flate2::read::GzDecoder;
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub(crate) struct WorldInfo {
    pub(crate) data_version: Option<i32>,
    pub(crate) spawn: Option<[i32; 3]>,
    pub(crate) player_position: Option<[f64; 3]>,
    pub(crate) dimension: Option<String>,
    pub(crate) time: Option<i64>,
}

pub(crate) fn world_root(path: &Path) -> &Path {
    if path.is_file()
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("level.dat"))
    {
        path.parent().unwrap_or(path)
    } else {
        path
    }
}

pub(crate) fn read_level_dat(world: &Path) -> Result<Option<WorldInfo>> {
    let path = world_root(world).join("level.dat");
    if !path.is_file() {
        return Ok(None);
    }
    let file = File::open(&path).with_context(|| format!("abrindo {}", path.display()))?;
    let mut decoder = GzDecoder::new(file);
    let root: HashMap<String, Value> = fastnbt::from_reader(&mut decoder)
        .with_context(|| format!("desserializando {}", path.display()))?;
    let data = match root.get("Data") {
        Some(Value::Compound(data)) => data,
        _ => &root,
    };

    let spawn = [
        int(data, "SpawnX"),
        int(data, "SpawnY"),
        int(data, "SpawnZ"),
    ];
    let spawn = spawn[0]
        .zip(spawn[1])
        .zip(spawn[2])
        .map(|((x, y), z)| [x, y, z]);
    let player = data.get("Player").and_then(compound).and_then(|player| {
        list(player, "Pos").and_then(|values| {
            let coords: Option<Vec<f64>> = values.iter().map(number).collect();
            let coords = coords?;
            (coords.len() >= 3).then(|| [coords[0], coords[1], coords[2]])
        })
    });

    Ok(Some(WorldInfo {
        data_version: int(data, "DataVersion"),
        spawn,
        player_position: player,
        dimension: data.get("Dimension").and_then(string).map(str::to_owned),
        time: int64(data, "Time"),
    }))
}

fn compound(value: &Value) -> Option<&HashMap<String, Value>> {
    match value {
        Value::Compound(value) => Some(value),
        _ => None,
    }
}

fn list<'a>(data: &'a HashMap<String, Value>, key: &str) -> Option<&'a Vec<Value>> {
    match data.get(key)? {
        Value::List(value) => Some(value),
        _ => None,
    }
}

fn string(value: &Value) -> Option<&str> {
    match value {
        Value::String(value) => Some(value),
        _ => None,
    }
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Byte(value) => Some(*value as f64),
        Value::Short(value) => Some(*value as f64),
        Value::Int(value) => Some(*value as f64),
        Value::Long(value) => Some(*value as f64),
        Value::Float(value) => Some(*value as f64),
        Value::Double(value) => Some(*value),
        _ => None,
    }
}

fn int(data: &HashMap<String, Value>, key: &str) -> Option<i32> {
    data.get(key).and_then(number).map(|value| value as i32)
}

fn int64(data: &HashMap<String, Value>, key: &str) -> Option<i64> {
    data.get(key).and_then(number).map(|value| value as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_numeric_values() {
        let mut data = HashMap::new();
        data.insert("SpawnX".into(), Value::Int(12));
        data.insert("SpawnY".into(), Value::Int(70));
        data.insert("SpawnZ".into(), Value::Int(-8));
        assert_eq!(int(&data, "SpawnX"), Some(12));
        assert_eq!(int64(&data, "SpawnZ"), Some(-8));
    }
}
