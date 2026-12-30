use eframe::egui;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

const MODELS: [&str; 4] = [
    "UVR_MDXNET_KARA_2 (Great for Karaoke)",
    "model_bs_roformer_ep_317_sdr_12.9755.ckpt (Best Quality)",
    "htdemucs.yaml (Extracts 4 Stems - LIGHTER)",
    "htdemucs_6s.yaml (Extracts 6 Stems - HEAVY)",
];

const HARDWARE_OPTIONS: [&str; 2] = [
    "GPU (Fast - NVIDIA CUDA)",
    "CPU (Safe Mode - Use for Demucs)",
];

enum WorkerMessage {
    Log(String),
    Finished(Result<String, String>),
}

struct SeparatismeApp {
    input_path: String,
    output_path: String,
    selected_model: usize,
    selected_hw: usize,
    is_processing: bool,
    logs: Vec<String>,
    status_popup: Option<(String, String)>, // (Title, Message)
    rx: Receiver<WorkerMessage>,
    tx: Sender<WorkerMessage>,
}

impl Default for SeparatismeApp {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            input_path: String::new(),
            output_path: String::new(),
            selected_model: 2, // Default: htdemucs.yaml
            selected_hw: 0,    // Default: GPU
            is_processing: false,
            logs: Vec::new(),
            status_popup: None,
            rx,
            tx,
        };
        app.run_backend_check();
        app
    }
}

impl SeparatismeApp {
    /// Replaces test_cli.py / perform_backend_test()
    fn run_backend_check(&mut self) {
        let tx = self.tx.clone();
        self.logs.push("1. Booting AI backend check...".into());

        thread::spawn(move || {
            let check = Command::new("audio-separator").arg("--version").output();
            match check {
                Ok(out) if out.status.success() => {
                    let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    let _ = tx.send(WorkerMessage::Log(format!(
                        "2. Backend is stable ({ver}). Ready."
                    )));
                }
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    let _ = tx.send(WorkerMessage::Log(format!("⚠️ Backend error: {err}")));
                }
                Err(e) => {
                    let _ = tx.send(WorkerMessage::Log(format!(
                        "⚠️ Could not find `audio-separator` in PATH: {e}"
                    )));
                }
            }
        });
    }

    fn start_processing(&mut self, ctx: egui::Context) {
        if self.input_path.is_empty() || self.output_path.is_empty() {
            self.status_popup = Some((
                "Missing Info".into(),
                "Please select both an input file and an output directory.".into(),
            ));
            return;
        }

        self.is_processing = true;
        self.logs.clear();

        let input = self.input_path.clone();
        let output = self.output_path.clone();
        let model_name = MODELS[self.selected_model]
            .split_whitespace()
            .next()
            .unwrap_or("htdemucs.yaml")
            .to_string();
        let force_cpu = HARDWARE_OPTIONS[self.selected_hw].contains("CPU");
        let tx = self.tx.clone();

        thread::spawn(move || {
            let mut cmd = Command::new("audio-separator");
            cmd.arg(&input)
                .arg("--model_filename")
                .arg(&model_name)
                .arg("--output_dir")
                .arg(&output)
                // Demucs params
                .arg("--demucs_segment_size")
                .arg("15")
                .arg("--demucs_shifts")
                .arg("0")
                .arg("--demucs_overlap")
                .arg("0.25")
                // MDX params
                .arg("--mdx_hop_length")
                .arg("1024")
                .arg("--mdx_segment_size")
                .arg("256")
                .arg("--mdx_overlap")
                .arg("0.25")
                .arg("--mdx_batch_size")
                .arg("1")
                // VR params
                .arg("--vr_batch_size")
                .arg("1")
                .arg("--vr_window_size")
                .arg("512")
                .arg("--vr_aggression")
                .arg("5")
                .arg("--vr_post_process_threshold")
                .arg("0.2")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            // Force CPU mode cleanly without monkey-patching PyTorch
            if force_cpu {
                cmd.env("CUDA_VISIBLE_DEVICES", "-1");
            }

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    let _ = tx.send(WorkerMessage::Finished(Err(format!(
                        "Failed to start audio-separator: {e}"
                    ))));
                    ctx.request_repaint();
                    return;
                }
            };

            // Stream stderr (where Python logging writes) and stdout
            if let Some(stderr) = child.stderr.take() {
                let tx_err = tx.clone();
                let ctx_err = ctx.clone();
                thread::spawn(move || {
                    for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                        let _ = tx_err.send(WorkerMessage::Log(line));
                        ctx_err.request_repaint();
                    }
                });
            }

            if let Some(stdout) = child.stdout.take() {
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    let _ = tx.send(WorkerMessage::Log(line));
                    ctx.request_repaint();
                }
            }

            match child.wait() {
                Ok(status) if status.success() => {
                    let _ = tx.send(WorkerMessage::Finished(Ok(format!(
                        "Separation complete!\nFiles saved in: {output}"
                    ))));
                }
                Ok(status) => {
                    let _ = tx.send(WorkerMessage::Finished(Err(format!(
                        "Process exited with status: {status}"
                    ))));
                }
                Err(e) => {
                    let _ = tx.send(WorkerMessage::Finished(Err(e.to_string())));
                }
            }
            ctx.request_repaint();
        });
    }
}

