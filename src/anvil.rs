use anyhow::{Context, Result};
use fastanvil::Region;
use fastnbt::from_bytes;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::Path;

use crate::{Block, Point};

#[derive(Debug, Deserialize, Default)]
struct ChunkEnvelope {
    #[serde(rename = "Data")]
    data: Option<ModernChunk>,
    #[serde(rename = "Level")]
    level: Option<LegacyLevel>,
}

#[derive(Debug, Deserialize, Default)]
struct ModernChunk {
    #[serde(rename = "xPos")]
    x_pos: Option<i32>,
    #[serde(rename = "zPos")]
    z_pos: Option<i32>,
    #[serde(default)]
    sections: Vec<ModernSection>,
}

#[derive(Debug, Deserialize, Default)]
struct ModernSection {
    #[serde(rename = "Y", default)]
    y: i8,
    #[serde(rename = "block_states")]
    block_states: Option<BlockStates>,
}

#[derive(Debug, Deserialize, Default)]
struct BlockStates {
    #[serde(default)]
    palette: Vec<PaletteEntry>,
    data: Option<Vec<i64>>,
}

#[derive(Debug, Deserialize, Default)]
struct LegacyLevel {
    #[serde(rename = "xPos")]
    x_pos: Option<i32>,
    #[serde(rename = "zPos")]
    z_pos: Option<i32>,
    #[serde(rename = "Sections", default)]
    sections: Vec<LegacySection>,
}

#[derive(Debug, Deserialize, Default)]
struct LegacySection {
    #[serde(rename = "Y", default)]
    y: i8,
    #[serde(rename = "Palette", default)]
    palette: Vec<PaletteEntry>,
    #[serde(rename = "BlockStates")]
    block_states: Option<Vec<i64>>,
}

#[derive(Debug, Deserialize, Default, Clone)]
struct PaletteEntry {
    #[serde(rename = "Name", default)]
    name: String,
    #[serde(rename = "Properties", default)]
    properties: BTreeMap<String, String>,
}

pub fn read_world<F>(world: &Path, min: Point, max: Point, mut progress: F) -> Result<Vec<Block>>
where
    F: FnMut(usize, usize, &str),
{
    let region_dir = world.join("region");
    let mut regions = fs::read_dir(&region_dir)
        .with_context(|| format!("abrindo a pasta de regiões {}", region_dir.display()))?
        .filter_map(|entry| entry.ok().map(|item| item.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "mca"))
        .collect::<Vec<_>>();
    regions.sort();
    let total = regions.len().max(1);
    let mut blocks = Vec::new();
    for (index, path) in regions.iter().enumerate() {
        progress(index, total, &format!("Lendo região {}", path.display()));
        let (region_x, region_z) = parse_region_coordinates(path)?;
        let file =
            File::open(path).with_context(|| format!("abrindo região {}", path.display()))?;
        let mut region = Region::from_stream(file)
            .map_err(|error| anyhow::anyhow!("lendo região {}: {error}", path.display()))?;
        for chunk in region.iter() {
            let chunk = chunk
                .map_err(|error| anyhow::anyhow!("lendo chunk em {}: {error}", path.display()))?;
            let fallback_x = region_x * 32 + chunk.x as i32;
            let fallback_z = region_z * 32 + chunk.z as i32;
            let envelope: ChunkEnvelope = from_bytes(&chunk.data)
                .with_context(|| format!("desserializando chunk {fallback_x},{fallback_z}"))?;
            let (chunk_x, chunk_z) = envelope
                .data
                .as_ref()
                .and_then(|data| data.x_pos.zip(data.z_pos))
                .or_else(|| {
                    envelope
                        .level
                        .as_ref()
                        .and_then(|level| level.x_pos.zip(level.z_pos))
                })
                .unwrap_or((fallback_x, fallback_z));
            if let Some(data) = envelope.data {
                for section in data.sections {
                    decode_section(
                        section.y as i32,
                        chunk_x,
                        chunk_z,
                        section.block_states,
                        min,
                        max,
                        &mut blocks,
                    );
                }
            } else if let Some(level) = envelope.level {
                for section in level.sections {
                    decode_legacy_section(
                        section.y as i32,
                        chunk_x,
                        chunk_z,
                        section.palette,
                        section.block_states,
                        min,
                        max,
                        &mut blocks,
                    );
                }
            }
        }
        progress(
            index + 1,
            total,
            &format!("Região concluída: {}", path.display()),
        );
    }
    Ok(blocks)
}

