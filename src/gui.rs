use eframe::egui;
use rfd::FileDialog;
use std::process::Command;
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
    result_rx: Option<Receiver<RunResult>>,
}

enum RunResult {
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
        self.log = "Executando ModMator...\n".into();
        thread::spawn(move || {
            let result = Command::new(executable).args(args).output();
            let message = match result {
                Ok(output) => {
                    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
                    text.push_str(&String::from_utf8_lossy(&output.stderr));
                    RunResult::Finished {
                        success: output.status.success(),
                        output: text,
                    }
                }
                Err(error) => RunResult::Finished {
                    success: false,
                    output: format!("Falha ao iniciar o processo: {error}"),
                },
            };
            let _ = tx.send(message);
        });
    }

    fn poll_result(&mut self) {
        let Some(receiver) = &self.result_rx else {
            return;
        };
        match receiver.try_recv() {
            Ok(RunResult::Finished { success, output }) => {
                self.running = false;
                self.log.push_str(&output);
                self.log.push_str(if success {
                    "\nConcluído com sucesso.\n"
                } else {
                    "\nFalha. Leia a mensagem acima.\n"
                });
                self.result_rx = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.running = false;
                self.log
                    .push_str("\nO processo foi encerrado sem retornar resultado.\n");
                self.result_rx = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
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
            ui.label("A versão atual aceita blocks.json/blocks.csv dentro da pasta do mundo; saves com region/*.mca ainda são reportados como não suportados.");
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