impl eframe::App for SeparatismeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Drain messages from background thread
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                WorkerMessage::Log(line) => self.logs.push(line),
                WorkerMessage::Finished(res) => {
                    self.is_processing = false;
                    match res {
                        Ok(info) => self.status_popup = Some(("Done".into(), info)),
                        Err(err) => self.status_popup = Some(("Error".into(), err)),
                    }
                }
            }
        }

        // Modal dialog for Done / Error / Missing Info
        if let Some((title, message)) = self.status_popup.clone() {
            egui::Window::new(title)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(message);
                    ui.add_space(10.0);
                    if ui.button("OK").clicked() {
                        self.status_popup = None;
                    }
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(12.0);
                ui.heading(egui::RichText::new("Separatisme").size(24.0).strong());
                ui.add_space(16.0);
            });

            // Input Audio
            ui.horizontal(|ui| {
                ui.add_sized([80.0, 24.0], egui::Label::new("Input Audio:"));
                ui.add_sized(
                    [440.0, 24.0],
                    egui::TextEdit::singleline(&mut self.input_path).interactive(false),
                );
                if ui.button("Browse").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Audio Files", &["wav", "mp3", "flac", "m4a"])
                        .pick_file()
                    {
                        self.input_path = path.display().to_string();
                        if self.output_path.is_empty() {
                            if let Some(parent) = Path::new(&self.input_path).parent() {
                                self.output_path = parent.display().to_string();
                            }
                        }
                    }
                }
            });
            ui.add_space(6.0);

            // Output Dir
            ui.horizontal(|ui| {
                ui.add_sized([80.0, 24.0], egui::Label::new("Output Dir:"));
                ui.add_sized(
                    [440.0, 24.0],
                    egui::TextEdit::singleline(&mut self.output_path).interactive(false),
                );
                if ui.button("Browse").clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.output_path = dir.display().to_string();
                    }
                }
            });
            ui.add_space(6.0);

            // Model Selection
            ui.horizontal(|ui| {
                ui.add_sized([80.0, 24.0], egui::Label::new("Model:"));
                egui::ComboBox::from_id_salt("model_combo")
                    .width(500.0)
                    .selected_text(MODELS[self.selected_model])
                    .show_ui(ui, |ui| {
                        for (i, model) in MODELS.iter().enumerate() {
                            ui.selectable_value(&mut self.selected_model, i, *model);
                        }
                    });
            });
            ui.add_space(6.0);

            // Hardware Selection
            ui.horizontal(|ui| {
                ui.add_sized([80.0, 24.0], egui::Label::new("Hardware:"));
                egui::ComboBox::from_id_salt("hw_combo")
                    .width(500.0)
                    .selected_text(HARDWARE_OPTIONS[self.selected_hw])
                    .show_ui(ui, |ui| {
                        for (i, hw) in HARDWARE_OPTIONS.iter().enumerate() {
                            ui.selectable_value(&mut self.selected_hw, i, *hw);
                        }
                    });
            });
            ui.add_space(16.0);

            // Process Button & Progress Indicator
            ui.vertical_centered(|ui| {
                let btn_text = if self.is_processing {
                    "Processing..."
                } else {
                    "Separate Tracks"
                };
                let btn = egui::Button::new(egui::RichText::new(btn_text).size(16.0).strong())
                    .min_size(egui::vec2(180.0, 40.0));

                if ui.add_enabled(!self.is_processing, btn).clicked() {
                    self.start_processing(ctx.clone());
                }

                if self.is_processing {
                    ui.add_space(8.0);
                    ui.spinner();
                    ctx.request_repaint(); // Keep spinner animating
                }
            });
            ui.add_space(12.0);

            // Terminal Log Box
            ui.label(egui::RichText::new("Process Log:").strong());
            ui.add_space(4.0);

            egui::Frame::none()
                .fill(egui::Color32::from_rgb(30, 30, 30))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false; 2])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            for line in &self.logs {
                                ui.label(
                                    egui::RichText::new(line)
                                        .monospace()
                                        .size(11.0)
                                        .color(egui::Color32::from_rgb(0, 255, 0)),
                                );
                            }
                        });
                });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([650.0, 740.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "Separatisme",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(SeparatismeApp::default()))
        }),
    )
}
