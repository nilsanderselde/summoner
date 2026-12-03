use super::*;

impl AwardWinningGuiView {
    /// Step 33.1: Real-time lock-free parameter automation bridge connecting GUI controls,
    /// device rack dials, and automation timelines directly to ParamBus for live streaming.
    pub fn sync_with_param_bus(
        &mut self,
        project: &summoner_project::schema::ProjectConfig,
        param_bus: &summoner_core::param_bus::ParamBus,
        automation_registry: &mut summoner_sequencer::automation::AutomationRegistry,
        automation_timeline: &mut summoner_sequencer::automation_timeline::AutomationTimeline,
        playhead_beat: f64,
        is_recording_automation: bool,
    ) {
        let track_idx = if !project.tracks.is_empty() {
            if self.selected_track_idx < project.tracks.len() {
                self.selected_track_idx
            } else {
                0
            }
        } else {
            self.selected_track_idx
        };
        let track_id = if !project.tracks.is_empty() {
            project.tracks[track_idx].id
        } else {
            self.tracks.get(track_idx).map(|t| t.id).unwrap_or(1)
        };

        // Synchronize Novice Macro knobs with Device Rack dials before dispatch/recording if altered
        if !self.top_bar_state.is_pro_mode
            && ((self.top_bar_state.macro_tone - self.last_applied_macros[0]).abs() > 1e-5
                || (self.top_bar_state.macro_space - self.last_applied_macros[1]).abs() > 1e-5
                || (self.top_bar_state.macro_punch - self.last_applied_macros[2]).abs() > 1e-5
                || (self.top_bar_state.macro_character - self.last_applied_macros[3]).abs() > 1e-5)
        {
            self.last_applied_macros[0] = self.top_bar_state.macro_tone;
            self.last_applied_macros[1] = self.top_bar_state.macro_space;
            self.last_applied_macros[2] = self.top_bar_state.macro_punch;
            self.last_applied_macros[3] = self.top_bar_state.macro_character;
            self.device_rack_state.cutoff = self.top_bar_state.macro_tone;
            self.device_rack_state.decay = self.top_bar_state.macro_space;
            self.device_rack_state.drive = self.top_bar_state.macro_punch;
            self.device_rack_state.mod_amt = self.top_bar_state.macro_character;
        }

        // 1. If playing and NOT recording, evaluate automated curves to drive GUI knobs
        if self.top_bar_state.is_playing && !is_recording_automation {
            let standard_keys = [
                ("cutoff", &mut self.device_rack_state.cutoff),
                ("resonance", &mut self.device_rack_state.resonance),
                ("decay", &mut self.device_rack_state.decay),
                ("env_decay", &mut self.device_rack_state.env_decay),
                ("mod_amt", &mut self.device_rack_state.mod_amt),
                ("drive", &mut self.device_rack_state.drive),
                ("osc_mix", &mut self.device_rack_state.osc_mix),
                ("shape", &mut self.device_rack_state.shape),
                ("volume", &mut self.device_rack_state.volume),
                ("lfo_speed", &mut self.device_rack_state.lfo_speed),
                ("lfo_depth", &mut self.device_rack_state.lfo_depth),
            ];
            for (key, val_ref) in standard_keys {
                let lane_key = format!("track_{}_{}", track_id, key);
                let slot_lane_key = format!(
                    "track_{}_node_{}_{}",
                    track_id, self.device_rack_state.selected_chain_idx, key
                );
                if let Some(val) = automation_timeline
                    .evaluate(&slot_lane_key, playhead_beat)
                    .or_else(|| automation_timeline.evaluate(&lane_key, playhead_beat))
                {
                    *val_ref = val;
                    self.device_rack_state
                        .node_param_values
                        .insert(key.to_string(), val);
                }
            }

            for (k, v) in &mut self.device_rack_state.node_param_values {
                let lane_key = format!("track_{}_{}", track_id, k);
                let slot_lane_key = format!(
                    "track_{}_node_{}_{}",
                    track_id, self.device_rack_state.selected_chain_idx, k
                );
                if let Some(val) = automation_timeline
                    .evaluate(&slot_lane_key, playhead_beat)
                    .or_else(|| automation_timeline.evaluate(&lane_key, playhead_beat))
                {
                    *v = val;
                }
            }

            // Evaluate Top Bar Macros & Master Volume from automation timeline
            let macro_keys = [
                ("macro_tone", &mut self.top_bar_state.macro_tone),
                ("macro_space", &mut self.top_bar_state.macro_space),
                ("macro_punch", &mut self.top_bar_state.macro_punch),
                ("macro_character", &mut self.top_bar_state.macro_character),
            ];
            let mut any_macro_automated = false;
            for (m_key, m_val_ref) in macro_keys {
                let lane_key = format!("track_{}_{}", track_id, m_key);
                if let Some(val) = automation_timeline
                    .evaluate(&lane_key, playhead_beat)
                    .or_else(|| automation_timeline.evaluate(m_key, playhead_beat))
                {
                    *m_val_ref = val;
                    any_macro_automated = true;
                }
            }
            if any_macro_automated {
                self.device_rack_state.cutoff = self.top_bar_state.macro_tone;
                self.device_rack_state.decay = self.top_bar_state.macro_space;
                self.device_rack_state.drive = self.top_bar_state.macro_punch;
                self.last_applied_macros = [
                    self.top_bar_state.macro_tone,
                    self.top_bar_state.macro_space,
                    self.top_bar_state.macro_punch,
                    self.top_bar_state.macro_character,
                ];
            }

            if let Some(val) = automation_timeline.evaluate("master_gain", playhead_beat) {
                self.top_bar_state.master_gain = val;
                if val > 0.0 {
                    self.is_master_muted = false;
                }
            }
            if let Some(val) = automation_timeline.evaluate("master_mono", playhead_beat) {
                self.is_master_mono = val >= 0.5;
            }
            if let Some(val) = automation_timeline.evaluate("master_mute", playhead_beat) {
                self.is_master_muted = val >= 0.5;
            }

            for (t_i, vt) in self.tracks.iter_mut().enumerate() {
                let t_id = vt.id;
                let gain_lane = format!("track_{}_gain", t_id);
                if let Some(val) = automation_timeline.evaluate(&gain_lane, playhead_beat) {
                    vt.gain = val;
                    if t_i == track_idx {
                        self.inspector_state.gain_db = (val - 1.0) * 12.0;
                        self.last_inspector_gain_db = self.inspector_state.gain_db;
                    }
                }
                let pan_lane = format!("track_{}_pan", t_id);
                if let Some(val) = automation_timeline.evaluate(&pan_lane, playhead_beat) {
                    vt.pan = val;
                    if t_i == track_idx {
                        self.inspector_state.pan_val = val;
                        self.last_inspector_pan = val;
                    }
                }
                let mute_lane = format!("track_{}_mute", t_id);
                if let Some(val) = automation_timeline.evaluate(&mute_lane, playhead_beat) {
                    let is_m = val >= 0.5;
                    vt.is_muted = is_m;
                    if t_i == track_idx {
                        self.inspector_state.is_muted = is_m;
                        self.last_inspector_muted = is_m;
                    }
                }
                let solo_lane = format!("track_{}_solo", t_id);
                if let Some(val) = automation_timeline.evaluate(&solo_lane, playhead_beat) {
                    let is_s = val >= 0.5;
                    vt.is_soloed = is_s;
                    if t_i == track_idx {
                        self.inspector_state.is_soloed = is_s;
                        self.last_inspector_soloed = is_s;
                    }
                }
                let phase_lane = format!("track_{}_phase", t_id);
                if let Some(val) = automation_timeline.evaluate(&phase_lane, playhead_beat) {
                    let is_p = val >= 0.5;
                    self.track_phase_inverted.insert(t_id, is_p);
                    if t_i == track_idx {
                        self.inspector_state.phase_inverted = is_p;
                        self.last_inspector_phase = is_p;
                    }
                }
                let trim_lane = format!("track_{}_trim", t_id);
                if let Some(val) = automation_timeline.evaluate(&trim_lane, playhead_beat) {
                    self.track_input_trim_db.insert(t_id, val);
                    if t_i == track_idx {
                        self.inspector_state.input_trim_db = val;
                        self.last_inspector_trim_db = val;
                    }
                }
                let clip_lane = format!("track_{}_clip", t_id);
                if let Some(val) = automation_timeline.evaluate(&clip_lane, playhead_beat) {
                    if val >= 0.0 {
                        vt.active_clip_idx = Some(val.round() as usize);
                    } else {
                        vt.active_clip_idx = None;
                    }
                }
            }
            for mod_node in &mut self.modular_nodes {
                for param in &mut mod_node.params {
                    let auto_key = format!("modular_{}_{}", mod_node.id, param.id);
                    if let Some(val) = automation_timeline.evaluate(&auto_key, playhead_beat) {
                        param.value = val.clamp(param.min, param.max);
                        if self.selected_modular_node_id.as_deref() == Some(&mod_node.id) {
                            self.inspector_state
                                .node_param_values
                                .insert(param.id.clone(), param.value);
                            self.device_rack_state
                                .node_param_values
                                .insert(param.id.clone(), param.value);
                        }
                    }
                }
            }
        }

        // 2. Dispatch all parameters to ParamBus and AutomationRegistry
        let registry = crate::dsp_node_ui::DspNodeRegistry::new();
        let cur_kind = self
            .device_rack_state
            .selected_node_kind
            .as_deref()
            .unwrap_or("AetherSynth");
        let opt_desc = registry.get(cur_kind);

        if let Some(desc) = opt_desc {
            for (p_i, schema) in desc.params.iter().enumerate() {
                let val = self
                    .device_rack_state
                    .node_param_values
                    .get(&schema.id)
                    .copied()
                    .or(match schema.id.as_str() {
                        "cutoff" => Some(self.device_rack_state.cutoff),
                        "resonance" => Some(self.device_rack_state.resonance),
                        "decay" => Some(self.device_rack_state.decay),
                        "env_decay" => Some(self.device_rack_state.env_decay),
                        "mod_amt" => Some(self.device_rack_state.mod_amt),
                        "drive" => Some(self.device_rack_state.drive),
                        "volume" => Some(self.device_rack_state.volume),
                        "osc_mix" => Some(self.device_rack_state.osc_mix),
                        "shape" => Some(self.device_rack_state.shape),
                        "lfo_speed" => Some(self.device_rack_state.lfo_speed),
                        "lfo_depth" => Some(self.device_rack_state.lfo_depth),
                        _ => None,
                    })
                    .unwrap_or(match &schema.widget {
                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob { default, .. }
                        | crate::dsp_node_ui::DspWidgetKind::VerticalFader { default, .. } => {
                            *default
                        }
                        _ => 0.5,
                    });

                let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + p_i as u32);
                if param_bus.get(pid).is_some() {
                    param_bus.set(pid, val);
                }
                let slot_pid = summoner_core::param_bus::ParamId(
                    track_id as u32 * 1000
                        + (self.device_rack_state.selected_chain_idx as u32 * 20)
                        + p_i as u32,
                );
                if param_bus.get(slot_pid).is_some() {
                    param_bus.set(slot_pid, val);
                }

                let auto_key = format!("track_{}_{}", track_id, schema.id);
                let slot_auto_key = format!(
                    "track_{}_node_{}_{}",
                    track_id, self.device_rack_state.selected_chain_idx, schema.id
                );
                if automation_registry.get_param(&auto_key).is_none() {
                    automation_registry.register_param(&auto_key, val);
                }
                automation_registry.set(&auto_key, val);
                if automation_registry.get_param(&slot_auto_key).is_none() {
                    automation_registry.register_param(&slot_auto_key, val);
                }
                automation_registry.set(&slot_auto_key, val);

                if is_recording_automation {
                    let point = summoner_sequencer::automation_timeline::AutomationPoint {
                        beat: playhead_beat,
                        value: val,
                        interp: summoner_sequencer::automation_timeline::Interpolation::Linear,
                    };
                    for key in [&auto_key, &slot_auto_key] {
                        let lane =
                            automation_timeline
                                .lanes
                                .entry(key.clone())
                                .or_insert_with(|| {
                                    summoner_sequencer::automation_timeline::AutomationLane {
                                param_id: key.clone(),
                                curve: summoner_sequencer::automation_timeline::AutomationCurve {
                                    points: Vec::new(),
                                },
                            }
                                });
                        match lane
                            .curve
                            .points
                            .binary_search_by(|p| p.beat.partial_cmp(&playhead_beat).unwrap())
                        {
                            Ok(idx) => lane.curve.points[idx] = point,
                            Err(idx) => lane.curve.points.insert(idx, point),
                        }
                    }
                }
            }
        }

