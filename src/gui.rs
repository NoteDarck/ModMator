use crate::preview::{self, Terrain};
use eframe::egui::{self, Color32, FontFamily, FontId, RichText, Stroke, TextStyle};
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;

// Paleta escura com um verde de destaque, usada em todas as caixas da janela.
const BG: Color32 = Color32::from_rgb(13, 17, 23);
const CARD: Color32 = Color32::from_rgb(21, 28, 37);
const CARD_BORDER: Color32 = Color32::from_rgb(44, 57, 73);
const INPUT_BG: Color32 = Color32::from_rgb(10, 14, 19);
const LOG_BG: Color32 = Color32::from_rgb(8, 12, 16);
const TEXT: Color32 = Color32::from_rgb(230, 237, 243);
const MUTED: Color32 = Color32::from_rgb(148, 163, 184);
const SUBTLE: Color32 = Color32::from_rgb(148, 163, 184);
const ACCENT: Color32 = Color32::from_rgb(63, 185, 128);
const ACCENT_ACTIVE: Color32 = Color32::from_rgb(48, 160, 110);
const ON_ACCENT: Color32 = Color32::from_rgb(8, 17, 13);
const OK: Color32 = Color32::from_rgb(74, 222, 128);
const ERROR: Color32 = Color32::from_rgb(248, 113, 113);
const WARN: Color32 = Color32::from_rgb(251, 191, 36);

fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

fn body_font() -> FontId {
    FontId::new(14.5, FontFamily::Proportional)
}

fn mono_font() -> FontId {
    FontId::new(12.5, FontFamily::Monospace)
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf")),
    );
    fonts.font_data.insert(
        "Inter SemiBold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Inter-SemiBold.ttf")),
    );
    fonts.font_data.insert(
        "JetBrains Mono".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "JetBrains Mono".to_owned());
    fonts.families.insert(
        semibold(),
        vec!["Inter SemiBold".to_owned(), "Inter".to_owned()],
    );
    ctx.set_fonts(fonts);
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    style.text_styles = [
        (TextStyle::Heading, FontId::new(26.0, semibold())),
        (TextStyle::Body, body_font()),
        (TextStyle::Button, body_font()),
        (
            TextStyle::Small,
            FontId::new(12.0, FontFamily::Proportional),
        ),
        (TextStyle::Monospace, mono_font()),
    ]
    .into();

    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.window_margin = egui::Margin::same(14.0);
    style.spacing.menu_margin = egui::Margin::same(10.0);
    style.spacing.indent = 18.0;
    style.spacing.interact_size = egui::vec2(40.0, 30.0);
    style.spacing.text_edit_width = 300.0;
    style.spacing.scroll.floating = false;
    style.spacing.scroll.bar_width = 10.0;

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = CARD;
    visuals.window_stroke = Stroke::new(1.0_f32, CARD_BORDER);
    visuals.window_rounding = egui::Rounding::same(12.0);
    visuals.menu_rounding = egui::Rounding::same(10.0);
    visuals.extreme_bg_color = INPUT_BG;
    visuals.faint_bg_color = Color32::from_rgb(26, 34, 45);
    visuals.code_bg_color = INPUT_BG;
    visuals.selection.bg_fill = Color32::from_rgb(30, 74, 58);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = WARN;
    visuals.error_fg_color = ERROR;

    let rounding = egui::Rounding::same(9.0);
    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.weak_bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, CARD_BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.noninteractive.rounding = rounding;

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(31, 41, 53);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(27, 36, 47);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, CARD_BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.inactive.rounding = rounding;

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(38, 50, 65);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(34, 45, 59);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.hovered.rounding = rounding;
    visuals.widgets.hovered.expansion = 1.0;

    visuals.widgets.active.bg_fill = Color32::from_rgb(44, 58, 75);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(40, 53, 69);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_ACTIVE);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.active.rounding = rounding;

    visuals.widgets.open = visuals.widgets.hovered;

    style.visuals = visuals;
    ctx.set_style(style);
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Running,
    Succeeded,
    Failed,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    Import,
    Preview,
}

#[derive(Default)]
enum PreviewState {
    #[default]
    Idle,
    Loading,
    Loaded,
    Failed(String),
}

struct Camera {
    yaw: f32,
    pitch: f32,
    zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.85,
            pitch: 0.55,
            zoom: 1.0,
        }
    }
}

enum PreviewMsg {
    Progress(String),
    Done(std::result::Result<Terrain, String>),
}

#[derive(Default, Deserialize, Serialize)]
struct LastSession {
    world: String,
    mods: String,
    min: String,
    max: String,
    output: String,
}

#[derive(Default)]
struct GuiApp {
    world: String,
    mods: String,
    min: String,
    max: String,
    output: String,
    log: String,
    phase: Phase,
    progress: f32,
    progress_label: String,
    result_rx: Option<Receiver<RunResult>>,
    notice: Option<(String, Color32)>,
    tab: Tab,
    preview_state: PreviewState,
    preview_rx: Option<Receiver<PreviewMsg>>,
    preview_label: String,
    preview_notice: Option<String>,
    terrain: Option<Terrain>,
    preview_textures: HashMap<String, egui::TextureHandle>,
    camera: Camera,
    selection_anchor: Option<egui::Pos2>,
}

enum RunResult {
    Log(String),
    Finished { success: bool, output: String },
}

