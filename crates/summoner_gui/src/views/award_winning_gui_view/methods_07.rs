use super::*;

impl AwardWinningGuiView {
    /// Convert the Master Bus linear DSP device chain into modular canvas nodes
    /// positioned horizontally and connected sequentially with audio patch cords,
    /// terminating into a dedicated Master Output DAC node.
    pub fn sync_master_chain_to_modular(&mut self) -> usize {
        if self.master_chain_devices.is_empty() {
            self.master_chain_devices.push(
                crate::views::modern_device_rack::RackChainDeviceVisual {
                    kind: "ParametricEqNode".to_string(),
                    display_name: "Master EQ".to_string(),
                    is_bypassed: false,
                },
            );
            self.master_chain_devices.push(
                crate::views::modern_device_rack::RackChainDeviceVisual {
                    kind: "TruePeakLimiter".to_string(),
                    display_name: "Limiter".to_string(),
                    is_bypassed: false,
                },
            );
        }

        self.modular_nodes.clear();
        self.patch_cords.clear();
        let registry = crate::dsp_node_ui::DspNodeRegistry::new();

        for (idx, dev) in self.master_chain_devices.iter().enumerate() {
            let node_id = format!("master_node_{}", idx);
            let opt_desc = registry.get(&dev.kind);
            let cat = opt_desc
                .map(|d| d.category)
                .unwrap_or(crate::dsp_node_ui::DspNodeCategory::DynamicsMaster);
            let disp = opt_desc
                .map(|d| d.display_name.clone())
                .unwrap_or_else(|| dev.display_name.clone());

            let ports = vec![
                ModularPort {
                    id: "in".into(),
                    name: "In".into(),
                    kind: ModularPortKind::AudioIn,
                    rel_pos: (14.0, 48.0),
                },
                ModularPort {
                    id: "cv".into(),
                    name: "CV".into(),
                    kind: ModularPortKind::ModulationIn,
                    rel_pos: (14.0, 78.0),
                },
                ModularPort {
                    id: "out".into(),
                    name: "Out".into(),
                    kind: ModularPortKind::AudioOut,
                    rel_pos: (126.0, 48.0),
                },
            ];

            let mut params = Vec::new();
            if let Some(desc) = opt_desc {
                for (p_idx, schema) in desc.params.iter().take(3).enumerate() {
                    let (min, max, def, unit) = match &schema.widget {
                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                            min,
                            max,
                            default,
                            unit,
                            ..
                        } => (*min, *max, *default, unit.clone()),
                        crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                            min,
                            max,
                            default,
                            unit,
                            ..
                        } => (*min, *max, *default, unit.clone()),
                        _ => (0.0, 1.0, 0.5, String::new()),
                    };
                    params.push(ModularNodeParam {
                        id: schema.id.clone(),
                        name: schema.name.clone(),
                        value: def,
                        min,
                        max,
                        default_value: def,
                        step: Some((max - min) * 0.01),
                        unit,
                        rel_pos: (44.0 + p_idx as f32 * 38.0, 48.0),
                    });
                }
            }

