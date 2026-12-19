use super::*;

impl SummonerApp {
    pub(super) fn handle_command_palette_and_transport(&mut self, ctx: &egui::Context) {
        // Execute command palette actions
        if let Some(action) = self.command_palette.show(ctx) {
            match action.as_str() {
                "nav_arranger" => self.current_view = ViewMode::Arranger,
                "nav_mixer" => self.current_view = ViewMode::Mixer,
                "nav_performance" => self.current_view = ViewMode::Performance,
                "nav_nodegraph" => {
                    let tid = self.selected_track_id.unwrap_or(1);
                    self.current_view = ViewMode::NodeGraph(tid);
                }
                "transport_play" => {
                    self.transport_running = !self.transport_running;
                    if !self.transport_running && self.recording_all {
                        self.stop_recording_session();
                    }
                }
                "transport_record" => {
                    if self.recording_all {
                        self.stop_recording_session();
                    } else {
                        self.start_recording_session();
                    }
                }
                "panic" => {
                    self.transport_running = false;
                    if self.recording_all {
                        self.stop_recording_session();
                    }
                    self.stage_view.trigger_panic();
                }
                "set_bpm" => {
                    self.project.transport.bpm = 120.0;
                }
                "add_track" => {
                    let next_id = self.project.tracks.len() as u64 + 1;
                    self.project
                        .tracks
                        .push(summoner_project::schema::TrackConfig {
                            id: next_id,
                            name: format!("Track {}", next_id),
                            channels: 2,
                            gain: 1.0,
                            pan: 0.0,
                            muted: false,
                            soloed: false,
                            send_level: 0.0,
                            nodes: Vec::new(),
                            sequence: None,
                            clips: Vec::new(),
                            connections: Vec::new(),
                            tuning_edo: None,
                            tuning_root_hz: None,
                            tuning_scl_path: None,
                            ..Default::default()
                        });
                }
                "render_wav" => {
                    self.export_wav();
                }
                "toggle_patch_browser" => {
                    self.show_patch_browser = !self.show_patch_browser;
                }
                "toggle_high_contrast" => {
                    self.high_contrast_mode = !self.high_contrast_mode;
                    self.status_message = Some(format!(
                        "High Contrast Mode: {}",
                        if self.high_contrast_mode {
                            "Enabled"
                        } else {
                            "Disabled"
                        }
                    ));
                }
                "toggle_reduce_motion" => {
                    self.reduce_motion = !self.reduce_motion;
                    self.status_message = Some(format!(
                        "Reduce Motion Mode: {}",
                        if self.reduce_motion {
                            "Enabled"
                        } else {
                            "Disabled"
                        }
                    ));
                }
                "open_accessibility_settings" => {
                    self.show_accessibility_modal = true;
                }
                "open_audio_driver_settings" => self.show_audio_driver_modal = true,
                "toggle_loudness_meter" => {
                    self.show_loudness_meter_panel = !self.show_loudness_meter_panel;
                }
                "open_mpe_editor" => self.show_mpe_editor_modal = true,
                "open_backup_manager" => self.show_backup_manager_modal = true,
                "open_style_transfer" => self.show_style_transfer_modal = true,
                "open_spectral_eq" => self.show_spectral_eq_modal = true,
                "open_spatial_panner" => self.show_spatial_panner_modal = true,
                "open_sample_editor" => self.show_sample_editor_modal = true,
                "open_theme_customizer" => self.show_theme_customizer_modal = true,
                "toggle_hud_overlay" => self.show_hud_overlay = !self.show_hud_overlay,
                "open_live_macro_rack" => self.show_live_macro_rack_modal = true,
                "open_spectrogram_3d" => self.show_spectrogram_3d_modal = true,
                "open_keybinding_editor" => self.show_keybinding_editor_modal = true,
                "open_meter_bridge" => self.show_meter_bridge_modal = true,
                "open_dpi_scale_panel" => self.show_dpi_scale_panel_modal = true,
                "open_crystal_resonator_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_crystal_resonator_hud();
                }
                "open_glass_armonica_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_glass_armonica_hud();
                }
                "open_hurdy_gurdy_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_hurdy_gurdy_hud();
                }
                "open_trompette_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_trompette_hud();
                }
                "open_hoa5_radar_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_hoa5_radar_hud();
                }
                "open_neural_morph_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_morph_hud();
                }
                "open_stems_export_modal" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_stems_export_modal();
                }
                "open_bowed_string_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_bowed_string_hud();
                }
                "open_shakuhachi_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_shakuhachi_hud();
                }
                "open_sitar_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_sitar_hud();
                }
                "open_turkish_ney_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_turkish_ney_hud();
                }
                "open_steelpan_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_steelpan_hud();
                }
                "open_mbira_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_mbira_hud();
                }
                "open_koto_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_koto_hud();
                }
                "open_gamelan_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_gamelan_hud();
                }
                "open_dulcimer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_dulcimer_hud();
                }
                "open_clavinet_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_clavinet_hud();
                }
                "open_grand_piano_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_grand_piano_hud();
                }
                "open_pipe_organ_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_pipe_organ_hud();
                }
                "open_electric_piano_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_electric_piano_hud();
                }
                "open_tonewheel_organ_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_tonewheel_organ_hud();
                }
                "open_waveguide_brass_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_waveguide_brass_hud();
                }
                "open_vocal_tract_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_vocal_tract_hud();
                }
                "open_rotary_speaker_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_rotary_speaker_hud();
                }
                "open_free_reed_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_free_reed_hud();
                }
                "open_granular_cloud_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_granular_cloud_hud();
                }
                "open_spring_lattice_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spring_lattice_hud();
                }
                "open_waveguide_mesh_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_waveguide_mesh_hud();
                }
                "open_plucked_string_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_plucked_string_hud();
                }
                "open_bellows_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_bellows_hud();
                }
                "open_jawari_bridge_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_jawari_bridge_hud();
                }
                "open_soundboard_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_soundboard_hud();
                }
                "open_sympathetic_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_sympathetic_hud();
                }
                "open_woodwind_jet_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_woodwind_jet_hud();
                }
                "open_tonehole_matrix_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_tonehole_matrix_hud();
                }
                "open_plate_dispersion_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_plate_dispersion_hud();
                }
                "open_membrane_cavity_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_membrane_cavity_hud();
                }
                "open_embouchure_angle_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_embouchure_angle_hud();
                }
                "open_friction_orbit_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_friction_orbit_hud();
                }
                "open_rank_voicing_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_rank_voicing_hud();
                }
                "open_tine_resonator_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_tine_resonator_hud();
                }
                "open_spring_reverb_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spring_reverb_hud();
                }
                "open_comb_resonator_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_comb_resonator_hud();
                }
                "open_wavefront_reflection_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_wavefront_reflection_hud();
                }
                "open_diffractive_propagation_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_diffractive_propagation_hud();
                }
                "open_membrane_resonator_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_membrane_resonator_hud();
                }
                "open_membrane_plate_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_membrane_plate_hud();
                }
                "open_idiophone_spectrum_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_idiophone_spectrum_hud();
                }
                "open_sonar_hydrophone_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_sonar_hydrophone_hud();
                }
                "open_hoa5_binaural_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_hoa5_binaural_hud();
                }
                "open_mpegh_3d_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_mpegh_3d_hud();
                }
                "open_atmos_916_spatializer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_atmos_916_spatializer_hud();
                }
                "open_auro3d_spatializer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_auro3d_spatializer_hud();
                }
                "open_nhk222_spatializer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_nhk222_spatializer_hud();
                }
                "open_wfs_array_spatializer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_wfs_array_spatializer_hud();
                }
                "open_binaural_panner_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_binaural_panner_hud();
                }
                "open_binaural_brir_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_binaural_brir_hud();
                }
                "open_continuous_doppler_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_continuous_doppler_hud();
                }
                "open_spatial_room_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spatial_room_hud();
                }
                "open_rotary_doppler_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_rotary_doppler_hud();
                }
                "open_raytraced_reverb_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_raytraced_reverb_hud();
                }
                "open_atmos_surround_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_atmos_surround_hud();
                }
                "open_atmos_proximity_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_atmos_proximity_hud();
                }
                "open_mpegh_trajectory_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_mpegh_trajectory_hud();
                }
                "open_nhk222_immersion_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_nhk222_immersion_hud();
                }
                "open_hoa4_spatializer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_hoa4_spatializer_hud();
                }
                "open_mpegh_spatializer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_mpegh_spatializer_hud();
                }
                "open_spatial_trajectory_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spatial_trajectory_hud();
                }
                "open_ambisonic_radar_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_ambisonic_radar_hud();
                }
                "open_hoa_spatializer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_hoa_spatializer_hud();
                }
                "open_neural_timbre_morph_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_timbre_morph_hud();
                }
                "open_neural_radiance_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_radiance_hud();
                }
                "open_neural_vocal_stylizer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_vocal_stylizer_hud();
                }
                "open_neural_speech_to_singing_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_speech_to_singing_hud();
                }
                "open_neural_choir_formant_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_choir_formant_hud();
                }
                "open_neural_vocoder_morph_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_vocoder_morph_hud();
                }
                "open_neural_wavetable_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_wavetable_hud();
                }
                "open_neural_phoneme_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_phoneme_hud();
                }
                "open_neural_dereverb_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_dereverb_hud();
                }
                "open_neural_super_resolution_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_super_resolution_hud();
                }
                "open_nam_amp_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_nam_amp_hud();
                }
                "open_neural_inpaint_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_inpaint_hud();
                }
                "open_neural_timbre_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_neural_timbre_hud();
                }
                "open_bitcrusher_morph_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_bitcrusher_morph_hud();
                }
                "open_bbd_chorus_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_bbd_chorus_hud();
                }
                "open_tube_bias_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_tube_bias_hud();
                }
                "open_tape_saturation_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_tape_saturation_hud();
                }
                "open_ladder_filter_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_ladder_filter_hud();
                }
                "open_granular_freeze_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_granular_freeze_hud();
                }
                "open_auto_wah_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_auto_wah_hud();
                }
                "open_formant_filter_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_formant_filter_hud();
                }
                "open_oversampled_limiter_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_oversampled_limiter_hud();
                }
                "open_vari_mu_master_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_vari_mu_master_hud();
                }
                "open_through_zero_flanger_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_through_zero_flanger_hud();
                }
                "open_multitap_delay_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_multitap_delay_hud();
                }
                "open_frequency_shifter_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_frequency_shifter_hud();
                }
                "open_optical_compressor_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_optical_compressor_hud();
                }
                "open_harmonic_exciter_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_harmonic_exciter_hud();
                }
                "open_stereo_widener_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_stereo_widener_hud();
                }
                "open_subharmonic_synth_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_subharmonic_synth_hud();
                }
                "open_tape_flutter_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_tape_flutter_hud();
                }
                "open_transient_designer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_transient_designer_hud();
                }
                "open_upward_compressor_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_upward_compressor_hud();
                }
                "open_resonance_suppressor_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_resonance_suppressor_hud();
                }
                "open_fm_matrix_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_fm_matrix_hud();
                }
                "open_spectral_deesser_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spectral_deesser_hud();
                }
                "open_spectral_matching_eq_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spectral_matching_eq_hud();
                }
                "open_multiband_saturator_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_multiband_saturator_hud();
                }
                "open_multiband_imager_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_multiband_imager_hud();
                }
                "open_multiband_clipper_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_multiband_clipper_hud();
                }
                "open_multiband_expander_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_multiband_expander_hud();
                }
                "open_multiband_decompressor_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_multiband_decompressor_hud();
                }
                "open_dynamic_stereo_width_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_dynamic_stereo_width_hud();
                }
                "open_dynamic_crest_shaper_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_dynamic_crest_shaper_hud();
                }
                "open_linear_phase_crossover_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_linear_phase_crossover_hud();
                }
                "open_parallel_transient_saturator_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view
                        .open_parallel_transient_saturator_hud();
                }
                "open_midside_focuser_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_midside_focuser_hud();
                }
                "open_transient_clipper_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_transient_clipper_hud();
                }
                "open_tape_flux_master_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_tape_flux_master_hud();
                }
                "open_transient_declicker_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_transient_declicker_hud();
                }
                "open_transient_gate_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_transient_gate_hud();
                }
                "open_dialog_gating_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_dialog_gating_hud();
                }
                "open_transient_reconstructor_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_transient_reconstructor_hud();
                }
                "open_transient_unwrapper_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_transient_unwrapper_hud();
                }
                "open_spectral_unmasker_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spectral_unmasker_hud();
                }
                "open_spectral_debleed_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spectral_debleed_hud();
                }
                "open_spectral_reshaper_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spectral_reshaper_hud();
                }
                "open_cassotto_chamber_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_cassotto_chamber_hud();
                }
                "open_zero_gravity_fluid_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_zero_gravity_fluid_hud();
                }
                "open_horn_reflection_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_horn_reflection_hud();
                }
                "open_glottal_pulse_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_glottal_pulse_hud();
                }
                "open_hammer_strike_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_hammer_strike_hud();
                }
                "open_console_emulation_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_console_emulation_hud();
                }
                "open_biwa_sawari_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_biwa_sawari_hud();
                }
                "open_schottky_wavefolder_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_schottky_wavefolder_hud();
                }
                "open_windchest_reservoir_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_windchest_reservoir_hud();
                }
                "open_tape_stop_glitch_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_tape_stop_glitch_hud();
                }
                "open_quantum_bloch_sphere_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_quantum_bloch_sphere_hud();
                }
                "open_chaotic_attractor_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_chaotic_attractor_hud();
                }
                "open_spectrogram_art_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_spectrogram_art_hud();
                }
                "open_bci_eeg_decoder_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_bci_eeg_decoder_hud();
                }
                "open_ring_mod_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_ring_mod_hud();
                }
                "open_dither_quantizer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_dither_quantizer_hud();
                }
                "open_air_reed_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_air_reed_hud();
                }
                "open_stem_separator_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_stem_separator_hud();
                }
                "open_chromatic_tuner_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_chromatic_tuner_hud();
                }
                "open_drum_machine_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_drum_machine_hud();
                }
                "open_live_session_recorder_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_live_session_recorder_hud();
                }
                "open_plugin_host_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_plugin_host_hud();
                }
                "open_ai_autonomous_mastering_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_ai_autonomous_mastering_hud();
                }
                "open_hardware_control_surface_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_hardware_control_surface_hud();
                }
                "open_parametric_eq_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_parametric_eq_hud();
                }
                "open_sfz_sampler_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_sfz_sampler_hud();
                }
                "open_loop_slicer_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_loop_slicer_hud();
                }
                "open_vocoder_matrix_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_vocoder_matrix_hud();
                }
                "open_aether_synth_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_aether_synth_hud();
                }
                "open_polyphase_oversampler_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_polyphase_oversampler_hud();
                }
                "open_simd_poly_wavetable_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_simd_poly_wavetable_hud();
                }
                "open_multiband_compressor_hud" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_multiband_compressor_hud();
                }
                "open_docking_layout" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.status_message =
                        Some("Switched to Modern Studio docking workspace".into());
                }
                "open_patch_matrix" => {
                    let tid = self.selected_track_id.unwrap_or(1);
                    self.current_view = ViewMode::NodeGraph(tid);
                    self.status_message = Some("Opened modular node graph patch matrix".into());
                }
                "open_oscilloscope" => {
                    self.show_rack = true;
                    self.current_view = ViewMode::ModernStudio;
                    self.status_message = Some("Opened live oscilloscope & device rack".into());
                }
                "toggle_transport_bar" => {
                    self.show_rack = !self.show_rack;
                    self.status_message = Some(format!(
                        "Device rack panel: {}",
                        if self.show_rack { "Shown" } else { "Hidden" }
                    ));
                }
                "open_touch_controls" => {
                    self.show_virtual_keyboard = !self.show_virtual_keyboard;
                    self.status_message = Some(format!(
                        "Touch / Virtual MIDI keyboard: {}",
                        if self.show_virtual_keyboard {
                            "Shown"
                        } else {
                            "Hidden"
                        }
                    ));
                }
                "sfz_convert" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_sfz_sampler_hud();
                    self.status_message =
                        Some("Opened SFZ Sampler HUD (CLI: summon convert-sfz)".into());
                }
                "auto_slice" => {
                    self.current_view = ViewMode::ModernStudio;
                    self.award_winning_view.open_loop_slicer_hud();
                    self.status_message =
                        Some("Opened Loop Slicer HUD (CLI: summon auto-slice)".into());
                }
                "load_preset" => {
                    self.show_patch_browser = true;
                    self.status_message = Some("Opened Patch & Preset Browser (Ctrl+B)".into());
                }
                "export_clap" => {
                    self.status_message = Some(
                        "Export CLAP plugin via CLI: summon export-clap <project.toml> <out_dir>"
                            .into(),
                    );
                }
                "toggle_simd" => {
                    self.status_message = Some(
                        "SIMD vectorization is managed automatically at compile/runtime".into(),
                    );
                }
                action_str if action_str.starts_with("add_node_") => {
                    let raw_kind = &action_str["add_node_".len()..];
                    if let Some(&matched_kind) = summoner_core::node::KNOWN_NODE_TYPES
                        .iter()
                        .find(|&&k| k.to_lowercase() == raw_kind)
                    {
                        let tid = self.selected_track_id.unwrap_or(1);
                        if let Some(track) = self.project.tracks.iter_mut().find(|t| t.id == tid) {
                            track.nodes.push(summoner_project::schema::NodeConfig {
                                kind: matched_kind.to_string(),
                                params: std::collections::HashMap::new(),
                                plugin_state: None,
                            });
                            self.sync_track_to_graph(tid);
                            self.rebuild_preview_runner();
                            self.commit_current_state(&format!("Add node {}", matched_kind));
                            self.current_view = ViewMode::NodeGraph(tid);
                        }
                    }
                }
                _ => {}
            }
        }

        // Advance playhead beat when transport is running & apply/record automation
        if self.transport_running {
            let dt = ctx.input(|i| i.stable_dt) as f64;
            let delta_beat = dt * (self.project.transport.bpm / 60.0);
            self.playhead_beat += delta_beat;
            self.current_beat = self.playhead_beat;

            if self.recording_all {
                self.automation_timeline
                    .record_beat(&mut self.automation_registry, self.current_beat);
            } else {
                self.automation_timeline
                    .apply_beat(&self.automation_registry, self.current_beat);
            }

            // Real-time DSP rendering, input/MIDI capture, and oscilloscope streaming
            let sample_rate = self.project.transport.sample_rate.max(1);
            let frames = ((dt * sample_rate as f64).round() as usize).clamp(16, 1024);

            if let Some(ref engine) = self.audio_engine {
                self.cpu_usage = engine.cpu_load_pct();
                while let Some(ev) = engine.try_recv_midi() {
                    self.midi_recorder
                        .process_event(ev.event, self.playhead_beat);
                }
                if self.recording_all {
                    let mut interleaved_in = [0.0f32; 2048];
                    let popped = engine.read_input_samples(&mut interleaved_in[..frames * 2]);
                    let popped_frames = popped / 2;
                    if popped_frames > 0 {
                        let mut in_l = [0.0f32; 1024];
                        let mut in_r = [0.0f32; 1024];
                        for f in 0..popped_frames {
                            in_l[f] = interleaved_in[f * 2];
                            in_r[f] = interleaved_in[f * 2 + 1];
                        }
                        let fpb = (sample_rate as f64 * 60.0) / self.project.transport.bpm.max(1.0);
                        let cur_frame = (self.playhead_beat * fpb).round().max(0.0) as u64;
                        self.audio_recorder.process_input_block(
                            cur_frame,
                            &in_l[..popped_frames],
                            &in_r[..popped_frames],
                        );
                    }
                }
                let mut out_drain = [0.0f32; 1024];
                let _ = engine.read_output_samples(&mut out_drain[..frames]);
            }

            let fpb = (sample_rate as f64 * 60.0) / self.project.transport.bpm.max(1.0);
            let frame_pos = (self.playhead_beat * fpb).round().max(0.0) as u64;
            let mut proc_ctx = summoner_core::node::ProcessContext::new(
                sample_rate,
                self.project.transport.bpm,
                frame_pos,
            );
            proc_ctx.param_bus = Some(Arc::clone(&self.param_bus));
            let mut out_l = [0.0f32; 1024];
            let mut out_r = [0.0f32; 1024];
            self.preview_runner.process_block(
                frames,
                &proc_ctx,
                &mut [&mut out_l[..frames], &mut out_r[..frames]],
            );

            for (idx, track) in self.project.tracks.iter().enumerate() {
                if !track.muted {
                    if let Some(osc) = self.oscilloscope_buffers.get(&track.id) {
                        if let Some(buf) = self.preview_runner.track_buffer_left(idx) {
                            for &sample in &buf[..frames] {
                                osc.write_sample(sample);
                            }
                        }
                    }
                }
            }
        }

        // Tier 20 auto-save check (Step 414)
        self.check_auto_save();
    }
}
