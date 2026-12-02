use super::*;

impl AwardWinningGuiView {
    /// Write active piano roll notes into a ProjectConfig track's sequence.
    pub fn sync_piano_roll_to_track(&self, track: &mut summoner_project::schema::TrackConfig) {
        if self.piano_roll_notes.is_empty() {
            return;
        }
        let step_div = 0.25_f32;
        let max_beat = self
            .piano_roll_notes
            .iter()
            .map(|n| n.start_beat + n.length_beats)
            .fold(16.0_f32, f32::max);
        let total_steps = ((max_beat / step_div).ceil() as usize).max(16);

        let seq = track
            .sequence
            .get_or_insert_with(|| summoner_project::schema::SequenceConfig {
                start_beat: 0.0,
                step_division: step_div as f64,
                clip_color: track.color,
                clip_name: Some(format!("{} Sequence", track.name)),
                name: format!("{} Sequence", track.name),
                is_unique: true,
                steps: vec![summoner_project::schema::TrackerStepConfig::default(); total_steps],
                ..Default::default()
            });

        if seq.steps.len() < total_steps {
            seq.steps.resize_with(
                total_steps,
                summoner_project::schema::TrackerStepConfig::default,
            );
        }
        for s in &mut seq.steps {
            s.active = false;
        }
        for note in &self.piano_roll_notes {
            let step_idx = ((note.start_beat / step_div).round() as usize)
                .min(seq.steps.len().saturating_sub(1));
            let step = &mut seq.steps[step_idx];
            step.note = (72 - (note.pitch_idx.min(12) as i32)) as f64;
            step.velocity = note.velocity;
            step.gate = (note.length_beats / step_div).max(0.1);
            step.active = true;
            step.muted = false;
        }
    }