fn decode_section(
    section_y: i32,
    chunk_x: i32,
    chunk_z: i32,
    states: Option<BlockStates>,
    min: Point,
    max: Point,
    blocks: &mut Vec<Block>,
) {
    let Some(states) = states else { return };
    decode_palette(
        section_y,
        chunk_x,
        chunk_z,
        states.palette,
        states.data,
        min,
        max,
        blocks,
    );
}

fn decode_legacy_section(
    section_y: i32,
    chunk_x: i32,
    chunk_z: i32,
    palette: Vec<PaletteEntry>,
    data: Option<Vec<i64>>,
    min: Point,
    max: Point,
    blocks: &mut Vec<Block>,
) {
    decode_palette(section_y, chunk_x, chunk_z, palette, data, min, max, blocks);
}

fn decode_palette(
    section_y: i32,
    chunk_x: i32,
    chunk_z: i32,
    palette: Vec<PaletteEntry>,
    data: Option<Vec<i64>>,
    min: Point,
    max: Point,
    blocks: &mut Vec<Block>,
) {
    if palette.is_empty() {
        return;
    }
    let bits = bits_per_block(palette.len());
    for local_y in 0..16usize {
        for local_z in 0..16usize {
            for local_x in 0..16usize {
                let index = (local_y << 8) | (local_z << 4) | local_x;
                let palette_index = data
                    .as_deref()
                    .map(|values| packed_value(values, index, bits))
                    .unwrap_or(0) as usize;
                let Some(entry) = palette.get(palette_index) else {
                    continue;
                };
                if entry.name.is_empty()
                    || entry.name == "minecraft:air"
                    || entry.name == "minecraft:cave_air"
                    || entry.name == "minecraft:void_air"
                {
                    continue;
                }
                let block = Block {
                    id: entry.name.clone(),
                    state: entry.properties.clone(),
                    x: chunk_x * 16 + local_x as i32,
                    y: section_y * 16 + local_y as i32,
                    z: chunk_z * 16 + local_z as i32,
                };
                if in_bounds(&block, min, max) {
                    blocks.push(block);
                }
            }
        }
    }
}

fn bits_per_block(palette_len: usize) -> usize {
    if palette_len <= 1 {
        return 4;
    }
    (usize::BITS as usize - (palette_len - 1).leading_zeros() as usize).max(4)
}

fn packed_value(values: &[i64], index: usize, bits: usize) -> u64 {
    let bit_index = index * bits;
    let long_index = bit_index / 64;
    let offset = bit_index % 64;
    let mask = (1u64 << bits) - 1;
    let first = values.get(long_index).copied().unwrap_or_default() as u64;
    let mut value = first >> offset;
    if offset + bits > 64 {
        let next = values.get(long_index + 1).copied().unwrap_or_default() as u64;
        value |= next << (64 - offset);
    }
    value & mask
}

fn parse_region_coordinates(path: &Path) -> Result<(i32, i32)> {
    let name = path
        .file_stem()
        .and_then(|value| value.to_str())
        .context("nome de região inválido")?;
    let mut parts = name.split('.');
    if parts.next() != Some("r") {
        anyhow::bail!("arquivo de região inválido: {}", path.display());
    }
    let x = parts
        .next()
        .context("coordenada X ausente")?
        .parse::<i32>()?;
    let z = parts
        .next()
        .context("coordenada Z ausente")?
        .parse::<i32>()?;
    Ok((x, z))
}

fn in_bounds(block: &Block, min: Point, max: Point) -> bool {
    block.x >= min.x.min(max.x)
        && block.x <= min.x.max(max.x)
        && block.y >= min.y.min(max.y)
        && block.y <= min.y.max(max.y)
        && block.z >= min.z.min(max.z)
        && block.z <= min.z.max(max.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_packed_palette_bits() {
        assert_eq!(bits_per_block(1), 4);
        assert_eq!(bits_per_block(16), 4);
        assert_eq!(bits_per_block(17), 5);
    }

    #[test]
    fn parses_region_name() {
        assert_eq!(
            parse_region_coordinates(Path::new("r.-2.7.mca")).unwrap(),
            (-2, 7)
        );
    }
}
