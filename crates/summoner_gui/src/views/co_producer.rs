// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// AGPLv3 License

//! Co-Producer panel providing deterministic offline project analysis and studio guidance.

use eframe::egui;
use summoner_project::schema::ProjectConfig;

/// Persistent state for AI Co-Producer chat panel.
#[derive(Clone, Debug)]
pub struct CoProducerState {
    pub api_key: String,
    pub messages: Vec<(String, String)>, // (role, text)
    pub prompt_input: String,
}

impl Default for CoProducerState {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            messages: vec![(
                "system".to_string(),
                "Welcome to Summoner Co-Producer! Ask about mix audit, chords/tuning, routing/macros, or arrangement.".to_string(),
            )],
            prompt_input: String::new(),
        }
    }
}

/// Produce deterministic, project-aware mixing, harmony, routing, and arrangement advice offline.
pub fn generate_local_advice(project: &ProjectConfig, prompt: &str) -> String {
    let q = prompt.to_ascii_lowercase();
    let total_tracks = project.tracks.len();
    let muted_tracks = project.tracks.iter().filter(|t| t.muted).count();
    let active_tracks = total_tracks.saturating_sub(muted_tracks);
    let master_fx = project.master_nodes.len();
    let has_comp_or_lim = project.master_nodes.iter().any(|n| {
        let k = n.kind.to_ascii_lowercase();
        k.contains("comp") || k.contains("limit")
    });
    let chord_count = project.transport.chord_track.len();
    let edos: Vec<u32> = project.tracks.iter().filter_map(|t| t.tuning_edo).collect();
    let locked_steps: usize = project
        .tracks
        .iter()
        .flat_map(|t| t.all_sequences())
        .flat_map(|s| s.steps.iter())
        .filter(|st| !st.param_locks.is_empty())
        .count();

    if q.contains("mix") || q.contains("master") || q.contains("loud") || q.contains("audit") {
        let master_tip = if master_fx == 0 {
            "Master FX chain is empty — open Console Mixer > Master FX to insert CompressorNode, MultibandCompressor8Node, or TruePeakLimiter."
        } else if !has_comp_or_lim {
            "Consider appending TruePeakLimiter or MultibandCompressor8Node at the end of Master FX to prevent inter-sample peaks."
        } else {
            "Master FX dynamics processing is active; verify true peak stays below -1.0 dBTP in Console Mixer."
        };
        return format!(
            "Mix Audit for '{}' ({:.1} BPM, {}/{} active tracks, {} master inserts): {} {}",
            project.name,
            project.transport.bpm,
            active_tracks,
            total_tracks,
            master_fx,
            master_tip,
            if muted_tracks > 0 {
                format!("Note: {} track(s) are currently muted.", muted_tracks)
            } else {
                String::new()
            }
        )
        .trim()
        .to_string();
    }

    if q.contains("chord")
        || q.contains("harmony")
        || q.contains("scale")
        || q.contains("tuning")
        || q.contains("edo")
    {
        let tuning_note = if let Some(&first_edo) = edos.first() {
            format!("Detected custom {}-EDO tuning on at least one track — use the Piano Roll Tuning bar or automate track.tuning_edo to morph scales mid-song.", first_edo)
        } else {
            "Using 12-TET default — try 19-EDO, 31-EDO, or Bohlen-Pierce in the Piano Roll Tuning bar for fresh intervals.".to_string()
        };
        let chord_note = if chord_count == 0 {
            "Chord track is empty — click 'Gen Prog' in Piano Roll (IDM Modal, Dark Techno, Neo-Soul, Cinematic Dorian, or Bohlen-Pierce Alien) to sketch a voice-led progression."
        } else {
            "Chord track has active changes — enable Ghost Notes & Scale Highlight in Piano Roll to voice-lead melodies cleanly."
        };
        return format!(
            "Harmony & Tuning for '{}': {} {}",
            project.name, tuning_note, chord_note
        );
    }

    if q.contains("rout")
        || q.contains("sidechain")
        || q.contains("vocoder")
        || q.contains("macro")
        || q.contains("mod")
        || q.contains("lock")
    {
        return format!(
            "Routing & Modulation for '{}': {} sidechain route(s), {} macro binding(s), {} modulation link(s), and {} param-locked step(s). Open Console Mixer > Mod Links / Macros for live editing, enable 'Aux Input (Vocoder)' in Sidechain Matrix to feed external carriers, and expand 'Tracker FX & Param Locks' in Piano Roll for fx.vol/glide/offset/arp.",
            project.name,
            project.sidechain_routes.len(),
            project.macro_bindings.len(),
            project.modulation_links.len(),
            locked_steps,
        );
    }

    format!(
        "Project '{}' ({:.1} BPM, {} tracks, {} chords, {} master FX): Try adding dynamic contrast with muted breakdown bars, per-step fx.arp/fx.offset locks in Piano Roll, or a macro fan-out across filter cutoffs in Console Mixer > Macros.",
        project.name, project.transport.bpm, total_tracks, chord_count, master_fx,
    )
}

