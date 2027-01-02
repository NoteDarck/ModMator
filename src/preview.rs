//! Simulador de terreno: lê o recorte do mundo e monta uma malha de faces
//! visíveis com a cor média da textura de cada bloco encontrada nos JARs.

use crate::{find_jars, read_blocks, world_data, Point};
use anyhow::Result;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

/// Limite de faces para manter a pré-visualização fluida em recortes grandes.
const MAX_FACES: usize = 150_000;

pub(crate) struct Face {
    pub(crate) quad: [[f32; 3]; 4],
    pub(crate) normal: [f32; 3],
    pub(crate) color: [f32; 3],
    #[allow(dead_code)]
    pub(crate) uv: [f32; 4],
    #[allow(dead_code)]
    pub(crate) texture: Option<String>,
}

pub(crate) struct Terrain {
    pub(crate) faces: Vec<Face>,
    pub(crate) textures: HashMap<String, Vec<u8>>,
    pub(crate) block_count: usize,
    pub(crate) unique_blocks: usize,
    pub(crate) missing_textures: usize,
    pub(crate) center: [f32; 3],
    pub(crate) radius: f32,
    pub(crate) truncated: bool,
    pub(crate) world_info: Option<world_data::WorldInfo>,
}

type Archive = ZipArchive<File>;

fn read_entry(archives: &mut [Archive], path: &str) -> Option<Vec<u8>> {
    for archive in archives.iter_mut() {
        if let Ok(mut entry) = archive.by_name(path) {
            let mut buffer = Vec::with_capacity(entry.size() as usize);
            if entry.read_to_end(&mut buffer).is_ok() {
                return Some(buffer);
            }
        }
    }
    None
}

fn split_rl(rl: &str) -> Option<(String, String)> {
    let rl = rl.trim();
    if rl.is_empty() || rl.starts_with("builtin") {
        return None;
    }
    match rl.split_once(':') {
        Some((namespace, path)) => Some((namespace.to_string(), path.to_string())),
        None => Some(("minecraft".to_string(), rl.to_string())),
    }
}

fn model_from_blockstate(json: &Value) -> Option<(String, String)> {
    let model = json
        .get("variants")
        .and_then(Value::as_object)
        .and_then(|variants| {
            variants.values().find_map(|entry| {
                if let Some(list) = entry.as_array() {
                    list.first().and_then(|item| item.get("model"))
                } else {
                    entry.get("model")
                }
            })
        })
        .or_else(|| {
            json.get("multipart")
                .and_then(Value::as_array)
                .and_then(|parts| {
                    parts.iter().find_map(|part| {
                        let apply = part.get("apply")?;
                        if let Some(list) = apply.as_array() {
                            list.first().and_then(|item| item.get("model"))
                        } else {
                            apply.get("model")
                        }
                    })
                })
        })?
        .as_str()?;
    split_rl(model)
}

struct ElementFace {
    uv: [f32; 4],
    texture: String,
}

struct ElementGeometry {
    from: [f32; 3],
    to: [f32; 3],
    faces: HashMap<String, ElementFace>,
}

