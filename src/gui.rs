use eframe::egui;
use rfd::FileDialog;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;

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
    running: bool,
    progress: f32,
    progress_label: String,
    result_rx: Option<Receiver<RunResult>>,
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
        if self.running {
            return;
        }
        let fields = [
            ("mundo", self.world.trim()),
            ("mods", self.mods.trim()),
            ("mínimo", self.min.trim()),
            ("máximo", self.max.trim()),
            ("projeto base", self.base_project.trim()),
            ("saída", self.output.trim()),
        ];
        if let Some((name, _)) = fields.iter().find(|(_, value)| value.is_empty()) {
            self.log = format!("Preencha o campo {name} antes de executar.");
            return;
        }

        let executable = match std::env::current_exe() {
            Ok(path) => path,
            Err(error) => {
                self.log = format!("Não foi possível localizar o executável: {error}");
                return;
            }
        };
        let mut args = vec![
            "scan".to_string(),
            "--world".to_string(),
            self.world.clone(),
            "--mods".to_string(),
            self.mods.clone(),
            "--min".to_string(),
            self.min.clone(),
            "--max".to_string(),
            self.max.clone(),
            "--base-project".to_string(),
            self.base_project.clone(),
            "--output".to_string(),
            self.output.clone(),
        ];
        if !self.config.trim().is_empty() {
            args.push("--config".to_string());
            args.push(self.config.clone());
        }
        let (tx, rx) = mpsc::channel();
        self.result_rx = Some(rx);
        self.running = true;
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
                    self.running = false;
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
                    self.running = false;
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

    fn path_row(
        ui: &mut egui::Ui,
        label: &str,
        value: &mut String,
        button: &str,
        folder: bool,
        save: bool,
        filter: &'static [(&'static str, &'static [&'static str])],
    ) {
        ui.horizontal(|ui| {
            ui.label(label);
            ui.add(egui::TextEdit::singleline(value).desired_width(430.0));
            if ui.button(button).clicked() {
                if folder {
                    Self::browse_dir(value);
                } else {
                    Self::browse_file(value, save, filter);
                }
            }
        });
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_result();
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("ModMator");
            ui.label("Importe blocos de mods para um projeto Mine-imator.");
            ui.separator();
            ui.collapsing("Entradas", |ui| {
                Self::path_row(ui, "Mundo", &mut self.world, "Escolher pasta", true, false, &[]);
                Self::path_row(ui, "Mods", &mut self.mods, "Escolher pasta", true, false, &[]);
                Self::path_row(ui, "Projeto base", &mut self.base_project, "Abrir", false, false, &[("Projeto Mine-imator", &["miproject", "json"])]);
                Self::path_row(ui, "Arquivo de saída", &mut self.output, "Salvar como", false, true, &[("Projeto Mine-imator", &["miproject", "json"])]);
                Self::path_row(ui, "Configuração", &mut self.config, "Abrir", false, false, &[("TOML", &["toml"])]);
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Mínimo (x,y,z)");
                ui.add(egui::TextEdit::singleline(&mut self.min).desired_width(150.0));
                ui.label("Máximo (x,y,z)");
                ui.add(egui::TextEdit::singleline(&mut self.max).desired_width(150.0));
            });
            ui.label("Aceita mundos reais do Minecraft com region/*.mca ou entradas blocks.json/blocks.csv.");
            ui.add(egui::ProgressBar::new(self.progress).text(format!(
                "{} — {:.0}%",
                self.progress_label,
                self.progress * 100.0
            )));
            ui.horizontal(|ui| {
                let button = ui.add_enabled(!self.running, egui::Button::new(if self.running { "Executando..." } else { "Executar importação" }));
                if button.clicked() { self.start_scan(); }
                if ui.button("Limpar log").clicked() { self.log.clear(); }
            });
            ui.separator();
            ui.label("Log da execução:");
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut self.log).desired_width(f32::INFINITY).desired_rows(12).interactive(false));
            });
        });
    }
}

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0])
            .with_min_inner_size([760.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ModMator",
        options,
        Box::new(|_cc| Ok(Box::new(GuiApp::default()))),
    )
}
