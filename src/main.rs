#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;
use zip::ZipArchive;

mod anvil;
mod gui;
mod preview;
mod sanitize;

#[derive(Parser, Debug)]
#[command(
    name = "modmator",
    version,
    about = "Importa blocos de mods para projetos Mine-imator sem modificar o Mine-imator"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Abre a interface gráfica desktop.
    Gui,
    Scan {
        #[arg(long)]
        world: PathBuf,
        #[arg(long)]
        mods: PathBuf,
        #[arg(long, value_parser = parse_point, allow_hyphen_values = true)]
        min: Point,
        #[arg(long, value_parser = parse_point, allow_hyphen_values = true)]
        max: Point,
        #[arg(long)]
        base_project: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value = "modmator.toml")]
        config: PathBuf,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub(crate) struct Point {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) z: i32,
}
pub(crate) fn parse_point(s: &str) -> Result<Point, String> {
    let values: Vec<i32> = s
        .split(',')
        .map(|v| {
            v.trim()
                .parse()
                .map_err(|_| format!("coordenada inválida: {v}"))
        })
        .collect::<Result<_, _>>()?;
    if values.len() != 3 {
        return Err("use x,y,z".into());
    }
    Ok(Point {
        x: values[0],
        y: values[1],
        z: values[2],
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Block {
    pub(crate) id: String,
    #[serde(default)]
    pub(crate) state: BTreeMap<String, String>,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) z: i32,
}
#[derive(Debug, Deserialize, Default)]
struct Config {
    #[serde(default)]
    interactive: Vec<String>,
    #[serde(default)]
    merge_region: Option<u32>,
}
#[derive(Debug, Serialize)]
struct MissingReport {
    backup_path: String,
    rotated_blocks: usize,
    missing_models: Vec<MissingEntry>,
}
#[derive(Debug, Serialize)]
struct MissingEntry {
    id: String,
    count: usize,
    coordinates: Vec<Point>,
}

#[cfg(all(windows, not(debug_assertions)))]
fn attach_parent_console() {
    // Binário gráfico (windows_subsystem): quando chamado de um terminal com
    // subcomando CLI, reanexa o console do processo pai para o texto aparecer.
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(dwProcessId: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() -> Result<()> {
    #[cfg(all(windows, not(debug_assertions)))]
    {
        let args: Vec<String> = std::env::args().collect();
        let is_gui_only = args.len() <= 1
            || args
                .get(1)
                .is_some_and(|arg| arg == "gui" || arg == "--gui");
        if !is_gui_only {
            attach_parent_console();
        }
    }
    let cli = Cli::parse();
    match cli.command {
        None | Some(Commands::Gui) => gui::run()
            .map_err(|error| anyhow::anyhow!("falha ao iniciar a interface gráfica: {error}")),
        Some(Commands::Scan {
            world,
            mods,
            min,
            max,
            base_project,
            output,
            config,
        }) => scan(world, mods, min, max, base_project, output, config),
    }
}

fn scan(
    world: PathBuf,
    mods: PathBuf,
    min: Point,
    max: Point,
    base: PathBuf,
    output: PathBuf,
    config_path: PathBuf,
) -> Result<()> {
    if !world.exists() {
        bail!("pasta/arquivo do mundo não existe: {}", world.display());
    }
    if !mods.exists() {
        bail!("pasta de mods não existe: {}", mods.display());
    }
    if !base.exists() {
        bail!("projeto base não existe: {}", base.display());
    }
    eprintln!("ModMator: lendo entrada {}", world.display());
    let config = load_config(&config_path)?;
    let blocks = read_blocks(&world, min, max, |current, total, label| {
        eprintln!("ModMator: PROGRESS {current} {total} {label}");
    })
    .context("não foi possível ler os blocos do mundo")?
    .into_iter()
    .collect::<Vec<_>>();
    eprintln!("ModMator: {} blocos dentro dos limites", blocks.len());
    let cache_dir = world
        .parent()
        .unwrap_or(Path::new("."))
        .join(".modmator_cache");
    fs::create_dir_all(&cache_dir)?;
    let jars = find_jars(&mods)?;
    eprintln!("ModMator: {} arquivo(s) JAR encontrado(s)", jars.len());
    eprintln!("ModMator: PROGRESS 0 1 resolvendo assets");
    let resolved: Vec<(Block, Option<Asset>)> = blocks
        .par_iter()
        .map(|block| {
            let asset = resolve_asset(block, &jars, &cache_dir).ok().flatten();
            (block.clone(), asset)
        })
        .collect();
    eprintln!("ModMator: PROGRESS 1 1 assets resolvidos");
    let mut missing: BTreeMap<String, Vec<Point>> = BTreeMap::new();
    for (block, asset) in &resolved {
        if asset.is_none() {
            missing.entry(block.id.clone()).or_default().push(Point {
                x: block.x,
                y: block.y,
                z: block.z,
            });
        }
    }
    let mut project: Value = serde_json::from_slice(
        &fs::read(&base).with_context(|| format!("abrindo projeto base {}", base.display()))?,
    )
    .context("o projeto base não é JSON válido")?;
    let rotated_blocks = inject(&mut project, &resolved, min, &config)?;
    let output_dir = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !output_dir.as_os_str().is_empty() {
        fs::create_dir_all(output_dir)?;
    }
    let backup_path = sanitize::backup_base_project(&base, &output_dir.join(".modmator_backups"))?;
    eprintln!(
        "ModMator: backup do projeto base em {}",
        backup_path.display()
    );
    fs::write(&output, serde_json::to_vec_pretty(&project)?)?;
    let report = MissingReport {
        backup_path: backup_path.display().to_string(),
        rotated_blocks,
        missing_models: missing
            .into_iter()
            .map(|(id, coordinates)| MissingEntry {
                id,
                count: coordinates.len(),
                coordinates,
            })
            .collect(),
    };
    let report_path = output
        .parent()
        .unwrap_or(Path::new("."))
        .join("missing_models.json");
    fs::write(&report_path, serde_json::to_vec_pretty(&report)?)?;
    eprintln!(
        "ModMator: {} blocos processados, relatório: {}",
        resolved.len(),
        report_path.display()
    );
    Ok(())
}

fn load_config(path: &Path) -> Result<Config> {
    if !path.exists() {
        return Ok(Config::default());
    }
    Ok(toml::from_str(&fs::read_to_string(path)?)?)
}
fn in_bounds(b: &Block, min: Point, max: Point) -> bool {
    b.x >= min.x.min(max.x)
        && b.x <= min.x.max(max.x)
        && b.y >= min.y.min(max.y)
        && b.y <= min.y.max(max.y)
        && b.z >= min.z.min(max.z)
        && b.z <= min.z.max(max.z)
}

pub(crate) fn read_blocks<F>(
    world: &Path,
    min: Point,
    max: Point,
    mut progress: F,
) -> Result<Vec<Block>>
where
    F: FnMut(usize, usize, &str),
{
    if world.is_dir() && world.join("region").is_dir() {
        return anvil::read_world(world, min, max, progress);
    }
    if world.is_file()
        && world
            .extension()
            .is_some_and(|extension| extension == "mca")
    {
        bail!(
            "arquivo .mca isolado detectado em {}; selecione a pasta do save que contém a subpasta region/",
            world.display()
        );
    }
    let json_path = if world.is_file() {
        world.to_path_buf()
    } else {
        world.join("blocks.json")
    };
    if json_path.exists() {
        let blocks: Vec<Block> = serde_json::from_slice(&fs::read(json_path)?)?;
        progress(1, 1, "blocks.json carregado");
        return Ok(blocks
            .into_iter()
            .filter(|block| in_bounds(block, min, max))
            .collect());
    }
    let csv_path = if world.is_file() {
        world.to_path_buf()
    } else {
        world.join("blocks.csv")
    };
    if csv_path.exists() {
        let blocks = read_csv(&csv_path)?;
        progress(1, 1, "blocks.csv carregado");
        return Ok(blocks
            .into_iter()
            .filter(|block| in_bounds(block, min, max))
            .collect());
    }
    bail!("entrada não encontrada: esperado uma pasta de save com region/*.mca, blocks.json ou blocks.csv em {}", world.display())
}
fn read_csv(path: &Path) -> Result<Vec<Block>> {
    fs::read_to_string(path)?
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(|(n, line)| {
            let p: Vec<&str> = line.split(',').map(str::trim).collect();
            if p.len() < 4 {
                bail!("linha {} inválida em {}", n + 1, path.display());
            }
            Ok(Block {
                id: p[0].to_string(),
                x: p[1].parse()?,
                y: p[2].parse()?,
                z: p[3].parse()?,
                state: BTreeMap::new(),
            })
        })
        .collect()
}

#[derive(Clone, Debug)]
struct Asset {
    model: String,
    texture: Option<String>,
}
pub(crate) fn find_jars(mods: &Path) -> Result<Vec<PathBuf>> {
    Ok(WalkDir::new(mods)
        .into_iter()
        .filter_map(|e| e.ok())
        .map(|e| e.path().to_path_buf())
        .filter(|p| p.extension().is_some_and(|x| x == "jar"))
        .collect())
}
fn resolve_asset(block: &Block, jars: &[PathBuf], cache: &Path) -> Result<Option<Asset>> {
    let (modid, name) = block
        .id
        .split_once(':')
        .unwrap_or(("minecraft", block.id.as_str()));
    let cache_file = cache.join(modid).join(format!("{name}.mimodel"));
    if cache_file.exists() {
        return Ok(Some(Asset {
            model: fs::read_to_string(cache_file)?,
            texture: None,
        }));
    }
    for jar in jars {
        let file = fs::File::open(jar)?;
        let mut zip = ZipArchive::new(file)?;
        let path = format!("assets/{modid}/blockstates/{name}.json");
        if let Ok(mut entry) = zip.by_name(&path) {
            let mut raw = String::new();
            std::io::Read::read_to_string(&mut entry, &mut raw)?;
            let model =
                json!({"source": block.id, "blockstate": serde_json::from_str::<Value>(&raw)?})
                    .to_string();
            fs::create_dir_all(cache_file.parent().unwrap())?;
            fs::write(&cache_file, &model)?;
            return Ok(Some(Asset {
                model,
                texture: None,
            }));
        };
    }
    Ok(None)
}

fn inject(
    project: &mut Value,
    resolved: &[(Block, Option<Asset>)],
    origin: Point,
    config: &Config,
) -> Result<usize> {
    let root = project
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!("projeto base precisa ser um objeto JSON"))?;
    let nodes = root
        .entry("modmator")
        .or_insert_with(|| json!({"static": [], "interactive": []}));
    let groups = nodes.as_object_mut().unwrap();
    let mut rotated_blocks = 0usize;
    for (block, asset) in resolved {
        let interactive = config
            .interactive
            .iter()
            .any(|prefix| block.id.starts_with(prefix));
        let facing = block.state.get("facing").map(String::as_str);
        let (rotation_y, rotated) = sanitize::normalize_rotation_y(facing, 0.0);
        if rotated {
            rotated_blocks += 1;
        }
        let item = json!({
            "id": block.id,
            "position": [block.x - origin.x, block.y - origin.y, block.z - origin.z],
            "rotation": [0.0, rotation_y, 0.0],
            "state": block.state,
            "model": asset.as_ref().map(|a| a.model.clone()).unwrap_or_else(|| "modmator:missing_proxy".into()),
        });
        groups
            .entry(if interactive { "interactive" } else { "static" })
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(item);
    }
    Ok(rotated_blocks)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_point() {
        assert_eq!(
            parse_point("-1, 2, 3").unwrap(),
            Point { x: -1, y: 2, z: 3 }
        );
    }
    #[test]
    fn bounds_are_inclusive() {
        let b = Block {
            id: "a:b".into(),
            state: BTreeMap::new(),
            x: 1,
            y: 2,
            z: 3,
        };
        assert!(in_bounds(
            &b,
            Point { x: 1, y: 2, z: 3 },
            Point { x: 1, y: 2, z: 3 }
        ));
    }
    #[test]
    fn injects_groups() {
        let mut v = json!({"version": 1});
        let b = Block {
            id: "m:chair".into(),
            state: BTreeMap::new(),
            x: 2,
            y: 3,
            z: 4,
        };
        inject(
            &mut v,
            &[(b, None)],
            Point { x: 0, y: 0, z: 0 },
            &Config::default(),
        )
        .unwrap();
        assert_eq!(
            v["modmator"]["static"][0]["model"],
            "modmator:missing_proxy"
        );
        assert_eq!(
            v["modmator"]["static"][0]["rotation"],
            json!([0.0, 0.0, 0.0])
        );
    }

    #[test]
    fn injects_facing_rotation() {
        let mut v = json!({"version": 1});
        let b = Block {
            id: "m:chair".into(),
            state: BTreeMap::from([("facing".to_string(), "west".to_string())]),
            x: 0,
            y: 0,
            z: 0,
        };
        let rotated = inject(
            &mut v,
            &[(b, None)],
            Point { x: 0, y: 0, z: 0 },
            &Config::default(),
        )
        .unwrap();
        assert_eq!(rotated, 1);
        assert_eq!(
            v["modmator"]["static"][0]["rotation"],
            json!([0.0, 270.0, 0.0])
        );
    }
}
