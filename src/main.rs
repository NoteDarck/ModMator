#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

mod anvil;
mod gui;
mod mod_models;
mod preview;
mod schematic;
mod world_data;

#[derive(Parser, Debug)]
#[command(
    name = "modmator",
    version,
    about = "Importa recortes de mundos Minecraft como cenários do Mine-imator"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Abre a interface gráfica desktop.
    Gui,
    /// Lê uma região do mundo e grava um cenário .schematic.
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
        output: PathBuf,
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
        .map(|value| {
            value
                .trim()
                .parse()
                .map_err(|_| format!("coordenada inválida: {value}"))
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

#[cfg(all(windows, not(debug_assertions)))]
fn attach_parent_console() {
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
            output,
        }) => scan(world, mods, min, max, output),
    }
}

fn scan(world: PathBuf, mods: PathBuf, min: Point, max: Point, output: PathBuf) -> Result<()> {
    if !world.exists() {
        bail!("pasta/arquivo do mundo não existe: {}", world.display());
    }
    if !mods.exists() {
        bail!("pasta de mods não existe: {}", mods.display());
    }
    if output
        .extension()
        .is_none_or(|extension| extension != "schematic")
    {
        bail!("a saída precisa terminar em .schematic para ser aberta como cenário no Mine-imator");
    }

    eprintln!("ModMator: lendo entrada {}", world.display());
    let blocks = read_blocks(&world, min, max, |current, total, label| {
        eprintln!("ModMator: PROGRESS {current} {total} {label}");
    })
    .context("não foi possível ler os blocos do mundo")?;
    eprintln!("ModMator: {} blocos no recorte selecionado", blocks.len());
    schematic::write(&output, &blocks, min, max).context("não foi possível gravar o cenário")?;
    let (exported_models, unresolved_models) =
        mod_models::export_for_blocks(&output, &blocks, &mods)?;
    eprintln!(
        "ModMator: cenário Mine-imator gravado em {}",
        output.display()
    );
    if exported_models > 0 || unresolved_models > 0 {
        eprintln!(
            "ModMator: {exported_models} modelo(s) modded exportado(s), {unresolved_models} sem modelo/textura; veja o manifesto ao lado do cenário"
        );
    }
    Ok(())
}

fn in_bounds(block: &Block, min: Point, max: Point) -> bool {
    block.x >= min.x.min(max.x)
        && block.x <= min.x.max(max.x)
        && block.y >= min.y.min(max.y)
        && block.y <= min.y.max(max.y)
        && block.z >= min.z.min(max.z)
        && block.z <= min.z.max(max.z)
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
    let world = world_data::world_root(world);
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
    if world.is_file()
        && world
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("leveldata.dat"))
    {
        bail!(
            "arquivo {} tem nome incorreto: o Minecraft usa level.dat; selecione a pasta do save ou o arquivo level.dat",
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
        .filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .map(|(number, line)| {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() < 4 {
                bail!("linha {} inválida em {}", number + 1, path.display());
            }
            Ok(Block {
                id: parts[0].to_string(),
                x: parts[1].parse()?,
                y: parts[2].parse()?,
                z: parts[3].parse()?,
                state: BTreeMap::new(),
            })
        })
        .collect()
}

pub(crate) fn find_jars(mods: &Path) -> Result<Vec<PathBuf>> {
    Ok(WalkDir::new(mods)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path().to_path_buf())
        .filter(|path| path.extension().is_some_and(|extension| extension == "jar"))
        .collect())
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
    fn bounds_are_inclusive_even_if_corners_are_reversed() {
        let block = Block {
            id: "a:b".into(),
            state: BTreeMap::new(),
            x: 1,
            y: 2,
            z: 3,
        };
        assert!(in_bounds(
            &block,
            Point { x: 3, y: 4, z: 5 },
            Point { x: 1, y: 2, z: 3 }
        ));
    }
}
