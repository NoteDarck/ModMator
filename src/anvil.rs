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
    #[serde(rename = "DataVersion", default)]
    data_version: Option<i32>,
    #[serde(rename = "xPos", default)]
    x_pos: Option<i32>,
    #[serde(rename = "zPos", default)]
    z_pos: Option<i32>,
    #[serde(rename = "sections", alias = "Sections", default)]
    sections: Vec<ModernSection>,
}

#[derive(Debug, Deserialize, Default)]
struct ModernChunk {
    #[serde(rename = "xPos")]
    x_pos: Option<i32>,
    #[serde(rename = "zPos")]
    z_pos: Option<i32>,
    #[serde(rename = "DataVersion", default)]
    data_version: Option<i32>,
    #[serde(default, alias = "Sections")]
    sections: Vec<ModernSection>,
}

#[derive(Debug, Deserialize, Default)]
struct ModernSection {
    #[serde(rename = "Y", alias = "y", default)]
    y: i32,
    #[serde(rename = "block_states", default)]
    block_states: Option<BlockStates>,
    // Minecraft 1.16–1.17 put the palette and long array directly in the section.
    #[serde(rename = "Palette", default)]
    palette: Vec<PaletteEntry>,
    #[serde(rename = "BlockStates")]
    packed_states: Option<Vec<i64>>,
}

#[derive(Debug, Deserialize, Default)]
struct BlockStates {
    #[serde(default, alias = "Palette")]
    palette: Vec<PaletteEntry>,
    data: Option<Vec<i64>>,
}

#[derive(Debug, Deserialize, Default)]
struct LegacyLevel {
    #[serde(rename = "xPos")]
    x_pos: Option<i32>,
    #[serde(rename = "zPos")]
    z_pos: Option<i32>,
    #[serde(rename = "DataVersion", default)]
    data_version: Option<i32>,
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
    #[serde(rename = "Name", alias = "name", default)]
    name: String,
    #[serde(rename = "Properties", alias = "properties", default)]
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
                .x_pos
                .zip(envelope.z_pos)
                .or_else(|| {
                    envelope
                        .data
                        .as_ref()
                        .and_then(|data| data.x_pos.zip(data.z_pos))
                })
                .or_else(|| {
                    envelope
                        .level
                        .as_ref()
                        .and_then(|level| level.x_pos.zip(level.z_pos))
                })
                .unwrap_or((fallback_x, fallback_z));
            let data_version = envelope
                .data_version
                .or_else(|| envelope.data.as_ref().and_then(|data| data.data_version))
                .or_else(|| envelope.level.as_ref().and_then(|level| level.data_version))
                .unwrap_or(0);
            let padded = data_version >= 2529;

