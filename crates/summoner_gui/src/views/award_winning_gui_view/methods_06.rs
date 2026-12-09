use super::*;

impl AwardWinningGuiView {
    /// Synchronize live session configuration, transport position, and active track between Summoner Core and the Studio GUI.
    pub fn sync_with_project(
        &mut self,
        project: &mut summoner_project::schema::ProjectConfig,
        playhead_beat: &mut f64,
        transport_running: &mut bool,
        selected_track_id: &mut Option<u64>,
    ) {
        // 1. Reconcile tracks if project has tracks
        if !project.tracks.is_empty() {
            let proj_ids: Vec<u64> = project.tracks.iter().map(|t| t.id).collect();
            let view_ids: Vec<u64> = self.tracks.iter().map(|t| t.id).collect();
            if proj_ids != view_ids {
                let default_colors = [
                    [56, 189, 248], // Cyan
                    [168, 85, 247], // Purple
                    [236, 72, 153], // Pink
                    [245, 158, 11], // Amber
                    [16, 185, 129], // Emerald
                    [59, 130, 246], // Blue
                    [239, 68, 68],  // Red
                    [14, 165, 233], // Sky
                ];
                let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                self.tracks = project
                    .tracks
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        let color = t
                            .color
                            .unwrap_or_else(|| default_colors[i % default_colors.len()]);
                        let (clip_start, clip_len) = if let Some(ref seq) = t.sequence {
                            (seq.start_beat as f32, seq.step_division as f32)
                        } else if let Some(clip) = t.clips.first() {
                            (clip.start_beat as f32, clip.step_division as f32)
                        } else {
                            (0.0_f32, 16.0_f32)
                        };
                        let is_audio = t.nodes.iter().any(|n| {
                            let k = n.kind.to_lowercase();
                            k.contains("audio") || k.contains("sample") || k.contains("wav")
                        });
                        let (device_names, device_kinds): (Vec<String>, Vec<String>) = t
                            .nodes
                            .iter()
                            .map(|n| {
                                let disp = registry
                                    .get(&n.kind)
                                    .map(|d| d.display_name.clone())
                                    .unwrap_or_else(|| n.kind.clone());
                                (disp, n.kind.clone())
                            })
                            .unzip();
                        let mut clips = Vec::new();
                        for (c_i, c) in t.clips.iter().enumerate() {
                            clips.push(ArrangerClipVisual {
                                id: c_i + 1,
                                name: c
                                    .clip_name
                                    .clone()
                                    .unwrap_or_else(|| format!("{} {}", t.name, c_i + 1)),
                                start_beat: c.start_beat as f32,
                                length_beats: (c.steps.len() as f32 * c.step_division as f32)
                                    .max(1.0),
                                fade_in: c.fade_in as f32,
                                fade_out: c.fade_out as f32,
                                gain: c.gain as f32,
                                is_selected: false,
                            });
                        }
                        if clips.is_empty() && clip_len > 0.0 {
                            clips.push(ArrangerClipVisual {
                                id: 1,
                                name: t.name.clone(),
                                start_beat: clip_start,
                                length_beats: clip_len,
                                fade_in: 0.0,
                                fade_out: 0.0,
                                gain: 1.0,
                                is_selected: false,
                            });
                        }
                        TrackVisualData {
                            id: t.id,
                            name: t.name.clone(),
                            color_rgb: color,
                            is_audio,
                            gain: t.gain,
                            pan: t.pan,
                            is_muted: t.muted,
                            is_soloed: t.soloed,
                            is_armed: t.record_armed,
                            clip_start_beat: clip_start,
                            clip_length_beats: clip_len,
                            clips,
                            active_clip_idx: None,
                            device_names,
                            device_kinds,
                        }
                    })
                    .collect();
                self.last_selected_track_idx = usize::MAX;
                self.last_synced_track_notes_idx = usize::MAX;
            } else {
                // Bi-directional parameter sync: push view track mutations to project tracks
                let registry = crate::dsp_node_ui::DspNodeRegistry::new();
                for t in &mut project.tracks {
                    if let Some(vt) = self.tracks.iter_mut().find(|v| v.id == t.id) {
                        t.gain = vt.gain;
                        t.pan = vt.pan;
                        t.muted = vt.is_muted;
                        t.soloed = vt.is_soloed;
                        t.record_armed = vt.is_armed;
                        let (d_names, d_kinds): (Vec<String>, Vec<String>) = t
                            .nodes
                            .iter()
                            .map(|n| {
                                let disp = registry
                                    .get(&n.kind)
                                    .map(|d| d.display_name.clone())
                                    .unwrap_or_else(|| n.kind.clone());
                                (disp, n.kind.clone())
                            })
                            .unzip();
                        vt.device_names = d_names;
                        vt.device_kinds = d_kinds;
                    }
                }
            }
        }

        // 2. Track selection sync
        if self.selected_track_idx >= self.tracks.len() && !self.tracks.is_empty() {
            self.selected_track_idx = 0;
        }
        if let Some(sel_id) = *selected_track_id {
            if let Some(pos) = self.tracks.iter().position(|t| t.id == sel_id) {
                self.selected_track_idx = pos;
            }
        } else if self.selected_track_idx < self.tracks.len() {
            *selected_track_id = Some(self.tracks[self.selected_track_idx].id);
        }

        // 3. Transport & Playhead sync
        if self.top_bar_state.is_playing != self.last_synced_is_playing {
            *transport_running = self.top_bar_state.is_playing;
            self.last_synced_is_playing = self.top_bar_state.is_playing;
        } else {
            self.top_bar_state.is_playing = *transport_running;
            self.last_synced_is_playing = *transport_running;
        }
        if *transport_running {
            self.playhead_beat = *playhead_beat as f32;
        } else {
            *playhead_beat = self.playhead_beat as f64;
        }

        // 4. Loop bounds & Tempo sync
        self.loop_start_beat = project.loop_start_beat as f32;
        self.loop_end_beat = project.loop_end_beat as f32;
        if (self.top_bar_state.bpm - self.last_synced_bpm).abs() > 0.01 {
            // User adjusted BPM in GUI top bar
            project.transport.bpm = self.top_bar_state.bpm;
            self.last_synced_bpm = self.top_bar_state.bpm;
        } else {
            // Project transport drives GUI
            self.top_bar_state.bpm = project.transport.bpm;
            self.last_synced_bpm = project.transport.bpm;
        }

        // 4b. Sync compact active tuning badge for the selected track
        if let Some(active_track) = project.tracks.get(self.selected_track_idx) {
            self.top_bar_state.tuning_label =
                crate::views::modern_top_bar::compact_tuning_badge_label(active_track);
        } else {
            self.top_bar_state.tuning_label = "12-TET".to_string();
        }

        // 5. Bidirectional Piano Roll <-> Track Sequence synchronization
        if self.selected_track_idx < project.tracks.len() {
            if self.selected_track_idx != self.last_synced_track_notes_idx {
                self.last_synced_track_notes_idx = self.selected_track_idx;
                let track = &project.tracks[self.selected_track_idx];
                self.load_piano_roll_from_track(track);
            } else {
                let track = &mut project.tracks[self.selected_track_idx];
                self.sync_piano_roll_to_track(track);
            }
        }

        // 6. Bidirectional Track DSP Nodes & Parameters synchronization
        if self.selected_track_idx < project.tracks.len() {
            let track_changed = self.selected_track_idx != self.last_selected_track_idx;
            self.last_selected_track_idx = self.selected_track_idx;

            let track = &mut project.tracks[self.selected_track_idx];
            if track.nodes.is_empty() {
                let default_kind = self
                    .device_rack_state
                    .selected_node_kind
                    .clone()
                    .unwrap_or_else(|| "AetherSynth".to_string());
                track.nodes.push(summoner_project::schema::NodeConfig {
                    kind: default_kind,
                    params: std::collections::HashMap::new(),
                    plugin_state: None,
                });
            }

            let registry = crate::dsp_node_ui::DspNodeRegistry::new();

            if track_changed {
                self.selected_node_idx = 0;
                self.device_rack_state.chain_devices.clear();
                for n in &track.nodes {
                    let disp = registry
                        .get(&n.kind)
                        .map(|d| d.display_name.clone())
                        .unwrap_or_else(|| n.kind.clone());
                    let bypassed = n
                        .plugin_state
                        .as_ref()
                        .map(|ps| ps.is_bypassed)
                        .unwrap_or(false);
                    self.device_rack_state.chain_devices.push(
                        crate::views::modern_device_rack::RackChainDeviceVisual {
                            kind: n.kind.clone(),
                            display_name: disp,
                            is_bypassed: bypassed,
                        },
                    );
                }
                self.device_rack_state.selected_chain_idx = 0;
                self.inspector_state.chain_devices = self.device_rack_state.chain_devices.clone();
                self.inspector_state.selected_chain_idx = 0;
            } else {
                // Synchronize if user interacted with chain in inspector
                if !self.inspector_state.chain_devices.is_empty()
                    && self.inspector_state.chain_devices != self.device_rack_state.chain_devices
                {
                    self.device_rack_state.chain_devices =
                        self.inspector_state.chain_devices.clone();
                    self.device_rack_state.selected_chain_idx =
                        self.inspector_state.selected_chain_idx;
                } else if self.inspector_state.selected_chain_idx
                    != self.device_rack_state.selected_chain_idx
                    && self.inspector_state.selected_chain_idx
                        < self.device_rack_state.chain_devices.len()
                {
                    self.device_rack_state.selected_chain_idx =
                        self.inspector_state.selected_chain_idx;
                }

                // If GUI added/removed/reordered devices in device_rack_state:
                if self.device_rack_state.chain_devices.is_empty() {
                    self.device_rack_state.ensure_chain();
                }
                while track.nodes.len() < self.device_rack_state.chain_devices.len() {
                    let next_i = track.nodes.len();
                    let dev = &self.device_rack_state.chain_devices[next_i];
                    let mut new_params = std::collections::HashMap::new();
                    if let Some(desc) = registry.get(&dev.kind) {
                        for schema in &desc.params {
                            let def = match &schema.widget {
                                crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                                    default, ..
                                }
                                | crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                                    default,
                                    ..
                                } => *default,
                                _ => 0.5,
                            };
                            new_params.insert(schema.id.clone(), def);
                        }
                    }
                    track.nodes.push(summoner_project::schema::NodeConfig {
                        kind: dev.kind.clone(),
                        params: new_params,
                        plugin_state: if dev.is_bypassed {
                            Some(summoner_project::schema::PluginStateConfig {
                                is_bypassed: true,
                                ..Default::default()
                            })
                        } else {
                            None
                        },
                    });
                }
                while track.nodes.len() > self.device_rack_state.chain_devices.len()
                    && track.nodes.len() > 1
                {
                    track.nodes.pop();
                }

                for (i, dev) in self.device_rack_state.chain_devices.iter().enumerate() {
                    if i < track.nodes.len() {
                        if track.nodes[i].kind != dev.kind {
                            track.nodes[i].kind = dev.kind.clone();
                        }
                        if dev.is_bypassed {
                            let ps = track.nodes[i]
                                .plugin_state
                                .get_or_insert_with(Default::default);
                            ps.is_bypassed = true;
                        } else if let Some(ref mut ps) = track.nodes[i].plugin_state {
                            ps.is_bypassed = false;
                        }
                    }
                }
            }

            if self.device_rack_state.selected_chain_idx < track.nodes.len() {
                self.selected_node_idx = self.device_rack_state.selected_chain_idx;
            } else {
                self.selected_node_idx = self
                    .selected_node_idx
                    .min(track.nodes.len().saturating_sub(1));
                self.device_rack_state.selected_chain_idx = self.selected_node_idx;
            }
            self.inspector_state.chain_devices = self.device_rack_state.chain_devices.clone();
            self.inspector_state.selected_chain_idx = self.selected_node_idx;

            let node_idx = self.selected_node_idx;
            let node_changed = track_changed || (node_idx != self.last_selected_node_idx);
            self.last_selected_node_idx = node_idx;

            let active_node = &mut track.nodes[node_idx];

            if node_changed {
                // Newly selected node: load node kind and parameters into GUI
                self.device_rack_state.selected_node_kind = Some(active_node.kind.clone());
                self.inspector_state.selected_node_kind = Some(active_node.kind.clone());
                let disp = registry
                    .get(&active_node.kind)
                    .map(|d| d.display_name.clone())
                    .unwrap_or_else(|| active_node.kind.clone());
                self.device_rack_state.device_name = disp.clone();
                self.inspector_state.target_name = disp;

                let is_bypassed = active_node
                    .plugin_state
                    .as_ref()
                    .map(|ps| ps.is_bypassed)
                    .unwrap_or(false);
                self.device_rack_state.is_enabled = !is_bypassed;

                if active_node.params.is_empty() {
                    active_node
                        .params
                        .insert("cutoff".to_string(), self.device_rack_state.cutoff);
                    active_node
                        .params
                        .insert("resonance".to_string(), self.device_rack_state.resonance);
                    active_node
                        .params
                        .insert("decay".to_string(), self.device_rack_state.decay);
                    active_node
                        .params
                        .insert("drive".to_string(), self.device_rack_state.drive);
                    active_node
                        .params
                        .insert("volume".to_string(), self.device_rack_state.volume);
                }
                for (k, v) in &active_node.params {
                    self.device_rack_state
                        .node_param_values
                        .insert(k.clone(), *v);
                    self.inspector_state.node_param_values.insert(k.clone(), *v);
                }
                if let Some(&c) = active_node.params.get("cutoff") {
                    self.device_rack_state.cutoff = c;
                }
                if let Some(&r) = active_node.params.get("resonance") {
                    self.device_rack_state.resonance = r;
                }
                if let Some(&d) = active_node.params.get("decay") {
                    self.device_rack_state.decay = d;
                }
                if let Some(&ed) = active_node.params.get("env_decay") {
                    self.device_rack_state.env_decay = ed;
                }
                if let Some(&ma) = active_node.params.get("mod_amt") {
                    self.device_rack_state.mod_amt = ma;
                }
                if let Some(&dr) = active_node.params.get("drive") {
                    self.device_rack_state.drive = dr;
                }
                if let Some(&om) = active_node.params.get("osc_mix") {
                    self.device_rack_state.osc_mix = om;
                }
                if let Some(&sh) = active_node.params.get("shape") {
                    self.device_rack_state.shape = sh;
                }
                if let Some(&v) = active_node.params.get("volume") {
                    self.device_rack_state.volume = v;
                }
                if let Some(&ls) = active_node.params.get("lfo_speed") {
                    self.device_rack_state.lfo_speed = ls;
                }
                if let Some(&ld) = active_node.params.get("lfo_depth") {
                    self.device_rack_state.lfo_depth = ld;
                }
            } else {
                // Same node: GUI edits propagate to project
                if let Some(ref gui_kind) = self.device_rack_state.selected_node_kind {
                    if &active_node.kind != gui_kind {
                        active_node.kind = gui_kind.clone();
                        self.inspector_state.selected_node_kind = Some(gui_kind.clone());
                    }
                } else if let Some(ref insp_kind) = self.inspector_state.selected_node_kind {
                    if &active_node.kind != insp_kind {
                        active_node.kind = insp_kind.clone();
                        self.device_rack_state.selected_node_kind = Some(insp_kind.clone());
                    }
                } else {
                    self.device_rack_state.selected_node_kind = Some(active_node.kind.clone());
                    self.inspector_state.selected_node_kind = Some(active_node.kind.clone());
                }

                // If node_param_values has newly updated values for standard dials, update them
                if let Some(&c) = self.device_rack_state.node_param_values.get("cutoff") {
                    if active_node.params.get("cutoff") != Some(&c) {
                        self.device_rack_state.cutoff = c;
                    }
                }
                if let Some(&r) = self.device_rack_state.node_param_values.get("resonance") {
                    if active_node.params.get("resonance") != Some(&r) {
                        self.device_rack_state.resonance = r;
                    }
                }
                if let Some(&dr) = self.device_rack_state.node_param_values.get("drive") {
                    if active_node.params.get("drive") != Some(&dr) {
                        self.device_rack_state.drive = dr;
                    }
                }

                // Sync GUI node_param_values to project
                for (k, v) in &self.device_rack_state.node_param_values {
                    active_node.params.insert(k.clone(), *v);
                }
                for (k, v) in &self.inspector_state.node_param_values {
                    active_node.params.insert(k.clone(), *v);
                }

                // Standard dials reflect into project
                active_node
                    .params
                    .insert("cutoff".to_string(), self.device_rack_state.cutoff);
                active_node
                    .params
                    .insert("resonance".to_string(), self.device_rack_state.resonance);
                active_node
                    .params
                    .insert("decay".to_string(), self.device_rack_state.decay);
                active_node
                    .params
                    .insert("env_decay".to_string(), self.device_rack_state.env_decay);
                active_node
                    .params
                    .insert("mod_amt".to_string(), self.device_rack_state.mod_amt);
                active_node
                    .params
                    .insert("drive".to_string(), self.device_rack_state.drive);
                active_node
                    .params
                    .insert("osc_mix".to_string(), self.device_rack_state.osc_mix);
                active_node
                    .params
                    .insert("shape".to_string(), self.device_rack_state.shape);
                active_node
                    .params
                    .insert("volume".to_string(), self.device_rack_state.volume);
                active_node
                    .params
                    .insert("lfo_speed".to_string(), self.device_rack_state.lfo_speed);
                active_node
                    .params
                    .insert("lfo_depth".to_string(), self.device_rack_state.lfo_depth);

                // Ensure node_param_values has dials updated
                self.device_rack_state
                    .node_param_values
                    .insert("cutoff".to_string(), self.device_rack_state.cutoff);
                self.device_rack_state
                    .node_param_values
                    .insert("resonance".to_string(), self.device_rack_state.resonance);
                self.device_rack_state
                    .node_param_values
                    .insert("decay".to_string(), self.device_rack_state.decay);
                self.device_rack_state
                    .node_param_values
                    .insert("env_decay".to_string(), self.device_rack_state.env_decay);
                self.device_rack_state
                    .node_param_values
                    .insert("mod_amt".to_string(), self.device_rack_state.mod_amt);
                self.device_rack_state
                    .node_param_values
                    .insert("drive".to_string(), self.device_rack_state.drive);
                self.device_rack_state
                    .node_param_values
                    .insert("osc_mix".to_string(), self.device_rack_state.osc_mix);
                self.device_rack_state
                    .node_param_values
                    .insert("shape".to_string(), self.device_rack_state.shape);
                self.device_rack_state
                    .node_param_values
                    .insert("volume".to_string(), self.device_rack_state.volume);
                self.device_rack_state
                    .node_param_values
                    .insert("lfo_speed".to_string(), self.device_rack_state.lfo_speed);
                self.device_rack_state
                    .node_param_values
                    .insert("lfo_depth".to_string(), self.device_rack_state.lfo_depth);
            }
        }
    }

    /// Select which DSP node in the active track's chain is inspected.
    pub fn select_track_node(&mut self, node_idx: usize) -> bool {
        if self.device_rack_state.select_device(node_idx) {
            self.selected_node_idx = self.device_rack_state.selected_chain_idx;
            self.inspector_state.select_device(self.selected_node_idx);
            self.last_selected_node_idx = usize::MAX;
            true
        } else {
            false
        }
    }

    /// Add a new DSP node from DspNodeRegistry to the active track's chain.
    pub fn add_dsp_node_to_track(&mut self, kind_id: &str) -> bool {
        let registry = crate::dsp_node_ui::DspNodeRegistry::new();
        if let Some(desc) = registry.get(kind_id) {
            self.device_rack_state
                .add_device(&desc.kind_id, &desc.display_name);
            self.selected_node_idx = self.device_rack_state.selected_chain_idx;
            self.inspector_state.chain_devices = self.device_rack_state.chain_devices.clone();
            self.inspector_state.selected_chain_idx = self.selected_node_idx;
            self.inspector_state.selected_node_kind = Some(desc.kind_id.clone());
            self.inspector_state.target_name = desc.display_name.clone();
            self.last_selected_node_idx = usize::MAX;
            true
        } else {
            false
        }
    }

    /// Remove a DSP node from the active track's chain by index.
    pub fn remove_dsp_node_from_track(&mut self, node_idx: usize) -> bool {
        if self.device_rack_state.remove_device(node_idx) {
            self.selected_node_idx = self.device_rack_state.selected_chain_idx;
            self.inspector_state.chain_devices = self.device_rack_state.chain_devices.clone();
            self.inspector_state.selected_chain_idx = self.selected_node_idx;
            self.inspector_state.selected_node_kind =
                self.device_rack_state.selected_node_kind.clone();
            self.inspector_state.target_name = self.device_rack_state.device_name.clone();
            self.last_selected_node_idx = usize::MAX;
            true
        } else {
            false
        }
    }

    /// Move a DSP node within the active track's chain from `from_idx` to `to_idx`.
    pub fn move_dsp_node(&mut self, from_idx: usize, to_idx: usize) -> bool {
        if self.device_rack_state.move_device(from_idx, to_idx) {
            self.selected_node_idx = self.device_rack_state.selected_chain_idx;
            self.inspector_state.chain_devices = self.device_rack_state.chain_devices.clone();
            self.inspector_state.selected_chain_idx = self.selected_node_idx;
            self.last_selected_node_idx = usize::MAX;
            true
        } else {
            false
        }
    }

    /// Add a DSP node to the Master Bus device chain.
    pub fn add_dsp_node_to_master(&mut self, kind_id: &str) -> usize {
        let registry = crate::dsp_node_ui::DspNodeRegistry::new();
        let disp = registry
            .get(kind_id)
            .map(|d| d.display_name.clone())
            .unwrap_or_else(|| kind_id.to_string());
        self.master_chain_devices
            .push(crate::views::modern_device_rack::RackChainDeviceVisual {
                kind: kind_id.to_string(),
                display_name: disp,
                is_bypassed: false,
            });
        let new_idx = self.master_chain_devices.len() - 1;
        self.selected_master_chain_idx = new_idx;
        new_idx
    }

    /// Remove a DSP node from the Master Bus device chain by slot index.
    pub fn remove_dsp_node_from_master(&mut self, slot_idx: usize) -> bool {
        if self.master_chain_devices.len() > 1 && slot_idx < self.master_chain_devices.len() {
            self.master_chain_devices.remove(slot_idx);
            if self.selected_master_chain_idx >= self.master_chain_devices.len() {
                self.selected_master_chain_idx = self.master_chain_devices.len().saturating_sub(1);
            }
            true
        } else {
            false
        }
    }

    /// Move a DSP node within the Master Bus device chain.
    pub fn move_dsp_node_in_master(&mut self, from_idx: usize, to_idx: usize) -> bool {
        let len = self.master_chain_devices.len();
        if from_idx < len && to_idx < len && from_idx != to_idx {
            let item = self.master_chain_devices.remove(from_idx);
            self.master_chain_devices.insert(to_idx, item);
            self.selected_master_chain_idx = to_idx;
            true
        } else {
            false
        }
    }

    /// Toggle bypass on a Master Bus device.
    pub fn toggle_master_node_bypass(&mut self, slot_idx: usize) -> bool {
        if let Some(dev) = self.master_chain_devices.get_mut(slot_idx) {
            dev.is_bypassed = !dev.is_bypassed;
            true
        } else {
            false
        }
    }

    /// Unified helper to select and inspect the Master Bus across all views.
    pub fn select_master(&mut self) -> bool {
        self.inspecting_master = true;
        self.selected_node_idx = 0;
        let chain_idx = self
            .selected_master_chain_idx
            .min(self.master_chain_devices.len().saturating_sub(1));
        self.device_rack_state.selected_chain_idx = chain_idx;
        self.device_rack_state.device_name = "Master Bus".to_string();
        self.inspector_state.target_name = "Master Bus".to_string();
        self.device_rack_state.chain_devices = self.master_chain_devices.clone();
        self.inspector_state.chain_devices = self.master_chain_devices.clone();
        self.inspector_state.selected_chain_idx = chain_idx;
        self.inspector_state.gain_db = if self.top_bar_state.master_gain < 1e-4 {
            -60.0
        } else {
            (self.top_bar_state.master_gain - 1.0) * 12.0
        };
        self.inspector_state.pan_val = 0.0;
        self.inspector_state.is_muted = self.is_master_muted;
        self.inspector_state.is_soloed = false;
        self.inspector_state.is_armed = false;
        self.inspector_state.phase_inverted = false;
        self.inspector_state.input_trim_db = self.master_trim_db;
        self.last_inspector_gain_db = self.inspector_state.gain_db;
        self.last_inspector_pan = self.inspector_state.pan_val;
        self.last_inspector_muted = self.inspector_state.is_muted;
        self.last_inspector_soloed = false;
        self.last_inspector_armed = false;
        self.last_inspector_phase = false;
        self.last_inspector_trim_db = self.master_trim_db;
        if let Some(dev) = self.master_chain_devices.get(chain_idx) {
            self.device_rack_state.selected_node_kind = Some(dev.kind.clone());
            self.inspector_state.selected_node_kind = Some(dev.kind.clone());
            let registry = crate::dsp_node_ui::DspNodeRegistry::new();
            if let Some(desc) = registry.get(&dev.kind) {
                self.inspector_state.node_param_values.clear();
                for schema in &desc.params {
                    let val = match &schema.widget {
                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob { default, .. }
                        | crate::dsp_node_ui::DspWidgetKind::VerticalFader { default, .. } => {
                            *default
                        }
                        _ => 0.5,
                    };
                    self.inspector_state
                        .node_param_values
                        .insert(schema.id.clone(), val);
                }
            }
        }
        true
    }

    /// Select a Master Bus device slot.
    pub fn select_master_node(&mut self, slot_idx: usize) -> bool {
        if slot_idx < self.master_chain_devices.len() {
            self.inspecting_master = true;
            self.selected_master_chain_idx = slot_idx;
            self.device_rack_state.selected_chain_idx = slot_idx;
            self.inspector_state.selected_chain_idx = slot_idx;
            self.device_rack_state.chain_devices = self.master_chain_devices.clone();
            self.inspector_state.chain_devices = self.master_chain_devices.clone();
            self.inspector_state.gain_db = if self.top_bar_state.master_gain < 1e-4 {
                -60.0
            } else {
                (self.top_bar_state.master_gain - 1.0) * 12.0
            };
            self.inspector_state.pan_val = 0.0;
            self.inspector_state.is_muted = self.is_master_muted;
            self.inspector_state.is_soloed = false;
            self.inspector_state.is_armed = false;
            self.inspector_state.phase_inverted = false;
            self.inspector_state.input_trim_db = self.master_trim_db;
            self.last_inspector_gain_db = self.inspector_state.gain_db;
            self.last_inspector_pan = self.inspector_state.pan_val;
            self.last_inspector_muted = self.inspector_state.is_muted;
            self.last_inspector_soloed = false;
            self.last_inspector_armed = false;
            self.last_inspector_phase = false;
            self.last_inspector_trim_db = self.master_trim_db;
            let dev = &self.master_chain_devices[slot_idx];
            self.device_rack_state.device_name = dev.display_name.clone();
            self.inspector_state.target_name = format!("Master — {}", dev.display_name);
            self.device_rack_state.selected_node_kind = Some(dev.kind.clone());
            self.inspector_state.selected_node_kind = Some(dev.kind.clone());
            let registry = crate::dsp_node_ui::DspNodeRegistry::new();
            if let Some(desc) = registry.get(&dev.kind) {
                self.inspector_state.node_param_values.clear();
                for schema in &desc.params {
                    let val = match &schema.widget {
                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob { default, .. }
                        | crate::dsp_node_ui::DspWidgetKind::VerticalFader { default, .. } => {
                            *default
                        }
                        _ => 0.5,
                    };
                    self.inspector_state
                        .node_param_values
                        .insert(schema.id.clone(), val);
                }
            }
            true
        } else {
            false
        }
    }

    /// Open live Bézier parameter automation editor for a specific Master Bus device parameter.
    pub fn open_master_device_automation_editor(
        &mut self,
        slot_idx: usize,
        param_id: &str,
    ) -> bool {
        if slot_idx < self.master_chain_devices.len() {
            self.selected_master_chain_idx = slot_idx;
            let dev = &self.master_chain_devices[slot_idx];
            let lane_key = format!("master_node_{}_{}", slot_idx, param_id);
            let registry = crate::dsp_node_ui::DspNodeRegistry::new();
            let opt_desc = registry.get(&dev.kind);
            let opt_schema = opt_desc.and_then(|desc| {
                desc.params
                    .iter()
                    .find(|p| p.id == param_id)
                    .or_else(|| {
                        desc.params
                            .iter()
                            .find(|p| p.name.to_lowercase().contains(&param_id.to_lowercase()))
                    })
                    .or_else(|| desc.params.first())
            });
            let (min_val, max_val, unit, def_val) = if let Some(schema) = opt_schema {
                match &schema.widget {
                    crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                        min,
                        max,
                        default,
                        unit,
                        ..
                    }
                    | crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                        min,
                        max,
                        default,
                        unit,
                        ..
                    } => (*min, *max, unit.as_str(), *default),
                    _ => (0.0, 1.0, "", 0.5),
                }
            } else {
                (0.0, 1.0, "", 0.5)
            };
            let custom_title = format!(
                "Master Bus — [{}] {}",
                dev.display_name,
                opt_schema.map(|s| s.name.as_str()).unwrap_or(param_id)
            );
            let norm_val = if (max_val - min_val).abs() > 0.0001 {
                ((def_val - min_val) / (max_val - min_val)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            let mut ed = crate::views::bezier_automation_editor::BezierAutomationEditorView::new(
                custom_title,
                unit.to_string(),
                min_val,
                max_val,
                16.0,
            );
            ed.nodes.clear();
            ed.nodes
                .push(crate::views::bezier_automation_editor::AutomationNode::new(
                    "start",
                    0.0,
                    norm_val,
                    crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                ));
            ed.nodes
                .push(crate::views::bezier_automation_editor::AutomationNode::new(
                    "end",
                    16.0,
                    norm_val,
                    crate::views::bezier_automation_editor::AutomationCurveType::Linear,
                ));
            self.requested_modular_automation_param = Some(lane_key);
            self.automation_editor = Some(ed);
            self.show_automation_editor_window = true;
            true
        } else {
            false
        }
    }

    /// Open live Bézier parameter automation editor for Master Bus Trim (-12 dB to +12 dB).
    pub fn open_master_trim_automation_editor(&mut self) -> bool {
        let custom_title = "Master Bus — Gain Trim".to_string();
        let mut ed = crate::views::bezier_automation_editor::BezierAutomationEditorView::new(
            custom_title,
            "dB".to_string(),
            -12.0,
            12.0,
            16.0,
        );
        let norm_val = ((self.master_trim_db - (-12.0)) / (12.0 - (-12.0))).clamp(0.0, 1.0);
        ed.nodes.clear();
        ed.nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "start",
                0.0,
                norm_val,
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        ed.nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "end",
                16.0,
                norm_val,
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        self.requested_modular_automation_param = Some("master_trim".to_string());
        self.automation_editor = Some(ed);
        self.show_automation_editor_window = true;
        true
    }

    /// Open live Bézier parameter automation editor for Master Bus Mono Audition (0.0 = Stereo, 1.0 = Mono).
    pub fn open_master_mono_automation_editor(&mut self) -> bool {
        let custom_title = "Master Bus — Mono Audition".to_string();
        let mut ed = crate::views::bezier_automation_editor::BezierAutomationEditorView::new(
            custom_title,
            "bool".to_string(),
            0.0,
            1.0,
            16.0,
        );
        let norm_val = if self.is_master_mono { 1.0 } else { 0.0 };
        ed.nodes.clear();
        ed.nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "start",
                0.0,
                norm_val,
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        ed.nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "end",
                16.0,
                norm_val,
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        self.requested_modular_automation_param = Some("master_mono".to_string());
        self.automation_editor = Some(ed);
        self.show_automation_editor_window = true;
        true
    }

    /// Open live Bézier parameter automation editor for Master Bus Mute State (0.0 = Active, 1.0 = Muted).
    pub fn open_master_mute_automation_editor(&mut self) -> bool {
        let custom_title = "Master Bus — Mute State".to_string();
        let mut ed = crate::views::bezier_automation_editor::BezierAutomationEditorView::new(
            custom_title,
            "bool".to_string(),
            0.0,
            1.0,
            16.0,
        );
        let norm_val = if self.is_master_muted { 1.0 } else { 0.0 };
        ed.nodes.clear();
        ed.nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "start",
                0.0,
                norm_val,
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        ed.nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "end",
                16.0,
                norm_val,
                crate::views::bezier_automation_editor::AutomationCurveType::Linear,
            ));
        self.requested_modular_automation_param = Some("master_mute".to_string());
        self.automation_editor = Some(ed);
        self.show_automation_editor_window = true;
        true
    }

    /// Check whether a track has its audio phase inverted (polarity flipped).
    pub fn is_track_phase_inverted(&self, track_id: u64) -> bool {
        self.track_phase_inverted
            .get(&track_id)
            .copied()
            .unwrap_or(false)
    }

    /// Toggle audio phase inversion (polarity flip) for a track.
    pub fn toggle_track_phase_invert(&mut self, track_id: u64) -> bool {
        let current = self.is_track_phase_inverted(track_id);
        let next = !current;
        self.track_phase_inverted.insert(track_id, next);
        if let Some(ref bus) = self.live_param_bus {
            let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 204);
            if bus.get(pid).is_some() {
                bus.set(pid, if next { 1.0 } else { 0.0 });
            }
        }
        next
    }

    /// Set audio phase inversion (polarity flip) for a track directly.
    pub fn set_track_phase_inverted(&mut self, track_id: u64, inverted: bool) {
        self.track_phase_inverted.insert(track_id, inverted);
        if let Some(ref bus) = self.live_param_bus {
            let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 204);
            if bus.get(pid).is_some() {
                bus.set(pid, if inverted { 1.0 } else { 0.0 });
            }
        }
    }

    /// Get input trim gain (in dB) for a track.
    pub fn get_track_input_trim(&self, track_id: u64) -> f32 {
        self.track_input_trim_db
            .get(&track_id)
            .copied()
            .unwrap_or(0.0)
    }

    /// Set input trim gain (in dB) for a track (-18.0 dB .. +18.0 dB).
    pub fn set_track_input_trim(&mut self, track_id: u64, trim_db: f32) {
        let clamped = trim_db.clamp(-18.0, 18.0);
        self.track_input_trim_db.insert(track_id, clamped);
        if let Some(ref bus) = self.live_param_bus {
            let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 205);
            if bus.get(pid).is_some() {
                bus.set(pid, clamped);
            }
        }
    }

    /// Set master bus trim gain (in dB) (-12.0 dB .. +12.0 dB).
    pub fn set_master_trim(&mut self, trim_db: f32) {
        self.master_trim_db = trim_db.clamp(-12.0, 12.0);
        if let Some(ref bus) = self.live_param_bus {
            let pid = summoner_core::param_bus::ParamId(9997);
            if bus.get(pid).is_some() {
                bus.set(pid, self.master_trim_db);
            }
        }
    }
}