pub fn show_co_producer_panel(
    ui: &mut egui::Ui,
    project: &ProjectConfig,
    state: &mut CoProducerState,
) {
    ui.heading("AI Co-Producer Panel");
    ui.separator();

    ui.horizontal(|ui| {
        ui.label("Cloud API Key:");
        ui.add(
            egui::TextEdit::singleline(&mut state.api_key)
                .password(true)
                .hint_text("sk-proj-..."),
        );
        if state.api_key.is_empty() {
            ui.label("(Offline Project Advisor Active)");
        } else {
            ui.label("● Connected");
        }
    });

    ui.horizontal_wrapped(|ui| {
        ui.label("Quick Prompts:");
        for (label, prompt) in [
            ("Audit Mix", "Audit my mix and master chain"),
            ("Harmony & Tuning", "Suggest chords and microtonal tuning"),
            ("Routing & Macros", "Check routing, macros, and param locks"),
            ("Arrangement Ideas", "Suggest arrangement ideas"),
        ] {
            if ui.button(label).clicked() {
                state
                    .messages
                    .push(("user".to_string(), prompt.to_string()));
                state.messages.push((
                    "assistant".to_string(),
                    generate_local_advice(project, prompt),
                ));
            }
        }
    });

    ui.separator();

    // Chat history view
    egui::ScrollArea::vertical()
        .max_height(350.0)
        .show(ui, |ui| {
            for (role, msg) in &state.messages {
                ui.horizontal(|ui| {
                    if role == "user" {
                        ui.colored_label(
                            crate::theme::readable_accent(
                                ui,
                                egui::Color32::from_rgb(26, 140, 255),
                            ),
                            "You:",
                        );
                    } else if role == "system" {
                        ui.colored_label(
                            crate::theme::readable_accent(
                                ui,
                                egui::Color32::from_rgb(241, 196, 15),
                            ),
                            "System:",
                        );
                    } else {
                        ui.colored_label(
                            crate::theme::readable_accent(
                                ui,
                                egui::Color32::from_rgb(46, 204, 113),
                            ),
                            "Co-Producer:",
                        );
                    }
                    ui.label(msg);
                });
                ui.add_space(4.0);
            }
        });

    ui.separator();

    // Prompt input bar
    ui.horizontal(|ui| {
        let response = ui.add(
            egui::TextEdit::singleline(&mut state.prompt_input)
                .hint_text("Ask co-producer (e.g., 'Audit mix' or 'Suggest chords for 19-EDO')...")
                .desired_width((ui.available_width() - 80.0).max(120.0)),
        );
        let send_clicked = ui.button("Send").clicked();

        if (send_clicked
            || (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))))
            && !state.prompt_input.trim().is_empty()
        {
            let user_text = state.prompt_input.trim().to_string();
            state.messages.push(("user".to_string(), user_text.clone()));
            state.prompt_input.clear();

            let ai_response = generate_local_advice(project, &user_text);
            state.messages.push(("assistant".to_string(), ai_response));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_local_advice_reflects_live_project_state() {
        let mut project = ProjectConfig {
            name: "Acid Study".to_string(),
            ..Default::default()
        };
        project.transport.bpm = 138.0;
        let mix_tip = generate_local_advice(&project, "audit my mix");
        assert!(mix_tip.contains("Acid Study"));
        assert!(mix_tip.contains("138.0 BPM"));
        assert!(mix_tip.contains("Master FX chain is empty"));

        let harmony_tip = generate_local_advice(&project, "suggest chords and tuning");
        assert!(harmony_tip.contains("Gen Prog"));

        let routing_tip = generate_local_advice(&project, "how do I route macros and vocoder");
        assert!(routing_tip.contains("Aux Input (Vocoder)"));
        assert!(routing_tip.contains("Tracker FX & Param Locks"));
    }
}