    /// Unified track selection helper that synchronizes active track index, device names,
    /// mix controls (gain, pan, mute, solo, arm), and live ParamBus channels.
    pub fn select_track(&mut self, track_idx: usize) -> bool {
        if track_idx < self.tracks.len() {
            self.inspecting_master = false;
            self.selected_track_idx = track_idx;
            self.selected_node_idx = 0;
            self.device_rack_state.selected_chain_idx = 0;
            self.last_selected_node_idx = usize::MAX;
            let tr = &self.tracks[track_idx];
            let tr_name = tr.name.clone();
            let tr_id = tr.id;
            let tr_gain = tr.gain;
            let tr_pan = tr.pan;
            let tr_muted = tr.is_muted;
            let tr_soloed = tr.is_soloed;
            let tr_armed = tr.is_armed;

            self.device_rack_state.device_name = tr_name.clone();
            self.inspector_state.target_name = tr_name;

            if !tr.device_names.is_empty() {
                self.device_rack_state.chain_devices.clear();
                let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                for (i, dev_name) in tr.device_names.iter().enumerate() {
                    let kind = tr
                        .device_kinds
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| dev_name.clone());
                    let disp = registry
                        .get(&kind)
                        .map(|d| d.display_name.clone())
                        .unwrap_or_else(|| dev_name.clone());
                    self.device_rack_state.chain_devices.push(
                        crate::views::modern_device_rack::RackChainDeviceVisual {
                            kind: kind.clone(),
                            display_name: disp,
                            is_bypassed: false,
                        },
                    );
                }
                self.device_rack_state.selected_chain_idx = 0;
                self.inspector_state.chain_devices = self.device_rack_state.chain_devices.clone();
                self.inspector_state.selected_chain_idx = 0;
                if let Some(first_kind) = tr.device_kinds.first() {
                    self.device_rack_state.selected_node_kind = Some(first_kind.clone());
                    self.inspector_state.selected_node_kind = Some(first_kind.clone());
                }
            }

            self.inspector_state.gain_db = (tr_gain - 1.0) * 12.0;
            self.inspector_state.pan_val = tr_pan;
            self.inspector_state.is_muted = tr_muted;
            self.inspector_state.is_soloed = tr_soloed;
            self.inspector_state.is_armed = tr_armed;
            let tr_phase = self.is_track_phase_inverted(tr_id);
            let tr_trim = self.get_track_input_trim(tr_id);
            self.inspector_state.phase_inverted = tr_phase;
            self.inspector_state.input_trim_db = tr_trim;

            self.last_inspector_gain_db = self.inspector_state.gain_db;
            self.last_inspector_pan = self.inspector_state.pan_val;
            self.last_inspector_muted = self.inspector_state.is_muted;
            self.last_inspector_soloed = self.inspector_state.is_soloed;
            self.last_inspector_armed = self.inspector_state.is_armed;
            self.last_inspector_phase = tr_phase;
            self.last_inspector_trim_db = tr_trim;

            // Live ParamBus zero-allocation synchronization
            if let Some(ref bus) = self.live_param_bus {
                let g_pid = summoner_core::param_bus::ParamId(tr_id as u32 * 1000 + 200);
                if bus.get(g_pid).is_some() {
                    bus.set(g_pid, tr_gain);
                }
                let p_pid = summoner_core::param_bus::ParamId(tr_id as u32 * 1000 + 201);
                if bus.get(p_pid).is_some() {
                    bus.set(p_pid, tr_pan);
                }
                let mute_pid = summoner_core::param_bus::ParamId(tr_id as u32 * 1000 + 202);
                if bus.get(mute_pid).is_some() {
                    bus.set(mute_pid, if tr_muted { 1.0 } else { 0.0 });
                }
                let solo_pid = summoner_core::param_bus::ParamId(tr_id as u32 * 1000 + 203);
                if bus.get(solo_pid).is_some() {
                    bus.set(solo_pid, if tr_soloed { 1.0 } else { 0.0 });
                }
                let phase_pid = summoner_core::param_bus::ParamId(tr_id as u32 * 1000 + 204);
                if bus.get(phase_pid).is_some() {
                    bus.set(phase_pid, if tr_phase { 1.0 } else { 0.0 });
                }
                let trim_pid = summoner_core::param_bus::ParamId(tr_id as u32 * 1000 + 205);
                if bus.get(trim_pid).is_some() {
                    bus.set(trim_pid, tr_trim);
                }
            }

            true
        } else {
            false
        }
    }

    /// Select active track for Piano Roll editing and reflect its device name.
    pub fn select_track_for_piano_roll(&mut self, track_idx: usize) -> bool {
        self.select_track(track_idx)
    }

    /// Select active track for Modular canvas routing and reflect its state across Inspector and Device Rack.
    pub fn select_track_for_modular(&mut self, track_idx: usize) -> bool {
        self.select_track(track_idx)
    }

    /// Select active track for Stage / Live Performance Matrix and reflect its state across Inspector and Device Rack.
    pub fn select_track_for_stage(&mut self, track_idx: usize) -> bool {
        self.select_track(track_idx)
    }

    /// Select active track for Console Mixer and reflect its state across Inspector and Device Rack.
    pub fn select_track_for_mixer(&mut self, track_idx: usize) -> bool {
        self.select_track(track_idx)
    }

    /// Select active track for Arranger timeline editing and reflect its state across Inspector and Device Rack.
    pub fn select_track_for_arranger(&mut self, track_idx: usize) -> bool {
        self.select_track(track_idx)
    }

    /// Select a specific clip in the Arranger and update track selection and clip highlight state.
    pub fn select_clip(&mut self, track_idx: usize, clip_id: usize) -> bool {
        if track_idx < self.tracks.len() {
            self.select_track_for_arranger(track_idx);
            let mut found = false;
            for (t_idx, tr) in self.tracks.iter_mut().enumerate() {
                for c in &mut tr.clips {
                    if t_idx == track_idx && c.id == clip_id {
                        c.is_selected = true;
                        found = true;
                    } else {
                        c.is_selected = false;
                    }
                }
            }
            if found {
                self.selected_clip = Some((track_idx, clip_id));
                return true;
            }
        }
        false
    }

    /// Deselect any currently selected clip in the Arranger.
    pub fn deselect_clip(&mut self) {
        self.selected_clip = None;
        for tr in &mut self.tracks {
            for c in &mut tr.clips {
                c.is_selected = false;
            }
        }
    }

    /// Duplicate the currently selected clip, or the first clip of the selected track if none selected.
    pub fn duplicate_selected_clip(&mut self) -> Option<(usize, usize)> {
        if let Some((t_idx, c_id)) = self.selected_clip {
            let new_id_opt = self
                .tracks
                .get_mut(t_idx)
                .and_then(|tr| tr.duplicate_clip(c_id));
            if let Some(new_id) = new_id_opt {
                self.select_clip(t_idx, new_id);
                return Some((t_idx, new_id));
            }
        } else {
            let t_idx = self.selected_track_idx;
            let new_id_opt = self.tracks.get_mut(t_idx).and_then(|tr| {
                tr.ensure_clips();
                let first_id = tr.clips.first()?.id;
                tr.duplicate_clip(first_id)
            });
            if let Some(new_id) = new_id_opt {
                self.select_clip(t_idx, new_id);
                return Some((t_idx, new_id));
            }
        }
        None
    }

    /// Delete the currently selected clip from its track.
    pub fn delete_selected_clip(&mut self) -> bool {
        if let Some((t_idx, c_id)) = self.selected_clip {
            if let Some(tr) = self.tracks.get_mut(t_idx) {
                let res = tr.delete_clip(c_id);
                self.selected_clip = None;
                return res;
            }
        }
        false
    }

    /// Quantize the selected clip (or all clips on active track) to the active Arranger snap grid.
    pub fn quantize_selected_clip(&mut self) -> bool {
        let step = self.arranger_snap_grid.step_beats();
        if step <= 0.0 {
            return false;
        }
        if let Some((t_idx, c_id)) = self.selected_clip {
            if let Some(tr) = self.tracks.get_mut(t_idx) {
                return tr.quantize_clip(c_id, step);
            }
        } else if let Some(tr) = self.tracks.get_mut(self.selected_track_idx) {
            let mut any = false;
            for c in &mut tr.clips {
                c.start_beat = ((c.start_beat / step).round() * step).max(0.0);
                any = true;
            }
            return any;
        }
        false
    }

    /// Split the selected clip (or the active clip under the playhead) at the current playhead position.
    pub fn split_selected_clip_at_playhead(&mut self) -> bool {
        let beat = self.playhead_beat;
        if let Some((t_idx, c_id)) = self.selected_clip {
            if let Some(tr) = self.tracks.get_mut(t_idx) {
                return tr.split_clip_at_beat(c_id, beat);
            }
        } else if let Some(tr) = self.tracks.get_mut(self.selected_track_idx) {
            tr.ensure_clips();
            if let Some(c_id) = tr
                .clips
                .iter()
                .find(|c| beat > c.start_beat && beat < c.start_beat + c.length_beats)
                .map(|c| c.id)
            {
                return tr.split_clip_at_beat(c_id, beat);
            }
        }
        false
    }

    /// Set timeline loop start and end bounds to match the selected clip's boundary.
    pub fn set_loop_to_selected_clip(&mut self) -> bool {
        if let Some((t_idx, c_id)) = self.selected_clip {
            if let Some(tr) = self.tracks.get(t_idx) {
                if let Some(c) = tr.clips.iter().find(|clip| clip.id == c_id) {
                    self.loop_start_beat = c.start_beat;
                    self.loop_end_beat = c.start_beat + c.length_beats;
                    return true;
                }
            }
        } else if let Some(tr) = self.tracks.get(self.selected_track_idx) {
            if let Some(c) = tr.clips.first() {
                self.loop_start_beat = c.start_beat;
                self.loop_end_beat = c.start_beat + c.length_beats;
                return true;
            }
        }
        false
    }

    /// Set whether note auditioning sound is enabled during Piano Roll editing.
    pub fn set_piano_roll_audition(&mut self, enabled: bool) {
        self.is_piano_roll_audition_enabled = enabled;
        if !enabled {
            self.last_auditioned_gate = 0.0;
        }
    }

    /// Toggle Piano Roll note auditioning sound state.
    pub fn toggle_piano_roll_audition(&mut self) -> bool {
        self.is_piano_roll_audition_enabled = !self.is_piano_roll_audition_enabled;
        if !self.is_piano_roll_audition_enabled {
            self.last_auditioned_gate = 0.0;
        }
        self.is_piano_roll_audition_enabled
    }

    /// Set the lower lane mode (Velocity, Gate Length, Pitch Bend).
    pub fn set_piano_roll_lane_mode(&mut self, mode: PianoRollLaneMode) {
        self.piano_roll_lane_mode = mode;
    }

    /// Clear all notes from the interactive Piano Roll.
    pub fn clear_piano_roll_notes(&mut self) {
        self.piano_roll_notes.clear();
        self.selected_note_id = None;
    }

    /// Duplicate currently selected note in the Piano Roll, advancing by active snap grid.
    pub fn duplicate_selected_piano_roll_note(&mut self) -> Option<usize> {
        if let Some(sel_id) = self.selected_note_id {
            if let Some(n) = self
                .piano_roll_notes
                .iter()
                .find(|n| n.id == sel_id)
                .cloned()
            {
                let step = self.piano_roll_snap.step_beats().max(0.5);
                let new_id = self.next_note_id;
                self.next_note_id += 1;
                self.piano_roll_notes.push(PianoRollNote {
                    id: new_id,
                    pitch_idx: n.pitch_idx,
                    start_beat: n.start_beat + step,
                    length_beats: n.length_beats,
                    velocity: n.velocity,
                });
                self.selected_note_id = Some(new_id);
                return Some(new_id);
            }
        }
        None
    }

    /// Quantize all notes or selected note to the active snap grid resolution.
    pub fn quantize_piano_roll_notes(&mut self) {
        let snap = self.piano_roll_snap;
        if let Some(sel_id) = self.selected_note_id {
            if let Some(n) = self.piano_roll_notes.iter_mut().find(|n| n.id == sel_id) {
                n.start_beat = snap.snap(n.start_beat);
            }
        } else {
            for n in &mut self.piano_roll_notes {
                n.start_beat = snap.snap(n.start_beat);
            }
        }
    }

    /// Transpose selected note by a number of semitones / steps.
    pub fn transpose_selected_piano_roll_note(&mut self, steps: i32) -> bool {
        let num_pitches = self.piano_roll_tuning.pitch_names().len();
        let max_p = num_pitches.saturating_sub(1);
        if let Some(sel_id) = self.selected_note_id {
            if let Some(n) = self.piano_roll_notes.iter_mut().find(|n| n.id == sel_id) {
                let new_p = (n.pitch_idx as i32 - steps).clamp(0, max_p as i32) as usize;
                n.pitch_idx = new_p;
                return true;
            }
        }
        false
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_modular_canvas(&mut self, ui: &mut egui::Ui) {
        let canvas_height = (self.tracks.len() as f32 * 36.0 + 36.0).max(280.0);
        egui::Frame::none()
            .fill(Color32::from_rgb(8, 12, 20))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(28, 40, 60)))
            .rounding(Rounding::same(6.0))
            .show(ui, |ui| {
                ui.set_height(canvas_height);

                // Modular Pro Toolbar: Switch between Patch Cords & Routing Matrix, Add Modules from DspNodeRegistry
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Modular Routing")
                            .font(FontId::proportional(11.0))
                            .strong()
                            .color(Color32::from_rgb(241, 245, 249)),
                    );
                    ui.add_space(4.0);

                    // 1-Click Pro View Switchers
                    if ui
                        .button(
                            RichText::new("📋 Arranger")
                                .font(FontId::proportional(10.0))
                                .color(Color32::from_rgb(200, 215, 235)),
                        )
                        .clicked()
                    {
                        self.top_bar_state.active_tab =
                            crate::views::modern_top_bar::ModernViewTab::Arranger;
                    }
                    if ui
                        .button(
                            RichText::new("🎹 Piano Roll")
                                .font(FontId::proportional(10.0))
                                .color(Color32::from_rgb(200, 215, 235)),
                        )
                        .clicked()
                    {
                        self.top_bar_state.active_tab =
                            crate::views::modern_top_bar::ModernViewTab::PianoRoll;
                    }
                    if ui
                        .button(
                            RichText::new("🎚 Mixer")
                                .font(FontId::proportional(10.0))
                                .color(Color32::from_rgb(200, 215, 235)),
                        )
                        .clicked()
                    {
                        self.top_bar_state.active_tab =
                            crate::views::modern_top_bar::ModernViewTab::Mixer;
                    }
                    if ui
                        .button(
                            RichText::new("🎭 Stage")
                                .font(FontId::proportional(10.0))
                                .color(Color32::from_rgb(200, 215, 235)),
                        )
                        .clicked()
                    {
                        self.top_bar_state.active_tab =
                            crate::views::modern_top_bar::ModernViewTab::Performance;
                    }

                    ui.add_space(4.0);

                    // Track Selector ComboBox
                    let cur_tname = if self.inspecting_master {
                        "Master Bus".to_string()
                    } else {
                        self.tracks
                            .get(self.selected_track_idx)
                            .map(|t| t.name.clone())
                            .unwrap_or_else(|| "Master".to_string())
                    };
                    let mut switch_track = None;
                    let mut switch_to_master = false;
                    egui::ComboBox::from_id_source("modular_track_selector")
                        .selected_text(
                            RichText::new(format!("🎚 {}", cur_tname))
                                .font(FontId::proportional(10.0))
                                .color(if self.inspecting_master {
                                    Color32::from_rgb(251, 191, 36)
                                } else {
                                    Color32::from_rgb(56, 189, 248)
                                }),
                        )
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(self.inspecting_master, "🎛 Master Bus")
                                .clicked()
                            {
                                switch_to_master = true;
                            }
                            ui.separator();
                            for (t_idx, t) in self.tracks.iter().enumerate() {
                                let is_sel =
                                    !self.inspecting_master && t_idx == self.selected_track_idx;
                                if ui.selectable_label(is_sel, &t.name).clicked() {
                                    switch_track = Some(t_idx);
                                }
                            }
                        });
                    if switch_to_master {
                        self.select_master();
                    } else if let Some(idx) = switch_track {
                        self.select_track_for_modular(idx);
                    }

                    ui.add_space(4.0);

                    // 1-Click Live Parameter Automation Launcher
                    let mut auto_req = None;
                    let mut mod_auto_req = None;
                    egui::ComboBox::from_id_source("modular_auto_selector")
                        .selected_text(
                            RichText::new("📈 Auto ▾")
                                .font(FontId::proportional(10.0))
                                .color(Color32::from_rgb(234, 179, 8)),
                        )
                        .show_ui(ui, |ui| {
                            let cur_tid = self
                                .tracks
                                .get(self.selected_track_idx)
                                .map(|t| t.id)
                                .unwrap_or(1);
                            if ui.button("Gain").clicked() {
                                auto_req = Some((cur_tid, "gain".to_string()));
                            }
                            if ui.button("Pan").clicked() {
                                auto_req = Some((cur_tid, "pan".to_string()));
                            }
                            if ui.button("Mute").clicked() {
                                auto_req = Some((cur_tid, "mute".to_string()));
                            }
                            if ui.button("Solo").clicked() {
                                auto_req = Some((cur_tid, "solo".to_string()));
                            }
                            if ui.button("Phase (Ø)").clicked() {
                                auto_req = Some((cur_tid, "phase".to_string()));
                            }
                            if ui.button("Trim (dB)").clicked() {
                                auto_req = Some((cur_tid, "trim".to_string()));
                            }
                            if ui.button("Cutoff").clicked() {
                                auto_req = Some((cur_tid, "cutoff".to_string()));
                            }
                            if ui.button("Resonance").clicked() {
                                auto_req = Some((cur_tid, "resonance".to_string()));
                            }
                            if ui.button("Drive").clicked() {
                                auto_req = Some((cur_tid, "drive".to_string()));
                            }
                            if let Some(ref sel_n_id) = self.selected_modular_node_id {
                                if let Some(node) =
                                    self.modular_nodes.iter().find(|n| &n.id == sel_n_id)
                                {
                                    ui.separator();
                                    ui.label(
                                        RichText::new(&node.display_name)
                                            .font(FontId::proportional(9.0))
                                            .color(Color32::from_rgb(148, 163, 184)),
                                    );
                                    for p in &node.params {
                                        if ui.button(&p.name).clicked() {
                                            mod_auto_req = Some((node.id.clone(), p.id.clone()));
                                        }
                                    }
                                }
                            }
                            let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                            if !self.device_rack_state.chain_devices.is_empty() {
                                for (slot_idx, dev) in
                                    self.device_rack_state.chain_devices.iter().enumerate()
                                {
                                    if let Some(desc) = registry.get(&dev.kind) {
                                        if !desc.params.is_empty() {
                                            ui.separator();
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} {}. {}",
                                                    desc.category.icon(),
                                                    slot_idx + 1,
                                                    dev.display_name
                                                ))
                                                .font(FontId::proportional(9.0))
                                                .color(Color32::from_rgb(56, 189, 248)),
                                            );
                                            for p in &desc.params {
                                                if ui
                                                    .selectable_label(
                                                        false,
                                                        format!("📈 {}", p.name),
                                                    )
                                                    .clicked()
                                                {
                                                    auto_req = Some((
                                                        cur_tid,
                                                        format!("node_{}_{}", slot_idx, p.id),
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                let cur_kind = self
                                    .device_rack_state
                                    .selected_node_kind
                                    .as_deref()
                                    .or(self.inspector_state.selected_node_kind.as_deref())
                                    .unwrap_or("AetherSynth");
                                if let Some(desc) = registry.get(cur_kind) {
                                    if !desc.params.is_empty() {
                                        ui.separator();
                                        ui.label(
                                            RichText::new(format!(
                                                "{} {}",
                                                desc.category.icon(),
                                                desc.display_name
                                            ))
                                            .font(FontId::proportional(9.0))
                                            .color(Color32::from_rgb(56, 189, 248)),
                                        );
                                        for p in &desc.params {
                                            if ui
                                                .selectable_label(false, format!("📈 {}", p.name))
                                                .clicked()
                                            {
                                                auto_req = Some((cur_tid, p.id.clone()));
                                            }
                                        }
                                    }
                                }
                            }

                            // Master Bus Automation Options
                            ui.separator();
                            ui.label(
                                RichText::new("👑 Master Bus")
                                    .font(FontId::proportional(9.0))
                                    .color(Color32::from_rgb(245, 158, 11)),
                            );
                            if ui
                                .selectable_label(false, "👑 Master Volume Gain")
                                .clicked()
                            {
                                auto_req = Some((cur_tid, "master_gain".to_string()));
                            }
                            if ui.selectable_label(false, "👑 Master Trim (dB)").clicked() {
                                auto_req = Some((cur_tid, "master_trim".to_string()));
                            }
                            if ui
                                .selectable_label(false, "👑 Master Mono Audition")
                                .clicked()
                            {
                                auto_req = Some((cur_tid, "master_mono".to_string()));
                            }
                            if ui.selectable_label(false, "👑 Master Mute").clicked() {
                                auto_req = Some((cur_tid, "master_mute".to_string()));
                            }
                            if !self.master_chain_devices.is_empty() {
                                for (m_slot, dev) in self.master_chain_devices.iter().enumerate() {
                                    if let Some(desc) = registry.get(&dev.kind) {
                                        if !desc.params.is_empty() {
                                            ui.label(
                                                RichText::new(format!(
                                                    "👑 {}. {}",
                                                    m_slot + 1,
                                                    dev.display_name
                                                ))
                                                .font(FontId::proportional(8.5))
                                                .color(Color32::from_rgb(251, 191, 36)),
                                            );
                                            for p in &desc.params {
                                                if ui
                                                    .selectable_label(
                                                        false,
                                                        format!("📈 {}", p.name),
                                                    )
                                                    .clicked()
                                                {
                                                    auto_req = Some((
                                                        cur_tid,
                                                        format!("master_node_{}_{}", m_slot, p.id),
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        });
                    if let Some((tid, param)) = auto_req {
                        self.open_track_automation_editor(tid, &param);
                    }
                    if let Some((node_id, param_id)) = mod_auto_req {
                        self.open_modular_automation_editor(&node_id, &param_id);
                    }

                    ui.separator();

                    // Mode Toggle: Patch Cords vs Matrix Grid
                    let cords_active = self.modular_mode == ModularCanvasMode::PatchCords;
                    if ui.selectable_label(cords_active, "∿ Patch Cords").clicked() {
                        if self.modular_mode == ModularCanvasMode::RoutingMatrix {
                            self.sync_routing_matrix_to_modular();
                        }
                        self.modular_mode = ModularCanvasMode::PatchCords;
                    }
                    let matrix_active = self.modular_mode == ModularCanvasMode::RoutingMatrix;
                    if ui
                        .selectable_label(matrix_active, "▦ Routing Matrix")
                        .clicked()
                    {
                        if self.modular_mode == ModularCanvasMode::PatchCords {
                            self.sync_modular_to_routing_matrix();
                        }
                        self.modular_mode = ModularCanvasMode::RoutingMatrix;
                    }

                    ui.separator();

                    // "➕ Add DSP Module..." Universal Catalog Launcher
                    let add_btn = ui.add(
                        egui::Button::new(
                            RichText::new("➕ Add DSP Module...")
                                .font(FontId::proportional(10.0))
                                .strong()
                                .color(Color32::from_rgb(56, 189, 248)),
                        )
                        .fill(Color32::from_rgb(20, 28, 44))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0)),
                    );
                    if add_btn.clicked() {
                        self.modular_add_modal_open = !self.modular_add_modal_open;
                    }

                    // "🔗 Track Chain ➔ Modular" One-Click Syncer
                    let sync_btn = ui.add(
                        egui::Button::new(
                            RichText::new("🔗 Track Chain ➔ Modular")
                                .font(FontId::proportional(10.0))
                                .strong()
                                .color(Color32::from_rgb(168, 85, 247)),
                        )
                        .fill(Color32::from_rgb(28, 20, 44))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(168, 85, 247)))
                        .rounding(Rounding::same(4.0)),
                    );
                    if sync_btn.clicked() {
                        self.sync_track_chain_to_modular();
                    }

                    // "🎛 Master Chain ➔ Modular" One-Click Syncer
                    let master_sync_btn = ui.add(
                        egui::Button::new(
                            RichText::new("🎛 Master Chain ➔ Modular")
                                .font(FontId::proportional(10.0))
                                .strong()
                                .color(Color32::from_rgb(251, 191, 36)),
                        )
                        .fill(Color32::from_rgb(44, 34, 16))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(251, 191, 36)))
                        .rounding(Rounding::same(4.0)),
                    );
                    if master_sync_btn.clicked() {
                        self.sync_master_chain_to_modular();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Clear Cords").clicked() {
                            self.patch_cords.clear();
                        }
                        if ui.small_button("Reset Layout").clicked() {
                            self.reset_modular_nodes();
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} Nodes | {} Cables",
                                self.modular_nodes.len(),
                                self.patch_cords.len()
                            ))
                            .font(FontId::proportional(9.0))
                            .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });
                });

                let mut cord_to_remove = None;
                let mut cord_to_auto = None;
                if let Some(c_idx) = self.selected_patch_cord_idx {
                    if c_idx < self.patch_cords.len() {
                        let cord = &mut self.patch_cords[c_idx];
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Cable:")
                                    .font(FontId::proportional(10.0))
                                    .strong()
                                    .color(Color32::from_rgb(56, 189, 248)),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{}:{} ➔ {}:{}",
                                    cord.from_node_id,
                                    cord.from_port_id,
                                    cord.to_node_id,
                                    cord.to_port_id
                                ))
                                .font(FontId::proportional(10.0))
                                .color(Color32::from_rgb(241, 245, 249)),
                            );
                            let sig_text = if cord.is_audio {
                                "[Audio]"
                            } else {
                                "[Modulation]"
                            };
                            let sig_col = if cord.is_audio {
                                Color32::from_rgb(56, 189, 248)
                            } else {
                                Color32::from_rgb(245, 158, 11)
                            };
                            ui.label(
                                RichText::new(sig_text)
                                    .font(FontId::proportional(9.0))
                                    .color(sig_col),
                            );

                            ui.label(
                                RichText::new("Attenuator:")
                                    .font(FontId::proportional(10.0))
                                    .color(Color32::from_rgb(148, 163, 184)),
                            );
                            ui.add(
                                egui::Slider::new(&mut cord.intensity, -1.0..=1.0)
                                    .show_value(true)
                                    .text(""),
                            );

                            if ui.small_button("± Invert").clicked() {
                                cord.intensity = -cord.intensity;
                            }
                            if ui.small_button("🔇 Mute").clicked() {
                                cord.intensity = 0.0;
                            }
                            if ui.small_button("100%").clicked() {
                                cord.intensity = 1.0;
                            }
                            if ui
                                .small_button(
                                    RichText::new("📈 Auto").color(Color32::from_rgb(234, 179, 8)),
                                )
                                .clicked()
                            {
                                cord_to_auto = Some(c_idx);
                            }
                            if ui
                                .small_button(
                                    RichText::new("✕ Disconnect")
                                        .color(Color32::from_rgb(239, 68, 68)),
                                )
                                .clicked()
                            {
                                cord_to_remove = Some(c_idx);
                            }
                        });
                    }
                }
                if let Some(c_idx) = cord_to_auto {
                    self.open_patch_cord_automation_editor(c_idx);
                }
                if let Some(c_idx) = cord_to_remove {
                    self.remove_patch_cord_by_index(c_idx);
                }

                ui.separator();

                match self.modular_mode {
                    ModularCanvasMode::RoutingMatrix => {
                        self.patch_matrix.ui(ui);
                        self.sync_routing_matrix_to_modular();
                    }
                    ModularCanvasMode::PatchCords => {
                        self.render_patch_cords_canvas(ui, canvas_height - 38.0);
                    }
                }
            });
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_modular_dsp_catalog_window(&mut self, ui: &mut egui::Ui) {
        if !self.modular_add_modal_open {
            return;
        }

        self.device_catalog.is_open = self.modular_add_modal_open;
        let mut is_open = self.modular_add_modal_open;
        let mut close_modal = false;

        egui::Window::new("🎛 Unified Modular DSP Catalog (1,090+ Registered Modules)")
            .id(egui::Id::new("modular_dsp_catalog_modal"))
            .open(&mut is_open)
            .default_size([720.0, 520.0])
            .min_size([540.0, 380.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                self.device_catalog.show_content(ui);
            });

        if let Some(kind) = self.device_catalog.take_requested_insert() {
            let registry = crate::dsp_node_ui::DspNodeRegistry::new();
            if let Some(desc) = registry.get(&kind) {
                self.add_modular_node_from_descriptor(desc);
                close_modal = true;
            }
        }

        if !self.device_catalog.is_open || close_modal {
            is_open = false;
        }
        self.modular_add_modal_open = is_open;
        self.device_catalog.is_open = is_open;
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_modular_automation_editor_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_automation_editor_window {
            return;
        }

        let mut is_open = self.show_automation_editor_window;
        let mut close_window = false;
        let param_title = self
            .requested_modular_automation_param
            .clone()
            .unwrap_or_else(|| "Parameter".into());
        let window_title = format!("🎛️ Live Parameter Automation — {} (M33)", param_title);

        egui::Window::new(window_title)
            .id(egui::Id::new("modular_automation_editor_modal"))
            .open(&mut is_open)
            .default_size([720.0, 420.0])
            .min_size([580.0, 340.0])
            .collapsible(true)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Quick Shapes:")
                            .font(FontId::proportional(11.0))
                            .strong()
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                    if ui.button("Flat").clicked() {
                        self.apply_automation_quick_shape(AutomationQuickShape::Flat);
                    }
                    if ui.button("📈 Ramp Up").clicked() {
                        self.apply_automation_quick_shape(AutomationQuickShape::RampUp);
                    }
                    if ui.button("📉 Ramp Down").clicked() {
                        self.apply_automation_quick_shape(AutomationQuickShape::RampDown);
                    }
                    if ui.button("∿ Sine LFO").clicked() {
                        self.apply_automation_quick_shape(AutomationQuickShape::SineLfo);
                    }
                    if ui.button("⚡ Exp Drop").clicked() {
                        self.apply_automation_quick_shape(AutomationQuickShape::ExpDrop);
                    }
                    if ui.button("〰 S-Curve").clicked() {
                        self.apply_automation_quick_shape(AutomationQuickShape::SCurve);
                    }
                    if ui.button("⇅ Invert").clicked() {
                        self.apply_automation_quick_shape(AutomationQuickShape::Invert);
                    }
                    if ui.button("✨ Smooth").clicked() {
                        self.apply_automation_quick_shape(AutomationQuickShape::Smooth);
                    }
                    ui.separator();
                    if ui.button("✕ Close").clicked() {
                        close_window = true;
                    }
                });
                ui.separator();

                if let Some(ref mut editor) = self.automation_editor {
                    editor.show(ui);
                }
            });

        if close_window {
            is_open = false;
        }
        self.show_automation_editor_window = is_open;
    }

    #[cfg(feature = "gui")]
    pub(super) fn show_crystal_resonator_modal_window(&mut self, ui: &mut egui::Ui) {
        if !self.show_crystal_resonator_modal {
            return;
        }

        let mut is_open = self.show_crystal_resonator_modal;
        let mut close_modal = false;

        egui::Window::new("🔮 Physical Modeling Crystal Singing Bowl & Glass Chalice HUD")
            .id(egui::Id::new("crystal_resonator_hud_modal"))
            .open(&mut is_open)
            .default_size([720.0, 520.0])
            .collapsible(false)
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(
                            "🔮 Physical Modeling Crystal Singing Bowl & Chalice Resonator",
                        )
                        .font(FontId::proportional(12.0))
                        .strong()
                        .color(Color32::from_rgb(56, 189, 248)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕ Close").clicked() {
                            close_modal = true;
                        }
                    });
                });
                ui.separator();
                self.crystal_resonator_view.ui(ui);
            });

        if close_modal {
            is_open = false;
        }
        self.show_crystal_resonator_modal = is_open;
        self.sync_crystal_resonator_hud_state();
    }
}
