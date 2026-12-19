use super::*;

pub(super) fn show_piano_roll_toolbar(
    ui: &mut egui::Ui,
    sequence: &mut SequenceConfig,
    tuning: &EdoTuning,
    state: &mut PianoRollState,
    harmonic_ctx: Option<&HarmonicContext>,
) {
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
}
