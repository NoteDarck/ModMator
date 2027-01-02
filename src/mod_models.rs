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
    textures: Vec<String>,
    texture_size: [u32; 2],
    parts: Vec<Part>,
}

#[derive(Serialize)]
struct Part {
    name: String,
    position: [i32; 3],
    shapes: Vec<Shape>,
}

#[derive(Serialize)]
struct Shape {
    #[serde(rename = "type")]
    shape_type: &'static str,
    from: [i32; 3],
    to: [i32; 3],
    uv: [i32; 2],
    face_uv: BTreeMap<String, [i32; 4]>,
    face_textures: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ModelRef {
    namespace: String,
    path: String,
    rotation_x: i32,
    rotation_y: i32,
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
    textures: Vec<String>,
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
    let block_states = blocks
        .iter()
        .filter(|block| !block.id.starts_with("minecraft:"))
        .map(|block| (block.id.clone(), block.state.clone()))
        .collect::<BTreeMap<_, _>>();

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

    for (block_id, block_state) in &block_states {
        let Some((shapes, textures)) = find_block_asset(&jars, block_id, block_state) else {
            unresolved.push(block_id.clone());
            continue;
        };
        let first_texture = textures
            .first()
            .map(|(_, bytes)| bytes)
            .ok_or_else(|| anyhow::anyhow!("nenhuma textura foi resolvida para {block_id}"))?;
        let size = image::load_from_memory(first_texture)
            .with_context(|| format!("decodificando a textura para {block_id}"))?
            .dimensions();
        let safe_name = safe_name(&block_id);
        let model_name = format!("{safe_name}.mimodel");
        let model_path = asset_dir.join(&model_name);
        fs::create_dir_all(&asset_dir)?;
        let mut texture_names = Vec::new();
        for (index, (_, bytes)) in textures.into_iter().enumerate() {
            let texture_name = if index == 0 {
                format!("{safe_name}.png")
            } else {
                format!("{safe_name}_{index}.png")
            };
            fs::write(asset_dir.join(&texture_name), bytes)?;
            texture_names.push(texture_name);
        }
        let texture_name = texture_names[0].clone();
        let texture_paths = texture_names
            .iter()
            .map(|name| asset_dir.join(name).display().to_string())
            .collect::<Vec<_>>();

        let model = Model {
            name: block_id.clone(),
            texture: texture_name.clone(),
            textures: texture_names.clone(),
            texture_size: [size.0, size.1],
            parts: vec![Part {
                name: "block".into(),
                position: [0, 0, 0],
                shapes,
            }],
        };
        fs::write(&model_path, serde_json::to_vec_pretty(&model)?)?;
        exported.push(ExportedModel {
            block: block_id.clone(),
            model: model_path.display().to_string(),
            texture: texture_paths[0].clone(),
            textures: texture_paths,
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

fn find_block_asset(
    jars: &[PathBuf],
    block_id: &str,
    block_state: &BTreeMap<String, String>,
) -> Option<(Vec<Shape>, Vec<(String, Vec<u8>)>)> {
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
        let models = models_from_blockstate(&blockstate, namespace, block_state);
        let mut shapes = Vec::new();
        let mut resolved_textures = Vec::new();
        for model_ref in models {
            let mut model_shapes =
                model_shapes(&mut archive, &model_ref.namespace, &model_ref.path, 0)?;
            rotate_shapes(
                &mut model_shapes,
                model_ref.rotation_x,
                model_ref.rotation_y,
            );
            let textures = model_textures(&mut archive, &model_ref.namespace, &model_ref.path);
            for texture in texture_bytes_all(&mut archive, &model_ref.namespace, &textures) {
                if !resolved_textures.iter().any(|(path, _)| path == &texture.0) {
                    resolved_textures.push(texture);
                }
            }
            shapes.extend(model_shapes);
        }
        if !resolved_textures.is_empty() && !shapes.is_empty() {
            return Some((shapes, resolved_textures));
        }
    }
    None
}

fn model_shapes(
    archive: &mut ZipArchive<fs::File>,
    namespace: &str,
    path: &str,
    depth: usize,
) -> Option<Vec<Shape>> {
    if depth >= 16 {
        return None;
    }
    let entry = format!("assets/{namespace}/models/{path}.json");
    let model = read_json(archive, &entry)?;
    if let Some(elements) = model.get("elements").and_then(Value::as_array) {
        let shapes = elements
            .iter()
            .filter_map(shape_from_element)
            .collect::<Vec<_>>();
        if !shapes.is_empty() {
            return Some(shapes);
        }
    }
    let parent = model.get("parent").and_then(Value::as_str)?;
    let (parent_namespace, parent_path) = split_resource(parent, namespace);
    model_shapes(archive, &parent_namespace, &parent_path, depth + 1)
}

fn shape_from_element(element: &Value) -> Option<Shape> {
    let from = vector3(element.get("from")?)?;
    let to = vector3(element.get("to")?)?;
    let mut face_uv = BTreeMap::new();
    let mut face_textures = BTreeMap::new();
    if let Some(faces) = element.get("faces").and_then(Value::as_object) {
        for (side, face) in faces {
            if let Some(uv) = face.get("uv").and_then(vector4) {
                face_uv.insert(side.clone(), uv);
            }
            if let Some(texture) = face.get("texture").and_then(Value::as_str) {
                face_textures.insert(side.clone(), texture.to_string());
            }
        }
    }
    let uv = face_uv
        .values()
        .next()
        .map(|uv| [uv[0], uv[1]])
        .unwrap_or([0, 0]);
    let mut shape = Shape {
        shape_type: "block",
        from,
        to,
        uv,
        face_uv,
        face_textures,
    };
    if let Some(rotation) = element.get("rotation") {
        rotate_element_shape(&mut shape, rotation);
    }
    Some(shape)
}

fn rotate_element_shape(shape: &mut Shape, rotation: &Value) {
    let Some(axis) = rotation.get("axis").and_then(Value::as_str) else {
        return;
    };
    let Some(angle) = rotation.get("angle").and_then(Value::as_f64) else {
        return;
    };
    let origin = rotation
        .get("origin")
        .and_then(vector3_f64)
        .unwrap_or([8.0, 8.0, 8.0]);
    let radians = angle.to_radians();
    let cosine = radians.cos();
    let sine = radians.sin();
    let rescale = rotation
        .get("rescale")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let scale = if rescale && cosine.abs() > f64::EPSILON {
        1.0 / cosine.abs()
    } else {
        1.0
    };
    let mut corners = Vec::with_capacity(8);
    for x in [shape.from[0] as f64, shape.to[0] as f64] {
        for y in [shape.from[1] as f64, shape.to[1] as f64] {
            for z in [shape.from[2] as f64, shape.to[2] as f64] {
                let point = [x - origin[0], y - origin[1], z - origin[2]];
                let mut point = match axis {
                    "x" => [
                        point[0],
                        point[1] * cosine - point[2] * sine,
                        point[1] * sine + point[2] * cosine,
                    ],
                    "y" => [
                        point[0] * cosine + point[2] * sine,
                        point[1],
                        -point[0] * sine + point[2] * cosine,
                    ],
                    "z" => [
                        point[0] * cosine - point[1] * sine,
                        point[0] * sine + point[1] * cosine,
                        point[2],
                    ],
                    _ => return,
                };
                if rescale {
                    for coordinate in &mut point {
                        *coordinate *= scale;
                    }
                }
                corners.push([
                    point[0] + origin[0],
                    point[1] + origin[1],
                    point[2] + origin[2],
                ]);
            }
        }
    }
    for axis in 0..3 {
        shape.from[axis] = corners
            .iter()
            .map(|point| point[axis].round() as i32)
            .min()
            .unwrap_or(shape.from[axis]);
        shape.to[axis] = corners
            .iter()
            .map(|point| point[axis].round() as i32)
            .max()
            .unwrap_or(shape.to[axis]);
    }
}

fn vector3(value: &Value) -> Option<[i32; 3]> {
    let values = value.as_array()?;
    Some([
        values.first()?.as_f64()?.round() as i32,
        values.get(1)?.as_f64()?.round() as i32,
        values.get(2)?.as_f64()?.round() as i32,
    ])
}

fn vector3_f64(value: &Value) -> Option<[f64; 3]> {
    let values = value.as_array()?;
    Some([
        values.first()?.as_f64()?,
        values.get(1)?.as_f64()?,
        values.get(2)?.as_f64()?,
    ])
}

fn vector4(value: &Value) -> Option<[i32; 4]> {
    let values = value.as_array()?;
    Some([
        values.first()?.as_f64()?.round() as i32,
        values.get(1)?.as_f64()?.round() as i32,
        values.get(2)?.as_f64()?.round() as i32,
        values.get(3)?.as_f64()?.round() as i32,
    ])
}

fn read_json(archive: &mut ZipArchive<fs::File>, entry: &str) -> Option<Value> {
    let mut file = archive.by_name(entry).ok()?;
    let mut raw = String::new();
    file.read_to_string(&mut raw).ok()?;
    serde_json::from_str(&raw).ok()
}

fn models_from_blockstate(
    state: &Value,
    default_namespace: &str,
    block_state: &BTreeMap<String, String>,
) -> Vec<ModelRef> {
    if let Some(variants) = state.get("variants").and_then(Value::as_object) {
        return variants
            .iter()
            .filter(|(condition, _)| variant_matches(condition, block_state))
            .flat_map(|(_, entry)| model_entries(entry, default_namespace))
            .take(1)
            .collect();
    }

    state
        .get("multipart")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|part| {
            part.get("when")
                .is_none_or(|condition| multipart_matches(condition, block_state))
        })
        .flat_map(|part| {
            part.get("apply")
                .map(|apply| model_entries(apply, default_namespace))
                .unwrap_or_default()
        })
        .collect()
}

fn model_entries(entry: &Value, default_namespace: &str) -> Vec<ModelRef> {
    let entries = entry
        .as_array()
        .map_or_else(|| vec![entry], |items| items.iter().collect());
    entries
        .into_iter()
        .filter_map(|item| {
            let model = item.get("model")?.as_str()?;
            let (namespace, path) = split_resource(model, default_namespace);
            Some(ModelRef {
                namespace,
                path,
                rotation_x: item.get("x").and_then(Value::as_i64).unwrap_or(0) as i32,
                rotation_y: item.get("y").and_then(Value::as_i64).unwrap_or(0) as i32,
            })
        })
        .collect()
}

fn rotate_shapes(shapes: &mut [Shape], rotation_x: i32, rotation_y: i32) {
    let x_turns = rotation_x.rem_euclid(360) / 90;
    let y_turns = rotation_y.rem_euclid(360) / 90;
    if x_turns == 0 && y_turns == 0 {
        return;
    }
    for shape in shapes {
        let mut corners = Vec::with_capacity(8);
        for x in [shape.from[0], shape.to[0]] {
            for y in [shape.from[1], shape.to[1]] {
                for z in [shape.from[2], shape.to[2]] {
                    let mut point = [x, y, z];
                    for _ in 0..x_turns {
                        point = [point[0], 16 - point[2], point[1]];
                    }
                    for _ in 0..y_turns {
                        point = [16 - point[2], point[1], point[0]];
                    }
                    corners.push(point);
                }
            }
        }
        for axis in 0..3 {
            shape.from[axis] = corners.iter().map(|point| point[axis]).min().unwrap_or(0);
            shape.to[axis] = corners.iter().map(|point| point[axis]).max().unwrap_or(16);
        }
    }
}

fn variant_matches(condition: &str, block_state: &BTreeMap<String, String>) -> bool {
    if condition.is_empty() {
        return true;
    }
    condition.split(',').all(|entry| {
        let Some((key, expected)) = entry.split_once('=') else {
            return false;
        };
        block_state
            .get(key)
            .is_some_and(|actual| expected.split('|').any(|value| value == actual))
    })
}

fn multipart_matches(condition: &Value, block_state: &BTreeMap<String, String>) -> bool {
    if let Some(object) = condition.as_object() {
        if let Some(or) = object.get("OR").and_then(Value::as_array) {
            return or.iter().any(|item| multipart_matches(item, block_state));
        }
        return object.iter().all(|(key, expected)| {
            let Some(actual) = block_state.get(key) else {
                return false;
            };
            expected
                .as_str()
                .map(|value| value.split('|').any(|item| item == actual))
                .unwrap_or(false)
        });
    }
    true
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

fn texture_bytes_all(
    archive: &mut ZipArchive<fs::File>,
    namespace: &str,
    textures: &BTreeMap<String, String>,
) -> Vec<(String, Vec<u8>)> {
    let order = ["all", "top", "side", "texture", "front", "particle"];
    let mut candidates = order
        .iter()
        .filter_map(|key| textures.get(*key))
        .cloned()
        .collect::<Vec<_>>();
    candidates.extend(textures.values().cloned());
    let mut seen = HashSet::new();
    let mut resolved = Vec::new();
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
            resolved.push((format!("{ns}:{path}"), bytes));
        }
    }
    resolved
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn converts_model_element_with_uv_into_shape() {
        let element = json!({
            "from": [0, 1.5, 2],
            "to": [8, 16, 14],
            "faces": {
                "north": { "uv": [1, 3, 9, 15], "texture": "#side" },
                "south": { "uv": [2, 4, 10, 16], "texture": "example:block/side" }
            }
        });
        let shape = shape_from_element(&element).expect("element válido");
        assert_eq!(shape.from, [0, 2, 2]);
        assert_eq!(shape.to, [8, 16, 14]);
        assert_eq!(shape.uv, [1, 3]);
        assert_eq!(shape.face_uv["north"], [1, 3, 9, 15]);
        assert_eq!(shape.face_textures["north"], "#side");
        assert_eq!(shape.face_textures["south"], "example:block/side");
    }

    #[test]
    fn applies_element_rotation_around_origin() {
        let element = json!({
            "from": [0, 0, 2],
            "to": [4, 4, 6],
            "rotation": { "origin": [8, 8, 8], "axis": "y", "angle": 90 }
        });
        let shape = shape_from_element(&element).expect("element válido");
        assert_eq!(shape.from, [2, 0, 12]);
        assert_eq!(shape.to, [6, 4, 16]);
    }

    #[test]
    fn accepts_variant_and_multipart_model_references() {
        let variant = json!({
            "variants": { "facing=north": { "model": "example:block/machine" } }
        });
        assert_eq!(
            models_from_blockstate(
                &variant,
                "minecraft",
                &BTreeMap::from([(String::from("facing"), String::from("north"))])
            ),
            vec![ModelRef {
                namespace: "example".into(),
                path: "block/machine".into(),
                rotation_x: 0,
                rotation_y: 0,
            }]
        );

        let multipart = json!({
            "multipart": [
                { "when": { "powered": "true" }, "apply": { "model": "example:block/powered" } },
                { "apply": [{ "model": "example:block/base" }, { "model": "example:block/detail" }] }
            ]
        });
        assert_eq!(
            models_from_blockstate(
                &multipart,
                "minecraft",
                &BTreeMap::from([(String::from("powered"), String::from("true"))])
            ),
            vec![
                ModelRef {
                    namespace: "example".into(),
                    path: "block/powered".into(),
                    rotation_x: 0,
                    rotation_y: 0
                },
                ModelRef {
                    namespace: "example".into(),
                    path: "block/base".into(),
                    rotation_x: 0,
                    rotation_y: 0
                },
                ModelRef {
                    namespace: "example".into(),
                    path: "block/detail".into(),
                    rotation_x: 0,
                    rotation_y: 0
                },
            ]
        );
    }

    #[test]
    fn rotates_shape_around_block_center() {
        let mut shapes = vec![Shape {
            shape_type: "block",
            from: [2, 4, 6],
            to: [5, 8, 10],
            uv: [0, 0],
            face_uv: BTreeMap::new(),
            face_textures: BTreeMap::new(),
        }];
        rotate_shapes(&mut shapes, 0, 90);
        assert_eq!(shapes[0].from, [6, 4, 2]);
        assert_eq!(shapes[0].to, [10, 8, 5]);
    }
}
