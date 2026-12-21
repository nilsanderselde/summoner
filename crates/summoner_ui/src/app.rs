//! Application shell. Holds the project and nothing else of substance.

use summoner_project::schema::ProjectConfig;

pub struct App {
    project: ProjectConfig,
}

impl App {
    pub fn new(project: ProjectConfig) -> Self {
        Self { project }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("transport").show(ctx, |ui| {
            ui.heading(format!("Summoner - {}", self.project.name));
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label(format!("{} tracks", self.project.tracks.len()));
        });
    }
}