fn model_elements(
    archives: &mut [Archive],
    namespace: &str,
    path: &str,
    depth: usize,
) -> Option<Vec<ElementGeometry>> {
    if depth >= 16 {
        return None;
    }
    let entry = format!("assets/{namespace}/models/{path}.json");
    let bytes = read_entry(archives, &entry)?;
    let json: Value = serde_json::from_slice(&bytes).ok()?;
    if let Some(elements) = json.get("elements").and_then(Value::as_array) {
        let parsed = elements
            .iter()
            .filter_map(|element| {
                let from = vector3_f32(element.get("from")?)?;
                let to = vector3_f32(element.get("to")?)?;
                let faces = element
                    .get("faces")
                    .and_then(Value::as_object)
                    .map(|faces| {
                        faces
                            .iter()
                            .filter_map(|(side, face)| {
                                let uv = face.get("uv").and_then(vector4_f32)?;
                                let texture = face.get("texture")?.as_str()?.to_string();
                                Some((side.clone(), ElementFace { uv, texture }))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                Some(ElementGeometry { from, to, faces })
            })
            .collect::<Vec<_>>();
        if !parsed.is_empty() {
            return Some(parsed);
        }
    }
    let parent = json.get("parent").and_then(Value::as_str)?;
    let (parent_namespace, parent_path) = split_rl(parent)?;
    model_elements(archives, &parent_namespace, &parent_path, depth + 1)
}

fn vector3_f32(value: &Value) -> Option<[f32; 3]> {
    let values = value.as_array()?;
    Some([
        values.first()?.as_f64()? as f32,
        values.get(1)?.as_f64()? as f32,
        values.get(2)?.as_f64()? as f32,
    ])
}

fn vector4_f32(value: &Value) -> Option<[f32; 4]> {
    let values = value.as_array()?;
    Some([
        values.first()?.as_f64()? as f32,
        values.get(1)?.as_f64()? as f32,
        values.get(2)?.as_f64()? as f32,
        values.get(3)?.as_f64()? as f32,
    ])
}

fn block_elements(archives: &mut [Archive], id: &str) -> Option<Vec<ElementGeometry>> {
    let (namespace, name) = id.split_once(':').unwrap_or(("minecraft", id));
    let blockstate_path = format!("assets/{namespace}/blockstates/{name}.json");
    let bytes = read_entry(archives, &blockstate_path)?;
    let json: Value = serde_json::from_slice(&bytes).ok()?;
    let (model_namespace, model_path) = model_from_blockstate(&json)?;
    let textures = model_textures(archives, &model_namespace, &model_path);
    let mut elements = model_elements(archives, &model_namespace, &model_path, 0)?;
    for element in &mut elements {
        for face in element.faces.values_mut() {
            if let Some(resolved) =
                resolve_texture_reference(&face.texture, &textures, &model_namespace)
            {
                face.texture = resolved;
            }
        }
    }
    Some(elements)
}

fn resolve_texture_reference(
    reference: &str,
    textures: &HashMap<String, String>,
    default_namespace: &str,
) -> Option<String> {
    let mut current = reference.to_string();
    for _ in 0..8 {
        if !current.starts_with('#') {
            let (namespace, path) = split_rl(&current)?;
            return Some(format!("{namespace}:{}", path.trim_end_matches(".png")));
        }
        current = textures.get(&current[1..])?.clone();
    }
    let (namespace, path) = split_rl(&current).or_else(|| {
        Some((
            default_namespace.to_string(),
            current.trim_start_matches('#').to_string(),
        ))
    })?;
    Some(format!("{namespace}:{}", path.trim_end_matches(".png")))
}

fn model_textures(
    archives: &mut [Archive],
    namespace: &str,
    path: &str,
) -> HashMap<String, String> {
    let mut merged: HashMap<String, String> = HashMap::new();
    let mut current = Some((namespace.to_string(), path.to_string()));
    let mut depth = 0;
    while let Some((ns, model_path)) = current.take() {
        depth += 1;
        if depth > 8 {
            break;
        }
        let entry = format!("assets/{ns}/models/{model_path}.json");
        let Some(bytes) = read_entry(archives, &entry) else {
            break;
        };
        let Ok(json) = serde_json::from_slice::<Value>(&bytes) else {
            break;
        };
        if let Some(textures) = json.get("textures").and_then(Value::as_object) {
            for (key, value) in textures {
                if let Some(texture) = value.as_str() {
                    merged
                        .entry(key.clone())
                        .or_insert_with(|| texture.to_string());
                }
            }
        }
        current = json
            .get("parent")
            .and_then(Value::as_str)
            .and_then(split_rl);
    }
    merged
}

fn average_color(bytes: &[u8]) -> Option<[u8; 3]> {
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let mut sum = [0u64; 3];
    let mut count = 0u64;
    for pixel in image.pixels() {
        if pixel[3] < 128 {
            continue;
        }
        sum[0] += pixel[0] as u64;
        sum[1] += pixel[1] as u64;
        sum[2] += pixel[2] as u64;
        count += 1;
    }
    if count == 0 {
        return None;
    }
    Some([
        (sum[0] / count) as u8,
        (sum[1] / count) as u8,
        (sum[2] / count) as u8,
    ])
}

fn texture_color(archives: &mut [Archive], textures: &HashMap<String, String>) -> Option<[u8; 3]> {
    let mut candidates: Vec<String> = ["all", "top", "side", "texture", "particle", "front", "end"]
        .iter()
        .filter_map(|key| textures.get(*key).cloned())
        .collect();
    if candidates.is_empty() {
        candidates = textures.values().cloned().collect();
    }
    for value in candidates {
        let mut current = value;
        let mut guard = 0;
        while current.starts_with('#') && guard < 8 {
            guard += 1;
            match textures.get(&current[1..]) {
                Some(next) => current = next.clone(),
                None => {
                    current.clear();
                }
            }
        }
        if current.is_empty() || current.starts_with('#') {
            continue;
        }
        let Some((namespace, path)) = split_rl(&current) else {
            continue;
        };
        let path = path.trim_end_matches(".png");
        let entry = format!("assets/{namespace}/textures/{path}.png");
        if let Some(bytes) = read_entry(archives, &entry) {
            if let Some(color) = average_color(&bytes) {
                return Some(color);
            }
        }
    }
    None
}

fn texture_bytes(
    archives: &mut [Archive],
    textures: &HashMap<String, String>,
) -> Vec<(String, Vec<u8>)> {
    let candidates = ["all", "top", "side", "texture", "particle", "front", "end"]
        .iter()
        .filter_map(|key| textures.get(*key).cloned())
        .chain(textures.values().cloned())
        .collect::<Vec<_>>();
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    for value in candidates {
        let mut current = value;
        for _ in 0..8 {
            if !current.starts_with('#') {
                break;
            }
            let Some(next) = textures.get(&current[1..]) else {
                current.clear();
                break;
            };
            current = next.clone();
        }
        let Some((namespace, path)) = split_rl(&current) else {
            continue;
        };
        let path = path.trim_end_matches(".png");
        let entry = format!("assets/{namespace}/textures/{path}.png");
        if !seen.insert(entry) {
            continue;
        }
        if let Some(bytes) =
            read_entry(archives, &format!("assets/{namespace}/textures/{path}.png"))
        {
            result.push((format!("{namespace}:{path}"), bytes));
        }
    }
    result
}

fn block_color(archives: &mut [Archive], id: &str) -> Option<[u8; 3]> {
    let (modid, name) = id.split_once(':').unwrap_or(("minecraft", id));
    let blockstate_path = format!("assets/{modid}/blockstates/{name}.json");
    let bytes = read_entry(archives, &blockstate_path)?;
    let json: Value = serde_json::from_slice(&bytes).ok()?;
    let (namespace, model_path) = model_from_blockstate(&json)?;
    let textures = model_textures(archives, &namespace, &model_path);
    if textures.is_empty() {
        return None;
    }
    texture_color(archives, &textures)
}

fn block_texture_bytes(archives: &mut [Archive], id: &str) -> Vec<(String, Vec<u8>)> {
    let (modid, name) = id.split_once(':').unwrap_or(("minecraft", id));
    let blockstate_path = format!("assets/{modid}/blockstates/{name}.json");
    let Some(bytes) = read_entry(archives, &blockstate_path) else {
        return Vec::new();
    };
    let Ok(json) = serde_json::from_slice::<Value>(&bytes) else {
        return Vec::new();
    };
    let Some((namespace, model_path)) = model_from_blockstate(&json) else {
        return Vec::new();
    };
    let textures = model_textures(archives, &namespace, &model_path);
    texture_bytes(archives, &textures)
}

fn fallback_color(id: &str) -> [u8; 3] {
    let mut hash: u32 = 2_166_136_261;
    for byte in id.bytes() {
        hash = (hash ^ byte as u32).wrapping_mul(16_777_619);
    }
    let hue = (hash % 360) as f32 / 360.0;
    hsv_to_rgb(hue, 0.42, 0.78)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h * 6.0;
    let sector = h.floor() as i32 % 6;
    let fraction = h - h.floor();
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * fraction);
    let t = v * (1.0 - s * (1.0 - fraction));
    let (r, g, b) = match sector {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    ]
}

fn shaded(base: [u8; 3], normal: [f32; 3]) -> [f32; 3] {
    let light = normalize([0.35, 0.90, 0.45]);
    let brightness = normal[0] * light[0] + normal[1] * light[1] + normal[2] * light[2];
    let shade = 0.45 + 0.55 * brightness.max(0.0);
    [
        base[0] as f32 / 255.0 * shade,
        base[1] as f32 / 255.0 * shade,
        base[2] as f32 / 255.0 * shade,
    ]
}

fn normalize(vector: [f32; 3]) -> [f32; 3] {
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    if length <= f32::EPSILON {
        return [0.0, 1.0, 0.0];
    }
    [vector[0] / length, vector[1] / length, vector[2] / length]
}

const DIRECTIONS: [(&str, [i32; 3], [f32; 3], [[f32; 3]; 4]); 6] = [
    // topo
    (
        "up",
        [0, 1, 0],
        [0.0, 1.0, 0.0],
        [
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 1.0],
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 0.0],
        ],
    ),
    // base
    (
        "down",
        [0, -1, 0],
        [0.0, -1.0, 0.0],
        [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
    ),
    // leste (+x)
    (
        "east",
        [1, 0, 0],
        [1.0, 0.0, 0.0],
        [
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
            [1.0, 0.0, 1.0],
        ],
    ),
    // oeste (-x)
    (
        "west",
        [-1, 0, 0],
        [-1.0, 0.0, 0.0],
        [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
            [0.0, 1.0, 0.0],
        ],
    ),
    // sul (+z)
    (
        "south",
        [0, 0, 1],
        [0.0, 0.0, 1.0],
        [
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
    ),
    // norte (-z)
    (
        "north",
        [0, 0, -1],
        [0.0, 0.0, -1.0],
        [
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
        ],
    ),
];

pub(crate) fn build(
    world: &Path,
    mods: &Path,
    min: Point,
    max: Point,
    progress: &mut dyn FnMut(usize, usize, &str),
) -> Result<Terrain> {
    let blocks = read_blocks(world, min, max, progress)?;
    let world_info = world_data::read_level_dat(world)?;
    let jars = find_jars(mods).unwrap_or_default();
    let mut archives: Vec<Archive> = Vec::new();
    for jar in &jars {
        if let Ok(file) = File::open(jar) {
            if let Ok(archive) = ZipArchive::new(file) {
                archives.push(archive);
            }
        }
    }

    let mut unique_ids: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for block in &blocks {
        if seen.insert(block.id.clone()) {
            unique_ids.push(block.id.clone());
        }
    }
    let mut colors: HashMap<String, [u8; 3]> = HashMap::new();
    let mut textures: HashMap<String, Vec<u8>> = HashMap::new();
    let mut missing_textures = 0usize;
    for id in &unique_ids {
        for (path, bytes) in block_texture_bytes(&mut archives, id) {
            textures.entry(path).or_insert(bytes);
        }
        match block_color(&mut archives, id) {
            Some(color) => {
                colors.insert(id.clone(), color);
            }
            None => {
                missing_textures += 1;
                colors.insert(id.clone(), fallback_color(id));
            }
        }
    }
    let mut geometries: HashMap<String, Vec<ElementGeometry>> = HashMap::new();
    for id in &unique_ids {
        if let Some(elements) = block_elements(&mut archives, id) {
            geometries.insert(id.clone(), elements);
        }
    }

    let occupied: HashSet<(i32, i32, i32)> = blocks
        .iter()
        .map(|block| (block.x, block.y, block.z))
        .collect();

    let mut faces: Vec<Face> = Vec::new();
    let mut truncated = false;
    'blocks: for block in &blocks {
        let base = colors
            .get(&block.id)
            .copied()
            .unwrap_or_else(|| fallback_color(&block.id));
        let fallback = [ElementGeometry {
            from: [0.0, 0.0, 0.0],
            to: [16.0, 16.0, 16.0],
            faces: HashMap::new(),
        }];
        let elements = geometries
            .get(&block.id)
            .map(Vec::as_slice)
            .unwrap_or(&fallback);
        for element in elements {
            let from = element.from;
            let to = element.to;
            let dimensions = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
            for (side, direction, normal, corners) in DIRECTIONS {
                let neighbor = (
                    block.x + direction[0],
                    block.y + direction[1],
                    block.z + direction[2],
                );
                if occupied.contains(&neighbor) {
                    continue;
                }
                if faces.len() >= MAX_FACES {
                    truncated = true;
                    break 'blocks;
                }
                let quad = corners.map(|corner| {
                    [
                        block.x as f32 + (from[0] + corner[0] * dimensions[0]) / 16.0,
                        block.y as f32 + (from[1] + corner[1] * dimensions[1]) / 16.0,
                        block.z as f32 + (from[2] + corner[2] * dimensions[2]) / 16.0,
                    ]
                });
                faces.push(Face {
                    quad,
                    normal,
                    color: shaded(base, normal),
                    uv: element
                        .faces
                        .get(side)
                        .map(|face| face.uv)
                        .unwrap_or([0.0, 0.0, 16.0, 16.0]),
                    texture: element.faces.get(side).map(|face| face.texture.clone()),
                });
            }
        }
    }

    let (mut min_x, mut min_y, mut min_z) = (i32::MAX, i32::MAX, i32::MAX);
    let (mut max_x, mut max_y, mut max_z) = (i32::MIN, i32::MIN, i32::MIN);
    for block in &blocks {
        min_x = min_x.min(block.x);
        min_y = min_y.min(block.y);
        min_z = min_z.min(block.z);
        max_x = max_x.max(block.x);
        max_y = max_y.max(block.y);
        max_z = max_z.max(block.z);
    }
    let center = if blocks.is_empty() {
        [0.0, 0.0, 0.0]
    } else {
        [
            (min_x + max_x + 1) as f32 / 2.0,
            (min_y + max_y + 1) as f32 / 2.0,
            (min_z + max_z + 1) as f32 / 2.0,
        ]
    };
    let extent = if blocks.is_empty() {
        2.0
    } else {
        ((max_x - min_x + 1)
            .max(max_y - min_y + 1)
            .max(max_z - min_z + 1)) as f32
    };
    let radius = (extent / 2.0).max(1.0) * 1.15;

    Ok(Terrain {
        faces,
        textures,
        block_count: blocks.len(),
        unique_blocks: unique_ids.len(),
        missing_textures,
        center,
        radius,
        truncated,
        world_info,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_chained_texture_reference_to_canonical_path() {
        let textures = HashMap::from([
            ("side".to_string(), "#base".to_string()),
            ("base".to_string(), "example:block/side".to_string()),
        ]);
        assert_eq!(
            resolve_texture_reference("#side", &textures, "minecraft"),
            Some("example:block/side".to_string())
        );
    }

    #[test]
    fn resolves_implicit_minecraft_texture_namespace() {
        let textures = HashMap::new();
        assert_eq!(
            resolve_texture_reference("minecraft:block/stone", &textures, "minecraft"),
            Some("minecraft:block/stone".to_string())
        );
    }
}
