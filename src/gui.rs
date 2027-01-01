use crate::preview::{self, Terrain};
use eframe::egui::{self, Color32, FontFamily, FontId, RichText, Stroke, TextStyle};
use rfd::FileDialog;
use std::io::{BufRead, BufReader};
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

#[derive(Default)]
struct GuiApp {
    world: String,
    mods: String,
    min: String,
    max: String,
    base_project: String,
    output: String,
    config: String,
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
    camera: Camera,
}

enum RunResult {
    Log(String),
    Finished { success: bool, output: String },
}

impl GuiApp {
    fn browse_dir(value: &mut String) {
        if let Some(path) = FileDialog::new().pick_folder() {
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
            ("projeto base", self.base_project.trim()),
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
        let mut args = vec![
            "scan".to_string(),
            format!("--world={}", self.world.trim()),
            format!("--mods={}", self.mods.trim()),
            format!("--min={}", self.min.trim()),
            format!("--max={}", self.max.trim()),
            format!("--base-project={}", self.base_project.trim()),
            format!("--output={}", self.output.trim()),
        ];
        if !self.config.trim().is_empty() {
            args.push(format!("--config={}", self.config.trim()));
        }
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
                draw_terrain(&painter, rect, terrain, &self.camera);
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
                        "Blocos de mods do Minecraft para projetos do Mine-imator · F11 tela cheia",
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
        Self::card(ui, "Entradas", |ui| {
            Self::field_row(
                ui,
                "Mundo",
                "Pasta do save (region/*.mca) ou blocks.json",
                &mut self.world,
                "Escolher pasta",
                true,
                false,
                &[],
            );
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
                "Projeto base",
                "Arquivo .miproject ou .json do Mine-imator",
                &mut self.base_project,
                "Abrir",
                false,
                false,
                &[("Projeto Mine-imator", &["miproject", "json"])],
            );
            Self::field_row(
                ui,
                "Saída",
                "Arquivo .miproject que será gravado",
                &mut self.output,
                "Salvar como",
                false,
                true,
                &[("Projeto Mine-imator", &["miproject", "json"])],
            );
            Self::field_row(
                ui,
                "Configuração",
                "Opcional: arquivo modmator.toml",
                &mut self.config,
                "Abrir",
                false,
                false,
                &[("TOML", &["toml"])],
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
            ui.label(
                RichText::new(
                    "Aceita saves do Minecraft com region/*.mca ou entradas blocks.json / blocks.csv.",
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

fn draw_terrain(painter: &egui::Painter, rect: egui::Rect, terrain: &Terrain, camera: &Camera) {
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
            Ok(Box::new(GuiApp::default()))
        }),
    )
}
