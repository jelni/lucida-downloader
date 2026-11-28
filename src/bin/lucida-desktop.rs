#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use eframe::egui;

enum DownloadEvent {
    Output(String),
    Finished(Result<ExitStatus, String>),
}

struct LucidaApp {
    urls: String,
    output_directory: String,
    force: bool,
    running: bool,
    status: String,
    log: Vec<String>,
    events: Option<Receiver<DownloadEvent>>,
}

impl Default for LucidaApp {
    fn default() -> Self {
        Self {
            urls: String::new(),
            output_directory: std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .display()
                .to_string(),
            force: false,
            running: false,
            status: "Ready".into(),
            log: Vec::new(),
            events: None,
        }
    }
}

impl LucidaApp {
    fn start_download(&mut self) {
        let urls: Vec<_> = self
            .urls
            .lines()
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .collect();

        if urls.is_empty() {
            self.status = "Add at least one URL to download.".into();
            return;
        }

        let (sender, receiver) = mpsc::channel();
        let mut command = Command::new(downloader_executable());
        command
            .arg("--output")
            .arg(&self.output_directory)
            .args(urls)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if self.force {
            command.arg("--force");
        }

        match command.spawn() {
            Ok(mut child) => {
                self.log.clear();
                self.status = "Downloading…".into();
                self.running = true;
                let stdout_reader = forward_output(child.stdout.take().unwrap(), sender.clone());
                let stderr_reader = forward_output(child.stderr.take().unwrap(), sender.clone());

                thread::spawn(move || {
                    let result = child.wait().map_err(|error| error.to_string());
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    let _ = sender.send(DownloadEvent::Finished(result));
                });
                self.events = Some(receiver);
            }
            Err(error) => {
                self.status = format!("Could not start the downloader: {error}");
            }
        }
    }

    fn receive_events(&mut self) {
        let received: Vec<_> = self
            .events
            .as_ref()
            .map(|events| events.try_iter().collect())
            .unwrap_or_default();

        for event in received {
            match event {
                DownloadEvent::Output(line) => {
                    self.log.push(line);
                    if self.log.len() > 2000 {
                        self.log.drain(..500);
                    }
                }
                DownloadEvent::Finished(Ok(status)) => {
                    self.running = false;
                    self.status = if status.success() {
                        "Download complete.".into()
                    } else {
                        format!("Downloader exited with {status}.")
                    };
                    self.events = None;
                    break;
                }
                DownloadEvent::Finished(Err(error)) => {
                    self.running = false;
                    self.status = format!("Could not wait for the downloader: {error}");
                    self.events = None;
                    break;
                }
            }
        }
    }
}

impl eframe::App for LucidaApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.receive_events();

        egui::CentralPanel::default().show(context, |ui| {
            ui.heading("Lucida Downloader");
            ui.label("Download music from Lucida links.");
            ui.add_space(12.0);

            ui.label("URLs (one per line)");
            ui.add_enabled(
                !self.running,
                egui::TextEdit::multiline(&mut self.urls)
                    .desired_rows(5)
                    .hint_text("https://lucida.to/..."),
            );

            ui.add_space(8.0);
            ui.label("Download folder");
            ui.add_enabled(
                !self.running,
                egui::TextEdit::singleline(&mut self.output_directory),
            );

            ui.add_enabled(
                !self.running,
                egui::Checkbox::new(&mut self.force, "Overwrite existing downloads"),
            );

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.running, egui::Button::new("Start download"))
                    .clicked()
                {
                    self.start_download();
                }
                ui.label(&self.status);
            });

            ui.separator();
            ui.label("Activity");
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    for line in &self.log {
                        ui.monospace(line);
                    }
                });
        });

        if self.running {
            context.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

fn downloader_executable() -> PathBuf {
    let executable = if cfg!(windows) {
        "lucida.exe"
    } else {
        "lucida"
    };

    if let Ok(current_executable) = std::env::current_exe()
        && let Some(sibling) = current_executable
            .parent()
            .map(|path| path.join(executable))
        && sibling.is_file()
    {
        return sibling;
    }

    PathBuf::from(executable)
}

fn forward_output<R: std::io::Read + Send + 'static>(
    stream: R,
    sender: Sender<DownloadEvent>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        for line in BufReader::new(stream).lines() {
            match line {
                Ok(line) => {
                    if sender.send(DownloadEvent::Output(line)).is_err() {
                        return;
                    }
                }
                Err(error) => {
                    let _ = sender.send(DownloadEvent::Output(format!(
                        "Failed to read downloader output: {error}"
                    )));
                    return;
                }
            }
        }
    });
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Lucida Downloader",
        eframe::NativeOptions::default(),
        Box::new(|_creation_context| Ok(Box::<LucidaApp>::default())),
    )
}