            let node_w = (params.len() as f32 * 40.0 + 70.0).max(135.0);
            self.modular_nodes.push(ModularNodeInstance {
                id: node_id,
                kind_id: dev.kind.clone(),
                display_name: format!("Master — {}", disp),
                category: cat,
                pos: (24.0 + idx as f32 * (node_w + 30.0), 30.0),
                size: (node_w, 105.0),
                ports,
                params,
                graph_node_idx: None,
                bypassed: dev.is_bypassed,
            });
        }

        // Add Master Out DAC sink node
        let dac_x = 24.0 + self.master_chain_devices.len() as f32 * 170.0;
        self.modular_nodes.push(ModularNodeInstance {
            id: "master_out_dac".into(),
            kind_id: "OutputDAC".into(),
            display_name: "Master Out DAC".into(),
            category: crate::dsp_node_ui::DspNodeCategory::Utility,
            pos: (dac_x, 30.0),
            size: (120.0, 105.0),
            ports: vec![ModularPort {
                id: "in".into(),
                name: "L/R In".into(),
                kind: ModularPortKind::AudioIn,
                rel_pos: (14.0, 48.0),
            }],
            params: vec![],
            graph_node_idx: None,
            bypassed: false,
        });

        // Patch cords sequentially connecting master devices
        for idx in 0..self.master_chain_devices.len().saturating_sub(1) {
            let from_id = format!("master_node_{}", idx);
            let to_id = format!("master_node_{}", idx + 1);
            self.patch_cords.push(ModularPatchCord {
                from_node_id: from_id,
                from_port_id: "out".into(),
                to_node_id: to_id,
                to_port_id: "in".into(),
                intensity: 1.0,
                is_audio: true,
            });
        }
        // Patch cord from last master device to Master Out DAC
        if !self.master_chain_devices.is_empty() {
            let last_from = format!("master_node_{}", self.master_chain_devices.len() - 1);
            self.patch_cords.push(ModularPatchCord {
                from_node_id: last_from,
                from_port_id: "out".into(),
                to_node_id: "master_out_dac".into(),
                to_port_id: "in".into(),
                intensity: 1.0,
                is_audio: true,
            });
        }

        if !self.modular_nodes.is_empty() {
            self.selected_modular_node_id = Some(self.modular_nodes[0].id.clone());
        }

        self.modular_nodes.len()
    }

    /// Convert the active track's linear DSP device chain into modular canvas nodes
    /// positioned horizontally and connected sequentially with audio patch cords.
    pub fn sync_track_chain_to_modular(&mut self) -> usize {
        self.device_rack_state.ensure_chain();
        let chain = self.device_rack_state.chain_devices.clone();
        if chain.is_empty() {
            return 0;
        }

        self.modular_nodes.clear();
        self.patch_cords.clear();
        let registry = crate::dsp_node_ui::DspNodeRegistry::new();

        for (idx, dev) in chain.iter().enumerate() {
            let node_id = format!("node_{}", idx);
            let opt_desc = registry.get(&dev.kind);
            let cat = opt_desc
                .map(|d| d.category)
                .unwrap_or(crate::dsp_node_ui::DspNodeCategory::Utility);
            let disp = format!("{}. {}", idx + 1, dev.kind);

            let mut ports = Vec::new();
            if idx > 0 || cat != crate::dsp_node_ui::DspNodeCategory::Oscillator {
                ports.push(ModularPort {
                    id: "in".into(),
                    name: "In".into(),
                    kind: ModularPortKind::AudioIn,
                    rel_pos: (14.0, 48.0),
                });
            }
            ports.push(ModularPort {
                id: "cv".into(),
                name: "CV".into(),
                kind: ModularPortKind::ModulationIn,
                rel_pos: (14.0, 78.0),
            });
            ports.push(ModularPort {
                id: "out".into(),
                name: "Out".into(),
                kind: ModularPortKind::AudioOut,
                rel_pos: (126.0, 48.0),
            });

            let mut params = Vec::new();
            if let Some(desc) = opt_desc {
                for (p_idx, schema) in desc.params.iter().take(3).enumerate() {
                    let (min, max, def, unit) = match &schema.widget {
                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                            min,
                            max,
                            default,
                            unit,
                            ..
                        } => (*min, *max, *default, unit.clone()),
                        crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                            min,
                            max,
                            default,
                            unit,
                            ..
                        } => (*min, *max, *default, unit.clone()),
                        _ => (0.0, 1.0, 0.5, String::new()),
                    };
                    params.push(ModularNodeParam {
                        id: schema.id.clone(),
                        name: schema.name.clone(),
                        value: def,
                        min,
                        max,
                        default_value: def,
                        step: Some((max - min) * 0.01),
                        unit,
                        rel_pos: (44.0 + p_idx as f32 * 38.0, 48.0),
                    });
                }
            }

            let node_w = (params.len() as f32 * 40.0 + 70.0).max(135.0);
            self.modular_nodes.push(ModularNodeInstance {
                id: node_id,
                kind_id: dev.kind.clone(),
                display_name: disp,
                category: cat,
                pos: (24.0 + idx as f32 * (node_w + 30.0), 30.0),
                size: (node_w, 105.0),
                ports,
                params,
                graph_node_idx: None,
                bypassed: dev.is_bypassed,
            });
        }

        for idx in 0..self.modular_nodes.len().saturating_sub(1) {
            let from_id = format!("node_{}", idx);
            let to_id = format!("node_{}", idx + 1);
            self.patch_cords.push(ModularPatchCord {
                from_node_id: from_id,
                from_port_id: "out".into(),
                to_node_id: to_id,
                to_port_id: "in".into(),
                intensity: 1.0,
                is_audio: true,
            });
        }

        if !self.modular_nodes.is_empty() {
            self.selected_modular_node_id = Some(self.modular_nodes[0].id.clone());
        }

        self.modular_nodes.len()
    }

    /// Loads a factory preset into the device rack, inspector, macros, and active track.
    /// If param_bus is provided, parameters are dispatched to the real-time audio thread without allocations.
    pub fn apply_factory_preset(
        &mut self,
        preset_name_or_id: &str,
        param_bus: Option<&summoner_core::param_bus::ParamBus>,
    ) -> bool {
        if let Some(preset) = crate::factory_presets::find_preset(preset_name_or_id) {
            self.top_bar_state.selected_preset = preset.name.to_string();
            self.last_applied_preset = preset.name.to_string();

            self.top_bar_state.macro_tone = preset.macro_tone;
            self.top_bar_state.macro_space = preset.macro_space;
            self.top_bar_state.macro_punch = preset.macro_punch;
            self.top_bar_state.macro_character = preset.macro_character;
            self.last_applied_macros = [
                preset.macro_tone,
                preset.macro_space,
                preset.macro_punch,
                preset.macro_character,
            ];

            self.device_rack_state.selected_node_kind = Some(preset.target_node_kind.to_string());
            self.device_rack_state.device_name = preset.name.to_string();
            self.device_rack_state.cutoff = preset.macro_tone;
            self.device_rack_state.decay = preset.macro_space;
            self.device_rack_state.drive = preset.macro_punch;
            self.device_rack_state.mod_amt = preset.macro_character;
            self.device_rack_state.node_param_values.clear();
            for &(p_name, p_val) in preset.params {
                self.device_rack_state
                    .node_param_values
                    .insert(p_name.to_string(), p_val);
            }

            self.inspector_state.selected_node_kind = Some(preset.target_node_kind.to_string());
            self.inspector_state.target_name = preset.name.to_string();
            self.inspector_state.node_param_values.clear();
            for &(p_name, p_val) in preset.params {
                self.inspector_state
                    .node_param_values
                    .insert(p_name.to_string(), p_val);
            }

            if let Some(edo) = preset.tuning_edo {
                self.inspector_state.scale_name = format!("{}-EDO Microtonal", edo);
                self.top_bar_state.key_signature = format!("{}-EDO", edo);
            }

            if let Some(track) = self.tracks.get_mut(self.selected_track_idx) {
                track.name = preset.name.to_string();
            }

            if let Some(bus) = param_bus {
                let track_id = (self.selected_track_idx + 1) as u32;
                Self::dispatch_preset_to_param_bus(bus, track_id, preset);
                bus.set(
                    summoner_core::param_bus::ParamId(track_id * 1000 + 106),
                    self.device_rack_state.volume,
                );
            }
            true
        } else {
            self.top_bar_state.selected_preset = preset_name_or_id.to_string();
            self.last_applied_preset = preset_name_or_id.to_string();

            let registry = crate::dsp_node_ui::DspNodeRegistry::new();
            if let Some(desc) = registry.get(preset_name_or_id) {
                self.device_rack_state.selected_node_kind = Some(desc.kind_id.clone());
                self.device_rack_state.device_name = desc.display_name.clone();
                self.inspector_state.selected_node_kind = Some(desc.kind_id.clone());
                self.inspector_state.target_name = desc.display_name.clone();
                true
            } else {
                false
            }
        }
    }

    /// Dispatches a factory preset's macro parameters and node parameters to ParamBus
    /// without any dynamic heap allocations, safe for real-time threads.
    #[inline]
    pub fn dispatch_preset_to_param_bus(
        bus: &summoner_core::param_bus::ParamBus,
        track_id: u32,
        preset: &crate::factory_presets::FactoryPreset,
    ) {
        bus.set(
            summoner_core::param_bus::ParamId(track_id * 1000 + 100),
            preset.macro_tone,
        );
        bus.set(
            summoner_core::param_bus::ParamId(track_id * 1000 + 102),
            preset.macro_space,
        );
        bus.set(
            summoner_core::param_bus::ParamId(track_id * 1000 + 105),
            preset.macro_punch,
        );

        for (p_idx, &(_p_name, p_val)) in preset.params.iter().enumerate() {
            bus.set(
                summoner_core::param_bus::ParamId(track_id * 1000 + p_idx as u32),
                p_val,
            );
        }
    }

    /// Loads a full factory multi-track demo project template into the arranger, mixer, and device racks.
    pub fn load_factory_demo_template(&mut self, template_id: &str) -> bool {
        if let Some(template) = crate::factory_presets::find_demo_template(template_id) {
            self.top_bar_state.bpm = template.bpm;
            self.top_bar_state.key_signature = template.key_signature.to_string();
            self.top_bar_state.time_signature = template.time_signature.to_string();
            if let Some(edo) = template.tuning_edo {
                self.inspector_state.scale_name = format!("{}-EDO Microtonal", edo);
            } else {
                self.inspector_state.scale_name = template.tuning_name.to_string();
            }

            self.tracks.clear();
            self.piano_roll_notes.clear();

            for (idx, dt) in template.tracks.iter().enumerate() {
                self.tracks.push(TrackVisualData {
                    id: dt.id as u64,
                    name: dt.name.to_string(),
                    color_rgb: dt.color_rgb,
                    is_audio: dt.is_audio,
                    gain: dt.gain,
                    pan: dt.pan,
                    is_muted: false,
                    is_soloed: false,
                    is_armed: idx == 0,
                    clip_start_beat: dt.clip_start_beat as f32,
                    clip_length_beats: dt.clip_length_beats as f32,
                    clips: Vec::new(),
                    active_clip_idx: None,
                    device_names: vec!["AetherSynth".to_string()],
                    device_kinds: vec!["AetherSynth".to_string()],
                });

                if idx == 0 {
                    for (n_i, &(pitch, start, len, vel)) in dt.notes.iter().enumerate() {
                        self.piano_roll_notes.push(PianoRollNote {
                            id: n_i + 1,
                            pitch_idx: pitch as usize,
                            start_beat: start as f32,
                            length_beats: len as f32,
                            velocity: vel,
                        });
                    }
                    self.next_note_id = dt.notes.len() + 1;
                    if !self.piano_roll_notes.is_empty() {
                        self.selected_note_id = Some(1);
                    }
                }
            }

            self.selected_track_idx = 0;
            self.last_selected_track_idx = 0;
            self.playhead_beat = 0.0;

            if let Some(first_track) = template.tracks.first() {
                let saved_track_name = self.tracks[0].name.clone();
                self.apply_factory_preset(first_track.preset_id, None);
                self.tracks[0].name = saved_track_name;
                self.top_bar_state.key_signature = template.key_signature.to_string();
            }
            true
        } else {
            false
        }
    }
}
