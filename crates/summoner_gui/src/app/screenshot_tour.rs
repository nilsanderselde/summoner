// Summoner - Automated Multi-View GPU Screenshot Tour for Vision QA
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::*;
use crate::views::award_winning_gui_view::save_png_file;
use std::path::PathBuf;

pub struct ScreenshotTourState {
    pub out_dir: PathBuf,
    pub stage_idx: usize,
    pub configured_stage: Option<usize>,
    pub settle_frames: u8,
    pub awaiting_screenshot: bool,
    pub wait_frames: u8,
}

impl ScreenshotTourState {
    pub fn new(out_dir: PathBuf) -> Self {
        Self {
            out_dir,
            stage_idx: 0,
            configured_stage: None,
            settle_frames: 0,
            awaiting_screenshot: false,
            wait_frames: 0,
        }
    }
}

const TOUR_FILES: &[&str] = &[
    "01_arranger.png",
    "02_modern_studio.png",
    "03_piano_roll_harmony.png",
    "04_sfz_sampler_hud.png",
    "05_loop_slicer_hud.png",
    "06_vocoder_matrix_hud.png",
    "07_mixer_console.png",
    "08_modern_studio_light.png",
    "09_piano_roll_light.png",
    "10_mixer_console_light.png",
    "11_node_graph.png",
    "12_stage_performance.png",
    "13_ai_coproducer.png",
    "14_user_manual.png",
    "15_arranger_light.png",
    "16_node_graph_light.png",
    "17_ai_coproducer_light.png",
    "18_user_manual_light.png",
    "19_stage_performance_light.png",
];

impl SummonerApp {
    fn configure_tour_stage(&mut self, stage_idx: usize) {
        self.show_first_run_wizard = false;
        self.show_crash_recovery_dialog = false;
        self.show_tips_modal = false;
        self.show_user_manual_modal = false;
        self.show_preferences_window = false;
        self.show_about_dialog = false;
        self.dark_theme = true;
        self.award_winning_view.close_sfz_sampler_hud();
        self.award_winning_view.close_loop_slicer_hud();
        self.award_winning_view.close_vocoder_matrix_hud();

        let track_id = self
            .selected_track_id
            .or_else(|| self.project.tracks.first().map(|t| t.id))
            .unwrap_or(1);

        match stage_idx {
            0 => self.current_view = ViewMode::Arranger,
            1 => self.current_view = ViewMode::ModernStudio,
            2 => self.current_view = ViewMode::PianoRoll(track_id),
            3 => {
                self.current_view = ViewMode::ModernStudio;
                self.award_winning_view.open_sfz_sampler_hud();
            }
            4 => {
                self.current_view = ViewMode::ModernStudio;
                self.award_winning_view.open_loop_slicer_hud();
            }
            5 => {
                self.current_view = ViewMode::ModernStudio;
                self.award_winning_view.open_vocoder_matrix_hud();
            }
            6 => self.current_view = ViewMode::Mixer,
            7 => {
                self.dark_theme = false;
                self.current_view = ViewMode::ModernStudio;
            }
            8 => {
                self.dark_theme = false;
                self.current_view = ViewMode::PianoRoll(track_id);
            }
            9 => {
                self.dark_theme = false;
                self.current_view = ViewMode::Mixer;
            }
            10 => self.current_view = ViewMode::NodeGraph(track_id),
            11 => self.current_view = ViewMode::Performance,
            12 => self.current_view = ViewMode::CoProducer,
            13 => {
                self.current_view = ViewMode::ModernStudio;
                self.show_user_manual_modal = true;
            }
            14 => {
                self.dark_theme = false;
                self.current_view = ViewMode::Arranger;
            }
            15 => {
                self.dark_theme = false;
                self.current_view = ViewMode::NodeGraph(track_id);
            }
            16 => {
                self.dark_theme = false;
                self.current_view = ViewMode::CoProducer;
            }
            17 => {
                self.dark_theme = false;
                self.current_view = ViewMode::ModernStudio;
                self.show_user_manual_modal = true;
            }
            18 => {
                self.dark_theme = false;
                self.current_view = ViewMode::Performance;
            }
            _ => {}
        }
    }

    pub(super) fn tick_screenshot_tour(&mut self, ctx: &egui::Context) {
        let Some(ref mut tour) = self.screenshot_tour else {
            return;
        };

        let captured = ctx.input(|i| {
            i.events.iter().find_map(|ev| {
                if let egui::Event::Screenshot { image, .. } = ev {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });

        if let Some(image) = captured {
            if let Some(filename) = TOUR_FILES.get(tour.stage_idx) {
                let _ = std::fs::create_dir_all(&tour.out_dir);
                let out_path = tour.out_dir.join(filename);
                let mut rgba = Vec::with_capacity(image.pixels.len() * 4);
                for px in &image.pixels {
                    rgba.extend_from_slice(&px.to_array());
                }
                if let Err(err) = save_png_file(
                    &out_path.to_string_lossy(),
                    image.width(),
                    image.height(),
                    &rgba,
                ) {
                    eprintln!("Screenshot save failed ({}): {}", out_path.display(), err);
                } else {
                    println!("Saved screenshot: {}", out_path.display());
                }
            }
            tour.stage_idx += 1;
            tour.awaiting_screenshot = false;
            tour.settle_frames = 0;
            tour.wait_frames = 0;
            if tour.stage_idx >= TOUR_FILES.len() {
                self.screenshot_tour = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            ctx.request_repaint();
            return;
        }

        let stage_idx = tour.stage_idx;
        if stage_idx >= TOUR_FILES.len() {
            self.screenshot_tour = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if tour.awaiting_screenshot {
            tour.wait_frames = tour.wait_frames.saturating_add(1);
            if tour.wait_frames > 45 {
                eprintln!(
                    "Timed out waiting for screenshot event on stage {}",
                    stage_idx
                );
                tour.stage_idx += 1;
                tour.awaiting_screenshot = false;
                tour.settle_frames = 0;
                tour.wait_frames = 0;
            }
            ctx.request_repaint();
            return;
        }

        if tour.configured_stage != Some(stage_idx) {
            tour.configured_stage = Some(stage_idx);
            tour.settle_frames = 0;
            let _ = tour;
            self.configure_tour_stage(stage_idx);
            ctx.request_repaint();
            return;
        }

        if tour.settle_frames < 3 {
            tour.settle_frames += 1;
            ctx.request_repaint();
            return;
        }

        tour.awaiting_screenshot = true;
        tour.wait_frames = 0;
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        ctx.request_repaint();
    }
}