            if let Some(data) = envelope.data {
                decode_modern_sections(
                    data.sections,
                    chunk_x,
                    chunk_z,
                    padded,
                    min,
                    max,
                    &mut blocks,
                );
            } else if !envelope.sections.is_empty() {
                decode_modern_sections(
                    envelope.sections,
                    chunk_x,
                    chunk_z,
                    padded,
                    min,
                    max,
                    &mut blocks,
                );
            } else if let Some(level) = envelope.level {
                for section in level.sections {
                    decode_palette(
                        section.y as i32,
                        chunk_x,
                        chunk_z,
                        section.palette,
                        section.block_states,
                        padded,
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

fn decode_modern_sections(
    sections: Vec<ModernSection>,
    chunk_x: i32,
    chunk_z: i32,
    padded: bool,
    min: Point,
    max: Point,
    blocks: &mut Vec<Block>,
) {
    for section in sections {
        if let Some(states) = section.block_states {
            decode_palette(
                section.y,
                chunk_x,
                chunk_z,
                states.palette,
                states.data,
                padded,
                min,
                max,
                blocks,
            );
        } else {
            decode_palette(
                section.y,
                chunk_x,
                chunk_z,
                section.palette,
                section.packed_states,
                padded,
                min,
                max,
                blocks,
            );
        }
    }
}

fn decode_palette(
    section_y: i32,
    chunk_x: i32,
    chunk_z: i32,
    palette: Vec<PaletteEntry>,
    data: Option<Vec<i64>>,
    padded: bool,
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
                    .map(|values| packed_value(values, index, bits, padded))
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

fn packed_value(values: &[i64], index: usize, bits: usize, padded: bool) -> u64 {
    let (long_index, offset) = if padded {
        let values_per_long = 64 / bits;
        (index / values_per_long, (index % values_per_long) * bits)
    } else {
        let bit_index = index * bits;
        (bit_index / 64, bit_index % 64)
    };
    let mask = (1u64 << bits) - 1;
    let first = values.get(long_index).copied().unwrap_or_default() as u64;
    let mut value = first >> offset;
    if !padded && offset + bits > 64 {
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
    use serde::Serialize;

    #[derive(Serialize)]
    struct RootChunkFixture {
        #[serde(rename = "DataVersion")]
        data_version: i32,
        #[serde(rename = "xPos")]
        x_pos: i32,
        #[serde(rename = "zPos")]
        z_pos: i32,
        sections: Vec<RootSectionFixture>,
    }

    #[derive(Serialize)]
    struct RootSectionFixture {
        #[serde(rename = "Y")]
        y: i32,
        block_states: RootStatesFixture,
    }

    #[derive(Serialize)]
    struct RootStatesFixture {
        palette: Vec<RootPaletteFixture>,
    }

    #[derive(Serialize)]
    struct RootPaletteFixture {
        #[serde(rename = "Name")]
        name: String,
    }

    #[derive(Serialize)]
    struct NestedChunkFixture {
        #[serde(rename = "DataVersion")]
        data_version: i32,
        #[serde(rename = "Level")]
        level: NestedLevelFixture,
    }

    #[derive(Serialize)]
    struct NestedLevelFixture {
        #[serde(rename = "xPos")]
        x_pos: i32,
        #[serde(rename = "zPos")]
        z_pos: i32,
        #[serde(rename = "Sections")]
        sections: Vec<NestedSectionFixture>,
    }

    #[derive(Serialize)]
    struct NestedSectionFixture {
        #[serde(rename = "Y")]
        y: i8,
        #[serde(rename = "Palette")]
        palette: Vec<RootPaletteFixture>,
        #[serde(rename = "BlockStates")]
        block_states: Vec<i64>,
    }

    #[test]
    fn computes_packed_palette_bits() {
        assert_eq!(bits_per_block(1), 4);
        assert_eq!(bits_per_block(16), 4);
        assert_eq!(bits_per_block(17), 5);
    }

    #[test]
    fn padded_palette_values_start_each_long_at_a_new_entry() {
        assert_eq!(packed_value(&[0, 7], 12, 5, true), 7);
        // Pre-1.16 packing is continuous and permits a value to cross a long boundary.
        assert_eq!(packed_value(&[(7u64 << 60) as i64, 0], 12, 5, false), 7);
    }

    #[test]
    fn reads_modern_root_chunk_and_negative_section_y() {
        let bytes = fastnbt::to_bytes(&RootChunkFixture {
            data_version: 3105,
            x_pos: 0,
            z_pos: 0,
            sections: vec![RootSectionFixture {
                y: -4,
                block_states: RootStatesFixture {
                    palette: vec![RootPaletteFixture {
                        name: "example:decorative_block".into(),
                    }],
                },
            }],
        })
        .unwrap();
        let envelope: ChunkEnvelope = from_bytes(&bytes).unwrap();
        assert_eq!(envelope.data_version, Some(3105));
        assert_eq!(envelope.sections.len(), 1);

        let mut blocks = Vec::new();
        decode_modern_sections(
            envelope.sections,
            0,
            0,
            true,
            Point { x: 0, y: -64, z: 0 },
            Point { x: 0, y: -64, z: 0 },
            &mut blocks,
        );
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].id, "example:decorative_block");
        assert_eq!((blocks[0].x, blocks[0].y, blocks[0].z), (0, -64, 0));
    }

    #[test]
    fn reads_nested_palette_chunk_from_minecraft_1_16() {
        let bytes = fastnbt::to_bytes(&NestedChunkFixture {
            data_version: 2529,
            level: NestedLevelFixture {
                x_pos: -1,
                z_pos: 2,
                sections: vec![NestedSectionFixture {
                    y: 0,
                    palette: vec![
                        RootPaletteFixture {
                            name: "minecraft:air".into(),
                        },
                        RootPaletteFixture {
                            name: "example:modded_block".into(),
                        },
                    ],
                    block_states: vec![1],
                }],
            },
        })
        .unwrap();
        let envelope: ChunkEnvelope = from_bytes(&bytes).unwrap();
        let data_version = envelope.data_version.unwrap();
        let level = envelope.level.unwrap();
        let section = level.sections.into_iter().next().unwrap();
        let mut blocks = Vec::new();
        decode_palette(
            section.y as i32,
            level.x_pos.unwrap(),
            level.z_pos.unwrap(),
            section.palette,
            section.block_states,
            data_version >= 2529,
            Point {
                x: -16,
                y: 0,
                z: 32,
            },
            Point {
                x: -16,
                y: 0,
                z: 32,
            },
            &mut blocks,
        );

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].id, "example:modded_block");
        assert_eq!((blocks[0].x, blocks[0].y, blocks[0].z), (-16, 0, 32));
    }

    #[test]
    fn parses_region_name() {
        assert_eq!(
            parse_region_coordinates(Path::new("r.-2.7.mca")).unwrap(),
            (-2, 7)
        );
    }
}
