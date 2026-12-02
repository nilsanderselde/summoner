use super::*;

impl AwardWinningGuiView {
    pub fn reset_modular_nodes(&mut self) {
        let mut graph = summoner_core::graph::NodeGraph::new("ModularCanvasGraph", 512, 2);
        let osc_idx = graph.add_node(Box::new(summoner_core::node::SineOscillatorNode::new(
            440.0,
        )));
        let filter_idx = graph.add_node(Box::new(summoner_core::node::GainNode::new(1.0)));
        let env_idx = graph.add_node(Box::new(summoner_core::node::GainNode::new(1.0)));
        let vca_idx = graph.add_node(Box::new(summoner_core::node::GainNode::new(1.0)));

        graph.connect(osc_idx, 0, filter_idx, 0);
        graph.connect(filter_idx, 0, vca_idx, 0);
        graph.connect(env_idx, 0, vca_idx, 1);

        self.audio_graph = std::sync::Arc::new(std::sync::Mutex::new(graph));

        self.modular_nodes = vec![
            ModularNodeInstance {
                id: "osc_1".into(),
                kind_id: "OscSaw".into(),
                display_name: "Osc Saw".into(),
                category: crate::dsp_node_ui::DspNodeCategory::Oscillator,
                pos: (24.0, 20.0),
                size: (140.0, 105.0),
                ports: vec![
                    ModularPort {
                        id: "voct".into(),
                        name: "V/Oct".into(),
                        kind: ModularPortKind::ModulationIn,
                        rel_pos: (14.0, 88.0),
                    },
                    ModularPort {
                        id: "sync".into(),
                        name: "Sync".into(),
                        kind: ModularPortKind::GateIn,
                        rel_pos: (45.0, 88.0),
                    },
                    ModularPort {
                        id: "out".into(),
                        name: "Out".into(),
                        kind: ModularPortKind::AudioOut,
                        rel_pos: (126.0, 88.0),
                    },
                ],
                params: vec![
                    ModularNodeParam {
                        id: "freq".into(),
                        name: "Freq".into(),
                        value: 440.0,
                        min: 20.0,
                        max: 2000.0,
                        default_value: 440.0,
                        step: Some(1.0),
                        unit: "Hz".into(),
                        rel_pos: (46.0, 48.0),
                    },
                    ModularNodeParam {
                        id: "shape".into(),
                        name: "Shape".into(),
                        value: 0.5,
                        min: 0.0,
                        max: 1.0,
                        default_value: 0.5,
                        step: Some(0.01),
                        unit: "".into(),
                        rel_pos: (96.0, 48.0),
                    },
                ],
                graph_node_idx: Some(osc_idx),
                bypassed: false,
            },
            ModularNodeInstance {
                id: "filter_1".into(),
                kind_id: "FilterSvf".into(),
                display_name: "Filter SVF".into(),
                category: crate::dsp_node_ui::DspNodeCategory::FilterEq,
                pos: (190.0, 35.0),
                size: (150.0, 115.0),
                ports: vec![
                    ModularPort {
                        id: "in".into(),
                        name: "In 1".into(),
                        kind: ModularPortKind::AudioIn,
                        rel_pos: (14.0, 45.0),
                    },
                    ModularPort {
                        id: "cv_cut".into(),
                        name: "CV Cut".into(),
                        kind: ModularPortKind::ModulationIn,
                        rel_pos: (14.0, 75.0),
                    },
                    ModularPort {
                        id: "lp".into(),
                        name: "LP".into(),
                        kind: ModularPortKind::AudioOut,
                        rel_pos: (136.0, 45.0),
                    },
                ],
                params: vec![
                    ModularNodeParam {
                        id: "cutoff".into(),
                        name: "Cutoff".into(),
                        value: 1200.0,
                        min: 20.0,
                        max: 20000.0,
                        default_value: 1200.0,
                        step: Some(10.0),
                        unit: "Hz".into(),
                        rel_pos: (48.0, 50.0),
                    },
                    ModularNodeParam {
                        id: "resonance".into(),
                        name: "Res".into(),
                        value: 1.0,
                        min: 0.1,
                        max: 10.0,
                        default_value: 1.0,
                        step: Some(0.05),
                        unit: "Q".into(),
                        rel_pos: (100.0, 50.0),
                    },
                ],
                graph_node_idx: Some(filter_idx),
                bypassed: false,
            },
            ModularNodeInstance {
                id: "env_1".into(),
                kind_id: "EnvAdsr".into(),
                display_name: "Env ADSR".into(),
                category: crate::dsp_node_ui::DspNodeCategory::Modulation,
                pos: (370.0, 20.0),
                size: (140.0, 105.0),
                ports: vec![
                    ModularPort {
                        id: "gate".into(),
                        name: "Gate".into(),
                        kind: ModularPortKind::GateIn,
                        rel_pos: (14.0, 88.0),
                    },
                    ModularPort {
                        id: "cv".into(),
                        name: "CV".into(),
                        kind: ModularPortKind::ModulationOut,
                        rel_pos: (126.0, 88.0),
                    },
                ],
                params: vec![
                    ModularNodeParam {
                        id: "attack".into(),
                        name: "Atk".into(),
                        value: 0.01,
                        min: 0.001,
                        max: 2.0,
                        default_value: 0.01,
                        step: Some(0.005),
                        unit: "s".into(),
                        rel_pos: (46.0, 48.0),
                    },
                    ModularNodeParam {
                        id: "decay".into(),
                        name: "Dec".into(),
                        value: 0.3,
                        min: 0.01,
                        max: 5.0,
                        default_value: 0.3,
                        step: Some(0.01),
                        unit: "s".into(),
                        rel_pos: (96.0, 48.0),
                    },
                ],
                graph_node_idx: Some(env_idx),
                bypassed: false,
            },
            ModularNodeInstance {
                id: "vca_1".into(),
                kind_id: "VcaNode".into(),
                display_name: "VCA Master".into(),
                category: crate::dsp_node_ui::DspNodeCategory::DynamicsMaster,
                pos: (540.0, 40.0),
                size: (140.0, 110.0),
                ports: vec![
                    ModularPort {
                        id: "audio".into(),
                        name: "Audio".into(),
                        kind: ModularPortKind::AudioIn,
                        rel_pos: (14.0, 45.0),
                    },
                    ModularPort {
                        id: "cv".into(),
                        name: "CV".into(),
                        kind: ModularPortKind::ModulationIn,
                        rel_pos: (14.0, 75.0),
                    },
                    ModularPort {
                        id: "main".into(),
                        name: "Main".into(),
                        kind: ModularPortKind::AudioOut,
                        rel_pos: (126.0, 60.0),
                    },
                ],
                params: vec![
                    ModularNodeParam {
                        id: "gain".into(),
                        name: "Gain".into(),
                        value: 1.0,
                        min: 0.0,
                        max: 2.0,
                        default_value: 1.0,
                        step: Some(0.01),
                        unit: "".into(),
                        rel_pos: (46.0, 50.0),
                    },
                    ModularNodeParam {
                        id: "drive".into(),
                        name: "Drive".into(),
                        value: 0.0,
                        min: 0.0,
                        max: 2.0,
                        default_value: 0.0,
                        step: Some(0.01),
                        unit: "".into(),
                        rel_pos: (96.0, 50.0),
                    },
                ],
                graph_node_idx: Some(vca_idx),
                bypassed: false,
            },
        ];

        self.patch_cords = vec![
            ModularPatchCord {
                from_node_id: "osc_1".into(),
                from_port_id: "out".into(),
                to_node_id: "filter_1".into(),
                to_port_id: "in".into(),
                is_audio: true,
                intensity: 1.0,
            },
            ModularPatchCord {
                from_node_id: "filter_1".into(),
                from_port_id: "lp".into(),
                to_node_id: "vca_1".into(),
                to_port_id: "audio".into(),
                is_audio: true,
                intensity: 1.0,
            },
            ModularPatchCord {
                from_node_id: "env_1".into(),
                from_port_id: "cv".into(),
                to_node_id: "vca_1".into(),
                to_port_id: "cv".into(),
                is_audio: false,
                intensity: 1.0,
            },
        ];
        self.selected_patch_cord_idx = None;
        self.select_modular_node("osc_1");
    }

