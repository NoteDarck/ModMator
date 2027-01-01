use anyhow::{bail, Context, Result};
use fastnbt::{to_bytes, ByteArray, IntArray};
use flate2::{write::GzEncoder, Compression};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use crate::{Block, Point};

const MAX_VOLUME: usize = 16_000_000;

#[derive(Serialize)]
struct Schematic<T> {
    #[serde(rename = "Version")]
    version: i32,
    #[serde(rename = "Width")]
    width: i16,
    #[serde(rename = "Length")]
    length: i16,
    #[serde(rename = "Height")]
    height: i16,
    #[serde(rename = "Metadata")]
    metadata: BTreeMap<String, String>,
    #[serde(rename = "Palette")]
    palette: BTreeMap<String, i32>,
    #[serde(rename = "PaletteMax")]
    palette_max: i32,
    #[serde(rename = "BlockData")]
    block_data: T,
}

#[derive(Serialize)]
struct Root<T> {
    #[serde(rename = "Schematic")]
    schematic: Schematic<T>,
}

/// Writes the gzip-NBT Sponge Schematic v1 variant consumed by Mine-imator.
/// Mine-imator stores world X/Y/Z as Width/Length/Height respectively and
/// reads block data with X as the fastest changing coordinate.
pub(crate) fn write(path: &Path, blocks: &[Block], min: Point, max: Point) -> Result<()> {
    let low = Point {
        x: min.x.min(max.x),
        y: min.y.min(max.y),
        z: min.z.min(max.z),
    };
    let high = Point {
        x: min.x.max(max.x),
        y: min.y.max(max.y),
        z: min.z.max(max.z),
    };
    let width = dimension(low.x, high.x, "X")?;
    let length = dimension(low.y, high.y, "Y")?;
    let height = dimension(low.z, high.z, "Z")?;
    let volume = (width as usize)
        .checked_mul(length as usize)
        .and_then(|area| area.checked_mul(height as usize))
        .context("o volume do recorte excede o limite numérico")?;
    if volume > MAX_VOLUME {
        bail!("o recorte contém {volume} posições; o limite é {MAX_VOLUME} para evitar consumo excessivo de memória");
    }

    let mut palette = BTreeMap::from([("minecraft:air".to_string(), 0i32)]);
    let mut selected = BTreeMap::<usize, i32>::new();
    for block in blocks {
        if !in_bounds(block, low, high) {
            continue;
        }
        let key = palette_key(block);
        let next = palette.len() as i32;
        let index = *palette.entry(key).or_insert(next);
        let x = (block.x - low.x) as usize;
        let y = (block.y - low.y) as usize;
        let z = (block.z - low.z) as usize;
        let offset = z * width as usize * length as usize + y * width as usize + x;
        selected.insert(offset, index);
    }

    let mut indices = vec![0i32; volume];
    for (offset, index) in selected {
        indices[offset] = index;
    }
    let output = if palette.len() <= 255 {
        let bytes = indices.iter().map(|index| *index as u8 as i8).collect();
        to_bytes(&Root {
            schematic: make_schematic(width, length, height, palette, ByteArray::new(bytes)),
        })?
    } else {
        to_bytes(&Root {
            schematic: make_schematic(width, length, height, palette, IntArray::new(indices)),
        })?
    };

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let file = fs::File::create(path).with_context(|| format!("criando {}", path.display()))?;
    let mut encoder = GzEncoder::new(file, Compression::default());
    encoder.write_all(&output)?;
    encoder.finish()?;
    Ok(())
}

fn make_schematic<T>(
    width: i16,
    length: i16,
    height: i16,
    palette: BTreeMap<String, i32>,
    block_data: T,
) -> Schematic<T> {
    Schematic {
        version: 1,
        width,
        length,
        height,
        metadata: BTreeMap::from([("FromMap".to_string(), "ModMator".to_string())]),
        palette_max: palette.len() as i32,
        palette,
        block_data,
    }
}

fn dimension(min: i32, max: i32, axis: &str) -> Result<i16> {
    let size = i64::from(max) - i64::from(min) + 1;
    if size <= 0 || size > i16::MAX as i64 {
        bail!(
            "a dimensão {axis} do recorte ({size}) precisa estar entre 1 e {} blocos",
            i16::MAX
        );
    }
    Ok(size as i16)
}

fn palette_key(block: &Block) -> String {
    if block.state.is_empty() {
        return block.id.clone();
    }
    let properties = block
        .state
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join(",");
    format!("{}[{properties}]", block.id)
}

fn in_bounds(block: &Block, min: Point, max: Point) -> bool {
    block.x >= min.x
        && block.x <= max.x
        && block.y >= min.y
        && block.y <= max.y
        && block.z >= min.z
        && block.z <= max.z
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::read::GzDecoder;
    use serde::Deserialize;
    use std::io::Read;

    #[derive(Deserialize)]
    struct ReadRoot {
        #[serde(rename = "Schematic")]
        schematic: ReadSchematic,
    }

    #[derive(Deserialize)]
    struct ReadSchematic {
        #[serde(rename = "Version")]
        version: i32,
        #[serde(rename = "Width")]
        width: i16,
        #[serde(rename = "Length")]
        length: i16,
        #[serde(rename = "Height")]
        height: i16,
        #[serde(rename = "Palette")]
        palette: BTreeMap<String, i32>,
        #[serde(rename = "BlockData")]
        block_data: ByteArray,
    }

    fn block(id: &str, x: i32, y: i32, z: i32) -> Block {
        Block {
            id: id.into(),
            state: BTreeMap::new(),
            x,
            y,
            z,
        }
    }

    #[test]
    fn writes_mineimator_schematic_with_expected_axis_order_and_gzip_nbt() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("terrain.schematic");
        let blocks = vec![block("minecraft:stone", 11, 6, -2)];
        write(
            &path,
            &blocks,
            Point { x: 10, y: 5, z: -3 },
            Point { x: 11, y: 6, z: -2 },
        )
        .unwrap();

        let mut decoded = Vec::new();
        GzDecoder::new(fs::File::open(path).unwrap())
            .read_to_end(&mut decoded)
            .unwrap();
        let root: ReadRoot = fastnbt::from_bytes(&decoded).unwrap();
        let schematic = root.schematic;
        assert_eq!(schematic.version, 1);
        assert_eq!(
            (schematic.width, schematic.length, schematic.height),
            (2, 2, 2)
        );
        assert_eq!(schematic.palette["minecraft:air"], 0);
        assert_eq!(schematic.palette["minecraft:stone"], 1);
        // z=1, y=1, x=1 -> x-fastest, then y, then z.
        assert_eq!(schematic.block_data[7], 1);
    }

    #[test]
    fn includes_block_properties_in_palette_key() {
        let b = Block {
            id: "minecraft:oak_log".into(),
            state: BTreeMap::from([("axis".into(), "y".into())]),
            x: 0,
            y: 0,
            z: 0,
        };
        assert_eq!(palette_key(&b), "minecraft:oak_log[axis=y]");
    }

    #[test]
    fn rejects_volume_above_safe_limit_before_allocating() {
        let error = write(
            Path::new("unused.schematic"),
            &[],
            Point { x: 0, y: 0, z: 0 },
            Point {
                x: 19_999,
                y: 0,
                z: 899,
            },
        )
        .unwrap_err();
        assert!(error.to_string().contains("limite é 16000000"));
    }
}