        // Standard dials dispatch
        let standard_dials = [
            ("cutoff", self.device_rack_state.cutoff, 0),
            ("resonance", self.device_rack_state.resonance, 1),
            ("decay", self.device_rack_state.decay, 2),
            ("env_decay", self.device_rack_state.env_decay, 3),
            ("mod_amt", self.device_rack_state.mod_amt, 4),
            ("drive", self.device_rack_state.drive, 5),
            ("volume", self.device_rack_state.volume, 6),
            ("osc_mix", self.device_rack_state.osc_mix, 7),
            ("shape", self.device_rack_state.shape, 8),
            ("lfo_speed", self.device_rack_state.lfo_speed, 9),
            ("lfo_depth", self.device_rack_state.lfo_depth, 10),
        ];
        for (name, val, offset) in standard_dials {
            let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 100 + offset);
            if param_bus.get(pid).is_some() {
                param_bus.set(pid, val);
            }

            let auto_key = format!("track_{}_{}", track_id, name);
            if automation_registry.get_param(&auto_key).is_none() {
                automation_registry.register_param(&auto_key, val);
            }
            automation_registry.set(&auto_key, val);

            if is_recording_automation {
                let point = summoner_sequencer::automation_timeline::AutomationPoint {
                    beat: playhead_beat,
                    value: val,
                    interp: summoner_sequencer::automation_timeline::Interpolation::Linear,
                };
                let lane = automation_timeline
                    .lanes
                    .entry(auto_key.clone())
                    .or_insert_with(|| summoner_sequencer::automation_timeline::AutomationLane {
                        param_id: auto_key.clone(),
                        curve: summoner_sequencer::automation_timeline::AutomationCurve {
                            points: Vec::new(),
                        },
                    });
                match lane
                    .curve
                    .points
                    .binary_search_by(|p| p.beat.partial_cmp(&playhead_beat).unwrap())
                {
                    Ok(idx) => lane.curve.points[idx] = point,
                    Err(idx) => lane.curve.points.insert(idx, point),
                }
            }
        }

        // 3. Novice Top Bar Macros Dispatch & Live Recording
        self.top_bar_state.macro_tone = self.device_rack_state.cutoff;
        self.top_bar_state.macro_space = self.device_rack_state.decay;
        self.top_bar_state.macro_punch = self.device_rack_state.drive;
        self.top_bar_state.macro_character = self.device_rack_state.mod_amt;
        self.last_applied_macros = [
            self.top_bar_state.macro_tone,
            self.top_bar_state.macro_space,
            self.top_bar_state.macro_punch,
            self.top_bar_state.macro_character,
        ];
        let top_macros = [
            ("macro_tone", self.device_rack_state.cutoff, 100),
            ("macro_space", self.device_rack_state.decay, 102),
            ("macro_punch", self.device_rack_state.drive, 105),
            ("macro_character", self.device_rack_state.mod_amt, 104),
        ];
        for (m_name, m_val, offset) in top_macros {
            let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + offset);
            if param_bus.get(pid).is_some() {
                param_bus.set(pid, m_val);
            }
            let auto_key = format!("track_{}_{}", track_id, m_name);
            if automation_registry.get_param(&auto_key).is_none() {
                automation_registry.register_param(&auto_key, m_val);
            }
            automation_registry.set(&auto_key, m_val);

            if is_recording_automation {
                let point = summoner_sequencer::automation_timeline::AutomationPoint {
                    beat: playhead_beat,
                    value: m_val,
                    interp: summoner_sequencer::automation_timeline::Interpolation::Linear,
                };
                let global_key = m_name.to_string();
                for lane_name in [&auto_key, &global_key] {
                    let lane = automation_timeline
                        .lanes
                        .entry(lane_name.clone())
                        .or_insert_with(|| {
                            summoner_sequencer::automation_timeline::AutomationLane {
                                param_id: lane_name.clone(),
                                curve: summoner_sequencer::automation_timeline::AutomationCurve {
                                    points: Vec::new(),
                                },
                            }
                        });
                    match lane
                        .curve
                        .points
                        .binary_search_by(|p| p.beat.partial_cmp(&playhead_beat).unwrap())
                    {
                        Ok(idx) => lane.curve.points[idx] = point,
                        Err(idx) => lane.curve.points.insert(idx, point),
                    }
                }
            }
        }

        // 4. Master Gain, Mono & Trim Dispatch & Live Recording
        let m_pid = summoner_core::param_bus::ParamId(9999);
        if param_bus.get(m_pid).is_some() {
            param_bus.set(m_pid, self.top_bar_state.master_gain);
        }
        let mono_pid = summoner_core::param_bus::ParamId(9998);
        if param_bus.get(mono_pid).is_some() {
            param_bus.set(mono_pid, if self.is_master_mono { 1.0 } else { 0.0 });
        }
        let m_trim_pid = summoner_core::param_bus::ParamId(9997);
        if param_bus.get(m_trim_pid).is_some() {
            param_bus.set(m_trim_pid, self.master_trim_db);
        }
        let mute_pid = summoner_core::param_bus::ParamId(9995);
        if param_bus.get(mute_pid).is_some() {
            param_bus.set(mute_pid, if self.is_master_muted { 1.0 } else { 0.0 });
        }
        let master_auto_key = "master_gain".to_string();
        if automation_registry.get_param(&master_auto_key).is_none() {
            automation_registry.register_param(&master_auto_key, self.top_bar_state.master_gain);
        }
        automation_registry.set(&master_auto_key, self.top_bar_state.master_gain);

        let master_mono_key = "master_mono".to_string();
        let mono_val = if self.is_master_mono { 1.0 } else { 0.0 };
        if automation_registry.get_param(&master_mono_key).is_none() {
            automation_registry.register_param(&master_mono_key, mono_val);
        }
        automation_registry.set(&master_mono_key, mono_val);

        let master_mute_key = "master_mute".to_string();
        let mute_val = if self.is_master_muted { 1.0 } else { 0.0 };
        if automation_registry.get_param(&master_mute_key).is_none() {
            automation_registry.register_param(&master_mute_key, mute_val);
        }
        automation_registry.set(&master_mute_key, mute_val);

        let master_trim_key = "master_trim".to_string();
        if automation_registry.get_param(&master_trim_key).is_none() {
            automation_registry.register_param(&master_trim_key, self.master_trim_db);
        }
        automation_registry.set(&master_trim_key, self.master_trim_db);
        if let Some(trim_val) = automation_timeline.evaluate(&master_trim_key, playhead_beat) {
            if param_bus.get(m_trim_pid).is_some() {
                param_bus.set(m_trim_pid, trim_val);
            }
            self.master_trim_db = trim_val;
        }

        if is_recording_automation {
            for (key, val, interp) in [
                (
                    &master_auto_key,
                    self.top_bar_state.master_gain,
                    summoner_sequencer::automation_timeline::Interpolation::Linear,
                ),
                (
                    &master_mono_key,
                    mono_val,
                    summoner_sequencer::automation_timeline::Interpolation::Step,
                ),
                (
                    &master_mute_key,
                    mute_val,
                    summoner_sequencer::automation_timeline::Interpolation::Step,
                ),
                (
                    &master_trim_key,
                    self.master_trim_db,
                    summoner_sequencer::automation_timeline::Interpolation::Linear,
                ),
            ] {
                let point = summoner_sequencer::automation_timeline::AutomationPoint {
                    beat: playhead_beat,
                    value: val,
                    interp,
                };
                let lane = automation_timeline
                    .lanes
                    .entry(key.clone())
                    .or_insert_with(|| summoner_sequencer::automation_timeline::AutomationLane {
                        param_id: key.clone(),
                        curve: summoner_sequencer::automation_timeline::AutomationCurve {
                            points: Vec::new(),
                        },
                    });
                match lane
                    .curve
                    .points
                    .binary_search_by(|p| p.beat.partial_cmp(&playhead_beat).unwrap())
                {
                    Ok(idx) => lane.curve.points[idx] = point,
                    Err(idx) => lane.curve.points.insert(idx, point),
                }
            }
        }

        // 5. Track Gain, Pan, Mute, Solo, Phase, Trim Dispatch & Live Recording across All Tracks
        for (t_i, tr) in self.tracks.iter().enumerate() {
            let t_id = tr.id;
            let t_gain = tr.gain;
            let t_pan = tr.pan;
            let t_muted = tr.is_muted;
            let t_soloed = tr.is_soloed;
            let m_val = if t_muted { 1.0 } else { 0.0 };
            let s_val = if t_soloed { 1.0 } else { 0.0 };
            let phase_inverted = self
                .track_phase_inverted
                .get(&t_id)
                .copied()
                .unwrap_or(false);
            let input_trim = self.track_input_trim_db.get(&t_id).copied().unwrap_or(0.0);

            let g_pid = summoner_core::param_bus::ParamId(t_id as u32 * 1000 + 200);
            if param_bus.get(g_pid).is_some() {
                param_bus.set(g_pid, t_gain);
            }
            let p_pid = summoner_core::param_bus::ParamId(t_id as u32 * 1000 + 201);
            if param_bus.get(p_pid).is_some() {
                param_bus.set(p_pid, t_pan);
            }
            let mute_pid = summoner_core::param_bus::ParamId(t_id as u32 * 1000 + 202);
            if param_bus.get(mute_pid).is_some() {
                param_bus.set(mute_pid, m_val);
            }
            let solo_pid = summoner_core::param_bus::ParamId(t_id as u32 * 1000 + 203);
            if param_bus.get(solo_pid).is_some() {
                param_bus.set(solo_pid, s_val);
            }
            let phase_pid = summoner_core::param_bus::ParamId(t_id as u32 * 1000 + 204);
            if param_bus.get(phase_pid).is_some() {
                param_bus.set(phase_pid, if phase_inverted { 1.0 } else { 0.0 });
            }
            let trim_pid = summoner_core::param_bus::ParamId(t_id as u32 * 1000 + 205);
            if param_bus.get(trim_pid).is_some() {
                param_bus.set(trim_pid, input_trim);
            }

            let gain_auto_key = format!("track_{}_gain", t_id);
            if automation_registry.get_param(&gain_auto_key).is_none() {
                automation_registry.register_param(&gain_auto_key, t_gain);
            }
            automation_registry.set(&gain_auto_key, t_gain);

            let pan_auto_key = format!("track_{}_pan", t_id);
            if automation_registry.get_param(&pan_auto_key).is_none() {
                automation_registry.register_param(&pan_auto_key, t_pan);
            }
            automation_registry.set(&pan_auto_key, t_pan);

            let mute_auto_key = format!("track_{}_mute", t_id);
            if automation_registry.get_param(&mute_auto_key).is_none() {
                automation_registry.register_param(&mute_auto_key, m_val);
            }
            automation_registry.set(&mute_auto_key, m_val);

            let solo_auto_key = format!("track_{}_solo", t_id);
            if automation_registry.get_param(&solo_auto_key).is_none() {
                automation_registry.register_param(&solo_auto_key, s_val);
            }
            automation_registry.set(&solo_auto_key, s_val);

            let phase_auto_key = format!("track_{}_phase", t_id);
            let phase_val = if phase_inverted { 1.0 } else { 0.0 };
            if automation_registry.get_param(&phase_auto_key).is_none() {
                automation_registry.register_param(&phase_auto_key, phase_val);
            }
            automation_registry.set(&phase_auto_key, phase_val);

            let trim_auto_key = format!("track_{}_trim", t_id);
            if automation_registry.get_param(&trim_auto_key).is_none() {
                automation_registry.register_param(&trim_auto_key, input_trim);
            }
            automation_registry.set(&trim_auto_key, input_trim);

            if is_recording_automation && t_i == track_idx {
                for (key, val, interp) in [
                    (
                        &gain_auto_key,
                        t_gain,
                        summoner_sequencer::automation_timeline::Interpolation::Linear,
                    ),
                    (
                        &pan_auto_key,
                        t_pan,
                        summoner_sequencer::automation_timeline::Interpolation::Linear,
                    ),
                    (
                        &mute_auto_key,
                        m_val,
                        summoner_sequencer::automation_timeline::Interpolation::Step,
                    ),
                    (
                        &solo_auto_key,
                        s_val,
                        summoner_sequencer::automation_timeline::Interpolation::Step,
                    ),
                    (
                        &phase_auto_key,
                        phase_val,
                        summoner_sequencer::automation_timeline::Interpolation::Step,
                    ),
                    (
                        &trim_auto_key,
                        input_trim,
                        summoner_sequencer::automation_timeline::Interpolation::Linear,
                    ),
                ] {
                    let point = summoner_sequencer::automation_timeline::AutomationPoint {
                        beat: playhead_beat,
                        value: val,
                        interp,
                    };
                    let lane = automation_timeline
                        .lanes
                        .entry(key.clone())
                        .or_insert_with(|| {
                            summoner_sequencer::automation_timeline::AutomationLane {
                                param_id: key.clone(),
                                curve: summoner_sequencer::automation_timeline::AutomationCurve {
                                    points: Vec::new(),
                                },
                            }
                        });
                    match lane
                        .curve
                        .points
                        .binary_search_by(|p| p.beat.partial_cmp(&playhead_beat).unwrap())
                    {
                        Ok(idx) => lane.curve.points[idx] = point,
                        Err(idx) => lane.curve.points.insert(idx, point),
                    }
                }
            }
        }

        // 6. Master Bus Multi-Node DSP Device Chain Live Evaluation & ParamBus Dispatch (Milestone 33)
        for (m_slot, dev) in self.master_chain_devices.iter().enumerate() {
            let registry = crate::dsp_node_ui::DspNodeRegistry::new();
            if let Some(desc) = registry.get(&dev.kind) {
                for (p_i, schema) in desc.params.iter().enumerate() {
                    let m_lane_key = format!("master_node_{}_{}", m_slot, schema.id);
                    let pid =
                        summoner_core::param_bus::ParamId(9000 + m_slot as u32 * 20 + p_i as u32);
                    let val_opt = automation_timeline
                        .evaluate(&m_lane_key, playhead_beat)
                        .or_else(|| {
                            if p_i == 0 {
                                automation_timeline
                                    .evaluate(
                                        &format!("master_node_{}_cutoff", m_slot),
                                        playhead_beat,
                                    )
                                    .or_else(|| {
                                        automation_timeline.evaluate(
                                            &format!("master_node_{}_threshold", m_slot),
                                            playhead_beat,
                                        )
                                    })
                            } else {
                                None
                            }
                        });
                    if let Some(val) = val_opt {
                        if param_bus.get(pid).is_some() {
                            param_bus.set(pid, val);
                        }
                    }
                    if is_recording_automation {
                        let active_val = param_bus.get(pid).unwrap_or(0.5);
                        let point = summoner_sequencer::automation_timeline::AutomationPoint {
                            beat: playhead_beat,
                            value: active_val,
                            interp: summoner_sequencer::automation_timeline::Interpolation::Linear,
                        };
                        let lane = automation_timeline
                            .lanes
                            .entry(m_lane_key.clone())
                            .or_insert_with(|| {
                                summoner_sequencer::automation_timeline::AutomationLane {
                                    param_id: m_lane_key.clone(),
                                    curve:
                                        summoner_sequencer::automation_timeline::AutomationCurve {
                                            points: Vec::new(),
                                        },
                                }
                            });
                        match lane
                            .curve
                            .points
                            .binary_search_by(|p| p.beat.partial_cmp(&playhead_beat).unwrap())
                        {
                            Ok(idx) => lane.curve.points[idx] = point,
                            Err(idx) => lane.curve.points.insert(idx, point),
                        }
                    }
                }
            }
        }

        // 7. Stage Live Scene & Track Clip Cue Dispatch to ParamBus (Milestone 33)
        let panic_pid = summoner_core::param_bus::ParamId(9996);
        let panic_val = if self.panic_triggered { 1.0 } else { 0.0 };
        if param_bus.get(panic_pid).is_some() {
            param_bus.set(panic_pid, panic_val);
        }

        let scene_pid = summoner_core::param_bus::ParamId(9994);
        let scene_val = self.active_scene_idx.map(|s| s as f32).unwrap_or(-1.0);
        if param_bus.get(scene_pid).is_some() {
            param_bus.set(scene_pid, scene_val);
        }
        let legacy_scene_pid = summoner_core::param_bus::ParamId(9997);
        if self.active_scene_idx.is_some() && param_bus.get(legacy_scene_pid).is_some() {
            param_bus.set(legacy_scene_pid, scene_val);
        }

        for tr in &self.tracks {
            let clip_pid = summoner_core::param_bus::ParamId(tr.id as u32 * 1000 + 206);
            let clip_val = tr.active_clip_idx.map(|c| c as f32).unwrap_or(-1.0);
            if param_bus.get(clip_pid).is_some() {
                param_bus.set(clip_pid, clip_val);
            }
            let legacy_clip_pid = summoner_core::param_bus::ParamId(tr.id as u32 * 1000 + 204);
            if !self.track_phase_inverted.contains_key(&tr.id)
                && param_bus.get(legacy_clip_pid).is_some()
            {
                param_bus.set(legacy_clip_pid, clip_val);
            }
        }

        // 7. Modular Node Bypass Dispatch & Live Recording
        for (m_idx, mod_node) in self.modular_nodes.iter().enumerate() {
            let byp_pid =
                summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 600 + m_idx as u32);
            let byp_val = if mod_node.bypassed { 1.0 } else { 0.0 };
            if param_bus.get(byp_pid).is_some() {
                param_bus.set(byp_pid, byp_val);
            }
            let byp_auto_key = format!("modular_{}_bypassed", mod_node.id);
            if automation_registry.get_param(&byp_auto_key).is_none() {
                automation_registry.register_param(&byp_auto_key, byp_val);
            }
            automation_registry.set(&byp_auto_key, byp_val);

            if is_recording_automation {
                let point = summoner_sequencer::automation_timeline::AutomationPoint {
                    beat: playhead_beat,
                    value: byp_val,
                    interp: summoner_sequencer::automation_timeline::Interpolation::Step,
                };
                let lane = automation_timeline
                    .lanes
                    .entry(byp_auto_key.clone())
                    .or_insert_with(|| summoner_sequencer::automation_timeline::AutomationLane {
                        param_id: byp_auto_key.clone(),
                        curve: summoner_sequencer::automation_timeline::AutomationCurve {
                            points: Vec::new(),
                        },
                    });
                match lane
                    .curve
                    .points
                    .binary_search_by(|p| p.beat.partial_cmp(&playhead_beat).unwrap())
                {
                    Ok(idx) => lane.curve.points[idx] = point,
                    Err(idx) => lane.curve.points.insert(idx, point),
                }
            }
        }

        // 7a-2. Sync active Bézier automation editor curve into automation timeline (M33)
        if let Some(ref lane_key) = self.requested_modular_automation_param {
            if let Some(ref editor) = self.automation_editor {
                let lane = automation_timeline
                    .lanes
                    .entry(lane_key.clone())
                    .or_insert_with(|| summoner_sequencer::automation_timeline::AutomationLane {
                        param_id: lane_key.clone(),
                        curve: summoner_sequencer::automation_timeline::AutomationCurve {
                            points: Vec::new(),
                        },
                    });
                lane.curve.points.clear();
                for node in &editor.nodes {
                    let val =
                        editor.min_display + node.value * (editor.max_display - editor.min_display);
                    let interp = match node.curve {
                        crate::views::bezier_automation_editor::AutomationCurveType::Hold => {
                            summoner_sequencer::automation_timeline::Interpolation::Step
                        }
                        _ => summoner_sequencer::automation_timeline::Interpolation::Linear,
                    };
                    lane.curve.points.push(
                        summoner_sequencer::automation_timeline::AutomationPoint {
                            beat: node.time_beats,
                            value: val,
                            interp,
                        },
                    );
                }
            }
        }

        // Keep selected modular node parameters synchronized with Inspector & Device Rack
        self.sync_selected_modular_node_params();

        // 7b. All Modular Nodes Faceplate Parameters Dispatch & Live Recording (M33)
        for (n_idx, mod_node) in self.modular_nodes.iter_mut().enumerate() {
            for (p_idx, param) in mod_node.params.iter_mut().enumerate() {
                let auto_key = format!("modular_{}_{}", mod_node.id, param.id);
                if !is_recording_automation {
                    if let Some(val) = automation_timeline.evaluate(&auto_key, playhead_beat) {
                        param.value = val.clamp(param.min, param.max);
                    }
                }
                let pid = summoner_core::param_bus::ParamId(
                    track_id as u32 * 1000 + 500 + (n_idx as u32 * 16) + p_idx as u32,
                );
                if param_bus.get(pid).is_some() {
                    param_bus.set(pid, param.value);
                }
                if automation_registry.get_param(&auto_key).is_none() {
                    automation_registry.register_param(&auto_key, param.value);
                }
                automation_registry.set(&auto_key, param.value);

                if is_recording_automation {
                    let point = summoner_sequencer::automation_timeline::AutomationPoint {
                        beat: playhead_beat,
                        value: param.value,
                        interp: summoner_sequencer::automation_timeline::Interpolation::Linear,
                    };
                    let lane = automation_timeline
                        .lanes
                        .entry(auto_key.clone())
                        .or_insert_with(|| {
                            summoner_sequencer::automation_timeline::AutomationLane {
                                param_id: auto_key.clone(),
                                curve: summoner_sequencer::automation_timeline::AutomationCurve {
                                    points: Vec::new(),
                                },
                            }
                        });
                    match lane
                        .curve
                        .points
                        .binary_search_by(|p| p.beat.partial_cmp(&playhead_beat).unwrap())
                    {
                        Ok(idx) => lane.curve.points[idx] = point,
                        Err(idx) => lane.curve.points.insert(idx, point),
                    }
                }
            }
        }

        if let Some(ref mod_node_id) = self.selected_modular_node_id {
            let is_external = self.modular_nodes.iter().all(|n| &n.id != mod_node_id);
            let mut sorted_params: Vec<_> = self.inspector_state.node_param_values.iter().collect();
            sorted_params.sort_by_key(|(k, _)| (*k).clone());
            for (p_idx, (k, &v)) in sorted_params.into_iter().enumerate() {
                let auto_key = format!("modular_{}_{}", mod_node_id, k);
                if automation_registry.get_param(&auto_key).is_none() {
                    automation_registry.register_param(&auto_key, v);
                }
                automation_registry.set(&auto_key, v);
                if is_external {
                    let pid = summoner_core::param_bus::ParamId(
                        track_id as u32 * 1000 + 500 + p_idx as u32,
                    );
                    if param_bus.get(pid).is_some() {
                        param_bus.set(pid, v);
                    }
                }
            }
        }

        // 7c. Modular Patch Cord Intensity Dispatch & Live Recording (M33)
        for (c_idx, cord) in self.patch_cords.iter_mut().enumerate() {
            let cord_auto_key = format!(
                "modular_cord_{}_{}_{}_{}_intensity",
                cord.from_node_id, cord.from_port_id, cord.to_node_id, cord.to_port_id
            );
            if !is_recording_automation {
                if let Some(val) = automation_timeline.evaluate(&cord_auto_key, playhead_beat) {
                    cord.intensity = val.clamp(-1.0, 1.0);
                }
            }
            let cord_pid =
                summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 700 + c_idx as u32);
            if param_bus.get(cord_pid).is_some() {
                param_bus.set(cord_pid, cord.intensity);
            }
            if automation_registry.get_param(&cord_auto_key).is_none() {
                automation_registry.register_param(&cord_auto_key, cord.intensity);
            }
            automation_registry.set(&cord_auto_key, cord.intensity);

            if is_recording_automation {
                let point = summoner_sequencer::automation_timeline::AutomationPoint {
                    beat: playhead_beat,
                    value: cord.intensity,
                    interp: summoner_sequencer::automation_timeline::Interpolation::Linear,
                };
                let lane = automation_timeline
                    .lanes
                    .entry(cord_auto_key.clone())
                    .or_insert_with(|| summoner_sequencer::automation_timeline::AutomationLane {
                        param_id: cord_auto_key.clone(),
                        curve: summoner_sequencer::automation_timeline::AutomationCurve {
                            points: Vec::new(),
                        },
                    });
                match lane
                    .curve
                    .points
                    .binary_search_by(|p| p.beat.partial_cmp(&playhead_beat).unwrap())
                {
                    Ok(idx) => lane.curve.points[idx] = point,
                    Err(idx) => lane.curve.points.insert(idx, point),
                }
            }
        }

        // 8. Piano Roll Note Audition Live Dispatch (M33)
        let pitch_pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 300);
        if param_bus.get(pitch_pid).is_some() {
            let pitch = if self.is_piano_roll_audition_enabled {
                self.last_auditioned_pitch_hz
            } else {
                0.0
            };
            param_bus.set(pitch_pid, pitch);
        }
        let gate_pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 301);
        if param_bus.get(gate_pid).is_some() {
            let gate = if self.is_piano_roll_audition_enabled {
                self.last_auditioned_gate
            } else {
                0.0
            };
            param_bus.set(gate_pid, gate);
        }
        let vel_pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 302);
        if param_bus.get(vel_pid).is_some() {
            let vel = self
                .selected_note_id
                .and_then(|sid| self.piano_roll_notes.iter().find(|n| n.id == sid))
                .map(|n| n.velocity)
                .unwrap_or(0.85);
            param_bus.set(vel_pid, vel);
        }
    }

    /// Load sequence steps from a ProjectConfig track into the interactive piano roll.
    pub fn load_piano_roll_from_track(&mut self, track: &summoner_project::schema::TrackConfig) {
        let seq_opt = track.sequence.as_ref().or_else(|| track.clips.first());
        if let Some(seq) = seq_opt {
            if !seq.steps.is_empty() {
                let step_div = if seq.step_division > 0.0 {
                    seq.step_division as f32
                } else {
                    0.25
                };
                self.piano_roll_notes = seq
                    .steps
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.active && !s.muted)
                    .map(|(i, s)| {
                        let pitch_idx = (72.0 - s.note).clamp(0.0, 12.0).round() as usize;
                        let start_beat = seq.start_beat as f32 + (i as f32) * step_div;
                        let length_beats = (s.gate * step_div).max(0.25);
                        PianoRollNote {
                            id: i + 1,
                            pitch_idx,
                            start_beat,
                            length_beats,
                            velocity: s.velocity,
                        }
                    })
                    .collect();
                self.selected_note_id = self.piano_roll_notes.first().map(|n| n.id);
                self.next_note_id = self
                    .piano_roll_notes
                    .iter()
                    .map(|n| n.id)
                    .max()
                    .unwrap_or(0)
                    + 1;
                return;
            }
        }
        self.piano_roll_notes.clear();
        self.selected_note_id = None;
    }
}