    pub fn add_modular_node_from_descriptor(
        &mut self,
        desc: &crate::dsp_node_ui::DspNodeDescriptor,
    ) {
        let count = self.modular_nodes.len();
        let col = (count % 4) as f32;
        let row = (count / 4) as f32;
        let x = 24.0 + col * 170.0;
        let y = 20.0 + row * 125.0;
        let node_id = format!("node_{}_{}", desc.kind_id.to_lowercase(), count + 1);

        let is_synth_source = matches!(
            desc.category,
            crate::dsp_node_ui::DspNodeCategory::Oscillator
                | crate::dsp_node_ui::DspNodeCategory::CompositeSynth
                | crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel
                | crate::dsp_node_ui::DspNodeCategory::SamplerSlicer
        );
        let is_mod = desc.category == crate::dsp_node_ui::DspNodeCategory::Modulation;
        let is_spatial = desc.category == crate::dsp_node_ui::DspNodeCategory::SpatialSurround;
        let is_master_dyn = desc.category == crate::dsp_node_ui::DspNodeCategory::DynamicsMaster;

        let mut ports = Vec::new();
        if is_synth_source {
            ports.push(ModularPort {
                id: "voct".into(),
                name: "V/Oct".into(),
                kind: ModularPortKind::ModulationIn,
                rel_pos: (14.0, 85.0),
            });
            ports.push(ModularPort {
                id: "gate".into(),
                name: "Gate".into(),
                kind: ModularPortKind::GateIn,
                rel_pos: (45.0, 85.0),
            });
            ports.push(ModularPort {
                id: "mod".into(),
                name: "Mod".into(),
                kind: ModularPortKind::ModulationIn,
                rel_pos: (76.0, 85.0),
            });
            ports.push(ModularPort {
                id: "out".into(),
                name: "Out".into(),
                kind: ModularPortKind::AudioOut,
                rel_pos: (126.0, 85.0),
            });
        } else if is_mod {
            ports.push(ModularPort {
                id: "gate".into(),
                name: "Gate".into(),
                kind: ModularPortKind::GateIn,
                rel_pos: (14.0, 85.0),
            });
            ports.push(ModularPort {
                id: "sync".into(),
                name: "Sync".into(),
                kind: ModularPortKind::ModulationIn,
                rel_pos: (45.0, 85.0),
            });
            ports.push(ModularPort {
                id: "cv_out".into(),
                name: "CV".into(),
                kind: ModularPortKind::ModulationOut,
                rel_pos: (126.0, 85.0),
            });
        } else if is_spatial {
            ports.push(ModularPort {
                id: "in_l".into(),
                name: "In L".into(),
                kind: ModularPortKind::AudioIn,
                rel_pos: (14.0, 45.0),
            });
            ports.push(ModularPort {
                id: "in_r".into(),
                name: "In R".into(),
                kind: ModularPortKind::AudioIn,
                rel_pos: (14.0, 75.0),
            });
            ports.push(ModularPort {
                id: "pos_cv".into(),
                name: "Pan CV".into(),
                kind: ModularPortKind::ModulationIn,
                rel_pos: (60.0, 85.0),
            });
            ports.push(ModularPort {
                id: "out_l".into(),
                name: "Out L".into(),
                kind: ModularPortKind::AudioOut,
                rel_pos: (126.0, 45.0),
            });
            ports.push(ModularPort {
                id: "out_r".into(),
                name: "Out R".into(),
                kind: ModularPortKind::AudioOut,
                rel_pos: (126.0, 75.0),
            });
        } else if is_master_dyn {
            ports.push(ModularPort {
                id: "in_l".into(),
                name: "In L".into(),
                kind: ModularPortKind::AudioIn,
                rel_pos: (14.0, 45.0),
            });
            ports.push(ModularPort {
                id: "in_r".into(),
                name: "In R".into(),
                kind: ModularPortKind::AudioIn,
                rel_pos: (14.0, 75.0),
            });
            ports.push(ModularPort {
                id: "sidechain".into(),
                name: "SC CV".into(),
                kind: ModularPortKind::ModulationIn,
                rel_pos: (60.0, 85.0),
            });
            ports.push(ModularPort {
                id: "out_l".into(),
                name: "Out L".into(),
                kind: ModularPortKind::AudioOut,
                rel_pos: (126.0, 45.0),
            });
            ports.push(ModularPort {
                id: "out_r".into(),
                name: "Out R".into(),
                kind: ModularPortKind::AudioOut,
                rel_pos: (126.0, 75.0),
            });
        } else {
            ports.push(ModularPort {
                id: "in".into(),
                name: "In".into(),
                kind: ModularPortKind::AudioIn,
                rel_pos: (14.0, 45.0),
            });
            ports.push(ModularPort {
                id: "cv".into(),
                name: "CV".into(),
                kind: ModularPortKind::ModulationIn,
                rel_pos: (14.0, 75.0),
            });
            ports.push(ModularPort {
                id: "out".into(),
                name: "Out".into(),
                kind: ModularPortKind::AudioOut,
                rel_pos: (126.0, 60.0),
            });
        }

        let mut graph_node_idx = None;
        if let Ok(mut g) = self.audio_graph.lock() {
            let node_box: Box<dyn summoner_core::node::AudioNode> = match desc.category {
                crate::dsp_node_ui::DspNodeCategory::Oscillator
                | crate::dsp_node_ui::DspNodeCategory::CompositeSynth
                | crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel => {
                    Box::new(summoner_core::node::SineOscillatorNode::new(440.0))
                }
                _ => Box::new(summoner_core::node::GainNode::new(1.0)),
            };
            graph_node_idx = Some(g.add_node(node_box));
        }

        let mut params = Vec::new();
        for (p_i, schema) in desc.params.iter().take(2).enumerate() {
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
                crate::dsp_node_ui::DspWidgetKind::Toggle { default } => {
                    (0.0, 1.0, if *default { 1.0 } else { 0.0 }, "".to_string())
                }
                _ => (0.0, 1.0, 0.5, "".to_string()),
            };
            let x_pos = if desc.params.len() == 1 {
                70.0
            } else if p_i == 0 {
                46.0
            } else {
                98.0
            };
            params.push(ModularNodeParam {
                id: schema.id.clone(),
                name: schema.name.clone(),
                value: def,
                min,
                max,
                default_value: def,
                step: None,
                unit,
                rel_pos: (x_pos, 48.0),
            });
        }

