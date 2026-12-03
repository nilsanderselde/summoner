use super::*;

impl AwardWinningGuiView {
    /// Apply an instant quick shape to the active automation curve.
    pub fn apply_automation_quick_shape(&mut self, shape: AutomationQuickShape) {
        if let Some(ref mut editor) = self.automation_editor {
            match shape {
                AutomationQuickShape::Flat => {
                    let cur_norm = editor.nodes.first().map(|n| n.value).unwrap_or(0.5);
                    editor.nodes = vec![
                        crate::views::bezier_automation_editor::AutomationNode::new(
                            "n0",
                            0.0,
                            cur_norm,
                            crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                        ),
                        crate::views::bezier_automation_editor::AutomationNode::new(
                            "n1",
                            editor.total_beats,
                            cur_norm,
                            crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                        ),
                    ];
                }
                AutomationQuickShape::RampUp => {
                    editor.nodes = vec![
                        crate::views::bezier_automation_editor::AutomationNode::new(
                            "n0",
                            0.0,
                            0.0,
                            crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                        ),
                        crate::views::bezier_automation_editor::AutomationNode::new(
                            "n1",
                            editor.total_beats,
                            1.0,
                            crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                        ),
                    ];
                }
                AutomationQuickShape::RampDown => {
                    editor.nodes = vec![
                        crate::views::bezier_automation_editor::AutomationNode::new(
                            "n0",
                            0.0,
                            1.0,
                            crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                        ),
                        crate::views::bezier_automation_editor::AutomationNode::new(
                            "n1",
                            editor.total_beats,
                            0.0,
                            crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                        ),
                    ];
                }
                AutomationQuickShape::SineLfo => {
                    editor.nodes.clear();
                    let steps = 8;
                    for s in 0..=steps {
                        let beat = (s as f64 / steps as f64) * editor.total_beats;
                        let phase = (s as f32 / steps as f32) * std::f32::consts::TAU * 2.0;
                        let val = 0.5 + 0.5 * phase.sin();
                        editor
                            .nodes
                            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                            format!("n{}", s),
                            beat,
                            val,
                            crate::views::bezier_automation_editor::AutomationCurveType::Bezier {
                                handle_out_y: val,
                                handle_in_y: val,
                            },
                        ));
                    }
                }
                AutomationQuickShape::ExpDrop => {
                    editor.nodes = vec![
                        crate::views::bezier_automation_editor::AutomationNode::new("n0", 0.0, 1.0, crate::views::bezier_automation_editor::AutomationCurveType::Exponential { tension: 0.7 }),
                        crate::views::bezier_automation_editor::AutomationNode::new("n1", editor.total_beats, 0.05, crate::views::bezier_automation_editor::AutomationCurveType::Linear),
                    ];
                }
                AutomationQuickShape::SCurve => {
                    editor.nodes = vec![
                        crate::views::bezier_automation_editor::AutomationNode::new(
                            "n0",
                            0.0,
                            0.0,
                            crate::views::bezier_automation_editor::AutomationCurveType::Bezier {
                                handle_out_y: 0.1,
                                handle_in_y: 0.9,
                            },
                        ),
                        crate::views::bezier_automation_editor::AutomationNode::new(
                            "n1",
                            editor.total_beats,
                            1.0,
                            crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                        ),
                    ];
                }
                AutomationQuickShape::Invert => {
                    for node in &mut editor.nodes {
                        node.value = (1.0 - node.value).clamp(0.0, 1.0);
                    }
                }
                AutomationQuickShape::Smooth => {
                    for node in &mut editor.nodes {
                        if let crate::views::bezier_automation_editor::AutomationCurveType::Linear =
                            node.curve
                        {
                            node.curve = crate::views::bezier_automation_editor::AutomationCurveType::Bezier {
                                handle_out_y: node.value,
                                handle_in_y: node.value,
                            };
                        }
                    }
                }
            }
        }
    }

    /// Open the live Bézier parameter automation editor for a specific track parameter (e.g. "gain", "pan", "mute", "solo", "cutoff").
    pub fn open_track_automation_editor(&mut self, track_id: u64, param_name: &str) -> bool {
        if param_name == "master_gain" {
            return self.open_master_automation_editor();
        }
        if param_name == "master_trim" {
            return self.open_master_trim_automation_editor();
        }
        if param_name == "master_mono" || (param_name == "mono" && self.inspecting_master) {
            return self.open_master_mono_automation_editor();
        }
        if param_name == "master_mute" || (param_name == "mute" && self.inspecting_master) {
            return self.open_master_mute_automation_editor();
        }
        if let Some(rest) = param_name.strip_prefix("master_node_") {
            if let Some((slot_str, p_id)) = rest.split_once('_') {
                if let Ok(slot) = slot_str.parse::<usize>() {
                    return self.open_master_device_automation_editor(slot, p_id);
                }
            }
        }
        if let Some(track) = self.tracks.iter().find(|t| t.id == track_id) {
            let (lane_key, title, min, max, unit, norm) = match param_name {
                "gain" => (
                    format!("track_{}_gain", track_id),
                    format!("{} — Volume Gain", track.name),
                    0.0_f32,
                    1.5_f32,
                    "x".to_string(),
                    (track.gain / 1.5).clamp(0.0, 1.0),
                ),
                "pan" => (
                    format!("track_{}_pan", track_id),
                    format!("{} — Stereo Pan", track.name),
                    -1.0_f32,
                    1.0_f32,
                    "".to_string(),
                    ((track.pan + 1.0) * 0.5).clamp(0.0, 1.0),
                ),
                "mute" => (
                    format!("track_{}_mute", track_id),
                    format!("{} — Mute", track.name),
                    0.0_f32,
                    1.0_f32,
                    "".to_string(),
                    if track.is_muted { 1.0 } else { 0.0 },
                ),
                "solo" => (
                    format!("track_{}_solo", track_id),
                    format!("{} — Solo", track.name),
                    0.0_f32,
                    1.0_f32,
                    "".to_string(),
                    if track.is_soloed { 1.0 } else { 0.0 },
                ),
                "phase" | "phase_invert" => (
                    format!("track_{}_phase", track_id),
                    format!("{} — Phase Invert", track.name),
                    0.0_f32,
                    1.0_f32,
                    "bool".to_string(),
                    if self.is_track_phase_inverted(track_id) {
                        1.0
                    } else {
                        0.0
                    },
                ),
                "trim" | "input_trim" => (
                    format!("track_{}_trim", track_id),
                    format!("{} — Input Trim", track.name),
                    -18.0_f32,
                    18.0_f32,
                    "dB".to_string(),
                    ((self.get_track_input_trim(track_id) - (-18.0)) / (18.0 - (-18.0)))
                        .clamp(0.0, 1.0),
                ),
                "cutoff" => (
                    format!("track_{}_cutoff", track_id),
                    format!("{} — Filter Cutoff", track.name),
                    20.0_f32,
                    20000.0_f32,
                    "Hz".to_string(),
                    self.device_rack_state.cutoff.clamp(0.0, 1.0),
                ),
                "resonance" => (
                    format!("track_{}_resonance", track_id),
                    format!("{} — Filter Resonance", track.name),
                    0.1_f32,
                    10.0_f32,
                    "Q".to_string(),
                    self.device_rack_state.resonance.clamp(0.0, 1.0),
                ),
                "decay" => (
                    format!("track_{}_decay", track_id),
                    format!("{} — Envelope Decay", track.name),
                    0.01_f32,
                    5.0_f32,
                    "s".to_string(),
                    self.device_rack_state.decay.clamp(0.0, 1.0),
                ),
                "drive" => (
                    format!("track_{}_drive", track_id),
                    format!("{} — Saturation Drive", track.name),
                    0.0_f32,
                    2.0_f32,
                    "x".to_string(),
                    self.device_rack_state.drive.clamp(0.0, 1.0),
                ),
                "mod" | "mod_amt" => (
                    format!("track_{}_mod_amt", track_id),
                    format!("{} — Modulation Depth", track.name),
                    0.0_f32,
                    1.0_f32,
                    "%".to_string(),
                    self.device_rack_state.mod_amt.clamp(0.0, 1.0),
                ),
                "volume" => (
                    format!("track_{}_volume", track_id),
                    format!("{} — Track Volume", track.name),
                    0.0_f32,
                    1.5_f32,
                    "x".to_string(),
                    self.device_rack_state.volume.clamp(0.0, 1.0),
                ),
                "osc_mix" => (
                    format!("track_{}_osc_mix", track_id),
                    format!("{} — Oscillator Mix", track.name),
                    0.0_f32,
                    1.0_f32,
                    "%".to_string(),
                    self.device_rack_state.osc_mix.clamp(0.0, 1.0),
                ),
                "shape" => (
                    format!("track_{}_shape", track_id),
                    format!("{} — Oscillator Shape", track.name),
                    0.0_f32,
                    1.0_f32,
                    "%".to_string(),
                    self.device_rack_state.shape.clamp(0.0, 1.0),
                ),
                "pitch" | "pitch_bend" => (
                    format!("track_{}_pitch", track_id),
                    format!("{} — Pitch Bend", track.name),
                    -12.0_f32,
                    12.0_f32,
                    "st".to_string(),
                    0.5_f32,
                ),
                "velocity" => (
                    format!("track_{}_velocity", track_id),
                    format!("{} — Note Velocity", track.name),
                    0.0_f32,
                    1.0_f32,
                    "%".to_string(),
                    self.selected_note_id
                        .and_then(|sid| self.piano_roll_notes.iter().find(|n| n.id == sid))
                        .map(|n| n.velocity)
                        .unwrap_or(0.85),
                ),
                "gate" | "gate_len" => (
                    format!("track_{}_gate", track_id),
                    format!("{} — Gate Length", track.name),
                    0.0_f32,
                    4.0_f32,
                    "beats".to_string(),
                    self.selected_note_id
                        .and_then(|sid| self.piano_roll_notes.iter().find(|n| n.id == sid))
                        .map(|n| (n.length_beats / 4.0).clamp(0.0, 1.0))
                        .unwrap_or(0.25),
                ),
                "expression" => (
                    format!("track_{}_expression", track_id),
                    format!("{} — Expression", track.name),
                    0.0_f32,
                    1.0_f32,
                    "%".to_string(),
                    1.0_f32,
                ),
                "macro_tone" | "tone" => (
                    "macro_tone".to_string(),
                    format!("{} — Macro Tone", track.name),
                    0.0_f32,
                    1.0_f32,
                    "%".to_string(),
                    self.top_bar_state.macro_tone.clamp(0.0, 1.0),
                ),
                "macro_space" | "space" => (
                    "macro_space".to_string(),
                    format!("{} — Macro Space", track.name),
                    0.0_f32,
                    1.0_f32,
                    "%".to_string(),
                    self.top_bar_state.macro_space.clamp(0.0, 1.0),
                ),
                "macro_punch" | "punch" => (
                    "macro_punch".to_string(),
                    format!("{} — Macro Punch", track.name),
                    0.0_f32,
                    1.0_f32,
                    "%".to_string(),
                    self.top_bar_state.macro_punch.clamp(0.0, 1.0),
                ),
                "macro_character" | "character" | "macro_char" | "char" => (
                    "macro_character".to_string(),
                    format!("{} — Macro Character", track.name),
                    0.0_f32,
                    1.0_f32,
                    "%".to_string(),
                    self.top_bar_state.macro_character.clamp(0.0, 1.0),
                ),
                other_name => {
                    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                    let (slot_opt, raw_param_id) =
                        if let Some(rest) = other_name.strip_prefix("node_") {
                            if let Some((slot_str, p_id)) = rest.split_once('_') {
                                if let Ok(slot) = slot_str.parse::<usize>() {
                                    (Some(slot), p_id)
                                } else {
                                    (None, other_name)
                                }
                            } else {
                                (None, other_name)
                            }
                        } else {
                            (None, other_name)
                        };

                    let mut found_desc_and_param = None;
                    let mut custom_title = None;
                    let mut custom_lane_key =
                        slot_opt.map(|s| format!("track_{}_node_{}_{}", track_id, s, raw_param_id));

                    if let Some(slot) = slot_opt {
                        if let Some(dev) = self.device_rack_state.chain_devices.get(slot) {
                            if let Some(desc) = registry.get(&dev.kind) {
                                if let Some(param) =
                                    desc.params.iter().find(|p| p.id == raw_param_id)
                                {
                                    custom_title = Some(format!(
                                        "{} — [{}] {}",
                                        track.name, dev.display_name, param.name
                                    ));
                                    custom_lane_key = Some(format!(
                                        "track_{}_node_{}_{}",
                                        track_id, slot, param.id
                                    ));
                                    found_desc_and_param = Some((desc, param));
                                }
                            }
                        }
                    }

                    if found_desc_and_param.is_none() {
                        let cur_kind = self
                            .device_rack_state
                            .selected_node_kind
                            .as_deref()
                            .unwrap_or("AetherSynth");
                        if let Some(desc) = registry.get(cur_kind) {
                            if let Some(param) = desc.params.iter().find(|p| p.id == raw_param_id) {
                                let cur_slot = self.device_rack_state.selected_chain_idx;
                                if cur_slot > 0 {
                                    if let Some(dev) =
                                        self.device_rack_state.chain_devices.get(cur_slot)
                                    {
                                        custom_title = Some(format!(
                                            "{} — [{}] {}",
                                            track.name, dev.display_name, param.name
                                        ));
                                        custom_lane_key = Some(format!(
                                            "track_{}_node_{}_{}",
                                            track_id, cur_slot, param.id
                                        ));
                                    }
                                }
                                found_desc_and_param = Some((desc, param));
                            }
                        }
                    }
                    if found_desc_and_param.is_none() {
                        if let Some(ref insp_kind) = self.inspector_state.selected_node_kind {
                            if let Some(desc) = registry.get(insp_kind) {
                                if let Some(param) =
                                    desc.params.iter().find(|p| p.id == raw_param_id)
                                {
                                    found_desc_and_param = Some((desc, param));
                                }
                            }
                        }
                    }
                    if found_desc_and_param.is_none() {
                        for mod_node in &self.modular_nodes {
                            if let Some(desc) = registry.get(&mod_node.kind_id) {
                                if let Some(param) =
                                    desc.params.iter().find(|p| p.id == raw_param_id)
                                {
                                    found_desc_and_param = Some((desc, param));
                                    break;
                                }
                            }
                        }
                    }
                    if found_desc_and_param.is_none() {
                        for desc in registry.list_all() {
                            if let Some(param) = desc.params.iter().find(|p| p.id == raw_param_id) {
                                found_desc_and_param = Some((desc, param));
                                break;
                            }
                        }
                    }

                    if let Some((_desc, param)) = found_desc_and_param {
                        let (min_v, max_v, unit_s) = match &param.widget {
                            crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                                min,
                                max,
                                unit,
                                ..
                            } => (*min, *max, unit.clone()),
                            crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                                min,
                                max,
                                unit,
                                ..
                            } => (*min, *max, unit.clone()),
                            crate::dsp_node_ui::DspWidgetKind::Toggle { .. } => {
                                (0.0, 1.0, "state".to_string())
                            }
                            crate::dsp_node_ui::DspWidgetKind::EnumChoice { .. } => {
                                (0.0, 1.0, "enum".to_string())
                            }
                            _ => (0.0, 1.0, String::new()),
                        };
                        let norm_v = self
                            .device_rack_state
                            .node_param_values
                            .get(raw_param_id)
                            .copied()
                            .or_else(|| {
                                self.inspector_state
                                    .node_param_values
                                    .get(raw_param_id)
                                    .copied()
                            })
                            .map(|v| ((v - min_v) / (max_v - min_v).max(1e-5)).clamp(0.0, 1.0))
                            .unwrap_or(0.5);
                        (
                            custom_lane_key
                                .unwrap_or_else(|| format!("track_{}_{}", track_id, param.id)),
                            custom_title
                                .unwrap_or_else(|| format!("{} — {}", track.name, param.name)),
                            min_v,
                            max_v,
                            unit_s,
                            norm_v,
                        )
                    } else if let Some(&active_val) = self
                        .device_rack_state
                        .node_param_values
                        .get(raw_param_id)
                        .or_else(|| self.inspector_state.node_param_values.get(raw_param_id))
                    {
                        (
                            custom_lane_key
                                .unwrap_or_else(|| format!("track_{}_{}", track_id, raw_param_id)),
                            custom_title
                                .unwrap_or_else(|| format!("{} — {}", track.name, raw_param_id)),
                            0.0_f32,
                            1.0_f32,
                            "%".to_string(),
                            active_val.clamp(0.0, 1.0),
                        )
                    } else {
                        return false;
                    }
                }
            };
            self.requested_modular_automation_param = Some(lane_key);
            self.show_automation_editor_window = true;
            let mut editor =
                crate::views::bezier_automation_editor::BezierAutomationEditorView::new(
                    title, unit, min, max, 16.0,
                );
            editor.nodes.clear();
            editor
                .nodes
                .push(crate::views::bezier_automation_editor::AutomationNode::new(
                    "start",
                    0.0,
                    norm,
                    crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                ));
            editor
                .nodes
                .push(crate::views::bezier_automation_editor::AutomationNode::new(
                    "end",
                    16.0,
                    norm,
                    crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                ));
            self.automation_editor = Some(editor);
            return true;
        }
        false
    }

    /// Open the live Bézier parameter automation editor for master bus volume gain.
    pub fn open_master_automation_editor(&mut self) -> bool {
        let lane_key = "master_gain".to_string();
        let title = "Master Bus — Gain".to_string();
        let norm = (self.top_bar_state.master_gain / 2.0).clamp(0.0, 1.0);
        self.requested_modular_automation_param = Some(lane_key);
        self.show_automation_editor_window = true;
        let mut editor = crate::views::bezier_automation_editor::BezierAutomationEditorView::new(
            title, "x", 0.0, 2.0, 16.0,
        );
        editor.nodes.clear();
        editor
            .nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "start",
                0.0,
                norm,
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        editor
            .nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "end",
                16.0,
                norm,
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        self.automation_editor = Some(editor);
        true
    }

    /// Open the live Bézier parameter automation editor for a Novice top-level macro (Tone, Space, Punch, Character).
    pub fn open_macro_automation_editor(&mut self, macro_name: &str) -> bool {
        let (lane_key, title, norm) = match macro_name {
            "macro_tone" | "tone" => (
                "macro_tone".to_string(),
                "Novice Macro — Tone (Cutoff / Brightness)".to_string(),
                self.top_bar_state.macro_tone,
            ),
            "macro_space" | "space" => (
                "macro_space".to_string(),
                "Novice Macro — Space (Decay / Reverb Diffusion)".to_string(),
                self.top_bar_state.macro_space,
            ),
            "macro_punch" | "punch" => (
                "macro_punch".to_string(),
                "Novice Macro — Punch (Drive / Transient Impact)".to_string(),
                self.top_bar_state.macro_punch,
            ),
            "macro_character" | "character" | "macro_char" | "char" => (
                "macro_character".to_string(),
                "Novice Macro — Character (Saturation / Color)".to_string(),
                self.top_bar_state.macro_character,
            ),
            _ => return false,
        };
        self.requested_modular_automation_param = Some(lane_key);
        self.show_automation_editor_window = true;
        let mut editor = crate::views::bezier_automation_editor::BezierAutomationEditorView::new(
            title,
            "%".to_string(),
            0.0,
            1.0,
            16.0,
        );
        editor.nodes.clear();
        editor
            .nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "start",
                0.0,
                norm.clamp(0.0, 1.0),
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        editor
            .nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "end",
                16.0,
                norm.clamp(0.0, 1.0),
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        self.automation_editor = Some(editor);
        true
    }

    /// Launch a live scene matrix row (0..4) in the Stage view with beat positioning and playback trigger across all tracks.
    pub fn launch_scene(&mut self, scene_idx: usize) -> bool {
        if scene_idx < 4 {
            self.active_scene_idx = Some(scene_idx);
            for tr in &mut self.tracks {
                tr.active_clip_idx = Some(scene_idx);
            }
            self.top_bar_state.is_playing = true;
            self.last_synced_is_playing = true;
            self.panic_triggered = false;
            self.playhead_beat = (scene_idx as f32) * 16.0;
            true
        } else {
            false
        }
    }

    /// Stop the active scene, reset all track playing clips, and pause transport in the Stage view.
    pub fn stop_scene(&mut self) {
        self.active_scene_idx = None;
        for tr in &mut self.tracks {
            tr.active_clip_idx = None;
        }
        self.top_bar_state.is_playing = false;
        self.last_synced_is_playing = false;
    }

    /// Launch or toggle an individual track clip in the Stage matrix.
    pub fn launch_track_clip(&mut self, track_idx: usize, clip_idx: usize) -> bool {
        if track_idx < self.tracks.len() && clip_idx < 4 {
            self.select_track_for_stage(track_idx);
            let is_already_active = self.tracks[track_idx].active_clip_idx == Some(clip_idx);
            if is_already_active {
                self.tracks[track_idx].active_clip_idx = None;
            } else {
                self.tracks[track_idx].active_clip_idx = Some(clip_idx);
            }
            self.top_bar_state.is_playing = true;
            self.last_synced_is_playing = true;
            self.panic_triggered = false;

            // If all tracks are playing the same clip, reflect as active scene
            if self
                .tracks
                .iter()
                .all(|t| t.active_clip_idx == Some(clip_idx))
            {
                self.active_scene_idx = Some(clip_idx);
            } else {
                self.active_scene_idx = None;
            }
            true
        } else {
            false
        }
    }

    /// Stop a specific track's playing clip in the Stage view.
    pub fn stop_track_clip(&mut self, track_idx: usize) -> bool {
        if track_idx < self.tracks.len() {
            self.tracks[track_idx].active_clip_idx = None;
            self.active_scene_idx = None;
            true
        } else {
            false
        }
    }

    /// Stop all active clips across all tracks and reset active scene in the Stage view.
    pub fn stop_all_clips(&mut self) {
        self.active_scene_idx = None;
        for tr in &mut self.tracks {
            tr.active_clip_idx = None;
        }
        self.top_bar_state.is_playing = false;
        self.last_synced_is_playing = false;
    }

    /// Tap tempo engine calculating BPM from consecutive taps with bounds clamping [40.0, 280.0].
    pub fn tap_tempo(&mut self) {
        let now = std::time::Instant::now();
        if let Some(prev) = self.last_tap_time {
            let elapsed_sec = now.duration_since(prev).as_secs_f64();
            if elapsed_sec > 0.15 && elapsed_sec < 2.5 {
                let computed_bpm = (60.0 / elapsed_sec).clamp(40.0, 280.0);
                self.top_bar_state.bpm = (computed_bpm * 10.0).round() / 10.0;
                self.last_synced_bpm = self.top_bar_state.bpm;
            }
        }
        self.last_tap_time = Some(now);
    }

    /// Trigger global panic killswitch: pause playback, disarm all tracks, stop clips, and flag panic.
    pub fn trigger_panic(&mut self) {
        self.top_bar_state.is_playing = false;
        self.last_synced_is_playing = false;
        self.active_scene_idx = None;
        for tr in &mut self.tracks {
            tr.is_armed = false;
            tr.active_clip_idx = None;
        }
        self.panic_triggered = true;
    }

    /// Set a track's stereo pan value with bounds clamping [-1.0, 1.0].
    pub fn set_track_pan(&mut self, track_idx: usize, pan: f32) -> bool {
        if let Some(track) = self.tracks.get_mut(track_idx) {
            track.pan = pan.clamp(-1.0, 1.0);
            if self.selected_track_idx == track_idx {
                self.inspector_state.pan_val = track.pan;
            }
            return true;
        }
        false
    }

    /// Reset a track's stereo pan value to center (0.0).
    pub fn reset_track_pan(&mut self, track_idx: usize) -> bool {
        self.set_track_pan(track_idx, 0.0)
    }

    /// Reset a track's volume gain to unity (1.0 = 0.0 dB).
    pub fn reset_track_gain(&mut self, track_idx: usize) -> bool {
        if let Some(track) = self.tracks.get_mut(track_idx) {
            track.gain = 1.0;
            if self.selected_track_idx == track_idx {
                self.inspector_state.gain_db = 0.0;
            }
            return true;
        }
        false
    }

    /// Reset master volume gain to unity (1.0 = 0.0 dB).
    pub fn reset_master_gain(&mut self) {
        self.top_bar_state.master_gain = 1.0;
        self.is_master_muted = false;
        if let Some(ref bus) = self.live_param_bus {
            let pid = summoner_core::param_bus::ParamId(9999);
            bus.set(pid, 1.0);
            let m_pid = summoner_core::param_bus::ParamId(9995);
            bus.set(m_pid, 0.0);
        }
    }

    /// Toggle master output mute state, muting to 0.0 and restoring previous gain on unmute.
    pub fn toggle_master_mute(&mut self) -> bool {
        if self.is_master_muted {
            self.top_bar_state.master_gain = self.unmuted_master_gain;
            self.is_master_muted = false;
        } else {
            self.unmuted_master_gain = self.top_bar_state.master_gain.max(0.1);
            self.top_bar_state.master_gain = 0.0;
            self.is_master_muted = true;
        }
        if let Some(ref bus) = self.live_param_bus {
            let pid = summoner_core::param_bus::ParamId(9995);
            bus.set(pid, if self.is_master_muted { 1.0 } else { 0.0 });
            let g_pid = summoner_core::param_bus::ParamId(9999);
            bus.set(g_pid, self.top_bar_state.master_gain);
        }
        self.is_master_muted
    }

    /// Toggle master output mono summing audition mode.
    pub fn toggle_master_mono(&mut self) -> bool {
        self.is_master_mono = !self.is_master_mono;
        if let Some(ref bus) = self.live_param_bus {
            let pid = summoner_core::param_bus::ParamId(9998);
            bus.set(pid, if self.is_master_mono { 1.0 } else { 0.0 });
        }
        self.is_master_mono
    }

    /// Reset all track channel faders to unity gain (1.0 = 0.0 dB) and center stereo pans (0.0).
    pub fn reset_all_channel_faders(&mut self) {
        for tr in &mut self.tracks {
            tr.gain = 1.0;
            tr.pan = 0.0;
        }
        if self.selected_track_idx < self.tracks.len() {
            self.inspector_state.gain_db = 0.0;
            self.inspector_state.pan_val = 0.0;
        }
    }

    /// Toggle mute across all tracks. If any track is unmuted, mute all; otherwise unmute all.
    pub fn toggle_all_tracks_mute(&mut self) -> bool {
        let any_unmuted = self.tracks.iter().any(|t| !t.is_muted);
        for tr in &mut self.tracks {
            tr.is_muted = any_unmuted;
        }
        if self.selected_track_idx < self.tracks.len() {
            self.inspector_state.is_muted = any_unmuted;
        }
        any_unmuted
    }

    /// Synchronize all modular node sockets and active patch cords into the PatchMatrixView.
    pub fn sync_modular_to_routing_matrix(&mut self) {
        let mut sources = Vec::new();
        let mut destinations = Vec::new();

        for node in &self.modular_nodes {
            let (r, g, b) = node.category.color_rgb();
            for port in &node.ports {
                let id = format!("{}:{}", node.id, port.id);
                let name = format!("{}: {}", node.display_name, port.name);
                if port.kind.is_output() {
                    let kind = if port.kind.is_modulation() {
                        crate::patch_matrix::SourceKind::Envelope
                    } else {
                        crate::patch_matrix::SourceKind::Custom("Audio".into())
                    };
                    sources.push(
                        crate::patch_matrix::SourceNode::new(id, name, kind).with_rgb(r, g, b),
                    );
                } else {
                    destinations.push(crate::patch_matrix::DestNode::new(
                        id,
                        name,
                        node.display_name.clone(),
                    ));
                }
            }
        }

        self.patch_matrix.sources = sources;
        self.patch_matrix.destinations = destinations;
        self.patch_matrix.connections.clear();

        for cord in &self.patch_cords {
            let key = (
                format!("{}:{}", cord.from_node_id, cord.from_port_id),
                format!("{}:{}", cord.to_node_id, cord.to_port_id),
            );
            self.patch_matrix.connections.insert(
                key,
                crate::patch_matrix::PatchConnection {
                    active: true,
                    intensity: cord.intensity.abs(),
                    muted: cord.intensity.abs() < 0.001,
                    inverted: cord.intensity < -0.001,
                },
            );
        }
    }

    /// Synchronize active connections from PatchMatrixView back into modular patch cords and audio graph.
    pub fn sync_routing_matrix_to_modular(&mut self) {
        let conns: Vec<((String, String), crate::patch_matrix::PatchConnection)> = self
            .patch_matrix
            .connections
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        for ((src, dst), conn) in conns {
            let src_parts: Vec<&str> = src.split(':').collect();
            let dst_parts: Vec<&str> = dst.split(':').collect();
            if src_parts.len() == 2 && dst_parts.len() == 2 {
                let (s_node, s_port) = (src_parts[0], src_parts[1]);
                let (d_node, d_port) = (dst_parts[0], dst_parts[1]);
                let intensity = if conn.inverted {
                    -conn.intensity
                } else {
                    conn.intensity
                };

                if conn.active {
                    if let Some(cord) = self.patch_cords.iter_mut().find(|c| {
                        c.from_node_id == s_node
                            && c.from_port_id == s_port
                            && c.to_node_id == d_node
                            && c.to_port_id == d_port
                    }) {
                        cord.intensity = intensity;
                    } else {
                        let is_audio = self
                            .modular_nodes
                            .iter()
                            .find(|n| n.id == s_node)
                            .and_then(|n| n.ports.iter().find(|p| p.id == s_port))
                            .map(|p| !p.kind.is_modulation())
                            .unwrap_or(true);
                        self.patch_cords.push(ModularPatchCord {
                            from_node_id: s_node.to_string(),
                            from_port_id: s_port.to_string(),
                            to_node_id: d_node.to_string(),
                            to_port_id: d_port.to_string(),
                            is_audio,
                            intensity,
                        });
                        self.connect_patch_cord_in_graph(s_node, s_port, d_node, d_port);
                    }
                } else if let Some(pos) = self.patch_cords.iter().position(|c| {
                    c.from_node_id == s_node
                        && c.from_port_id == s_port
                        && c.to_node_id == d_node
                        && c.to_port_id == d_port
                }) {
                    self.patch_cords.remove(pos);
                    self.disconnect_patch_cord_in_graph(s_node, s_port, d_node, d_port);
                }
            }
        }
    }

    /// Run real-time block processing through the live modular NodeGraph.
    pub fn process_modular_graph(
        &self,
        input: &[&[summoner_core::audio::Sample]],
        output: &mut [&mut [summoner_core::audio::Sample]],
        ctx: &summoner_core::node::ProcessContext,
    ) {
        if let Ok(mut g) = self.audio_graph.lock() {
            g.process(input, output, ctx);
        }
    }
}
