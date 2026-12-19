use super::*;

pub fn show_piano_roll(
    ui: &mut egui::Ui,
    sequence: &mut SequenceConfig,
    tuning: &EdoTuning,
    state: &mut PianoRollState,
    _viewport: &Viewport,
    harmonic_ctx: Option<&HarmonicContext>,
) {
    if state.history.is_empty() {
        state.history.push(sequence.steps.clone());
        state.history_idx = 0;
    }

    // Keyboard shortcuts for pattern history & clipboard (Ctrl+Z, Ctrl+Y, Ctrl+C, Ctrl+V)
    if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Z)) {
        if ui.input(|i| i.modifiers.shift) {
            redo_pattern(state, &mut sequence.steps);
        } else {
            undo_pattern(state, &mut sequence.steps);
        }
    }
    if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Y)) {
        redo_pattern(state, &mut sequence.steps);
    }
    if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::C)) {
        state.clipboard = state
            .selected_notes
            .iter()
            .filter_map(|&idx| sequence.steps.get(idx).cloned().map(|s| (idx, s)))
            .collect();
    }
    if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::V)) {
        push_history(state, &sequence.steps);
        for (orig_idx, step) in &state.clipboard {
            let paste_idx = orig_idx + 4;
            if paste_idx < sequence.steps.len() {
                sequence.steps[paste_idx] = step.clone();
                state.selected_notes.insert(paste_idx);
            }
        }
    }

    // Header toolbar - Row 1
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut state.mode, PianoRollMode::StepGrid, "Step Grid");
        ui.selectable_value(&mut state.mode, PianoRollMode::PianoRoll, "Piano Roll");
        ui.selectable_value(&mut state.mode, PianoRollMode::DrumGrid, "Drum Grid");
        ui.separator();
        ui.label("Snap Grid:");
        egui::ComboBox::from_id_source("piano_roll_snap_combo")
            .selected_text(format!("1/{:.0}", 1.0 / state.snap_division))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.snap_division, 1.0, "1/1 (Bar)");
                ui.selectable_value(&mut state.snap_division, 0.5, "1/2 (Half)");
                ui.selectable_value(&mut state.snap_division, 0.25, "1/4 (Beat)");
                ui.selectable_value(&mut state.snap_division, 0.125, "1/8 (Eighth)");
                ui.selectable_value(&mut state.snap_division, 0.0625, "1/16 (Sixteenth)");
            });

        ui.toggle_value(&mut state.lock_scale, "Lock Scale");
        ui.toggle_value(&mut state.step_record, "Step Rec");
        if state.step_record {
            ui.label(format!("Head: {}", state.step_record_head + 1));
        }
        ui.toggle_value(&mut state.auto_color_notes, "Pitch Colors");
        ui.toggle_value(&mut state.midi_chord_detect, "♪ Chord Detect");
        ui.toggle_value(&mut state.show_hertz, "Hz Display");

        if ui.button("Quantize").clicked() {
            push_history(state, &sequence.steps);
            quantize_notes(sequence, state.snap_division, &state.selected_notes);
        }
    });

    // Secondary pattern transforms, generators, and MIDI I/O collapsed by default (V7.2)
    ui.collapsing("Pattern Transform, Arp, Groove & MIDI I/O", |ui| {
        // Header toolbar - Row 2 (Pattern Actions & Transposition Strip - Step 451, 453-457)
        ui.horizontal_wrapped(|ui| {
            ui.label("Shift Transpose:");
            if ui.button("-12").clicked() {
                push_history(state, &sequence.steps);
                for (i, s) in sequence.steps.iter_mut().enumerate() {
                    if state.selected_notes.is_empty() || state.selected_notes.contains(&i) {
                        s.note = (s.note - 12.0).max(0.0);
                        if state.lock_scale {
                            s.note = snap_pitch_to_scale(s.note, tuning, harmonic_ctx);
                        }
                    }
                }
            }
            if ui.button("-1").clicked() {
                push_history(state, &sequence.steps);
                for (i, s) in sequence.steps.iter_mut().enumerate() {
                    if state.selected_notes.is_empty() || state.selected_notes.contains(&i) {
                        s.note = (s.note - 1.0).max(0.0);
                        if state.lock_scale {
                            s.note = snap_pitch_to_scale(s.note, tuning, harmonic_ctx);
                        }
                    }
                }
            }
            if ui.button("+1").clicked() {
                push_history(state, &sequence.steps);
                for (i, s) in sequence.steps.iter_mut().enumerate() {
                    if state.selected_notes.is_empty() || state.selected_notes.contains(&i) {
                        s.note = (s.note + 1.0).min(127.0);
                        if state.lock_scale {
                            s.note = snap_pitch_to_scale(s.note, tuning, harmonic_ctx);
                        }
                    }
                }
            }
            if ui.button("+12").clicked() {
                push_history(state, &sequence.steps);
                for (i, s) in sequence.steps.iter_mut().enumerate() {
                    if state.selected_notes.is_empty() || state.selected_notes.contains(&i) {
                        s.note = (s.note + 12.0).min(127.0);
                        if state.lock_scale {
                            s.note = snap_pitch_to_scale(s.note, tuning, harmonic_ctx);
                        }
                    }
                }
            }
            ui.separator();
            if ui.button("Copy").clicked() {
                state.pattern_clipboard = Some(sequence.steps.clone());
            }
            if ui.button("Paste").clicked() {
                let cb = state.pattern_clipboard.clone();
                if let Some(cb_steps) = cb {
                    push_history(state, &sequence.steps);
                    sequence.steps = cb_steps;
                }
            }
            if ui.button("◀ L").clicked() {
                push_history(state, &sequence.steps);
                sequence.steps.rotate_left(1);
            }
            if ui.button("▶ R").clicked() {
                push_history(state, &sequence.steps);
                sequence.steps.rotate_right(1);
            }
            if ui.button("⟳ Reverse").clicked() {
                push_history(state, &sequence.steps);
                sequence.steps.reverse();
            }
            if ui.button("Mutate").clicked() {
                push_history(state, &sequence.steps);
                for (i, step) in sequence.steps.iter_mut().enumerate() {
                    let seed = (i as f32 * 37.0 + state.mutate_amount * 100.0) % 1.0;
                    if seed < state.mutate_amount {
                        let shift = (((i as i32 * 7) % 7) - 3) as f64;
                        step.note = (step.note + shift).clamp(36.0, 96.0);
                        if state.lock_scale {
                            step.note = snap_pitch_to_scale(step.note, tuning, harmonic_ctx);
                        }
                        step.velocity = (step.velocity + (seed - 0.5) * 0.4).clamp(0.1, 1.0);
                    }
                }
            }
            ui.add(egui::Slider::new(&mut state.mutate_amount, 0.0..=1.0).text("Mutate Amt"));
            ui.separator();

            if ui.button("♦ AI Suggest").clicked() {
                push_history(state, &sequence.steps);
                let active_notes: Vec<u8> = sequence
                    .steps
                    .iter()
                    .filter(|s| s.active)
                    .map(|s| s.note as u8)
                    .collect();
                let seed_notes = if active_notes.is_empty() {
                    vec![60, 62, 64]
                } else {
                    active_notes
                };
                let gen_melody =
                    summoner_sequencer::generate_melody_onnx(&seed_notes, sequence.steps.len());
                for (idx, &pitch) in gen_melody.iter().enumerate() {
                    if idx < sequence.steps.len() {
                        sequence.steps[idx].note = pitch as f64;
                        sequence.steps[idx].active = true;
                        if state.lock_scale {
                            sequence.steps[idx].note =
                                snap_pitch_to_scale(sequence.steps[idx].note, tuning, harmonic_ctx);
                        }
                    }
                }
            }

            ui.label("Groove:");
            let groove_templates = [
                ("Funk", summoner_sequencer::GrooveTemplate::Funk),
                ("House", summoner_sequencer::GrooveTemplate::House),
                ("HipHop", summoner_sequencer::GrooveTemplate::HipHop),
                ("BossaNova", summoner_sequencer::GrooveTemplate::BossaNova),
            ];
            egui::ComboBox::from_id_source("piano_roll_groove_combo")
                .selected_text(groove_templates[state.selected_groove_idx % 4].0)
                .show_ui(ui, |ui| {
                    for (idx, (name, _)) in groove_templates.iter().enumerate() {
                        ui.selectable_value(&mut state.selected_groove_idx, idx, *name);
                    }
                });
            if ui.button("♪ Groove").clicked() {
                push_history(state, &sequence.steps);
                let template = groove_templates[state.selected_groove_idx % 4].1;
                summoner_sequencer::apply_groove_quantize(
                    &mut sequence.steps,
                    template,
                    state.groove_amount,
                );
            }
            ui.add(egui::Slider::new(&mut state.groove_amount, 0.0..=1.0).text("Amt"));
        });

        // Header toolbar - Row 3 (Arpeggiator, Chord Input & Note Length Quick Buttons - Step 458-461)
        ui.horizontal_wrapped(|ui| {
            ui.label("Arp:");
            if ui.button("Up").clicked() {
                push_history(state, &sequence.steps);
                arpeggiate_selected_notes(sequence, &state.selected_notes, "Up");
            }
            if ui.button("Down").clicked() {
                push_history(state, &sequence.steps);
                arpeggiate_selected_notes(sequence, &state.selected_notes, "Down");
            }
            if ui.button("Up/Down").clicked() {
                push_history(state, &sequence.steps);
                arpeggiate_selected_notes(sequence, &state.selected_notes, "UpDown");
            }
            if ui.button("Rand").clicked() {
                push_history(state, &sequence.steps);
                arpeggiate_selected_notes(sequence, &state.selected_notes, "Random");
            }
            ui.separator();
            ui.label("Chord:");
            ui.text_edit_singleline(&mut state.chord_input);
            if ui.button("+ Insert").clicked() {
                let chord_pitches = parse_chord_notes(&state.chord_input, 4);
                if !chord_pitches.is_empty() {
                    push_history(state, &sequence.steps);
                    let start_idx = state.step_record_head;
                    for (offset, &p) in chord_pitches.iter().enumerate() {
                        let target_idx = (start_idx + offset) % sequence.steps.len();
                        sequence.steps[target_idx].note = p;
                        sequence.steps[target_idx].active = true;
                        sequence.steps[target_idx].gate = 1.0;
                        sequence.steps[target_idx].velocity = 0.8;
                    }
                }
            }
            ui.separator();
            ui.label("Note Len:");
            if ui.button("1/4").clicked() {
                push_history(state, &sequence.steps);
                for (i, s) in sequence.steps.iter_mut().enumerate() {
                    if state.selected_notes.is_empty() || state.selected_notes.contains(&i) {
                        s.gate = 1.0;
                    }
                }
            }
            if ui.button("1/8").clicked() {
                push_history(state, &sequence.steps);
                for (i, s) in sequence.steps.iter_mut().enumerate() {
                    if state.selected_notes.is_empty() || state.selected_notes.contains(&i) {
                        s.gate = 0.5;
                    }
                }
            }
            if ui.button("1/16").clicked() {
                push_history(state, &sequence.steps);
                for (i, s) in sequence.steps.iter_mut().enumerate() {
                    if state.selected_notes.is_empty() || state.selected_notes.contains(&i) {
                        s.gate = 0.25;
                    }
                }
            }
            if ui.button("1/32").clicked() {
                push_history(state, &sequence.steps);
                for (i, s) in sequence.steps.iter_mut().enumerate() {
                    if state.selected_notes.is_empty() || state.selected_notes.contains(&i) {
                        s.gate = 0.125;
                    }
                }
            }
        });

        // Header toolbar - Row 4 (Steps 616-625 Pattern Tools & MIDI Export/Import)
        ui.horizontal_wrapped(|ui| {
            ui.label("Pattern Len:");
            let mut len = sequence.steps.len();
            if ui
                .add(egui::Slider::new(&mut len, 1..=64).text("Steps"))
                .changed()
            {
                push_history(state, &sequence.steps);
                summoner_sequencer::set_pattern_length(sequence, len);
            }

            if ui
                .toggle_value(&mut state.triplet_steps, "3/2 Triplets")
                .changed()
            {
                summoner_sequencer::set_pattern_resolution(
                    sequence,
                    sequence.step_division,
                    state.triplet_steps,
                );
            }

            ui.separator();
            if ui.button("Randomize").clicked() {
                push_history(state, &sequence.steps);
                summoner_sequencer::randomize_pattern(
                    sequence,
                    state.random_seed,
                    state.random_density,
                    (48, 72),
                );
            }
            ui.add(egui::DragValue::new(&mut state.random_seed).prefix("Seed: "));
            ui.add(egui::Slider::new(&mut state.random_density, 0.0..=1.0).text("Dens"));

            ui.separator();
            if ui.button("Filter Density").clicked() {
                push_history(state, &sequence.steps);
                summoner_sequencer::apply_pattern_density(sequence, state.pattern_density);
            }
            ui.add(egui::Slider::new(&mut state.pattern_density, 0.0..=1.0).text("Filter"));

            if ui.button("Quantize Vel").clicked() {
                push_history(state, &sequence.steps);
                summoner_sequencer::quantize_velocities(sequence, &[0.2, 0.5, 0.8, 1.0]);
            }

            ui.separator();
            if ui.button("Export MIDI").clicked() {
                let path = std::path::Path::new("pattern_export.mid");
                let _ = summoner_sequencer::export_pattern_to_midi_file(sequence, 120.0, path);
            }
            if ui.button("Import MIDI").clicked() {
                let path = std::path::Path::new("pattern_export.mid");
                if let Ok(imported) = summoner_sequencer::import_pattern_from_midi_file(path) {
                    push_history(state, &sequence.steps);
                    *sequence = imported;
                }
            }
        });
    });

    // Header toolbar - Row 5 (Steps 626-630 Scale & Chord Controls)
    ui.horizontal_wrapped(|ui| {
        ui.label("Scale Root:");
        let note_names = [
            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
        ];
        egui::ComboBox::from_id_source("piano_roll_root_combo")
            .selected_text(note_names[(state.root_note % 12) as usize])
            .show_ui(ui, |ui| {
                for (idx, &name) in note_names.iter().enumerate() {
                    ui.selectable_value(&mut state.root_note, idx as u8, name);
                }
            });

        ui.label("Scale Type:");
        let scale_types = [
            "Major",
            "Minor",
            "Dorian",
            "Mixolydian",
            "Pentatonic",
            "Harmonic Minor",
            "Blues",
        ];
        egui::ComboBox::from_id_source("piano_roll_scale_combo")
            .selected_text(&state.scale_type)
            .show_ui(ui, |ui| {
                for &st in &scale_types {
                    ui.selectable_value(&mut state.scale_type, st.to_string(), st);
                }
            });

        if ui.button("♪ Transpose to Scale").clicked() {
            push_history(state, &sequence.steps);
            summoner_sequencer::transpose_sequence_to_scale(
                sequence,
                state.root_note,
                &state.scale_type,
            );
        }

        ui.separator();
        let active_pitches: Vec<f64> = sequence
            .steps
            .iter()
            .filter(|s| s.active)
            .map(|s| s.note)
            .collect();
        let current_chord = summoner_sequencer::detect_chord_name_from_notes(&active_pitches);
        ui.label(format!("Detected Chord: {}", current_chord));
    });

    // Header toolbar - Row 6 (Task D2 Piano Roll Parity Tools: Scale Highlight, Ghost Notes, Chord Stamps, Quantize Strength, Humanize, Bottom Lane)
    ui.horizontal_wrapped(|ui| {
        ui.toggle_value(&mut state.highlight_scale, "Scale Highlight");
        ui.toggle_value(&mut state.show_ghost_notes, "Ghost Notes");

        ui.separator();
        ui.label("Stamp:");
        let stamp_options = [
            ("Maj", ChordStamp::MajorTriad),
            ("Min", ChordStamp::MinorTriad),
            ("Dim", ChordStamp::Diminished),
            ("Aug", ChordStamp::Augmented),
            ("Maj7", ChordStamp::Maj7),
            ("Min7", ChordStamp::Min7),
            ("Dom7", ChordStamp::Dom7),
            ("Sus4", ChordStamp::Sus4),
            ("Add9", ChordStamp::Add9),
            ("Min9", ChordStamp::Min9),
        ];
        egui::ComboBox::from_id_source("piano_roll_chord_stamp_combo")
            .selected_text(match state.selected_chord_stamp {
                ChordStamp::MajorTriad => "Maj",
                ChordStamp::MinorTriad => "Min",
                ChordStamp::Diminished => "Dim",
                ChordStamp::Augmented => "Aug",
                ChordStamp::Maj7 => "Maj7",
                ChordStamp::Min7 => "Min7",
                ChordStamp::Dom7 => "Dom7",
                ChordStamp::Sus4 => "Sus4",
                ChordStamp::Add9 => "Add9",
                ChordStamp::Min9 => "Min9",
            })
            .show_ui(ui, |ui| {
                for (name, st) in &stamp_options {
                    ui.selectable_value(&mut state.selected_chord_stamp, *st, *name);
                }
            });
        if ui.button("Stamp").clicked() {
            push_history(state, &sequence.steps);
            let target_idx = state
                .selected_notes
                .iter()
                .copied()
                .next()
                .unwrap_or(state.step_record_head);
            let root_pitch = sequence
                .steps
                .get(target_idx)
                .map(|s| s.note)
                .unwrap_or(60.0);
            stamp_chord_notes(sequence, target_idx, root_pitch, state.selected_chord_stamp);
        }

        ui.separator();
        ui.label("Q%:");
        ui.add(egui::Slider::new(&mut state.quantize_strength, 0.0..=1.0).text("Strength"));
        if ui.button("Q-Strength").clicked() {
            push_history(state, &sequence.steps);
            quantize_notes_with_strength(
                sequence,
                state.snap_division,
                state.quantize_strength,
                &state.selected_notes,
            );
        }

        ui.separator();
        if ui.button("Humanize").clicked() {
            push_history(state, &sequence.steps);
            humanize_notes(
                sequence,
                state.humanize_gate_jitter,
                state.humanize_velocity_jitter,
                state.random_seed,
                &state.selected_notes,
            );
        }

        ui.separator();
        ui.label("Lane:");
        ui.selectable_value(&mut state.bottom_lane_mode, BottomLaneMode::Velocity, "Vel");
        ui.selectable_value(&mut state.bottom_lane_mode, BottomLaneMode::ModWheel, "Mod");
        ui.selectable_value(&mut state.bottom_lane_mode, BottomLaneMode::Volume, "Vol");
        ui.selectable_value(&mut state.bottom_lane_mode, BottomLaneMode::Pan, "Pan");
        ui.selectable_value(
            &mut state.bottom_lane_mode,
            BottomLaneMode::Expression,
            "Exp",
        );
        ui.selectable_value(&mut state.bottom_lane_mode, BottomLaneMode::Sustain, "Sus");
        ui.selectable_value(&mut state.bottom_lane_mode, BottomLaneMode::Timbre, "Tbr");
        ui.selectable_value(
            &mut state.bottom_lane_mode,
            BottomLaneMode::MpePitch,
            "MPE Pitch",
        );
    });

    if state.show_euclidean_popup {
        ui.horizontal(|ui| {
            ui.label("Hits:");
            ui.add(egui::Slider::new(&mut state.euclidean_pulses, 1..=32));
            ui.label("Steps:");
            ui.add(egui::Slider::new(&mut state.euclidean_steps, 1..=32));
            if ui.button("Apply Euclidean Rhythm").clicked() {
                push_history(state, &sequence.steps);
                let rhythm = summoner_sequencer::generative::GenerativeEngine::euclidean_rhythm(
                    state.euclidean_pulses,
                    state.euclidean_steps,
                );
                summoner_sequencer::generative::GenerativeEngine::apply_rhythm_to_sequence(
                    &rhythm,
                    &mut sequence.steps,
                );
            }
        });
        ui.separator();
    }

    if let Some(hc) = harmonic_ctx {
        ui.collapsing("🎼 Real-Time Chord Suggestions", |ui| {
            crate::views::chord_suggestion_panel::show_chord_suggestion_panel(
                ui, hc, sequence, 0.0,
            );
        });
    }

    ui.separator();

    match state.mode {
        PianoRollMode::StepGrid => {
            let step_width = 46.0;
            let step_height = 140.0;

            egui::ScrollArea::horizontal()
                .id_source("piano_roll_step_grid_scroll")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut i = 0;
                        while i < sequence.steps.len() {
                            let step = &mut sequence.steps[i];

                            ui.push_id(("piano_roll_step_col", i), |ui| {
                                ui.allocate_ui(egui::vec2(step_width, step_height), |ui| {
                                    ui.vertical(|ui| {
                                        let mut active = step.gate > 0.0 && !step.muted;
                                        let step_label = if step.muted {
                                            format!("{} 🔇", i + 1)
                                        } else {
                                            format!("{}", i + 1)
                                        };
                                        if ui.toggle_value(&mut active, step_label).changed() {
                                            step.gate = if active { 0.5 } else { 0.0 };
                                            step.active = active;
                                            step.muted = false;
                                        }

                                        ui.add(
                                            egui::Slider::new(&mut step.velocity, 0.0..=1.0)
                                                .orientation(egui::SliderOrientation::Vertical),
                                        );

                                        // Probability display (Step 612)
                                        let prob = step.probability;
                                        let prob_text = if prob < 1.0 {
                                            format!("{:.0}%", prob * 100.0)
                                        } else {
                                            "100%".to_string()
                                        };
                                        ui.label(prob_text);

                                        // Ratchet & Micro-shift indicator (Steps 613-614)
                                        if step.ratchet > 1 || step.micro_shift != 0 {
                                            ui.label(format!(
                                                "r:{} ms:{}",
                                                step.ratchet, step.micro_shift
                                            ));
                                        }
                                        // Param-lock / tracker FX indicator badge
                                        if !step.param_locks.is_empty() {
                                            let summary = step
                                                .param_locks
                                                .iter()
                                                .map(|(k, v)| format!("{k}={v:.2}"))
                                                .collect::<Vec<_>>()
                                                .join(", ");
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "FX:{}",
                                                    step.param_locks.len()
                                                ))
                                                .size(9.0)
                                                .strong()
                                                .color(crate::theme::accent_text(ui)),
                                            )
                                            .on_hover_text(summary);
                                        }

                                        // Mini piano keyboard pitch key preview (Step 449)
                                        let note_label = note_name_for_pitch(
                                            step.note,
                                            tuning.divisions as usize,
                                        );
                                        let btn_color = if step.muted {
                                            egui::Color32::from_gray(60)
                                        } else if state.auto_color_notes {
                                            pitch_to_color(step.note, tuning.divisions as usize)
                                        } else {
                                            egui::Color32::from_rgb(40, 60, 90)
                                        };

                                        let pitch_btn = ui.add(
                                            egui::Button::new(
                                                egui::RichText::new(&note_label)
                                                    .size(10.0)
                                                    .color(egui::Color32::WHITE),
                                            )
                                            .fill(btn_color)
                                            .min_size(egui::vec2(step_width - 4.0, 14.0)),
                                        );
                                        if pitch_btn.clicked() && state.step_record {
                                            state.step_record_head = i;
                                        }
                                    });
                                })
                                .response
                                .context_menu(|ui| {
                                    ui.heading("Step Properties");
                                    ui.checkbox(&mut step.muted, "🔇 Mute Step");
                                    if ui.button("📋 Copy Step").clicked() {
                                        state.copied_step = Some(step.clone());
                                    }
                                    if ui.button("📥 Paste Step").clicked() {
                                        if let Some(ref cs) = state.copied_step {
                                            *step = cs.clone();
                                        }
                                    }
                                    ui.add(
                                        egui::Slider::new(&mut step.ratchet, 1..=16)
                                            .text("Ratchet"),
                                    );
                                    ui.add(
                                        egui::Slider::new(&mut step.micro_shift, -64..=64)
                                            .text("Micro Shift"),
                                    );
                                    ui.add(
                                        egui::Slider::new(&mut step.swing, 0.0..=1.0).text("Swing"),
                                    );

                                    ui.add(
                                        egui::Slider::new(&mut step.pan, -1.0..=1.0).text("Pan"),
                                    );
                                    ui.add(
                                        egui::Slider::new(&mut step.pitch_offset, -100.0..=100.0)
                                            .text("Pitch Cents"),
                                    );
                                    ui.separator();
                                    ui.collapsing("Tracker FX & Param Locks", |ui| {
                                        let mut vol =
                                            step.param_locks.get("fx.vol").copied().unwrap_or(1.0);
                                        if ui
                                            .add(
                                                egui::Slider::new(&mut vol, 0.0..=2.0)
                                                    .text("Vol (Cxx)"),
                                            )
                                            .changed()
                                        {
                                            if (vol - 1.0).abs() < 0.01 {
                                                step.param_locks.remove("fx.vol");
                                            } else {
                                                step.param_locks.insert("fx.vol".into(), vol);
                                            }
                                        }
                                        let mut glide = step
                                            .param_locks
                                            .get("fx.glide")
                                            .copied()
                                            .unwrap_or(0.0);
                                        if ui
                                            .add(
                                                egui::Slider::new(&mut glide, 0.0..=500.0)
                                                    .text("Glide ms (3xx)"),
                                            )
                                            .changed()
                                        {
                                            if glide < 1.0 {
                                                step.param_locks.remove("fx.glide");
                                            } else {
                                                step.param_locks.insert("fx.glide".into(), glide);
                                            }
                                        }
                                        let mut offset = step
                                            .param_locks
                                            .get("fx.offset")
                                            .copied()
                                            .unwrap_or(0.0);
                                        if ui
                                            .add(
                                                egui::Slider::new(&mut offset, 0.0..=0.99)
                                                    .text("Offset (9xx)"),
                                            )
                                            .changed()
                                        {
                                            if offset < 0.005 {
                                                step.param_locks.remove("fx.offset");
                                            } else {
                                                step.param_locks.insert("fx.offset".into(), offset);
                                            }
                                        }
                                        ui.horizontal(|ui| {
                                            ui.label("Arp (0xy):");
                                            let cur_arp = step
                                                .param_locks
                                                .get("fx.arp")
                                                .copied()
                                                .unwrap_or(0.0);
                                            for (code, label) in [
                                                (0.0_f32, "Off"),
                                                (0x37 as f32, "Min"),
                                                (0x47 as f32, "Maj"),
                                                (0x0C as f32, "Oct"),
                                            ] {
                                                let active = (cur_arp - code).abs() < 0.5;
                                                if ui.selectable_label(active, label).clicked() {
                                                    if code == 0.0 {
                                                        step.param_locks.remove("fx.arp");
                                                    } else {
                                                        step.param_locks
                                                            .insert("fx.arp".into(), code);
                                                    }
                                                }
                                            }
                                        });
                                        if !step.param_locks.is_empty()
                                            && ui.button("Clear All Locks").clicked()
                                        {
                                            step.param_locks.clear();
                                        }
                                    });
                                });
                            });
                            i += 1;
                        }
                    });
                });
        }
        PianoRollMode::PianoRoll | PianoRollMode::DrumGrid => {
            let keys_per_octave = (tuning.divisions as usize).max(1);
            let num_octaves = 8;
            let total_keys = keys_per_octave * num_octaves;
            let key_height = 14.0;
            let beat_width = 80.0;
            let num_beats = (sequence.steps.len() as f64 * sequence.step_division).max(16.0) as f32;

            let strip_width = if state.mode == PianoRollMode::DrumGrid {
                80.0
            } else if state.show_hertz {
                48.0
            } else {
                24.0
            };
            let canvas_width = strip_width + (num_beats * beat_width);
            let canvas_height = total_keys as f32 * key_height;
            let grid_max_h = (ui.available_height() - 104.0).max(160.0);

            egui::ScrollArea::both()
                .id_source("piano_roll_canvas_scroll")
                .max_height(grid_max_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let (response, painter) = ui.allocate_painter(
                        egui::vec2(canvas_width, canvas_height),
                        egui::Sense::click_and_drag(),
                    );
                    let canvas_rect = response.rect;

                    // Draw left piano keyboard strip (Step 478 Hz Display mode / Drum Grid mode)
                    for k in 0..total_keys {
                        let y_bottom = canvas_rect.bottom() - (k as f32) * key_height;
                        let y_top = y_bottom - key_height;
                        let key_rect = egui::Rect::from_min_max(
                            egui::pos2(canvas_rect.left(), y_top),
                            egui::pos2(canvas_rect.left() + strip_width, y_bottom),
                        );

                        let pitch_class = k % keys_per_octave;
                        let octave = k / keys_per_octave;
                        let root_pc = harmonic_ctx
                            .map_or(0, |hc| (hc.root_note % keys_per_octave as u16) as usize);
                        let rel_pc = ((pitch_class as i32 - root_pc as i32)
                            .rem_euclid(keys_per_octave as i32))
                            as u16;
                        let is_in_scale =
                            harmonic_ctx.is_none_or(|hc| hc.scale.degrees.contains(&rel_pc));
                        let scale_name =
                            harmonic_ctx.map_or("Chromatic", |hc| hc.scale.name.as_str());

                        let is_black = if keys_per_octave == 12 {
                            matches!(pitch_class, 1 | 3 | 6 | 8 | 10)
                        } else {
                            !pitch_class.is_multiple_of(2)
                        };

                        let bg_color = if is_in_scale {
                            if is_black {
                                egui::Color32::from_rgb(35, 55, 80)
                            } else {
                                egui::Color32::from_rgb(220, 235, 255)
                            }
                        } else {
                            if is_black {
                                egui::Color32::from_gray(18)
                            } else {
                                egui::Color32::from_gray(115)
                            }
                        };
                        painter.rect_filled(key_rect, 0.0, bg_color);

                        let border_stroke = if rel_pc == 0 && is_in_scale {
                            egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(255, 200, 50))
                        } else if is_in_scale {
                            egui::Stroke::new(0.8_f32, egui::Color32::from_rgb(26, 140, 255))
                        } else {
                            egui::Stroke::new(0.5_f32, egui::Color32::from_gray(60))
                        };
                        painter.rect_stroke(key_rect, 0.0, border_stroke);

                        let freq = tuning.note_to_freq(k as f64);
                        if state.mode == PianoRollMode::DrumGrid {
                            painter.text(
                                key_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                drum_pad_name(k),
                                egui::FontId::proportional(8.0),
                                if is_black {
                                    egui::Color32::LIGHT_GRAY
                                } else {
                                    egui::Color32::BLACK
                                },
                            );
                        } else if state.show_hertz {
                            let text_color = if is_black || !is_in_scale {
                                egui::Color32::WHITE
                            } else {
                                egui::Color32::BLACK
                            };
                            painter.text(
                                key_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("{:.0}Hz", freq),
                                egui::FontId::proportional(8.5),
                                text_color,
                            );
                        } else if pitch_class == 0 {
                            let text_color = if is_black || is_in_scale {
                                egui::Color32::BLACK
                            } else {
                                egui::Color32::WHITE
                            };
                            painter.text(
                                key_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                format!("C{}", octave),
                                egui::FontId::proportional(9.0),
                                text_color,
                            );
                        }

                        // Hover tooltip with Hz + note label + scale status
                        let key_interact = ui.interact(
                            key_rect,
                            ui.id().with(("key", k)),
                            egui::Sense::click_and_drag(),
                        );
                        let key_clicked = key_interact.clicked();
                        key_interact.on_hover_text(format!(
                            "Note {} (Oct {}, Deg {}): {:.1} Hz | Scale: {} (In Scale: {})",
                            k,
                            octave,
                            pitch_class,
                            freq,
                            scale_name,
                            if is_in_scale { "Yes" } else { "No" }
                        ));

                        // Step record mode key click (Step 452)
                        if key_clicked && state.step_record {
                            push_history(state, &sequence.steps);
                            let target_step = state.step_record_head % sequence.steps.len();
                            let mut final_pitch = k as f64;
                            if state.lock_scale {
                                final_pitch =
                                    snap_pitch_to_scale(final_pitch, tuning, harmonic_ctx);
                            }
                            sequence.steps[target_step].note = final_pitch;
                            sequence.steps[target_step].active = true;
                            sequence.steps[target_step].gate = 1.0;
                            sequence.steps[target_step].velocity = 0.8;
                            state.step_record_head = (target_step + 1) % sequence.steps.len();
                        }
                    }

                    // Draw background grid lines on piano roll canvas area (x > left + strip_width)
                    let roll_left = canvas_rect.left() + strip_width;
                    let roll_width = canvas_rect.width() - strip_width;

                    // Horizontal key lines and scale highlight (Task D2 + U3.2 per-beat automation)
                    let total_beat_count = (roll_width / beat_width) as usize;
                    if state.highlight_scale && !state.per_beat_scale_guides.is_empty() {
                        for b in 0..total_beat_count.max(1) {
                            let guide = state
                                .per_beat_scale_guides
                                .get(b)
                                .unwrap_or_else(|| state.per_beat_scale_guides.last().unwrap());
                            let col_left = roll_left + b as f32 * beat_width;
                            let col_right = (col_left + beat_width).min(canvas_rect.right());
                            if col_left >= canvas_rect.right() {
                                break;
                            }
                            for k in 0..total_keys {
                                let y_bottom = canvas_rect.bottom() - (k as f32) * key_height;
                                let y_top = y_bottom - key_height;
                                let cell_rect = egui::Rect::from_min_max(
                                    egui::pos2(col_left, y_top),
                                    egui::pos2(col_right, y_bottom),
                                );
                                if guide.scale.contains_pitch(guide.root_note, k) {
                                    painter.rect_filled(
                                        cell_rect,
                                        0.0,
                                        egui::Color32::from_rgba_unmultiplied(35, 75, 120, 32),
                                    );
                                } else if state.show_out_of_scale_shading {
                                    painter.rect_filled(
                                        cell_rect,
                                        0.0,
                                        egui::Color32::from_rgba_unmultiplied(14, 10, 22, 85),
                                    );
                                }
                            }
                            let changed = b == 0
                                || state.per_beat_scale_guides.get(b - 1).is_some_and(|prev| {
                                    prev.root_note != guide.root_note
                                        || prev.scale_name != guide.scale_name
                                });
                            if changed {
                                let root_lbl =
                                    crate::views::automation_lanes::AUTOMATION_ROOT_NOTE_LABELS
                                        [(guide.root_note as usize) % 12];
                                painter.text(
                                    egui::pos2(col_left + 3.0, canvas_rect.top() + 14.0),
                                    egui::Align2::LEFT_TOP,
                                    format!("{root_lbl} {}", guide.scale_name),
                                    egui::FontId::proportional(9.5),
                                    egui::Color32::from_rgb(125, 211, 252),
                                );
                            }
                        }
                        for k in 0..total_keys {
                            let y_bottom = canvas_rect.bottom() - (k as f32) * key_height;
                            painter.line_segment(
                                [
                                    egui::pos2(roll_left, y_bottom),
                                    egui::pos2(canvas_rect.right(), y_bottom),
                                ],
                                egui::Stroke::new(0.5_f32, egui::Color32::from_gray(25)),
                            );
                        }
                    } else {
                        for k in 0..total_keys {
                            let y_bottom = canvas_rect.bottom() - (k as f32) * key_height;
                            let y_top = y_bottom - key_height;
                            let row_rect = egui::Rect::from_min_max(
                                egui::pos2(roll_left, y_top),
                                egui::pos2(canvas_rect.right(), y_bottom),
                            );

                            if state.highlight_scale
                                && state.musical_scale.contains_pitch(state.root_note, k)
                            {
                                painter.rect_filled(
                                    row_rect,
                                    0.0,
                                    egui::Color32::from_rgba_unmultiplied(35, 75, 120, 30),
                                );
                            }

                            painter.line_segment(
                                [
                                    egui::pos2(roll_left, y_bottom),
                                    egui::pos2(canvas_rect.right(), y_bottom),
                                ],
                                egui::Stroke::new(0.5_f32, egui::Color32::from_gray(25)),
                            );
                        }
                    }

                    // Vertical beat grid lines
                    for b in 0..=total_beat_count {
                        let x = roll_left + b as f32 * beat_width;
                        let is_bar = b % 4 == 0;
                        painter.line_segment(
                            [
                                egui::pos2(x, canvas_rect.top()),
                                egui::pos2(x, canvas_rect.bottom()),
                            ],
                            egui::Stroke::new(
                                if is_bar { 1.2_f32 } else { 0.5_f32 },
                                if is_bar {
                                    egui::Color32::from_gray(70)
                                } else {
                                    egui::Color32::from_gray(35)
                                },
                            ),
                        );
                    }

                    // Draw ghost notes from background tracks (Task D2)
                    if state.show_ghost_notes {
                        for gn in &state.ghost_notes {
                            let g_start_x = roll_left + (gn.beat as f32 * beat_width);
                            let g_width = (gn.duration_beats as f32 * beat_width).max(4.0);
                            let g_y_bottom = canvas_rect.bottom() - (gn.pitch as f32 * key_height);
                            let g_y_top = g_y_bottom - key_height;
                            let g_rect = egui::Rect::from_min_max(
                                egui::pos2(g_start_x, g_y_top + 1.0),
                                egui::pos2(g_start_x + g_width, g_y_bottom - 1.0),
                            );
                            painter.rect_filled(
                                g_rect,
                                2.0,
                                egui::Color32::from_rgba_unmultiplied(140, 160, 200, 45),
                            );
                            painter.rect_stroke(
                                g_rect,
                                2.0,
                                egui::Stroke::new(
                                    0.8_f32,
                                    egui::Color32::from_rgba_unmultiplied(160, 180, 220, 80),
                                ),
                            );
                        }
                    }

                    // Loop bracket range selection overlay
                    let loop_start_x = roll_left + (state.loop_start as f32 * beat_width);
                    let loop_end_x = roll_left + (state.loop_end as f32 * beat_width);
                    let loop_rect = egui::Rect::from_min_max(
                        egui::pos2(loop_start_x.max(roll_left), canvas_rect.top()),
                        egui::pos2(
                            loop_end_x.min(canvas_rect.right()),
                            canvas_rect.top() + 12.0,
                        ),
                    );
                    let (loop_fill, loop_text) = if ui.visuals().dark_mode {
                        (
                            egui::Color32::from_rgba_unmultiplied(26, 140, 255, 60),
                            egui::Color32::WHITE,
                        )
                    } else {
                        (
                            egui::Color32::from_rgba_unmultiplied(2, 132, 199, 64),
                            egui::Color32::from_rgb(12, 74, 110),
                        )
                    };
                    painter.rect_filled(loop_rect, 2.0, loop_fill);
                    painter.text(
                        loop_rect.left_center() + egui::vec2(4.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        "🔁 LOOP",
                        egui::FontId::proportional(9.0),
                        loop_text,
                    );

                    // Render notes from sequence
                    let mut note_to_delete: Option<usize> = None;
                    let pointer_pos =
                        ui.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()));

                    for (idx, step) in sequence.steps.iter_mut().enumerate() {
                        if !step.active || step.gate <= 0.0 {
                            continue;
                        }

                        let start_beat = idx as f64 * sequence.step_division;
                        let beat_duration = (step.gate as f64).max(0.1) * sequence.step_division;
                        let k = (step.note.round() as usize).min(total_keys - 1);

                        let note_left = roll_left + (start_beat as f32 * beat_width);
                        let note_right = note_left + (beat_duration as f32 * beat_width);
                        let note_bottom = canvas_rect.bottom() - (k as f32) * key_height;
                        let note_top = note_bottom - key_height;
                        let note_rect = egui::Rect::from_min_max(
                            egui::pos2(note_left, note_top + 1.0),
                            egui::pos2(note_right, note_bottom - 1.0),
                        );

                        let is_selected = state.selected_notes.contains(&idx);
                        let fill_color = if is_selected {
                            egui::Color32::from_rgb(255, 160, 40)
                        } else if state.auto_color_notes {
                            pitch_to_color(step.note, keys_per_octave)
                        } else {
                            egui::Color32::from_rgb(26, 140, 255)
                        };

                        painter.rect_filled(note_rect, 3.0, fill_color);
                        painter.rect_stroke(
                            note_rect,
                            3.0,
                            egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
                        );
                        // Compact amber badge on notes with parameter locks / tracker FX commands
                        if !step.param_locks.is_empty() && note_rect.width() >= 14.0 {
                            painter.text(
                                egui::pos2(note_rect.left() + 3.0, note_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                "P",
                                egui::FontId::proportional(8.5),
                                crate::theme::COLOR_ACCENT,
                            );
                        }

                        // Snapped note guide for out-of-scale pitches under per-beat scale automation (U3.2)
                        if !state.per_beat_scale_guides.is_empty() {
                            let note_beat = start_beat.floor().max(0.0) as usize;
                            let pitch_u8 = k as u8;
                            let snapped = state.snap_pitch_at_beat(note_beat, pitch_u8);
                            if snapped != pitch_u8 {
                                let sk = (snapped as usize).min(total_keys - 1);
                                let s_bottom = canvas_rect.bottom() - (sk as f32) * key_height;
                                let s_top = s_bottom - key_height;
                                let snap_rect = egui::Rect::from_min_max(
                                    egui::pos2(note_left, s_top + 2.0),
                                    egui::pos2(note_right, s_bottom - 2.0),
                                );
                                painter.rect_stroke(
                                    snap_rect,
                                    2.0,
                                    egui::Stroke::new(
                                        1.2_f32,
                                        egui::Color32::from_rgba_unmultiplied(56, 189, 248, 190),
                                    ),
                                );
                            }
                        }

                        // Note drag handle for right edge resizing
                        let handle_rect = egui::Rect::from_min_max(
                            egui::pos2(note_right - 6.0, note_top),
                            egui::pos2(note_right + 2.0, note_bottom),
                        );
                        let handle_interact = ui.interact(
                            handle_rect,
                            ui.id().with(("resize_handle", idx)),
                            egui::Sense::drag(),
                        );
                        if handle_interact.dragged() {
                            let delta_x = handle_interact.drag_delta().x;
                            let delta_beats = (delta_x / beat_width) as f64;
                            let new_gate = (step.gate as f64
                                + (delta_beats / sequence.step_division))
                                .max(0.1);
                            step.gate = new_gate as f32;
                        }

                        // Context menu for note delete / selection
                        let note_interact = ui.interact(
                            note_rect,
                            ui.id().with(("note_rect", idx)),
                            egui::Sense::click(),
                        );
                        if note_interact.clicked() {
                            if !ui.input(|i| i.modifiers.shift) {
                                state.selected_notes.clear();
                            }
                            state.selected_notes.insert(idx);
                        }

                        note_interact.context_menu(|ui| {
                            if ui.button("🗑 Delete Note").clicked() {
                                note_to_delete = Some(idx);
                                ui.close_menu();
                            }
                        });
                    }

                    if let Some(del_idx) = note_to_delete {
                        if del_idx < sequence.steps.len() {
                            push_history(state, &sequence.steps);
                            sequence.steps[del_idx].active = false;
                            sequence.steps[del_idx].gate = 0.0;
                            state.selected_notes.remove(&del_idx);
                        }
                    }

                    // Add note when clicking empty area on canvas
                    if response.clicked() {
                        if let Some(pos) = pointer_pos {
                            if pos.x > roll_left {
                                let rel_x = pos.x - roll_left;
                                let click_beat = (rel_x / beat_width) as f64;
                                let snap = state.snap_division.max(0.01);
                                let snapped_beat = (click_beat / snap).floor() * snap;
                                let step_idx =
                                    (snapped_beat / sequence.step_division).floor() as usize;

                                let y_offset = canvas_rect.bottom() - pos.y;
                                let mut clicked_pitch = (y_offset / key_height).floor() as f64;

                                if state.lock_scale {
                                    clicked_pitch =
                                        snap_pitch_to_scale(clicked_pitch, tuning, harmonic_ctx);
                                }

                                if step_idx < sequence.steps.len() {
                                    push_history(state, &sequence.steps);
                                    sequence.steps[step_idx].note = clicked_pitch;
                                    sequence.steps[step_idx].active = true;
                                    sequence.steps[step_idx].gate = 1.0;
                                    sequence.steps[step_idx].velocity = 0.8;
                                    state.selected_notes.clear();
                                    state.selected_notes.insert(step_idx);

                                    if state.step_record {
                                        state.step_record_head =
                                            (step_idx + 1) % sequence.steps.len();
                                    }
                                }
                            }
                        }
                    }
                });

            ui.add_space(8.0);
            ui.separator();
            let lane_name = match state.bottom_lane_mode {
                BottomLaneMode::Velocity => "Velocity",
                BottomLaneMode::ModWheel => "CC1 Mod Wheel",
                BottomLaneMode::Volume => "CC7 Volume",
                BottomLaneMode::Pan => "CC10 Pan",
                BottomLaneMode::Expression => "CC11 Expression",
                BottomLaneMode::Sustain => "CC64 Sustain",
                BottomLaneMode::Timbre => "CC74 Timbre / Slide",
                BottomLaneMode::MpePitch => "MPE Per-Note Pitch Glide (+/-12 st)",
            };
            ui.label(format!(
                "Lane: {} (Click/Drag = Edit | Shift+Drag = Ramp | Alt+Drag = Prob Ramp)",
                lane_name
            ));

            // Bottom Lane Panel below piano roll canvas (Task D2 + V6.4 MPE Pitch)
            let velocity_panel_height = 60.0;
            let (vel_response, vel_painter) = ui.allocate_painter(
                egui::vec2(canvas_width, velocity_panel_height),
                egui::Sense::click_and_drag(),
            );
            let vel_rect = vel_response.rect;
            vel_painter.rect_filled(vel_rect, 4.0, egui::Color32::from_rgb(18, 18, 24));

            let roll_left = vel_rect.left() + strip_width;
            let step_width_px = sequence.step_division as f32 * beat_width;

            if state.bottom_lane_mode == BottomLaneMode::MpePitch {
                let mpe_rect = egui::Rect::from_min_max(
                    egui::pos2(roll_left, vel_rect.top()),
                    vel_rect.right_bottom(),
                );
                let _ = harmony_mpe::render_mpe_pitch_lane(
                    ui,
                    &mut sequence.steps,
                    mpe_rect,
                    step_width_px,
                );
            } else {
                let mut active_ramp_end: Option<(usize, f32)> = None;

                for (i, step) in sequence.steps.iter_mut().enumerate() {
                    let bar_x = roll_left + (i as f32 * step_width_px);
                    let bar_w = (step_width_px - 2.0).max(4.0);

                    let current_val = match state.bottom_lane_mode {
                        BottomLaneMode::Velocity => step.velocity,
                        BottomLaneMode::Pan => (step.pan + 1.0) * 0.5,
                        _ => step.velocity,
                    };

                    let bar_h = (current_val * (velocity_panel_height - 10.0))
                        .clamp(2.0, velocity_panel_height - 10.0);
                    let bar_rect = egui::Rect::from_min_size(
                        egui::pos2(bar_x, vel_rect.bottom() - 5.0 - bar_h),
                        egui::vec2(bar_w, bar_h),
                    );

                    let bar_color = if !step.active {
                        egui::Color32::from_gray(60)
                    } else {
                        match state.bottom_lane_mode {
                            BottomLaneMode::Velocity => egui::Color32::from_rgb(46, 204, 113),
                            BottomLaneMode::ModWheel => egui::Color32::from_rgb(52, 152, 219),
                            BottomLaneMode::Volume => egui::Color32::from_rgb(241, 196, 15),
                            BottomLaneMode::Pan => egui::Color32::from_rgb(230, 126, 34),
                            BottomLaneMode::Expression => egui::Color32::from_rgb(155, 89, 182),
                            BottomLaneMode::Sustain => egui::Color32::from_rgb(26, 188, 156),
                            BottomLaneMode::Timbre | BottomLaneMode::MpePitch => {
                                egui::Color32::from_rgb(231, 76, 60)
                            }
                        }
                    };
                    vel_painter.rect_filled(bar_rect, 2.0, bar_color);

                    // Drag/Click on velocity panel to adjust velocity or start ramp
                    let bar_col_rect = egui::Rect::from_min_size(
                        egui::pos2(bar_x, vel_rect.top()),
                        egui::vec2(bar_w, velocity_panel_height),
                    );
                    let bar_interact = ui.interact(
                        bar_col_rect,
                        ui.id().with(("vel_bar", i)),
                        egui::Sense::click_and_drag(),
                    );

                    if bar_interact.drag_started() {
                        let is_shift = ui.input(|inp| inp.modifiers.shift);
                        let is_alt = ui.input(|inp| inp.modifiers.alt);
                        if is_shift || is_alt {
                            state.drag_ramp_start = Some((i, step.velocity, step.probability));
                        }
                    }

                    if bar_interact.clicked() || bar_interact.dragged() {
                        if let Some(pos) = ui.input(|inp| inp.pointer.interact_pos()) {
                            let new_val = ((vel_rect.bottom() - 5.0 - pos.y)
                                / (velocity_panel_height - 10.0))
                                .clamp(0.0, 1.0);
                            if ui.input(|inp| inp.modifiers.alt) {
                                step.probability = new_val;
                            } else if !ui.input(|inp| inp.modifiers.shift) {
                                match state.bottom_lane_mode {
                                    BottomLaneMode::Velocity => step.velocity = new_val,
                                    BottomLaneMode::Pan => step.pan = new_val * 2.0 - 1.0,
                                    _ => step.velocity = new_val,
                                }
                            } else {
                                active_ramp_end = Some((i, new_val));
                            }
                        }
                    }
                }

                // Apply Shift+Drag velocity ramp or Alt+Drag probability ramp
                if let (Some((start_i, start_v, start_p)), Some((end_i, end_val))) =
                    (state.drag_ramp_start, active_ramp_end)
                {
                    let is_alt = ui.input(|inp| inp.modifiers.alt);
                    let (min_i, max_i) = (start_i.min(end_i), start_i.max(end_i));
                    let count = (max_i - min_i).max(1);
                    for (offset, step) in sequence.steps[min_i..=max_i].iter_mut().enumerate() {
                        let t = offset as f32 / count as f32;
                        let initial = if is_alt { start_p } else { start_v };
                        let ramp_val = initial + t * (end_val - initial);
                        if is_alt {
                            step.probability = ramp_val.clamp(0.0, 1.0);
                        } else {
                            match state.bottom_lane_mode {
                                BottomLaneMode::Velocity => {
                                    step.velocity = ramp_val.clamp(0.0, 1.0)
                                }
                                BottomLaneMode::Pan => {
                                    step.pan = ramp_val.clamp(0.0, 1.0) * 2.0 - 1.0
                                }
                                _ => step.velocity = ramp_val.clamp(0.0, 1.0),
                            }
                        }
                    }
                }
            }

            if ui.input(|inp| inp.pointer.any_released()) {
                state.drag_ramp_start = None;
            }
        }
    }
}