        let instance = ModularNodeInstance {
            id: node_id.clone(),
            kind_id: desc.kind_id.clone(),
            display_name: desc.display_name.clone(),
            category: desc.category,
            pos: (x, y),
            size: (145.0, 105.0),
            ports,
            params,
            graph_node_idx,
            bypassed: false,
        };
        let n_id = node_id.clone();
        self.modular_nodes.push(instance);
        self.select_modular_node(&n_id);
    }

    /// Remove a modular node from the canvas, disconnect all its cables, and update the graph.
    pub fn remove_modular_node(&mut self, node_id: &str) -> bool {
        if let Some(pos) = self.modular_nodes.iter().position(|n| n.id == node_id) {
            let node = self.modular_nodes.remove(pos);

            // Disconnect and remove all cords connected to this node
            let cords_to_remove: Vec<ModularPatchCord> = self
                .patch_cords
                .iter()
                .filter(|c| c.from_node_id == node_id || c.to_node_id == node_id)
                .cloned()
                .collect();
            for c in cords_to_remove {
                self.disconnect_patch_cord_in_graph(
                    &c.from_node_id,
                    &c.from_port_id,
                    &c.to_node_id,
                    &c.to_port_id,
                );
            }
            self.patch_cords
                .retain(|c| c.from_node_id != node_id && c.to_node_id != node_id);
            if let Some(sel) = self.selected_patch_cord_idx {
                if sel >= self.patch_cords.len() {
                    self.selected_patch_cord_idx = None;
                }
            }

            // Clean up graph node edges if present
            if let Some(g_idx) = node.graph_node_idx {
                if let Ok(mut g) = self.audio_graph.lock() {
                    let edges_to_remove: Vec<summoner_core::graph::Edge> = g
                        .edges
                        .iter()
                        .filter(|e| e.from_node == g_idx || e.to_node == g_idx)
                        .cloned()
                        .collect();
                    for e in edges_to_remove {
                        g.remove_edge(e);
                    }
                }
            }

            // Update selection if the removed node was selected
            if self.selected_modular_node_id.as_deref() == Some(node_id) {
                self.selected_modular_node_id = self.modular_nodes.first().map(|n| n.id.clone());
                if let Some(ref first_id) = self.selected_modular_node_id {
                    if let Some(first_node) = self.modular_nodes.iter().find(|n| &n.id == first_id)
                    {
                        self.device_rack_state.selected_node_kind =
                            Some(first_node.kind_id.clone());
                        self.device_rack_state.device_name = first_node.display_name.clone();
                        self.inspector_state.selected_node_kind = Some(first_node.kind_id.clone());
                        self.inspector_state.target_name = first_node.display_name.clone();
                    }
                } else {
                    self.device_rack_state.selected_node_kind = None;
                    self.inspector_state.selected_node_kind = None;
                }
            }
            true
        } else {
            false
        }
    }

    /// Duplicate an existing modular node with an offset position.
    pub fn duplicate_modular_node(&mut self, node_id: &str) -> Option<String> {
        let source_node = self.modular_nodes.iter().find(|n| n.id == node_id)?.clone();
        let new_id = format!("{}_copy_{}", node_id, self.modular_nodes.len() + 1);
        let new_pos = (
            (source_node.pos.0 + 25.0).clamp(0.0, 1200.0),
            (source_node.pos.1 + 25.0).clamp(0.0, 800.0),
        );

        let mut graph_node_idx = None;
        if let Ok(mut g) = self.audio_graph.lock() {
            let node_box: Box<dyn summoner_core::node::AudioNode> = match source_node.category {
                crate::dsp_node_ui::DspNodeCategory::Oscillator
                | crate::dsp_node_ui::DspNodeCategory::CompositeSynth
                | crate::dsp_node_ui::DspNodeCategory::AcousticPhysicalModel => {
                    Box::new(summoner_core::node::SineOscillatorNode::new(440.0))
                }
                _ => Box::new(summoner_core::node::GainNode::new(1.0)),
            };
            graph_node_idx = Some(g.add_node(node_box));
        }

        let new_instance = ModularNodeInstance {
            id: new_id.clone(),
            kind_id: source_node.kind_id.clone(),
            display_name: format!("{} (Copy)", source_node.display_name),
            category: source_node.category,
            pos: new_pos,
            size: source_node.size,
            ports: source_node.ports.clone(),
            params: source_node.params.clone(),
            graph_node_idx,
            bypassed: source_node.bypassed,
        };

        self.selected_modular_node_id = Some(new_id.clone());
        self.device_rack_state.selected_node_kind = Some(new_instance.kind_id.clone());
        self.device_rack_state.device_name = new_instance.display_name.clone();
        self.inspector_state.selected_node_kind = Some(new_instance.kind_id.clone());
        self.inspector_state.target_name = new_instance.display_name.clone();
        self.modular_nodes.push(new_instance);
        Some(new_id)
    }

    /// Toggle the bypass state of a modular node.
    pub fn toggle_bypass_modular_node(&mut self, node_id: &str) -> Option<bool> {
        let node = self.modular_nodes.iter_mut().find(|n| n.id == node_id)?;
        node.bypassed = !node.bypassed;
        Some(node.bypassed)
    }

    /// Dynamically connect two modular nodes with an audio or CV cord in the underlying NodeGraph.
    pub fn connect_patch_cord_in_graph(
        &mut self,
        src_node_id: &str,
        src_port_id: &str,
        dst_node_id: &str,
        dst_port_id: &str,
    ) {
        let from_node = self.modular_nodes.iter().find(|n| n.id == src_node_id);
        let to_node = self.modular_nodes.iter().find(|n| n.id == dst_node_id);

        if let (Some(from), Some(to)) = (from_node, to_node) {
            if let (Some(f_idx), Some(t_idx)) = (from.graph_node_idx, to.graph_node_idx) {
                let from_port_idx = from
                    .ports
                    .iter()
                    .position(|p| p.id == src_port_id)
                    .unwrap_or(0);
                let to_port_idx = to
                    .ports
                    .iter()
                    .position(|p| p.id == dst_port_id)
                    .unwrap_or(0);

                if let Ok(mut g) = self.audio_graph.lock() {
                    g.connect(f_idx, from_port_idx, t_idx, to_port_idx);
                }
            }
        }
    }

    /// Disconnect an edge from the underlying NodeGraph.
    pub fn disconnect_patch_cord_in_graph(
        &mut self,
        src_node_id: &str,
        src_port_id: &str,
        dst_node_id: &str,
        dst_port_id: &str,
    ) {
        let from_node = self.modular_nodes.iter().find(|n| n.id == src_node_id);
        let to_node = self.modular_nodes.iter().find(|n| n.id == dst_node_id);

        if let (Some(from), Some(to)) = (from_node, to_node) {
            if let (Some(f_idx), Some(t_idx)) = (from.graph_node_idx, to.graph_node_idx) {
                let from_port_idx = from
                    .ports
                    .iter()
                    .position(|p| p.id == src_port_id)
                    .unwrap_or(0);
                let to_port_idx = to
                    .ports
                    .iter()
                    .position(|p| p.id == dst_port_id)
                    .unwrap_or(0);

                if let Ok(mut g) = self.audio_graph.lock() {
                    g.remove_edge(summoner_core::graph::Edge {
                        from_node: f_idx,
                        from_port: from_port_idx,
                        to_node: t_idx,
                        to_port: to_port_idx,
                    });
                }
            }
        }
    }

    /// Set a patch cord's intensity / attenuation factor (-1.0..=1.0).
    pub fn set_patch_cord_intensity(&mut self, cord_idx: usize, intensity: f32) -> bool {
        if let Some(cord) = self.patch_cords.get_mut(cord_idx) {
            cord.intensity = intensity.clamp(-1.0, 1.0);
            true
        } else {
            false
        }
    }

    /// Toggle patch cord polarity (+ / -) or invert its intensity.
    pub fn toggle_patch_cord_polarity(&mut self, cord_idx: usize) -> Option<f32> {
        if let Some(cord) = self.patch_cords.get_mut(cord_idx) {
            cord.intensity = -cord.intensity;
            Some(cord.intensity)
        } else {
            None
        }
    }

    /// Remove a patch cord by index, disconnecting it from the underlying graph and updating selection.
    pub fn remove_patch_cord_by_index(&mut self, cord_idx: usize) -> bool {
        if cord_idx < self.patch_cords.len() {
            let cord = self.patch_cords.remove(cord_idx);
            self.disconnect_patch_cord_in_graph(
                &cord.from_node_id,
                &cord.from_port_id,
                &cord.to_node_id,
                &cord.to_port_id,
            );
            if self.selected_patch_cord_idx == Some(cord_idx) {
                self.selected_patch_cord_idx = None;
            } else if let Some(sel) = self.selected_patch_cord_idx {
                if sel > cord_idx {
                    self.selected_patch_cord_idx = Some(sel - 1);
                }
            }
            true
        } else {
            false
        }
    }

    /// Get reference to currently selected patch cord, if any.
    pub fn selected_patch_cord(&self) -> Option<&ModularPatchCord> {
        self.selected_patch_cord_idx
            .and_then(|idx| self.patch_cords.get(idx))
    }

    /// Get mutable reference to currently selected patch cord, if any.
    pub fn selected_patch_cord_mut(&mut self) -> Option<&mut ModularPatchCord> {
        self.selected_patch_cord_idx
            .and_then(|idx| self.patch_cords.get_mut(idx))
    }

    /// Set a modular node's parameter value by node_id and param_id.
    pub fn set_modular_node_param(&mut self, node_id: &str, param_id: &str, value: f32) -> bool {
        if let Some(node) = self.modular_nodes.iter_mut().find(|n| n.id == node_id) {
            if let Some(param) = node.params.iter_mut().find(|p| p.id == param_id) {
                param.value = value.clamp(param.min, param.max);
                if self.selected_modular_node_id.as_deref() == Some(node_id) {
                    self.inspector_state
                        .node_param_values
                        .insert(param_id.to_string(), param.value);
                    self.device_rack_state
                        .node_param_values
                        .insert(param_id.to_string(), param.value);
                }
                return true;
            }
        }
        false
    }

    /// Get a modular node's parameter value by node_id and param_id.
    pub fn get_modular_node_param(&self, node_id: &str, param_id: &str) -> Option<f32> {
        let node = self.modular_nodes.iter().find(|n| n.id == node_id)?;
        let param = node.params.iter().find(|p| p.id == param_id)?;
        Some(param.value)
    }

    /// Reset a modular node's parameter to its default value.
    pub fn reset_modular_node_param(&mut self, node_id: &str, param_id: &str) -> Option<f32> {
        let node = self.modular_nodes.iter_mut().find(|n| n.id == node_id)?;
        let param = node.params.iter_mut().find(|p| p.id == param_id)?;
        param.value = param.default_value;
        let def = param.default_value;
        if self.selected_modular_node_id.as_deref() == Some(node_id) {
            self.inspector_state
                .node_param_values
                .insert(param_id.to_string(), def);
            self.device_rack_state
                .node_param_values
                .insert(param_id.to_string(), def);
        }
        Some(def)
    }

    /// Programmatically select a modular node by id, synchronizing its descriptor and parameters
    /// into both the Pro Inspector and Device Rack drawers.
    pub fn select_modular_node(&mut self, node_id: &str) -> bool {
        if let Some(node) = self.modular_nodes.iter().find(|n| n.id == node_id).cloned() {
            self.selected_patch_cord_idx = None;
            self.selected_modular_node_id = Some(node_id.to_string());
            self.device_rack_state.selected_node_kind = Some(node.kind_id.clone());
            self.device_rack_state.device_name = node.display_name.clone();
            self.inspector_state.selected_node_kind = Some(node.kind_id);
            self.inspector_state.target_name = node.display_name;
            self.inspector_state.node_param_values.clear();
            self.device_rack_state.node_param_values.clear();
            self.last_inspector_node_param_values.clear();
            self.last_device_rack_node_param_values.clear();
            for p in &node.params {
                self.inspector_state
                    .node_param_values
                    .insert(p.id.clone(), p.value);
                self.last_inspector_node_param_values
                    .insert(p.id.clone(), p.value);
                self.device_rack_state
                    .node_param_values
                    .insert(p.id.clone(), p.value);
                self.last_device_rack_node_param_values
                    .insert(p.id.clone(), p.value);
            }
            return true;
        }
        false
    }

    /// Synchronize parameter values bidirectionally between selected modular node faceplate
    /// and the active Inspector / Device Rack parameter maps.
    pub fn sync_selected_modular_node_params(&mut self) {
        if let Some(ref sel_node_id) = self.selected_modular_node_id {
            if let Some(node) = self.modular_nodes.iter_mut().find(|n| &n.id == sel_node_id) {
                for param in &mut node.params {
                    let insp_val = self
                        .inspector_state
                        .node_param_values
                        .get(&param.id)
                        .copied();
                    let last_insp = self
                        .last_inspector_node_param_values
                        .get(&param.id)
                        .copied();
                    let rack_val = self
                        .device_rack_state
                        .node_param_values
                        .get(&param.id)
                        .copied();
                    let last_rack = self
                        .last_device_rack_node_param_values
                        .get(&param.id)
                        .copied();

                    // If inspector changed, it takes precedence
                    if let (Some(iv), Some(liv)) = (insp_val, last_insp) {
                        if (iv - liv).abs() > 1e-4 {
                            param.value = iv.clamp(param.min, param.max);
                        }
                    } else if let Some(iv) = insp_val {
                        if (iv - param.value).abs() > 1e-4 && last_insp.is_none() {
                            param.value = iv.clamp(param.min, param.max);
                        }
                    }

                    // If rack changed, it takes precedence
                    if let (Some(rv), Some(lrv)) = (rack_val, last_rack) {
                        if (rv - lrv).abs() > 1e-4 {
                            param.value = rv.clamp(param.min, param.max);
                        }
                    } else if let Some(rv) = rack_val {
                        if (rv - param.value).abs() > 1e-4 && last_rack.is_none() {
                            param.value = rv.clamp(param.min, param.max);
                        }
                    }

                    // Keep both maps and shadows updated to param.value
                    self.inspector_state
                        .node_param_values
                        .insert(param.id.clone(), param.value);
                    self.last_inspector_node_param_values
                        .insert(param.id.clone(), param.value);
                    self.device_rack_state
                        .node_param_values
                        .insert(param.id.clone(), param.value);
                    self.last_device_rack_node_param_values
                        .insert(param.id.clone(), param.value);
                }
            }
        }
    }

    /// Take any pending requested modular parameter automation lane.
    pub fn take_requested_modular_automation_param(&mut self) -> Option<String> {
        self.requested_modular_automation_param.take()
    }

    /// Open the live Bézier parameter automation editor for a specific modular node parameter.
    pub fn open_modular_automation_editor(&mut self, node_id: &str, param_id: &str) -> bool {
        if let Some(node) = self.modular_nodes.iter().find(|n| n.id == node_id) {
            if let Some(param) = node.params.iter().find(|p| p.id == param_id) {
                let lane_key = format!("modular_{}_{}", node.id, param.id);
                self.requested_modular_automation_param = Some(lane_key.clone());
                self.show_automation_editor_window = true;
                let title = format!("{} — {}", node.display_name, param.name);
                let mut editor =
                    crate::views::bezier_automation_editor::BezierAutomationEditorView::new(
                        title,
                        &param.unit,
                        param.min,
                        param.max,
                        16.0,
                    );
                let norm = if (param.max - param.min).abs() > 1e-4 {
                    ((param.value - param.min) / (param.max - param.min)).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                editor.nodes.clear();
                editor
                    .nodes
                    .push(crate::views::bezier_automation_editor::AutomationNode::new(
                        "start",
                        0.0,
                        norm,
                        crate::views::bezier_automation_editor::AutomationCurveType::Bezier {
                            handle_out_y: norm,
                            handle_in_y: norm,
                        },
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
        }
        false
    }

    /// Close the modular parameter automation editor window.
    pub fn close_modular_automation_editor(&mut self) {
        self.show_automation_editor_window = false;
    }

    /// Open the live Bézier automation editor for a modular patch cord's intensity attenuator.
    pub fn open_patch_cord_automation_editor(&mut self, cord_idx: usize) -> bool {
        if cord_idx >= self.patch_cords.len() {
            return false;
        }
        let cord = &self.patch_cords[cord_idx];
        let lane_key = format!(
            "modular_cord_{}_{}_{}_{}_intensity",
            cord.from_node_id, cord.from_port_id, cord.to_node_id, cord.to_port_id
        );
        self.requested_modular_automation_param = Some(lane_key);
        self.show_automation_editor_window = true;
        let title = format!(
            "Cable: {}:{} ➔ {}:{} Attenuation",
            cord.from_node_id, cord.from_port_id, cord.to_node_id, cord.to_port_id
        );
        let mut editor = crate::views::bezier_automation_editor::BezierAutomationEditorView::new(
            title, "%", -1.0, 1.0, 16.0,
        );
        let norm = ((cord.intensity + 1.0) / 2.0).clamp(0.0, 1.0);
        editor.nodes.clear();
        editor
            .nodes
            .push(crate::views::bezier_automation_editor::AutomationNode::new(
                "start",
                0.0,
                norm,
                crate::views::bezier_automation_editor::AutomationCurveType::Bezier {
                    handle_out_y: norm,
                    handle_in_y: norm,
                },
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
}