impl GuiApp {
    fn session_path() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
            .map(|home| home.join(".modmator-session.json"))
    }

    fn load_session(&mut self) {
        let Some(path) = Self::session_path() else {
            return;
        };
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        let Ok(session) = serde_json::from_slice::<LastSession>(&bytes) else {
            return;
        };
        self.world = session.world;
        self.mods = session.mods;
        self.min = session.min;
        self.max = session.max;
        self.output = session.output;
    }

    fn save_session(&self) {
        let Some(path) = Self::session_path() else {
            return;
        };
        let session = LastSession {
            world: self.world.clone(),
            mods: self.mods.clone(),
            min: self.min.clone(),
            max: self.max.clone(),
            output: self.output.clone(),
        };
        if let Ok(bytes) = serde_json::to_vec_pretty(&session) {
            let _ = std::fs::write(path, bytes);
        }
    }

    fn auto_detect(&mut self) {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let mut minecraft_roots = Vec::new();
        if let Some(appdata) = std::env::var_os("APPDATA") {
            minecraft_roots.push(PathBuf::from(appdata).join(".minecraft"));
        }
        if let Some(home) = &home {
            minecraft_roots.push(home.join(".minecraft"));
            minecraft_roots.push(home.join(".local/share/minecraft"));
            minecraft_roots.push(home.join("Library/Application Support/minecraft"));
        }

        if self.world.trim().is_empty() {
            for root in &minecraft_roots {
                let saves = root.join("saves");
                let Ok(entries) = std::fs::read_dir(&saves) else {
                    continue;
                };
                if let Some(path) = entries
                    .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                    .find(|path| path.join("level.dat").is_file() && path.join("region").is_dir())
                {
                    self.world = path.display().to_string();
                    break;
                }
            }
        }
        if self.mods.trim().is_empty() {
            let mut candidates = minecraft_roots
                .iter()
                .map(|root| root.join("mods"))
                .collect::<Vec<_>>();
            if let Some(home) = home {
                candidates.push(home.join(".local/share/PrismLauncher/instances"));
                candidates.push(home.join(".local/share/modrinth-app/profiles"));
            }
            if let Some(path) = candidates.into_iter().find(|path| {
                crate::find_jars(path)
                    .map(|jars| !jars.is_empty())
                    .unwrap_or(false)
            }) {
                self.mods = path.display().to_string();
            }
        }
        if self.output.trim().is_empty() {
            self.output = "modmator-export.schematic".into();
        }
    }

    fn set_limits_from_level_data(&mut self, use_player: bool) {
        let Some(world) = (!self.world.trim().is_empty()).then(|| PathBuf::from(self.world.trim()))
        else {
            self.notice = Some((
                "Escolha um mundo antes de usar o spawn/jogador.".into(),
                WARN,
            ));
            return;
        };
        let info = match crate::world_data::read_level_dat(&world) {
            Ok(Some(info)) => info,
            Ok(None) => {
                self.notice = Some((
                    "Não encontrei level.dat. O nome correto é level.dat; selecione a pasta do save.".into(),
                    WARN,
                ));
                return;
            }
            Err(error) => {
                self.notice = Some((format!("Não foi possível ler level.dat: {error}"), WARN));
                return;
            }
        };
        let anchor = if use_player {
            info.player_position.map(|position| crate::Point {
                x: position[0].round() as i32,
                y: position[1].round() as i32,
                z: position[2].round() as i32,
            })
        } else {
            info.spawn.map(|point| crate::Point {
                x: point[0],
                y: point[1],
                z: point[2],
            })
        };
        let Some(center) = anchor else {
            self.notice = Some((
                "Essa informação não está disponível no level.dat.".into(),
                WARN,
            ));
            return;
        };
        let lower = crate::Point {
            x: center.x - 32,
            y: center.y - 12,
            z: center.z - 32,
        };
        let upper = crate::Point {
            x: center.x + 31,
            y: center.y + 19,
            z: center.z + 31,
        };
        self.min = format!("{},{},{}", lower.x, lower.y, lower.z);
        self.max = format!("{},{},{}", upper.x, upper.y, upper.z);
        self.notice = Some((
            format!(
                "Recorte centralizado no {}.",
                if use_player { "jogador" } else { "spawn" }
            ),
            ACCENT,
        ));
    }

    fn browse_dir(value: &mut String) {
        if let Some(path) = FileDialog::new().pick_folder() {
            *value = path.display().to_string();
        }
    }

    fn browse_level_dat(value: &mut String) {
        if let Some(path) = FileDialog::new()
            .add_filter("Minecraft level.dat", &["dat"])
            .pick_file()
        {
            *value = path.display().to_string();
        }
    }

    fn browse_file(
        value: &mut String,
        save: bool,
        filter: &'static [(&'static str, &'static [&'static str])],
    ) {
        let dialog = FileDialog::new().add_filter(filter[0].0, filter[0].1);
        let path = if save {
            dialog.save_file()
        } else {
            dialog.pick_file()
        };
        if let Some(path) = path {
            *value = path.display().to_string();
        }
    }

    fn start_scan(&mut self) {
        if self.phase == Phase::Running {
            return;
        }
        self.notice = None;
        let fields = [
            ("mundo", self.world.trim()),
            ("mods", self.mods.trim()),
            ("mínimo", self.min.trim()),
            ("máximo", self.max.trim()),
            ("saída", self.output.trim()),
        ];
        if let Some((name, _)) = fields.iter().find(|(_, value)| value.is_empty()) {
            self.notice = Some((format!("Preencha o campo {name} antes de executar."), WARN));
            return;
        }

        let executable = match std::env::current_exe() {
            Ok(path) => path,
            Err(error) => {
                self.notice = Some((
                    format!("Não foi possível localizar o executável: {error}"),
                    ERROR,
                ));
                return;
            }
        };
        let args = vec![
            "scan".to_string(),
            format!("--world={}", self.world.trim()),
            format!("--mods={}", self.mods.trim()),
            format!("--min={}", self.min.trim()),
            format!("--max={}", self.max.trim()),
            format!("--output={}", self.output.trim()),
        ];
        self.save_session();
        let (tx, rx) = mpsc::channel();
        self.result_rx = Some(rx);
        self.phase = Phase::Running;
        self.progress = 0.0;
        self.progress_label = "Iniciando...".into();
        self.log = "Executando ModMator...\n".into();
        thread::spawn(move || {
            let result = Command::new(executable)
                .args(args)
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn();
            let mut child = match result {
                Ok(child) => child,
                Err(error) => {
                    let _ = tx.send(RunResult::Finished {
                        success: false,
                        output: format!("Falha ao iniciar o processo: {error}"),
                    });
                    return;
                }
            };
            if let Some(stderr) = child.stderr.take() {
                for line in BufReader::new(stderr).lines() {
                    match line {
                        Ok(line) => {
                            let _ = tx.send(RunResult::Log(line));
                        }
                        Err(error) => {
                            let _ = tx.send(RunResult::Log(format!("Erro lendo log: {error}")));
                            break;
                        }
                    }
                }
            }
            match child.wait() {
                Ok(status) => {
                    let _ = tx.send(RunResult::Finished {
                        success: status.success(),
                        output: String::new(),
                    });
                }
                Err(error) => {
                    let _ = tx.send(RunResult::Finished {
                        success: false,
                        output: format!("Falha aguardando o processo: {error}"),
                    });
                }
            }
        });
    }

    fn poll_result(&mut self) {
        let Some(receiver) = self.result_rx.take() else {
            return;
        };
        let mut finished = false;
        loop {
            let event = match receiver.try_recv() {
                Ok(event) => event,
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.phase = Phase::Failed;
                    self.log
                        .push_str("\nO processo foi encerrado sem retornar resultado.\n");
                    finished = true;
                    break;
                }
            };
            match event {
                RunResult::Log(line) => {
                    if let Some(rest) = line.strip_prefix("ModMator: PROGRESS ") {
                        let mut parts = rest.splitn(3, ' ');
                        let current = parts
                            .next()
                            .and_then(|value| value.parse::<f32>().ok())
                            .unwrap_or(0.0);
                        let total = parts
                            .next()
                            .and_then(|value| value.parse::<f32>().ok())
                            .unwrap_or(1.0)
                            .max(1.0);
                        self.progress = (current / total).clamp(0.0, 1.0);
                        self.progress_label = parts.next().unwrap_or("Processando...").to_string();
                    }
                    self.log.push_str(&line);
                    self.log.push('\n');
                }
                RunResult::Finished { success, output } => {
                    self.phase = if success {
                        Phase::Succeeded
                    } else {
                        Phase::Failed
                    };
                    self.log.push_str(&output);
                    self.progress = if success { 1.0 } else { self.progress };
                    self.progress_label = if success {
                        "Concluído".into()
                    } else {
                        "Falhou".into()
                    };
                    self.log.push_str(if success {
                        "\nConcluído com sucesso.\n"
                    } else {
                        "\nFalha. Leia a mensagem acima.\n"
                    });
                    finished = true;
                    break;
                }
            }
        }
        if !finished {
            self.result_rx = Some(receiver);
        }
    }

    fn start_preview(&mut self) {
        if matches!(self.preview_state, PreviewState::Loading) {
            return;
        }
        let world = self.world.trim().to_string();
        let mods = self.mods.trim().to_string();
        if world.is_empty() || mods.is_empty() {
            self.preview_notice = Some("Preencha Mundo e Mods na aba Importar.".into());
            return;
        }
        let min = match crate::parse_point(self.min.trim()) {
            Ok(point) => point,
            Err(error) => {
                self.preview_notice = Some(format!("Limite mínimo inválido: {error}"));
                return;
            }
        };
        let max = match crate::parse_point(self.max.trim()) {
            Ok(point) => point,
            Err(error) => {
                self.preview_notice = Some(format!("Limite máximo inválido: {error}"));
                return;
            }
        };
        self.preview_notice = None;
        self.preview_state = PreviewState::Loading;
        self.preview_label = "Lendo o mundo...".into();
        let (tx, rx) = mpsc::channel();
        self.preview_rx = Some(rx);
        thread::spawn(move || {
            let tx_progress = tx.clone();
            let mut progress = move |current: usize, total: usize, label: &str| {
                let text = if total > 0 {
                    format!("{label} ({current}/{total})")
                } else {
                    label.to_string()
                };
                let _ = tx_progress.send(PreviewMsg::Progress(text));
            };
            let result = preview::build(
                &std::path::PathBuf::from(world),
                &std::path::PathBuf::from(mods),
                min,
                max,
                &mut progress,
            )
            .map_err(|error| format!("{error:#}"));
            let _ = tx.send(PreviewMsg::Done(result));
        });
    }

    fn poll_preview(&mut self) {
        let Some(receiver) = self.preview_rx.take() else {
            return;
        };
        let mut done = false;
        loop {
            match receiver.try_recv() {
                Ok(PreviewMsg::Progress(label)) => {
                    self.preview_label = label;
                }
                Ok(PreviewMsg::Done(result)) => {
                    match result {
                        Ok(terrain) => {
                            self.terrain = Some(terrain);
                            self.preview_textures.clear();
                            self.preview_state = PreviewState::Loaded;
                            self.camera = Camera::default();
                        }
                        Err(error) => {
                            self.terrain = None;
                            self.preview_state = PreviewState::Failed(error);
                        }
                    }
                    done = true;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    if !matches!(
                        self.preview_state,
                        PreviewState::Loaded | PreviewState::Failed(_)
                    ) {
                        self.preview_state = PreviewState::Failed(
                            "A leitura do terreno terminou sem resultado.".into(),
                        );
                    }
                    done = true;
                    break;
                }
            }
        }
        if !done {
            self.preview_rx = Some(receiver);
        }
    }

    fn tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (tab, label) in [(Tab::Import, "Importar"), (Tab::Preview, "Visualizador")] {
                let selected = self.tab == tab;
                let button = egui::Button::new(
                    RichText::new(label)
                        .font(FontId::new(
                            14.0,
                            if selected {
                                semibold()
                            } else {
                                FontFamily::Proportional
                            },
                        ))
                        .color(if selected { ON_ACCENT } else { TEXT }),
                )
                .fill(if selected {
                    ACCENT
                } else {
                    Color32::from_rgb(26, 36, 48)
                })
                .stroke(if selected {
                    Stroke::NONE
                } else {
                    Stroke::new(1.0_f32, CARD_BORDER)
                })
                .rounding(egui::Rounding::same(9.0))
                .min_size(egui::vec2(140.0, 36.0));
                if ui.add(button).clicked() {
                    self.tab = tab;
                }
            }
        });
    }

    fn preview_view(&mut self, ui: &mut egui::Ui) {
        let loading = matches!(self.preview_state, PreviewState::Loading);
        let ready = !self.world.trim().is_empty()
            && !self.mods.trim().is_empty()
            && !self.min.trim().is_empty()
            && !self.max.trim().is_empty();

        Self::card(ui, "Simulador de terreno", |ui| {
            ui.horizontal(|ui| {
                let button = egui::Button::new(
                    RichText::new(if loading {
                        "Carregando..."
                    } else {
                        "Carregar terreno"
                    })
                    .font(FontId::new(14.5, semibold()))
                    .color(if ready && !loading { ON_ACCENT } else { MUTED }),
                )
                .fill(if ready && !loading {
                    ACCENT
                } else {
                    Color32::from_rgb(34, 46, 59)
                })
                .stroke(Stroke::NONE)
                .rounding(egui::Rounding::same(9.0))
                .min_size(egui::vec2(190.0, 36.0));
                if ui.add_enabled(ready && !loading, button).clicked() {
                    self.start_preview();
                }
                let clear_button = egui::Button::new(RichText::new("Limpar").color(TEXT))
                    .rounding(egui::Rounding::same(9.0))
                    .min_size(egui::vec2(90.0, 36.0));
                if ui
                    .add_enabled(self.terrain.is_some(), clear_button)
                    .clicked()
                {
                    self.terrain = None;
                    self.preview_state = PreviewState::Idle;
                    self.preview_notice = None;
                }
                ui.add_space(4.0);
                match &self.preview_state {
                    PreviewState::Loading => {
                        ui.spinner();
                        ui.label(RichText::new(&self.preview_label).color(MUTED));
                    }
                    PreviewState::Loaded => {
                        if let Some(terrain) = &self.terrain {
                            ui.label(
                                RichText::new(format!(
                                    "{} blocos · {} tipos de bloco",
                                    terrain.block_count, terrain.unique_blocks
                                ))
                                .color(MUTED)
                                .size(13.0),
                            );
                            if let Some(info) = &terrain.world_info {
                                let spawn = info
                                    .spawn
                                    .map(|point| format!("spawn {},{},{}", point[0], point[1], point[2]))
                                    .unwrap_or_else(|| "spawn não definido".into());
                                let dimension = info
                                    .dimension
                                    .as_deref()
                                    .unwrap_or("dimensão não informada");
                                let time = info
                                    .time
                                    .map(|time| format!(" · tempo {time}"))
                                    .unwrap_or_default();
                                ui.label(
                                    RichText::new(format!(
                                        "level.dat · {spawn} · {dimension}{time}{}",
                                        info.data_version
                                            .map(|version| format!(" · DataVersion {version}"))
                                            .unwrap_or_default()
                                    ))
                                    .color(ACCENT)
                                    .size(12.0),
                                );
                                if let Some(position) = info.player_position {
                                    ui.label(
                                        RichText::new(format!(
                                            "posição do jogador: {:.1}, {:.1}, {:.1}",
                                            position[0], position[1], position[2]
                                        ))
                                        .color(MUTED)
                                        .size(12.0),
                                    );
                                }
                            } else {
                                ui.label(
                                    RichText::new(
                                        "level.dat não encontrado; visualizando apenas os chunks Anvil.",
                                    )
                                    .color(WARN)
                                    .size(12.0),
                                );
                            }
                        }
                    }
                    PreviewState::Failed(error) => {
                        ui.label(RichText::new(error).color(ERROR).size(13.0));
                    }
                    PreviewState::Idle => {
                        ui.label(
                            RichText::new(if ready {
                                "Pronto para carregar."
                            } else {
                                "Preencha Mundo, Mods e os limites na aba Importar."
                            })
                            .color(MUTED)
                            .size(13.0),
                        );
                    }
                }
            });

            if let Some(note) = &self.preview_notice {
                ui.label(RichText::new(note).color(WARN).size(13.0));
            }
            ui.label(
                RichText::new(
                    "Arraste para girar · roda do mouse para aproximar · cores pela textura média de cada bloco achada nos .jar",
                )
                .size(12.0)
                .color(MUTED),
            );
            if let Some(terrain) = &self.terrain {
                if terrain.truncated {
                    ui.label(
                        RichText::new(
                            "Recorte grande: a pré-visualização mostra só uma parte das faces — reduza os limites para ver tudo.",
                        )
                        .color(WARN)
                        .size(12.0),
                    );
                }
                if terrain.missing_textures > 0 {
                    ui.label(
                        RichText::new(format!(
                            "{} tipo(s) sem textura nos jars: aparecem com cor gerada.",
                            terrain.missing_textures
                        ))
                        .size(12.0)
                        .color(MUTED),
                    );
                }
            }
            if self.terrain.is_some() {
                self.selection_map(ui);
            }
            ui.add_space(4.0);

            let height = (ui.available_height() - 4.0).max(220.0);
            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), height),
                egui::Sense::click_and_drag(),
            );

            if response.dragged() {
                let delta = response.drag_delta();
                self.camera.yaw -= delta.x * 0.008;
                self.camera.pitch = (self.camera.pitch + delta.y * 0.008).clamp(0.05, 1.5);
            }
            if response.hovered() {
                let scroll = ui.input(|input| input.smooth_scroll_delta.y);
                if scroll != 0.0 {
                    self.camera.zoom =
                        (self.camera.zoom * (1.0 + scroll * 0.0015)).clamp(0.25, 12.0);
                }
            }

            let painter = ui.painter_at(rect);
            painter.rect(
                rect,
                egui::Rounding::same(10.0),
                Color32::from_rgb(10, 14, 19),
                Stroke::new(1.0_f32, Color32::from_rgb(32, 42, 54)),
            );
            if let Some(terrain) = &self.terrain {
                draw_terrain(
                    &painter,
                    rect,
                    terrain,
                    &self.camera,
                    &self.preview_textures,
                );
            } else {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Escolha mundo, mods e limites e clique em Carregar terreno.",
                    FontId::new(14.0, FontFamily::Proportional),
                    MUTED,
                );
            }
        });
    }

    fn selection_map(&mut self, ui: &mut egui::Ui) {
        let Ok(first) = crate::parse_point(self.min.trim()) else {
            return;
        };
        let Ok(second) = crate::parse_point(self.max.trim()) else {
            return;
        };
        let low = crate::Point {
            x: first.x.min(second.x),
            y: first.y.min(second.y),
            z: first.z.min(second.z),
        };
        let high = crate::Point {
            x: first.x.max(second.x),
            y: first.y.max(second.y),
            z: first.z.max(second.z),
        };
        let span_x = (high.x - low.x + 1).max(1) as f32;
        let span_z = (high.z - low.z + 1).max(1) as f32;
        ui.label(
            RichText::new("Mapa superior — arraste entre dois cantos para escolher a área; a altura Y permanece igual.")
                .size(12.0)
                .color(MUTED),
        );
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 210.0),
            egui::Sense::click_and_drag(),
        );
        let aspect = span_x / span_z;
        let available = rect.shrink(8.0);
        let map_size = if aspect > available.width() / available.height() {
            egui::vec2(available.width(), available.width() / aspect)
        } else {
            egui::vec2(available.height() * aspect, available.height())
        };
        let map_rect = egui::Rect::from_center_size(available.center(), map_size);
        let painter = ui.painter_at(rect);
        painter.rect(
            rect,
            egui::Rounding::same(8.0),
            Color32::from_rgb(10, 14, 19),
            Stroke::new(1.0_f32, CARD_BORDER),
        );
        painter.rect_filled(
            map_rect,
            egui::Rounding::same(2.0),
            Color32::from_rgb(13, 21, 27),
        );

        if let Some(terrain) = &self.terrain {
            for face in terrain
                .faces
                .iter()
                .filter(|face| face.normal[1] > 0.9)
                .take(60_000)
            {
                let min_x = face
                    .quad
                    .iter()
                    .map(|point| point[0])
                    .fold(f32::INFINITY, f32::min);
                let max_x = face
                    .quad
                    .iter()
                    .map(|point| point[0])
                    .fold(f32::NEG_INFINITY, f32::max);
                let min_z = face
                    .quad
                    .iter()
                    .map(|point| point[2])
                    .fold(f32::INFINITY, f32::min);
                let max_z = face
                    .quad
                    .iter()
                    .map(|point| point[2])
                    .fold(f32::NEG_INFINITY, f32::max);
                let map_x =
                    |x: f32| map_rect.left() + (x - low.x as f32) / span_x * map_rect.width();
                let map_z =
                    |z: f32| map_rect.top() + (z - low.z as f32) / span_z * map_rect.height();
                let block_rect = egui::Rect::from_min_max(
                    egui::pos2(map_x(min_x), map_z(min_z)),
                    egui::pos2(map_x(max_x), map_z(max_z)),
                );
                let color = Color32::from_rgb(
                    (face.color[0].clamp(0.0, 1.0) * 255.0) as u8,
                    (face.color[1].clamp(0.0, 1.0) * 255.0) as u8,
                    (face.color[2].clamp(0.0, 1.0) * 255.0) as u8,
                );
                painter.rect_filled(block_rect, egui::Rounding::ZERO, color);
            }
        }

        if response.drag_started() {
            self.selection_anchor = response.interact_pointer_pos();
        }
        let drag_end = response
            .drag_stopped()
            .then(|| response.interact_pointer_pos())
            .flatten();
        if let (Some(anchor), Some(pointer)) =
            (self.selection_anchor, response.interact_pointer_pos())
        {
            if response.dragged() || drag_end.is_some() {
                let selection = egui::Rect::from_two_pos(anchor, pointer).intersect(map_rect);
                painter.rect_filled(
                    selection,
                    egui::Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(63, 185, 128, 45),
                );
                painter.rect_stroke(
                    selection,
                    egui::Rounding::ZERO,
                    Stroke::new(2.0_f32, ACCENT),
                );
            }
        }
        if let (Some(anchor), Some(pointer)) = (self.selection_anchor, drag_end) {
            if anchor.distance(pointer) >= 6.0 {
                let world_at = |point: egui::Pos2| crate::Point {
                    x: low.x
                        + (((point.x.clamp(map_rect.left(), map_rect.right()) - map_rect.left())
                            / map_rect.width())
                            * (span_x - 1.0))
                            .round() as i32,
                    y: low.y,
                    z: low.z
                        + (((point.y.clamp(map_rect.top(), map_rect.bottom()) - map_rect.top())
                            / map_rect.height())
                            * (span_z - 1.0))
                            .round() as i32,
                };
                let a = world_at(anchor);
                let b = world_at(pointer);
                let new_min = crate::Point {
                    x: a.x.min(b.x),
                    y: low.y,
                    z: a.z.min(b.z),
                };
                let new_max = crate::Point {
                    x: a.x.max(b.x),
                    y: high.y,
                    z: a.z.max(b.z),
                };
                self.min = format!("{},{},{}", new_min.x, new_min.y, new_min.z);
                self.max = format!("{},{},{}", new_max.x, new_max.y, new_max.z);
                self.selection_anchor = None;
                self.start_preview();
            }
        } else if response.drag_stopped() {
            self.selection_anchor = None;
        }
    }

    fn card<R>(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::none()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, CARD_BORDER))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::same(16.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(title)
                        .font(FontId::new(11.5, semibold()))
                        .color(SUBTLE),
                );
                ui.add_space(4.0);
                add_contents(ui)
            })
            .inner
    }

    fn badge(ui: &mut egui::Ui, text: &str) {
        let font = FontId::new(12.0, semibold());
        let galley = ui.painter().layout_no_wrap(text.to_owned(), font, MUTED);
        let size = galley.size() + egui::vec2(20.0, 8.0);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter().rect(
            rect,
            egui::Rounding::same(999.0),
            Color32::from_rgb(26, 36, 48),
            Stroke::new(1.0_f32, CARD_BORDER),
        );
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, MUTED);
    }

    fn progress_bar(ui: &mut egui::Ui, progress: f32, fill: Color32) {
        let height = 10.0;
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), height),
            egui::Sense::hover(),
        );
        let rounding = egui::Rounding::same(height / 2.0);
        ui.painter()
            .rect(rect, rounding, Color32::from_rgb(34, 46, 60), Stroke::NONE);
        let progress = progress.clamp(0.0, 1.0);
        if progress > 0.0 {
            let filled = egui::Rect::from_min_size(
                rect.min,
                egui::vec2((rect.width() * progress).max(height), rect.height()),
            );
            ui.painter().rect(filled, rounding, fill, Stroke::NONE);
        }
    }

    fn field_row(
        ui: &mut egui::Ui,
        label: &str,
        hint: &str,
        value: &mut String,
        button: &str,
        folder: bool,
        save: bool,
        filter: &'static [(&'static str, &'static [&'static str])],
    ) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let clicked = ui
                    .add(
                        egui::Button::new(RichText::new(button).color(TEXT))
                            .min_size(egui::vec2(120.0, 30.0)),
                    )
                    .clicked();
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add_sized(
                        [112.0, 30.0],
                        egui::Label::new(RichText::new(label).color(MUTED)),
                    );
                    let edit_width = (ui.available_width() - 2.0).max(120.0);
                    ui.add(
                        egui::TextEdit::singleline(value)
                            .hint_text(RichText::new(hint).color(SUBTLE))
                            .font(body_font())
                            .desired_width(edit_width),
                    );
                });
                if clicked {
                    if folder {
                        Self::browse_dir(value);
                    } else {
                        Self::browse_file(value, save, filter);
                    }
                }
            });
        });
    }

    fn header(ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("ModMator")
                        .font(FontId::new(28.0, semibold()))
                        .color(TEXT),
                );
                ui.label(
                    RichText::new(
                        "Selecione um recorte e exporte cenário para Mine-imator · F11 tela cheia",
                    )
                    .size(13.5)
                    .color(MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                Self::badge(ui, concat!("v", env!("CARGO_PKG_VERSION")));
            });
        });
    }

    fn inputs_card(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Detectar Minecraft automaticamente").clicked() {
                self.auto_detect();
                self.notice = Some((
                    "Busca automática concluída; confira os caminhos encontrados.".into(),
                    ACCENT,
                ));
            }
            if ui.button("Limpar caminhos").clicked() {
                self.world.clear();
                self.mods.clear();
                self.output.clear();
                self.notice = None;
            }
        });
        ui.add_space(6.0);
        Self::card(ui, "Entradas", |ui| {
            Self::field_row(
                ui,
                "Mundo",
                "Pasta do save (region/*.mca) ou arquivo level.dat",
                &mut self.world,
                "Escolher pasta",
                true,
                false,
                &[],
            );
            ui.horizontal(|ui| {
                ui.add_space(112.0);
                if ui.button("Selecionar arquivo level.dat").clicked() {
                    Self::browse_level_dat(&mut self.world);
                }
                ui.label(
                    RichText::new(
                        "Pasta recomendada; level.dat sozinho não contém os blocos do terreno.",
                    )
                    .color(SUBTLE)
                    .size(11.0),
                );
            });
            Self::field_row(
                ui,
                "Mods",
                "Pasta com os arquivos .jar dos mods",
                &mut self.mods,
                "Escolher pasta",
                true,
                false,
                &[],
            );
            Self::field_row(
                ui,
                "Saída",
                "Cenário .schematic que o Mine-imator abre como Scenery",
                &mut self.output,
                "Salvar como",
                false,
                true,
                &[("Mine-imator schematic", &["schematic"])],
            );
        });
    }

    fn limits_card(&mut self, ui: &mut egui::Ui) {
        Self::card(ui, "Limites do recorte", |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Mínimo (x,y,z)").color(MUTED));
                ui.add(
                    egui::TextEdit::singleline(&mut self.min)
                        .hint_text(RichText::new("-20,60,-20").color(SUBTLE))
                        .font(body_font())
                        .desired_width(140.0),
                );
                ui.add_space(18.0);
                ui.label(RichText::new("Máximo (x,y,z)").color(MUTED));
                ui.add(
                    egui::TextEdit::singleline(&mut self.max)
                        .hint_text(RichText::new("20,80,20").color(SUBTLE))
                        .font(body_font())
                        .desired_width(140.0),
                );
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Tamanho rápido:").color(MUTED));
                for (label, width, height, depth) in [
                    ("Pequeno 50×20×50", 50, 20, 50),
                    ("Médio 200×30×200", 200, 30, 200),
                    ("Grande 400×50×400", 400, 50, 400),
                ] {
                    if ui.button(label).clicked() {
                        let min = crate::parse_point(self.min.trim()).ok();
                        let max = crate::parse_point(self.max.trim()).ok();
                        let center = match (min, max) {
                            (Some(min), Some(max)) => crate::Point {
                                x: (min.x + max.x) / 2,
                                y: (min.y + max.y) / 2,
                                z: (min.z + max.z) / 2,
                            },
                            (Some(point), None) | (None, Some(point)) => point,
                            (None, None) => crate::Point { x: 0, y: 64, z: 0 },
                        };
                        let lower = crate::Point {
                            x: center.x - width / 2,
                            y: center.y - height / 2,
                            z: center.z - depth / 2,
                        };
                        let upper = crate::Point {
                            x: lower.x + width - 1,
                            y: lower.y + height - 1,
                            z: lower.z + depth - 1,
                        };
                        self.min = format!("{},{},{}", lower.x, lower.y, lower.z);
                        self.max = format!("{},{},{}", upper.x, upper.y, upper.z);
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Centralizar em:").color(MUTED));
                if ui.button("Spawn do mundo").clicked() {
                    self.set_limits_from_level_data(false);
                }
                if ui.button("Posição do jogador").clicked() {
                    self.set_limits_from_level_data(true);
                }
            });
            ui.label(
                RichText::new(
                    "A seleção é o volume entre os dois cantos; ajuste as coordenadas e confira no Visualizador antes de exportar.",
                )
                .size(12.0)
                .color(MUTED),
            );
        });
    }

    fn run_card(&mut self, ui: &mut egui::Ui) {
        Self::card(ui, "Execução", |ui| {
            if let Some((message, color)) = &self.notice {
                egui::Frame::none()
                    .fill(Color32::from_rgb(30, 24, 12))
                    .stroke(Stroke::new(1.0_f32, *color))
                    .rounding(egui::Rounding::same(9.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(message).color(*color).size(13.5));
                    });
                ui.add_space(2.0);
            }

            if let (Ok(min), Ok(max)) = (
                crate::parse_point(self.min.trim()),
                crate::parse_point(self.max.trim()),
            ) {
                let width = (max.x - min.x).abs() + 1;
                let height = (max.y - min.y).abs() + 1;
                let depth = (max.z - min.z).abs() + 1;
                ui.label(
                    RichText::new(format!(
                        "Resumo: área {width} × {height} × {depth} · {} blocos possíveis",
                        i64::from(width) * i64::from(height) * i64::from(depth)
                    ))
                    .color(MUTED)
                    .size(12.0),
                );
                if let Some(terrain) = &self.terrain {
                    ui.label(
                        RichText::new(format!(
                            "Visualizado: {} blocos · {} tipos · {} sem textura",
                            terrain.block_count, terrain.unique_blocks, terrain.missing_textures
                        ))
                        .color(MUTED)
                        .size(12.0),
                    );
                }
            }

            ui.horizontal(|ui| {
                match self.phase {
                    Phase::Running => {
                        ui.spinner();
                        ui.label(
                            RichText::new(if self.progress_label.is_empty() {
                                "Processando..."
                            } else {
                                self.progress_label.as_str()
                            })
                            .color(TEXT),
                        );
                    }
                    Phase::Idle => {
                        ui.label(RichText::new("Pronto para executar.").color(MUTED));
                    }
                    Phase::Succeeded => {
                        ui.label(RichText::new("Concluído com sucesso.").color(OK).size(13.5));
                    }
                    Phase::Failed => {
                        ui.label(
                            RichText::new("A importação falhou — veja o log abaixo.")
                                .color(ERROR)
                                .size(13.5),
                        );
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let color = match self.phase {
                        Phase::Succeeded => OK,
                        Phase::Failed => ERROR,
                        _ => MUTED,
                    };
                    ui.label(
                        RichText::new(format!("{:.0}%", self.progress * 100.0))
                            .font(FontId::new(12.0, semibold()))
                            .color(color),
                    );
                });
            });

            let bar_fill = if self.phase == Phase::Failed {
                ERROR
            } else {
                ACCENT
            };
            Self::progress_bar(ui, self.progress, bar_fill);

            ui.horizontal(|ui| {
                let running = self.phase == Phase::Running;
                let label = if running {
                    "Executando..."
                } else {
                    "Executar importação"
                };
                let run_button = egui::Button::new(
                    RichText::new(label)
                        .font(FontId::new(14.5, semibold()))
                        .color(if running { MUTED } else { ON_ACCENT }),
                )
                .fill(if running {
                    Color32::from_rgb(34, 46, 59)
                } else {
                    ACCENT
                })
                .stroke(Stroke::NONE)
                .rounding(egui::Rounding::same(9.0))
                .min_size(egui::vec2(190.0, 36.0));
                let clicked = ui.add_enabled(!running, run_button).clicked();

                let clear_button = egui::Button::new(RichText::new("Limpar log").color(TEXT))
                    .rounding(egui::Rounding::same(9.0))
                    .min_size(egui::vec2(120.0, 36.0));
                let cleared = ui.add_enabled(!self.log.is_empty(), clear_button).clicked();

                if clicked {
                    self.start_scan();
                }
                if cleared {
                    self.log.clear();
                    self.notice = None;
                }
            });

            ui.add_space(2.0);
            let log_height = (ui.available_height() - 52.0).clamp(112.0, 700.0);
            ui.label(
                RichText::new("Log da execução")
                    .font(FontId::new(11.5, semibold()))
                    .color(SUBTLE),
            );
            egui::Frame::none()
                .fill(LOG_BG)
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(32, 42, 54)))
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(log_height);
                    egui::ScrollArea::vertical()
                        .max_height(log_height)
                        .auto_shrink([false, true])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if self.log.is_empty() {
                                ui.label(
                                    RichText::new("Nada executado ainda.")
                                        .font(mono_font())
                                        .color(SUBTLE),
                                );
                            } else {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&self.log)
                                            .font(mono_font())
                                            .color(Color32::from_rgb(196, 212, 226)),
                                    )
                                    .selectable(true)
                                    .wrap(),
                                );
                            }
                        });
                });
        });
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_result();
        self.poll_preview();
        if let Some(terrain) = &self.terrain {
            for (path, bytes) in &terrain.textures {
                if self.preview_textures.contains_key(path) {
                    continue;
                }
                let Ok(image) = image::load_from_memory(bytes) else {
                    continue;
                };
                let image = image.to_rgba8();
                let size = [image.width() as usize, image.height() as usize];
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
                let handle = ctx.load_texture(
                    format!("modmator-preview-{path}"),
                    color_image,
                    egui::TextureOptions::NEAREST,
                );
                self.preview_textures.insert(path.clone(), handle);
            }
        }
        if self.phase == Phase::Running || matches!(self.preview_state, PreviewState::Loading) {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if ctx.input(|input| input.key_pressed(egui::Key::F11)) {
            let fullscreen = ctx.input(|input| input.viewport().fullscreen.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG)
                    .inner_margin(egui::Margin::same(20.0)),
            )
            .show(ctx, |ui| {
                Self::header(ui);
                ui.add_space(8.0);
                self.tabs(ui);
                ui.add_space(12.0);
                if self.tab == Tab::Import {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.inputs_card(ui);
                            ui.add_space(12.0);
                            self.limits_card(ui);
                            ui.add_space(12.0);
                            self.run_card(ui);
                        });
                } else {
                    self.preview_view(ui);
                }
            });
    }
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length3(vector: [f32; 3]) -> f32 {
    dot3(vector, vector).sqrt()
}

fn normalize3(vector: [f32; 3]) -> [f32; 3] {
    let length = length3(vector);
    if length <= f32::EPSILON {
        return [0.0, 1.0, 0.0];
    }
    [vector[0] / length, vector[1] / length, vector[2] / length]
}

fn draw_terrain(
    painter: &egui::Painter,
    rect: egui::Rect,
    terrain: &Terrain,
    camera: &Camera,
    textures: &HashMap<String, egui::TextureHandle>,
) {
    let center = terrain.center;
    let distance = terrain.radius * 2.6 / camera.zoom.max(0.05);
    let pitch = camera.pitch.clamp(0.02, 1.52);
    let direction = [
        pitch.cos() * camera.yaw.sin(),
        pitch.sin(),
        pitch.cos() * camera.yaw.cos(),
    ];
    let camera_pos = [
        center[0] + distance * direction[0],
        center[1] + distance * direction[1],
        center[2] + distance * direction[2],
    ];
    let forward = normalize3(sub3(center, camera_pos));
    let right_raw = cross3(forward, [0.0, 1.0, 0.0]);
    let right = if length3(right_raw) < 1e-4 {
        [1.0, 0.0, 0.0]
    } else {
        normalize3(right_raw)
    };
    let up = cross3(right, forward);
    let field_of_view = 60.0_f32.to_radians();
    let focal = (rect.height() * 0.5) / (field_of_view / 2.0).tan();

    let mut order: Vec<(f32, usize)> = Vec::with_capacity(terrain.faces.len());
    for (index, face) in terrain.faces.iter().enumerate() {
        let cx = (face.quad[0][0] + face.quad[1][0] + face.quad[2][0] + face.quad[3][0]) * 0.25;
        let cy = (face.quad[0][1] + face.quad[1][1] + face.quad[2][1] + face.quad[3][1]) * 0.25;
        let cz = (face.quad[0][2] + face.quad[1][2] + face.quad[2][2] + face.quad[3][2]) * 0.25;
        let to_camera = [camera_pos[0] - cx, camera_pos[1] - cy, camera_pos[2] - cz];
        if dot3(face.normal, to_camera) <= 0.0 {
            continue;
        }
        order.push((dot3(to_camera, to_camera), index));
    }
    order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let center_screen = rect.center();
    let mut mesh = egui::Mesh::default();
    for (_, index) in order {
        let face = &terrain.faces[index];
        let mut points = [egui::Pos2::ZERO; 4];
        let mut visible = true;
        for (corner_index, corner) in face.quad.iter().enumerate() {
            let relative = sub3(*corner, camera_pos);
            let x = dot3(relative, right);
            let y = dot3(relative, up);
            let z = dot3(relative, forward);
            if z <= 0.05 {
                visible = false;
                break;
            }
            points[corner_index] = egui::Pos2::new(
                center_screen.x + x / z * focal,
                center_screen.y - y / z * focal,
            );
        }
        if !visible {
            continue;
        }
        if let Some(texture_key) = face.texture.as_deref() {
            if let Some(handle) = textures.get(texture_key) {
                let mut textured = egui::Mesh::with_texture(handle.id());
                let [u1, v1, u2, v2] = face.uv;
                let uv = [
                    egui::pos2(u1 / 16.0, v1 / 16.0),
                    egui::pos2(u1 / 16.0, v2 / 16.0),
                    egui::pos2(u2 / 16.0, v2 / 16.0),
                    egui::pos2(u2 / 16.0, v1 / 16.0),
                ];
                let color = Color32::WHITE;
                for (point, uv) in points.into_iter().zip(uv) {
                    textured.vertices.push(egui::epaint::Vertex {
                        pos: point,
                        uv,
                        color,
                    });
                }
                textured.add_triangle(0, 1, 2);
                textured.add_triangle(0, 2, 3);
                painter.add(egui::Shape::mesh(textured));
                continue;
            }
        }
        let color = Color32::from_rgb(
            (face.color[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            (face.color[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            (face.color[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        );
        let base = mesh.vertices.len() as u32;
        for point in points {
            mesh.colored_vertex(point, color);
        }
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    painter.add(egui::Shape::mesh(mesh));

    let project = |point: [f32; 3]| {
        let relative = sub3(point, camera_pos);
        let x = dot3(relative, right);
        let y = dot3(relative, up);
        let z = dot3(relative, forward);
        (z > 0.05).then(|| {
            egui::Pos2::new(
                center_screen.x + x / z * focal,
                center_screen.y - y / z * focal,
            )
        })
    };
    if let Some(info) = &terrain.world_info {
        if let Some(spawn) = info.spawn {
            if let Some(position) = project([
                spawn[0] as f32 + 0.5,
                spawn[1] as f32 + 1.0,
                spawn[2] as f32 + 0.5,
            ]) {
                painter.circle_filled(position, 7.0, Color32::from_rgb(251, 191, 36));
                painter.circle_stroke(
                    position,
                    10.0,
                    Stroke::new(2.0_f32, Color32::from_rgb(120, 80, 20)),
                );
                painter.text(
                    position + egui::vec2(10.0, -8.0),
                    egui::Align2::LEFT_CENTER,
                    "Spawn",
                    FontId::new(11.0, semibold()),
                    Color32::from_rgb(251, 191, 36),
                );
            }
        }
        if let Some(player) = info.player_position {
            if let Some(position) = project([player[0] as f32, player[1] as f32, player[2] as f32])
            {
                painter.circle_filled(position, 6.0, ACCENT);
                painter.circle_stroke(position, 9.0, Stroke::new(2.0_f32, ON_ACCENT));
                painter.text(
                    position + egui::vec2(10.0, 8.0),
                    egui::Align2::LEFT_CENTER,
                    "Jogador",
                    FontId::new(11.0, semibold()),
                    ACCENT,
                );
            }
        }
    }
}

fn load_icon() -> Arc<egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../assets/modmator-icon.png"))
        .expect("ícone embutido inválido")
        .into_rgba8();
    let (width, height) = image.dimensions();
    Arc::new(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ModMator")
            .with_app_id("modmator")
            .with_icon(load_icon())
            .with_inner_size([960.0, 900.0])
            .with_min_inner_size([800.0, 640.0])
            .with_maximized(true),
        ..Default::default()
    };
    eframe::run_native(
        "ModMator",
        options,
        Box::new(|cc| {
            configure_fonts(&cc.egui_ctx);
            configure_style(&cc.egui_ctx);
            let mut app = GuiApp::default();
            app.load_session();
            app.auto_detect();
            Ok(Box::new(app))
        }),
    )
}
