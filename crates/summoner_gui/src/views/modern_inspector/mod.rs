// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// AGPLv3 License

//! Modern Right Sidebar Inspector for Track/Clip Properties & Microtonal Tuning.

#[cfg(feature = "gui")]
use eframe::egui::{self, Color32, FontId, RichText, Rounding, Stroke};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModernInspectorState {
    pub target_name: String,
    #[serde(default)]
    pub selected_node_kind: Option<String>,
    #[serde(default)]
    pub node_param_values: std::collections::HashMap<String, f32>,
    pub gain_db: f32,
    pub pan_val: f32,
    pub is_muted: bool,
    pub is_soloed: bool,
    pub is_armed: bool,
    pub scale_name: String,
    pub scale_ratio_num: i32,
    pub scale_ratio_den: i32,
    pub root_ratio: f32,
    pub octave_offset: i32,
    pub is_collapsed: bool,
    #[serde(default)]
    pub requested_automation_param: Option<String>,
    #[serde(default)]
    pub chain_devices: Vec<crate::views::modern_device_rack::RackChainDeviceVisual>,
    #[serde(default)]
    pub selected_chain_idx: usize,
    #[serde(default)]
    pub phase_inverted: bool,
    #[serde(default)]
    pub input_trim_db: f32,
    #[serde(default)]
    pub requested_open_crystal_hud: bool,
    #[serde(default)]
    pub requested_open_armonica_hud: bool,
    #[serde(default)]
    pub requested_open_hurdy_gurdy_hud: bool,
    #[serde(default)]
    pub requested_open_trompette_hud: bool,
    #[serde(default)]
    pub requested_open_hoa5_radar_hud: bool,
    #[serde(default)]
    pub requested_open_neural_morph_hud: bool,
    #[serde(default)]
    pub requested_open_stems_export_modal: bool,
    #[serde(default)]
    pub requested_open_bowed_string_hud: bool,
    #[serde(default)]
    pub requested_open_shakuhachi_hud: bool,
    #[serde(default)]
    pub requested_open_sitar_hud: bool,
    #[serde(default)]
    pub requested_open_turkish_ney_hud: bool,
    #[serde(default)]
    pub requested_open_steelpan_hud: bool,
    #[serde(default)]
    pub requested_open_mbira_hud: bool,
    #[serde(default)]
    pub requested_open_koto_hud: bool,
    #[serde(default)]
    pub requested_open_gamelan_hud: bool,
    #[serde(default)]
    pub requested_open_dulcimer_hud: bool,
    #[serde(default)]
    pub requested_open_clavinet_hud: bool,
    #[serde(default)]
    pub requested_open_grand_piano_hud: bool,
    #[serde(default)]
    pub requested_open_pipe_organ_hud: bool,
    #[serde(default)]
    pub requested_open_electric_piano_hud: bool,
    #[serde(default)]
    pub requested_open_tonewheel_organ_hud: bool,
    #[serde(default)]
    pub requested_open_waveguide_brass_hud: bool,
    #[serde(default)]
    pub requested_open_vocal_tract_hud: bool,
    #[serde(default)]
    pub requested_open_rotary_speaker_hud: bool,
    #[serde(default)]
    pub requested_open_free_reed_hud: bool,
    #[serde(default)]
    pub requested_open_granular_cloud_hud: bool,
    #[serde(default)]
    pub requested_open_spring_lattice_hud: bool,
    #[serde(default)]
    pub requested_open_waveguide_mesh_hud: bool,
    #[serde(default)]
    pub requested_open_plucked_string_hud: bool,
    #[serde(default)]
    pub requested_open_bellows_hud: bool,
    #[serde(default)]
    pub requested_open_jawari_bridge_hud: bool,
    #[serde(default)]
    pub requested_open_soundboard_hud: bool,
    #[serde(default)]
    pub requested_open_sympathetic_hud: bool,
    #[serde(default)]
    pub requested_open_woodwind_jet_hud: bool,
    #[serde(default)]
    pub requested_open_tonehole_matrix_hud: bool,
    #[serde(default)]
    pub requested_open_plate_dispersion_hud: bool,
    #[serde(default)]
    pub requested_open_membrane_cavity_hud: bool,
    #[serde(default)]
    pub requested_open_embouchure_angle_hud: bool,
    #[serde(default)]
    pub requested_open_friction_orbit_hud: bool,
    #[serde(default)]
    pub requested_open_rank_voicing_hud: bool,
    #[serde(default)]
    pub requested_open_tine_resonator_hud: bool,
    #[serde(default)]
    pub requested_open_spring_reverb_hud: bool,
    #[serde(default)]
    pub requested_open_comb_resonator_hud: bool,
    #[serde(default)]
    pub requested_open_wavefront_reflection_hud: bool,
    #[serde(default)]
    pub requested_open_diffractive_propagation_hud: bool,
    #[serde(default)]
    pub requested_open_membrane_resonator_hud: bool,
    #[serde(default)]
    pub requested_open_membrane_plate_hud: bool,
    #[serde(default)]
    pub requested_open_idiophone_spectrum_hud: bool,
    #[serde(default)]
    pub requested_open_sonar_hydrophone_hud: bool,
    #[serde(default)]
    pub requested_open_hoa5_binaural_hud: bool,
    #[serde(default)]
    pub requested_open_mpegh_3d_hud: bool,
    #[serde(default)]
    pub requested_open_atmos_916_hud: bool,
    #[serde(default)]
    pub requested_open_auro3d_hud: bool,
    #[serde(default)]
    pub requested_open_nhk222_hud: bool,
    #[serde(default)]
    pub requested_open_wfs_array_hud: bool,
    #[serde(default)]
    pub requested_open_binaural_panner_hud: bool,
    #[serde(default)]
    pub requested_open_binaural_brir_hud: bool,
    #[serde(default)]
    pub requested_open_continuous_doppler_hud: bool,
    #[serde(default)]
    pub requested_open_spatial_room_hud: bool,
    #[serde(default)]
    pub requested_open_rotary_doppler_hud: bool,
    #[serde(default)]
    pub requested_open_raytraced_reverb_hud: bool,
    #[serde(default)]
    pub requested_open_atmos_surround_hud: bool,
    #[serde(default)]
    pub requested_open_atmos_proximity_hud: bool,
    #[serde(default)]
    pub requested_open_mpegh_trajectory_hud: bool,
    #[serde(default)]
    pub requested_open_nhk222_immersion_hud: bool,
    #[serde(default)]
    pub requested_open_hoa4_spatializer_hud: bool,
    #[serde(default)]
    pub requested_open_mpegh_spatializer_hud: bool,
    #[serde(default)]
    pub requested_open_spatial_trajectory_hud: bool,
    #[serde(default)]
    pub requested_open_ambisonic_radar_hud: bool,
    #[serde(default)]
    pub requested_open_hoa_spatializer_hud: bool,
    #[serde(default)]
    pub requested_open_neural_timbre_morph_hud: bool,
    #[serde(default)]
    pub requested_open_neural_radiance_hud: bool,
    #[serde(default)]
    pub requested_open_neural_vocal_stylizer_hud: bool,
    #[serde(default)]
    pub requested_open_neural_speech_to_singing_hud: bool,
    #[serde(default)]
    pub requested_open_neural_choir_formant_hud: bool,
    #[serde(default)]
    pub requested_open_neural_vocoder_morph_hud: bool,
    #[serde(default)]
    pub requested_open_neural_wavetable_hud: bool,
    #[serde(default)]
    pub requested_open_neural_phoneme_hud: bool,
    #[serde(default)]
    pub requested_open_neural_dereverb_hud: bool,
    #[serde(default)]
    pub requested_open_neural_super_resolution_hud: bool,
    #[serde(default)]
    pub requested_open_nam_amp_hud: bool,
    #[serde(default)]
    pub requested_open_neural_inpaint_hud: bool,
    #[serde(default)]
    pub requested_open_neural_timbre_hud: bool,
    #[serde(default)]
    pub requested_open_bitcrusher_morph_hud: bool,
    #[serde(default)]
    pub requested_open_bbd_chorus_hud: bool,
    #[serde(default)]
    pub requested_open_tube_bias_hud: bool,
    #[serde(default)]
    pub requested_open_tape_saturation_hud: bool,
    #[serde(default)]
    pub requested_open_ladder_filter_hud: bool,
    #[serde(default)]
    pub requested_open_granular_freeze_hud: bool,
    #[serde(default)]
    pub requested_open_auto_wah_hud: bool,
    #[serde(default)]
    pub requested_open_formant_filter_hud: bool,
    #[serde(default)]
    pub requested_open_oversampled_limiter_hud: bool,
    #[serde(default)]
    pub requested_open_vari_mu_master_hud: bool,
    #[serde(default)]
    pub requested_open_through_zero_flanger_hud: bool,
    #[serde(default)]
    pub requested_open_multitap_delay_hud: bool,
    #[serde(default)]
    pub requested_open_frequency_shifter_hud: bool,
    #[serde(default)]
    pub requested_open_optical_compressor_hud: bool,
    #[serde(default)]
    pub requested_open_harmonic_exciter_hud: bool,
    #[serde(default)]
    pub requested_open_stereo_widener_hud: bool,
    #[serde(default)]
    pub requested_open_subharmonic_synth_hud: bool,
    #[serde(default)]
    pub requested_open_tape_flutter_hud: bool,
    #[serde(default)]
    pub requested_open_transient_designer_hud: bool,
    #[serde(default)]
    pub requested_open_upward_compressor_hud: bool,
    #[serde(default)]
    pub requested_open_resonance_suppressor_hud: bool,
    #[serde(default)]
    pub requested_open_fm_matrix_hud: bool,
    #[serde(default)]
    pub requested_open_spectral_deesser_hud: bool,
    #[serde(default)]
    pub requested_open_spectral_matching_eq_hud: bool,
    #[serde(default)]
    pub requested_open_multiband_saturator_hud: bool,
    #[serde(default)]
    pub requested_open_multiband_imager_hud: bool,
    #[serde(default)]
    pub requested_open_multiband_clipper_hud: bool,
    #[serde(default)]
    pub requested_open_multiband_expander_hud: bool,
    #[serde(default)]
    pub requested_open_multiband_decompressor_hud: bool,
    #[serde(default)]
    pub requested_open_dynamic_stereo_width_hud: bool,
    #[serde(default)]
    pub requested_open_dynamic_crest_shaper_hud: bool,
    #[serde(default)]
    pub requested_open_linear_phase_crossover_hud: bool,
    #[serde(default)]
    pub requested_open_parallel_transient_saturator_hud: bool,
    #[serde(default)]
    pub requested_open_midside_focuser_hud: bool,
    #[serde(default)]
    pub requested_open_transient_clipper_hud: bool,
    #[serde(default)]
    pub requested_open_tape_flux_master_hud: bool,
    #[serde(default)]
    pub requested_open_transient_declicker_hud: bool,
    #[serde(default)]
    pub requested_open_transient_gate_hud: bool,
    #[serde(default)]
    pub requested_open_dialog_gating_hud: bool,
    #[serde(default)]
    pub requested_open_transient_reconstructor_hud: bool,
    #[serde(default)]
    pub requested_open_transient_unwrapper_hud: bool,
    #[serde(default)]
    pub requested_open_spectral_unmasker_hud: bool,
    #[serde(default)]
    pub requested_open_spectral_debleed_hud: bool,
    #[serde(default)]
    pub requested_open_spectral_reshaper_hud: bool,
    #[serde(default)]
    pub requested_open_cassotto_chamber_hud: bool,
    #[serde(default)]
    pub requested_open_zero_gravity_fluid_hud: bool,
    #[serde(default)]
    pub requested_open_horn_reflection_hud: bool,
    #[serde(default)]
    pub requested_open_glottal_pulse_hud: bool,
    #[serde(default)]
    pub requested_open_hammer_strike_hud: bool,
    #[serde(default)]
    pub requested_open_console_emulation_hud: bool,
    #[serde(default)]
    pub requested_open_biwa_sawari_hud: bool,
    #[serde(default)]
    pub requested_open_schottky_wavefolder_hud: bool,
    #[serde(default)]
    pub requested_open_windchest_reservoir_hud: bool,
    #[serde(default)]
    pub requested_open_tape_stop_glitch_hud: bool,
    #[serde(default)]
    pub requested_open_quantum_bloch_sphere_hud: bool,
    #[serde(default)]
    pub requested_open_chaotic_attractor_hud: bool,
    #[serde(default)]
    pub requested_open_spectrogram_art_hud: bool,
    #[serde(default)]
    pub requested_open_bci_eeg_decoder_hud: bool,
    #[serde(default)]
    pub requested_open_ring_mod_hud: bool,
    #[serde(default)]
    pub requested_open_dither_quantizer_hud: bool,
    #[serde(default)]
    pub requested_open_air_reed_hud: bool,
    #[serde(default)]
    pub requested_open_stem_separator_hud: bool,
    #[serde(default)]
    pub requested_open_chromatic_tuner_hud: bool,
    #[serde(default)]
    pub requested_open_drum_machine_hud: bool,
    #[serde(default)]
    pub requested_open_live_session_recorder_hud: bool,
    #[serde(default)]
    pub requested_open_plugin_host_hud: bool,
    #[serde(default)]
    pub requested_open_ai_autonomous_mastering_hud: bool,
    #[serde(default)]
    pub requested_open_hardware_control_surface_hud: bool,
    #[serde(default)]
    pub requested_open_parametric_eq_hud: bool,
    #[serde(default)]
    pub requested_open_sfz_sampler_hud: bool,
    #[serde(default)]
    pub requested_open_aether_synth_hud: bool,
    #[serde(default)]
    pub requested_open_polyphase_oversampler_hud: bool,
    #[serde(default)]
    pub requested_open_simd_poly_wavetable_hud: bool,
    #[serde(default)]
    pub requested_open_multiband_compressor_hud: bool,
    #[serde(default)]
    pub requested_open_true_peak_limiter_hud: bool,
    #[serde(default)]
    pub requested_open_modal_synthesis_hud: bool,
    /// Track voice-allocation mode projected from `summoner_project::TrackConfig::voice_mode`.
    #[serde(default)]
    pub voice_mode: summoner_project::schema::VoiceMode,
    /// Ephemeral mutation request routed back into `summoner_project::TrackConfig::voice_mode`.
    #[serde(skip)]
    pub requested_voice_mode_change: Option<summoner_project::schema::VoiceMode>,
}

impl Default for ModernInspectorState {
    fn default() -> Self {
        Self {
            target_name: "Synth 1".to_string(),
            selected_node_kind: Some("AetherSynth".to_string()),
            node_param_values: std::collections::HashMap::new(),
            gain_db: 0.0,
            pan_val: 0.0,
            is_muted: false,
            is_soloed: false,
            is_armed: true,
            phase_inverted: false,
            input_trim_db: 0.0,
            scale_name: "A Minor Pentatonic".to_string(),
            scale_ratio_num: 1,
            scale_ratio_den: 1,
            root_ratio: 1.0,
            octave_offset: -1,
            is_collapsed: false,
            requested_automation_param: None,
            chain_devices: Vec::new(),
            selected_chain_idx: 0,
            requested_open_crystal_hud: false,
            requested_open_armonica_hud: false,
            requested_open_hurdy_gurdy_hud: false,
            requested_open_trompette_hud: false,
            requested_open_hoa5_radar_hud: false,
            requested_open_neural_morph_hud: false,
            requested_open_stems_export_modal: false,
            requested_open_bowed_string_hud: false,
            requested_open_shakuhachi_hud: false,
            requested_open_sitar_hud: false,
            requested_open_turkish_ney_hud: false,
            requested_open_steelpan_hud: false,
            requested_open_mbira_hud: false,
            requested_open_koto_hud: false,
            requested_open_gamelan_hud: false,
            requested_open_dulcimer_hud: false,
            requested_open_clavinet_hud: false,
            requested_open_grand_piano_hud: false,
            requested_open_pipe_organ_hud: false,
            requested_open_electric_piano_hud: false,
            requested_open_tonewheel_organ_hud: false,
            requested_open_waveguide_brass_hud: false,
            requested_open_vocal_tract_hud: false,
            requested_open_rotary_speaker_hud: false,
            requested_open_free_reed_hud: false,
            requested_open_granular_cloud_hud: false,
            requested_open_spring_lattice_hud: false,
            requested_open_waveguide_mesh_hud: false,
            requested_open_plucked_string_hud: false,
            requested_open_bellows_hud: false,
            requested_open_jawari_bridge_hud: false,
            requested_open_soundboard_hud: false,
            requested_open_sympathetic_hud: false,
            requested_open_woodwind_jet_hud: false,
            requested_open_tonehole_matrix_hud: false,
            requested_open_plate_dispersion_hud: false,
            requested_open_membrane_cavity_hud: false,
            requested_open_embouchure_angle_hud: false,
            requested_open_friction_orbit_hud: false,
            requested_open_rank_voicing_hud: false,
            requested_open_tine_resonator_hud: false,
            requested_open_spring_reverb_hud: false,
            requested_open_comb_resonator_hud: false,
            requested_open_wavefront_reflection_hud: false,
            requested_open_diffractive_propagation_hud: false,
            requested_open_membrane_resonator_hud: false,
            requested_open_membrane_plate_hud: false,
            requested_open_idiophone_spectrum_hud: false,
            requested_open_sonar_hydrophone_hud: false,
            requested_open_hoa5_binaural_hud: false,
            requested_open_mpegh_3d_hud: false,
            requested_open_atmos_916_hud: false,
            requested_open_auro3d_hud: false,
            requested_open_nhk222_hud: false,
            requested_open_wfs_array_hud: false,
            requested_open_binaural_panner_hud: false,
            requested_open_binaural_brir_hud: false,
            requested_open_continuous_doppler_hud: false,
            requested_open_spatial_room_hud: false,
            requested_open_rotary_doppler_hud: false,
            requested_open_raytraced_reverb_hud: false,
            requested_open_atmos_surround_hud: false,
            requested_open_atmos_proximity_hud: false,
            requested_open_mpegh_trajectory_hud: false,
            requested_open_nhk222_immersion_hud: false,
            requested_open_hoa4_spatializer_hud: false,
            requested_open_mpegh_spatializer_hud: false,
            requested_open_spatial_trajectory_hud: false,
            requested_open_ambisonic_radar_hud: false,
            requested_open_hoa_spatializer_hud: false,
            requested_open_neural_timbre_morph_hud: false,
            requested_open_neural_radiance_hud: false,
            requested_open_neural_vocal_stylizer_hud: false,
            requested_open_neural_speech_to_singing_hud: false,
            requested_open_neural_choir_formant_hud: false,
            requested_open_neural_vocoder_morph_hud: false,
            requested_open_neural_wavetable_hud: false,
            requested_open_neural_phoneme_hud: false,
            requested_open_neural_dereverb_hud: false,
            requested_open_neural_super_resolution_hud: false,
            requested_open_nam_amp_hud: false,
            requested_open_neural_inpaint_hud: false,
            requested_open_neural_timbre_hud: false,
            requested_open_bitcrusher_morph_hud: false,
            requested_open_bbd_chorus_hud: false,
            requested_open_tube_bias_hud: false,
            requested_open_tape_saturation_hud: false,
            requested_open_ladder_filter_hud: false,
            requested_open_granular_freeze_hud: false,
            requested_open_auto_wah_hud: false,
            requested_open_formant_filter_hud: false,
            requested_open_oversampled_limiter_hud: false,
            requested_open_vari_mu_master_hud: false,
            requested_open_through_zero_flanger_hud: false,
            requested_open_multitap_delay_hud: false,
            requested_open_frequency_shifter_hud: false,
            requested_open_optical_compressor_hud: false,
            requested_open_harmonic_exciter_hud: false,
            requested_open_stereo_widener_hud: false,
            requested_open_subharmonic_synth_hud: false,
            requested_open_tape_flutter_hud: false,
            requested_open_transient_designer_hud: false,
            requested_open_upward_compressor_hud: false,
            requested_open_resonance_suppressor_hud: false,
            requested_open_fm_matrix_hud: false,
            requested_open_spectral_deesser_hud: false,
            requested_open_spectral_matching_eq_hud: false,
            requested_open_multiband_saturator_hud: false,
            requested_open_multiband_imager_hud: false,
            requested_open_multiband_clipper_hud: false,
            requested_open_multiband_expander_hud: false,
            requested_open_multiband_decompressor_hud: false,
            requested_open_dynamic_stereo_width_hud: false,
            requested_open_dynamic_crest_shaper_hud: false,
            requested_open_linear_phase_crossover_hud: false,
            requested_open_parallel_transient_saturator_hud: false,
            requested_open_midside_focuser_hud: false,
            requested_open_transient_clipper_hud: false,
            requested_open_tape_flux_master_hud: false,
            requested_open_transient_declicker_hud: false,
            requested_open_transient_gate_hud: false,
            requested_open_dialog_gating_hud: false,
            requested_open_transient_reconstructor_hud: false,
            requested_open_transient_unwrapper_hud: false,
            requested_open_spectral_unmasker_hud: false,
            requested_open_spectral_debleed_hud: false,
            requested_open_spectral_reshaper_hud: false,
            requested_open_cassotto_chamber_hud: false,
            requested_open_zero_gravity_fluid_hud: false,
            requested_open_horn_reflection_hud: false,
            requested_open_glottal_pulse_hud: false,
            requested_open_hammer_strike_hud: false,
            requested_open_console_emulation_hud: false,
            requested_open_biwa_sawari_hud: false,
            requested_open_schottky_wavefolder_hud: false,
            requested_open_windchest_reservoir_hud: false,
            requested_open_tape_stop_glitch_hud: false,
            requested_open_quantum_bloch_sphere_hud: false,
            requested_open_chaotic_attractor_hud: false,
            requested_open_spectrogram_art_hud: false,
            requested_open_bci_eeg_decoder_hud: false,
            requested_open_ring_mod_hud: false,
            requested_open_dither_quantizer_hud: false,
            requested_open_air_reed_hud: false,
            requested_open_stem_separator_hud: false,
            requested_open_chromatic_tuner_hud: false,
            requested_open_drum_machine_hud: false,
            requested_open_live_session_recorder_hud: false,
            requested_open_plugin_host_hud: false,
            requested_open_ai_autonomous_mastering_hud: false,
            requested_open_hardware_control_surface_hud: false,
            requested_open_parametric_eq_hud: false,
            requested_open_sfz_sampler_hud: false,
            requested_open_aether_synth_hud: false,
            requested_open_polyphase_oversampler_hud: false,
            requested_open_simd_poly_wavetable_hud: false,
            requested_open_multiband_compressor_hud: false,
            requested_open_true_peak_limiter_hud: false,
            requested_open_modal_synthesis_hud: false,
            voice_mode: summoner_project::schema::VoiceMode::Poly,
            requested_voice_mode_change: None,
        }
    }
}

impl ModernInspectorState {
    /// Ensure the chain has at least one device matching the currently selected node kind.
    pub fn ensure_chain(&mut self) {
        if self.chain_devices.is_empty() {
            let kind = self
                .selected_node_kind
                .clone()
                .unwrap_or_else(|| "AetherSynth".to_string());
            let name = self.target_name.clone();
            self.chain_devices
                .push(crate::views::modern_device_rack::RackChainDeviceVisual {
                    kind,
                    display_name: name,
                    is_bypassed: false,
                });
            self.selected_chain_idx = 0;
        }
    }

    /// Select a device slot in the track chain.
    pub fn select_device(&mut self, idx: usize) -> bool {
        self.ensure_chain();
        if idx < self.chain_devices.len() {
            self.selected_chain_idx = idx;
            let dev = &self.chain_devices[idx];
            self.selected_node_kind = Some(dev.kind.clone());
            self.target_name = dev.display_name.clone();
            true
        } else {
            false
        }
    }

    /// Add a new DSP device module to the end of the track chain and select it.
    pub fn add_device(&mut self, kind: &str, display_name: &str) -> usize {
        self.ensure_chain();
        self.chain_devices
            .push(crate::views::modern_device_rack::RackChainDeviceVisual {
                kind: kind.to_string(),
                display_name: display_name.to_string(),
                is_bypassed: false,
            });
        let new_idx = self.chain_devices.len() - 1;
        self.select_device(new_idx);
        new_idx
    }

    /// Remove a DSP device from the chain (keeping at least 1 device).
    pub fn remove_device(&mut self, idx: usize) -> bool {
        self.ensure_chain();
        if self.chain_devices.len() > 1 && idx < self.chain_devices.len() {
            self.chain_devices.remove(idx);
            if self.selected_chain_idx >= self.chain_devices.len() {
                self.selected_chain_idx = self.chain_devices.len() - 1;
            }
            let sel = self.selected_chain_idx;
            self.select_device(sel);
            true
        } else {
            false
        }
    }

    /// Move a device within the chain from `from` to `to`.
    pub fn move_device(&mut self, from: usize, to: usize) -> bool {
        self.ensure_chain();
        if from < self.chain_devices.len() && to < self.chain_devices.len() && from != to {
            let dev = self.chain_devices.remove(from);
            self.chain_devices.insert(to, dev);
            self.selected_chain_idx = to;
            true
        } else {
            false
        }
    }

    /// Toggle bypass state for a device in the chain.
    pub fn toggle_device_bypass(&mut self, idx: usize) -> bool {
        self.ensure_chain();
        if let Some(dev) = self.chain_devices.get_mut(idx) {
            dev.is_bypassed = !dev.is_bypassed;
            true
        } else {
            false
        }
    }

    /// Get kind of active device.
    pub fn selected_device_kind(&self) -> Option<&str> {
        self.chain_devices
            .get(self.selected_chain_idx)
            .map(|d| d.kind.as_str())
            .or(self.selected_node_kind.as_deref())
    }

    /// Get name of active device.
    pub fn selected_device_name(&self) -> Option<&str> {
        self.chain_devices
            .get(self.selected_chain_idx)
            .map(|d| d.display_name.as_str())
            .or(Some(&self.target_name))
    }

    /// Check if active device is bypassed.
    pub fn is_selected_bypassed(&self) -> bool {
        self.chain_devices
            .get(self.selected_chain_idx)
            .map(|d| d.is_bypassed)
            .unwrap_or(false)
    }

    /// Request live parameter automation for a given parameter ID.
    pub fn request_automation(&mut self, param_id: &str) {
        if self.selected_chain_idx > 0
            && !param_id.starts_with("node_")
            && !param_id.starts_with("master_node_")
        {
            self.requested_automation_param =
                Some(format!("node_{}_{}", self.selected_chain_idx, param_id));
        } else {
            self.requested_automation_param = Some(param_id.to_string());
        }
    }

    /// Reset track gain, pan, mute, solo, phase, and trim controls to unity / centered defaults.
    pub fn reset_mix_controls(&mut self) {
        self.gain_db = 0.0;
        self.pan_val = 0.0;
        self.is_muted = false;
        self.is_soloed = false;
        self.phase_inverted = false;
        self.input_trim_db = 0.0;
    }
}

#[cfg(feature = "gui")]
pub fn show_modern_inspector(ui: &mut egui::Ui, state: &mut ModernInspectorState) {
    show_modern_inspector_with_context(ui, state, None, 1);
}

#[cfg(feature = "gui")]
pub fn show_modern_inspector_with_context(
    ui: &mut egui::Ui,
    state: &mut ModernInspectorState,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) {
    if state.is_collapsed {
        if ui.button("◀").clicked() {
            state.is_collapsed = false;
        }
        return;
    }

    let panel_w = 240.0;
    ui.allocate_ui_with_layout(
        egui::vec2(panel_w + 20.0, ui.available_height()),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            egui::Frame::none()
                .fill(ui.visuals().panel_fill)
                .stroke(Stroke::new(
                    1.0_f32,
                    ui.visuals().widgets.noninteractive.bg_stroke.color,
                ))
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(10.0, 10.0))
                .show(ui, |ui| {
                    ui.set_width(panel_w);
                    ui.set_height(ui.available_height());

                    egui::ScrollArea::vertical()
                        .id_source("modern_inspector_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let inner_w = (panel_w - 14.0).max(180.0);
                            ui.set_width(inner_w);
                            ui.set_max_width(inner_w);
                            ui.spacing_mut().slider_width = (inner_w - 10.0).max(80.0);
                            ui.vertical(|ui| {
                                ui.set_max_width(inner_w);
                                // Header
            ui.horizontal(|ui| {
                ui.label(RichText::new("Inspector").font(FontId::proportional(12.0)).strong().color(ui.visuals().strong_text_color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("▶").clicked() {
                        state.is_collapsed = true;
                    }
                });
            });

            ui.add_space(8.0);

            // Active Track Target Box
            egui::Frame::none()
                .fill(ui.visuals().faint_bg_color)
                .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
                .rounding(Rounding::same(4.0))
                .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                .show(ui, |ui| {
                    ui.label(RichText::new(&state.target_name).font(FontId::proportional(12.0)).strong().color(crate::theme::primary_text(ui)));
                    let dev_count = state.chain_devices.len().max(1);
                    let dev_word = if dev_count == 1 { "device" } else { "devices" };
                    ui.label(
                        RichText::new(format!("{dev_count} {dev_word}  |  {}", state.scale_name))
                            .font(FontId::proportional(9.5))
                            .color(ui.visuals().weak_text_color()),
                    );
                });

            ui.add_space(12.0);

            // Properties Section
            ui.label(RichText::new("Properties").font(FontId::proportional(11.0)).strong().color(ui.visuals().text_color()));
            ui.add_space(4.0);

            // Gain Fader
            ui.horizontal(|ui| {
                ui.label(RichText::new("Gain Fader").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                if ui.small_button(RichText::new("📈").font(FontId::proportional(9.0))).on_hover_text("Open Live Bézier Automation Lane for Volume Gain").clicked() {
                    state.requested_automation_param = Some("gain".to_string());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.1}dB", state.gain_db)).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)));
                });
            });
            let gain_resp = ui.add(egui::Slider::new(&mut state.gain_db, -36.0..=12.0).show_value(false));
            if gain_resp.double_clicked() {
                state.gain_db = 0.0;
            }
            if gain_resp.secondary_clicked() {
                state.requested_automation_param = Some("gain".to_string());
            }
            if gain_resp.changed() || gain_resp.double_clicked() {
                if let Some(bus) = param_bus {
                    let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 200);
                    let gain_lin = ((state.gain_db / 12.0) + 1.0).clamp(0.0, 2.0);
                    if bus.get(pid).is_some() {
                        bus.set(pid, gain_lin);
                    }
                }
            }
            if gain_resp.hovered() {
                let _ = gain_resp.on_hover_text(format!(
                    "Gain Fader: {:.1} dB\n[Drag to adjust | Double-click for 0dB unity | Right-click to automate]",
                    state.gain_db
                ));
            }

            ui.add_space(6.0);

            // Pan Fader
            ui.horizontal(|ui| {
                ui.label(RichText::new("Pan").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                if ui.small_button(RichText::new("📈").font(FontId::proportional(9.0))).on_hover_text("Open Live Bézier Automation Lane for Stereo Pan").clicked() {
                    state.requested_automation_param = Some("pan".to_string());
                }
                let pan_text = if state.pan_val.abs() < 0.05 {
                    "C".to_string()
                } else if state.pan_val < 0.0 {
                    format!("L {:.0}%", state.pan_val.abs() * 100.0)
                } else {
                    format!("R {:.0}%", state.pan_val * 100.0)
                };
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(pan_text).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)));
                });
            });
            let pan_resp = ui.add(egui::Slider::new(&mut state.pan_val, -1.0..=1.0).show_value(false));
            if pan_resp.double_clicked() {
                state.pan_val = 0.0;
            }
            if pan_resp.secondary_clicked() {
                state.requested_automation_param = Some("pan".to_string());
            }
            if pan_resp.changed() || pan_resp.double_clicked() {
                if let Some(bus) = param_bus {
                    let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 201);
                    if bus.get(pid).is_some() {
                        bus.set(pid, state.pan_val);
                    }
                }
            }
            if pan_resp.hovered() {
                let pan_display = if state.pan_val.abs() < 0.05 {
                    "C".to_string()
                } else if state.pan_val < 0.0 {
                    format!("L {:.0}%", state.pan_val.abs() * 100.0)
                } else {
                    format!("R {:.0}%", state.pan_val * 100.0)
                };
                let _ = pan_resp.on_hover_text(format!(
                    "Stereo Pan: {}\n[Drag to adjust | Double-click to center | Right-click to automate]",
                    pan_display
                ));
            }

            ui.add_space(8.0);

            // Quick Mute, Solo, Arm Buttons
            ui.horizontal(|ui| {
                let border = ui.visuals().widgets.noninteractive.bg_stroke.color;
                let inactive_bg = ui.visuals().widgets.inactive.bg_fill;
                let mute_btn = ui.add(
                    egui::Button::new(RichText::new("Mute").font(FontId::proportional(11.0)).color(if state.is_muted { crate::theme::accent_text(ui) } else { ui.visuals().text_color() }))
                        .fill(if state.is_muted { crate::theme::tinted_surface(ui, crate::theme::COLOR_ACCENT) } else { inactive_bg })
                        .stroke(Stroke::new(1.0_f32, if state.is_muted { crate::theme::COLOR_ACCENT } else { border }))
                        .rounding(Rounding::same(4.0))
                );
                if mute_btn.clicked() {
                    state.is_muted = !state.is_muted;
                    if let Some(bus) = param_bus {
                        let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 202);
                        if bus.get(pid).is_some() {
                            bus.set(pid, if state.is_muted { 1.0 } else { 0.0 });
                        }
                    }
                }
                if mute_btn.secondary_clicked() {
                    state.requested_automation_param = Some("mute".to_string());
                }

                let solo_btn = ui.add(
                    egui::Button::new(RichText::new("Solo").font(FontId::proportional(11.0)).color(if state.is_soloed { crate::theme::primary_text(ui) } else { ui.visuals().text_color() }))
                        .fill(if state.is_soloed { crate::theme::tinted_surface(ui, crate::theme::COLOR_PRIMARY) } else { inactive_bg })
                        .stroke(Stroke::new(1.0_f32, if state.is_soloed { crate::theme::COLOR_PRIMARY } else { border }))
                        .rounding(Rounding::same(4.0))
                );
                if solo_btn.clicked() {
                    state.is_soloed = !state.is_soloed;
                    if let Some(bus) = param_bus {
                        let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 203);
                        if bus.get(pid).is_some() {
                            bus.set(pid, if state.is_soloed { 1.0 } else { 0.0 });
                        }
                    }
                }
                if solo_btn.secondary_clicked() {
                    state.requested_automation_param = Some("solo".to_string());
                }

                let arm_btn = ui.add(
                    egui::Button::new(RichText::new("Arm").font(FontId::proportional(11.0)).strong().color(if state.is_armed { crate::theme::COLOR_DANGER } else { ui.visuals().text_color() }))
                        .fill(if state.is_armed { crate::theme::tinted_surface(ui, crate::theme::COLOR_DANGER) } else { inactive_bg })
                        .stroke(Stroke::new(1.0_f32, if state.is_armed { crate::theme::COLOR_DANGER } else { border }))
                        .rounding(Rounding::same(4.0))
                );
                if arm_btn.clicked() {
                    state.is_armed = !state.is_armed;
                }
            });

            ui.add_space(8.0);

            // Phase Invert ([Ø]) & Input Trim (-18.0 .. +18.0 dB)
            ui.horizontal(|ui| {
                ui.label(RichText::new("Input Trim").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                if ui.small_button(RichText::new("📈").font(FontId::proportional(9.0))).on_hover_text("Open Live Bézier Automation Lane for Input Trim").clicked() {
                    state.requested_automation_param = Some("trim".to_string());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.1}dB", state.input_trim_db)).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)));
                });
            });
            let trim_resp = ui.add(egui::Slider::new(&mut state.input_trim_db, -18.0..=18.0).show_value(false));
            if trim_resp.double_clicked() {
                state.input_trim_db = 0.0;
            }
            if trim_resp.secondary_clicked() {
                state.requested_automation_param = Some("trim".to_string());
            }
            if trim_resp.changed() || trim_resp.double_clicked() {
                if let Some(bus) = param_bus {
                    let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 205);
                    if bus.get(pid).is_some() {
                        bus.set(pid, state.input_trim_db);
                    }
                }
            }
            if trim_resp.hovered() {
                let _ = trim_resp.on_hover_text(format!(
                    "Input Trim: {:.1} dB\n[Drag to adjust | Double-click for 0.0dB | Right-click to automate]",
                    state.input_trim_db
                ));
            }

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                let border = ui.visuals().widgets.noninteractive.bg_stroke.color;
                let phase_col = if state.phase_inverted { crate::theme::accent_text(ui) } else { ui.visuals().text_color() };
                let phase_bg = if state.phase_inverted { crate::theme::tinted_surface(ui, crate::theme::COLOR_ACCENT) } else { ui.visuals().widgets.inactive.bg_fill };
                let phase_btn = ui.add(
                    egui::Button::new(RichText::new(if state.phase_inverted { "Ø Phase Inverted" } else { "Ø Phase Normal" }).font(FontId::proportional(10.0)).color(phase_col))
                        .fill(phase_bg)
                        .stroke(Stroke::new(1.0_f32, if state.phase_inverted { crate::theme::COLOR_ACCENT } else { border }))
                        .rounding(Rounding::same(4.0))
                );
                if phase_btn.clicked() {
                    state.phase_inverted = !state.phase_inverted;
                    if let Some(bus) = param_bus {
                        let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 204);
                        if bus.get(pid).is_some() {
                            bus.set(pid, if state.phase_inverted { 1.0 } else { 0.0 });
                        }
                    }
                }
                if phase_btn.secondary_clicked() {
                    state.requested_automation_param = Some("phase".to_string());
                }
                let _ = phase_btn.on_hover_text("Toggle Audio Polarity Inversion (180° phase flip)\n[Click to toggle | Right-click to automate]");
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Voices")
                        .font(FontId::proportional(10.0))
                        .color(ui.visuals().weak_text_color()),
                );
                let border = ui.visuals().widgets.noninteractive.bg_stroke.color;
                for (mode, label, tip) in [
                    (
                        summoner_project::schema::VoiceMode::Poly,
                        "Poly",
                        "Overlapping notes ring independently",
                    ),
                    (
                        summoner_project::schema::VoiceMode::Mono,
                        "Mono",
                        "Overlapping notes choke prior note before retrigger",
                    ),
                    (
                        summoner_project::schema::VoiceMode::Legato,
                        "Legato",
                        "Overlapping notes glide/retune without retriggering envelopes",
                    ),
                ] {
                    let is_sel = state.voice_mode == mode;
                    let fill = if is_sel {
                        crate::theme::tinted_surface(ui, crate::theme::COLOR_PRIMARY)
                    } else {
                        ui.visuals().widgets.inactive.bg_fill
                    };
                    let txt_col = if is_sel {
                        crate::theme::primary_text(ui)
                    } else {
                        ui.visuals().text_color()
                    };
                    let btn = ui
                        .add(
                            egui::Button::new(
                                RichText::new(label)
                                    .font(FontId::proportional(9.5))
                                    .color(txt_col),
                            )
                            .fill(fill)
                            .stroke(Stroke::new(
                                1.0_f32,
                                if is_sel {
                                    crate::theme::COLOR_PRIMARY
                                } else {
                                    border
                                },
                            ))
                            .rounding(Rounding::same(3.0)),
                        )
                        .on_hover_text(tip);
                    if btn.clicked() && state.voice_mode != mode {
                        state.voice_mode = mode;
                        state.requested_voice_mode_change = Some(mode);
                    }
                }
            });

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(6.0);

            // Microtonal Tuning Section
            ui.label(RichText::new("Microtonal Tuning").font(FontId::proportional(11.0)).strong().color(ui.visuals().text_color()));
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Scale").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                let scale_w = (ui.available_width() - 4.0).max(90.0);
                egui::ComboBox::from_id_source("inspector_scale_combo")
                    .width(scale_w)
                    .selected_text(RichText::new(&state.scale_name).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)))
                    .show_ui(ui, |ui| {
                        for scale_opt in [
                            "12-EDO Major",
                            "12-EDO Natural Minor",
                            "Dorian",
                            "Phrygian",
                            "Lydian",
                            "Mixolydian",
                            "Harmonic Minor",
                            "Melodic Minor",
                            "A Minor Pentatonic",
                            "Whole Tone",
                            "19-EDO Equal",
                            "24-EDO Quarter-Tone",
                            "31-EDO Fokker",
                            "53-EDO Mercator",
                            "Bohlen-Pierce",
                            "Just Intonation 5-Limit",
                            "Pythagorean",
                            "Maqam Hijaz",
                            "Raga Bhairav",
                        ] {
                            ui.selectable_value(&mut state.scale_name, scale_opt.to_string(), scale_opt);
                        }
                    });
            });

            ui.add_space(8.0);

            // Interactive Microtonal Ratio Grid (explicit widths so ScrollArea max_rect never expands)
            let col_gap = 4.0;
            let col_w = ((inner_w - col_gap * 2.0) / 3.0).max(56.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = col_gap;
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, 42.0),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        egui::Frame::none()
                            .fill(ui.visuals().faint_bg_color)
                            .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(egui::Margin::symmetric(4.0, 4.0))
                            .show(ui, |ui| {
                                ui.set_width((col_w - 8.0).max(40.0));
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("Ratio").font(FontId::proportional(9.0)).color(ui.visuals().weak_text_color()));
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 1.0;
                                        ui.add(egui::DragValue::new(&mut state.scale_ratio_num).speed(0.1).range(1..=64));
                                        ui.label(RichText::new(":").font(FontId::proportional(9.0)));
                                        ui.add(egui::DragValue::new(&mut state.scale_ratio_den).speed(0.1).range(1..=64));
                                    });
                                });
                            });
                    },
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, 42.0),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        egui::Frame::none()
                            .fill(ui.visuals().faint_bg_color)
                            .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(egui::Margin::symmetric(4.0, 4.0))
                            .show(ui, |ui| {
                                ui.set_width((col_w - 8.0).max(40.0));
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("Root").font(FontId::proportional(9.0)).color(ui.visuals().weak_text_color()));
                                    ui.add(egui::DragValue::new(&mut state.root_ratio).speed(0.05).range(0.1..=16.0).max_decimals(2));
                                });
                            });
                    },
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, 42.0),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        egui::Frame::none()
                            .fill(ui.visuals().faint_bg_color)
                            .stroke(Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(egui::Margin::symmetric(4.0, 4.0))
                            .show(ui, |ui| {
                                ui.set_width((col_w - 8.0).max(40.0));
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("Octave").font(FontId::proportional(9.0)).color(ui.visuals().weak_text_color()));
                                    ui.add(egui::DragValue::new(&mut state.octave_offset).speed(0.05).range(-4..=4));
                                });
                            });
                    },
                );
            });

            // Surgical DSP Node Inspector Section
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            state.ensure_chain();
            let registry = crate::dsp_node_ui::DspNodeRegistry::new();

            ui.set_max_width(inner_w);
            ui.horizontal(|ui| {
                ui.set_max_width(inner_w);
                ui.label(RichText::new("DSP Params").font(FontId::proportional(11.0)).strong().color(ui.visuals().text_color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(RichText::new("📈 Auto").font(FontId::proportional(8.5)).color(crate::theme::accent_text(ui)))
                        .on_hover_text("Open Live Bézier Automation Lane for current DSP module primary parameter")
                        .clicked()
                    {
                        if let Some(ref node_kind) = state.selected_node_kind {
                            if let Some(desc) = registry.get(node_kind) {
                                if let Some(primary) = desc.params.first() {
                                    state.request_automation(&primary.id);
                                }
                            }
                        }
                    }

                    let is_bypassed = state.is_selected_bypassed();
                    let byp_text = if is_bypassed { "BYPASS" } else { "ACTIVE" };
                    let byp_col = if is_bypassed { Color32::from_rgb(239, 68, 68) } else { Color32::from_rgb(34, 197, 94) };
                    if ui.small_button(RichText::new(byp_text).font(FontId::proportional(8.5)).color(byp_col))
                        .on_hover_text("Toggle bypass state of inspected DSP device")
                        .clicked()
                    {
                        state.toggle_device_bypass(state.selected_chain_idx);
                    }
                });
            });
            ui.add_space(6.0);

            // Specialized Physical Modeling Instrument HUD Launchers
            let active_kind = state.selected_device_kind().unwrap_or_default().to_string();
            let _handled_hud = hud_launchers_a::show_hud_launchers_a(ui, state, &active_kind)
                || hud_launchers_b::show_hud_launchers_b(ui, state, &active_kind)
                || hud_launchers_c::show_hud_launchers_c(ui, state, &active_kind)
                || hud_launchers_d::show_hud_launchers_d(ui, state, &active_kind);

            // Track Multi-Node Device Chain Strip
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Chain ({}):", state.chain_devices.len())).font(FontId::proportional(10.0)).strong().color(ui.visuals().weak_text_color()));
                if state.chain_devices.len() > 1 {
                    if state.selected_chain_idx > 0 && ui.small_button(RichText::new("◀").font(FontId::proportional(8.5))).on_hover_text("Move device earlier in chain").clicked() {
                        let cur = state.selected_chain_idx;
                        state.move_device(cur, cur - 1);
                    }
                    if state.selected_chain_idx + 1 < state.chain_devices.len() && ui.small_button(RichText::new("▶").font(FontId::proportional(8.5))).on_hover_text("Move device later in chain").clicked() {
                        let cur = state.selected_chain_idx;
                        state.move_device(cur, cur + 1);
                    }
                    if ui.small_button(RichText::new("✕").font(FontId::proportional(8.5)).color(Color32::from_rgb(239, 68, 68))).on_hover_text("Remove selected device from chain").clicked() {
                        let cur = state.selected_chain_idx;
                        state.remove_device(cur);
                    }
                }
            });
            ui.add_space(3.0);

            // Horizontal Device Chain Pills
            let mut dev_to_select = None;
            let mut dev_to_toggle_bypass = None;
            ui.horizontal_wrapped(|ui| {
                for (d_i, dev) in state.chain_devices.iter().enumerate() {
                    let is_sel = d_i == state.selected_chain_idx;
                    let d_desc = registry.get(&dev.kind);
                    let (dr, dg, db) = d_desc.map(|d| d.category.color_rgb()).unwrap_or((56, 189, 248));
                    let d_accent = Color32::from_rgb(dr, dg, db);
                    let d_icon = d_desc.map(|d| d.category.icon()).unwrap_or("🎛️");

                    let border_col = if is_sel { d_accent } else { ui.visuals().widgets.noninteractive.bg_stroke.color };
                    let bg_col = if is_sel { crate::theme::tinted_surface(ui, d_accent) } else { ui.visuals().faint_bg_color };

                    egui::Frame::none()
                        .fill(bg_col)
                        .stroke(Stroke::new(if is_sel { 1.5_f32 } else { 1.0_f32 }, border_col))
                        .rounding(Rounding::same(4.0))
                        .inner_margin(egui::Margin::symmetric(4.0, 2.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let byp_col = if !dev.is_bypassed { Color32::from_rgb(34, 197, 94) } else { Color32::from_rgb(100, 116, 139) };
                                if ui.small_button(RichText::new("⏻").font(FontId::proportional(8.5)).color(byp_col)).on_hover_text(if dev.is_bypassed { "Device Bypassed" } else { "Device Active" }).clicked() {
                                    dev_to_toggle_bypass = Some(d_i);
                                }
                                let short_name: String = if dev.display_name.chars().count() > 22 {
                                    let mut s: String = dev.display_name.chars().take(21).collect();
                                    s.push('…');
                                    s
                                } else {
                                    dev.display_name.clone()
                                };
                                let badge_text = format!("{} {}. {}", d_icon, d_i + 1, short_name);
                                let badge_resp = ui
                                    .selectable_label(is_sel, RichText::new(badge_text).font(FontId::proportional(9.0)).strong().color(if is_sel { ui.visuals().strong_text_color() } else { ui.visuals().text_color() }))
                                    .on_hover_text(&dev.display_name);
                                if badge_resp.clicked() {
                                    dev_to_select = Some(d_i);
                                }
                            });
                        });
                    ui.add_space(2.0);
                }
            });

            if let Some(idx) = dev_to_select {
                state.select_device(idx);
            }
            if let Some(idx) = dev_to_toggle_bypass {
                state.toggle_device_bypass(idx);
            }

            ui.add_space(4.0);

            // [➕ Add Device ▾] Dropdown Menu across DSP categories
            let mut module_to_add: Option<String> = None;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Add:").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                let add_w = (ui.available_width() - 4.0).max(90.0);
                egui::ComboBox::from_id_source("inspector_add_device_combo")
                    .width(add_w)
                    .selected_text(RichText::new("+ Add Device").font(FontId::proportional(9.5)).color(crate::theme::primary_text(ui)))
                    .show_ui(ui, |ui| {
                        for cat in [
                            crate::dsp_node_ui::DspCategory::Oscillator,
                            crate::dsp_node_ui::DspCategory::FilterEq,
                            crate::dsp_node_ui::DspCategory::Modulation,
                            crate::dsp_node_ui::DspCategory::DynamicsMaster,
                            crate::dsp_node_ui::DspCategory::DistortionSaturation,
                            crate::dsp_node_ui::DspCategory::TimeSpace,
                            crate::dsp_node_ui::DspCategory::SpatialSurround,
                            crate::dsp_node_ui::DspCategory::AcousticPhysicalModel,
                            crate::dsp_node_ui::DspCategory::SpectralResynthesis,
                            crate::dsp_node_ui::DspCategory::NeuralAi,
                            crate::dsp_node_ui::DspCategory::SamplerSlicer,
                        ] {
                            let cat_nodes = registry.list_by_category(cat);
                            if !cat_nodes.is_empty() {
                                ui.label(RichText::new(format!("{} {} ({})", cat.icon(), cat.name(), cat_nodes.len())).font(FontId::proportional(9.0)).strong().color(Color32::from_rgb(148, 163, 184)));
                                for desc in cat_nodes {
                                    if ui.selectable_label(false, format!("  {} {}", desc.category.icon(), desc.display_name)).clicked() {
                                        module_to_add = Some(desc.kind_id.clone());
                                    }
                                }
                                ui.separator();
                            }
                        }
                    });
            });

            if let Some(kind_id) = module_to_add {
                if let Some(desc) = registry.get(&kind_id) {
                    state.add_device(&desc.kind_id, &desc.display_name);
                    state.node_param_values.clear();
                    for (p_i, schema) in desc.params.iter().enumerate() {
                        let def = match &schema.widget {
                            crate::dsp_node_ui::DspWidgetKind::RotaryKnob { default, .. }
                            | crate::dsp_node_ui::DspWidgetKind::VerticalFader { default, .. } => *default,
                            _ => 0.5,
                        };
                        state.node_param_values.insert(schema.id.clone(), def);
                        if let Some(bus) = param_bus {
                            let pid_pro = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 500 + p_i as u32);
                            if bus.get(pid_pro).is_some() {
                                bus.set(pid_pro, def);
                            }
                            let pid_multi = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + state.selected_chain_idx as u32 * 20 + p_i as u32);
                            if bus.get(pid_multi).is_some() {
                                bus.set(pid_multi, def);
                            }
                        }
                    }
                }
            }

            ui.add_space(6.0);

            // Module Type Swap Selector Dropdown
            let cur_selection = state.selected_node_kind.clone().unwrap_or_else(|| "AetherSynth".to_string());
            let cur_full_display = registry.get(&cur_selection).map(|d| format!("{} {}", d.category.icon(), d.display_name)).unwrap_or_else(|| cur_selection.clone());
            let cur_display: String = if cur_full_display.chars().count() > 22 {
                let mut s: String = cur_full_display.chars().take(21).collect();
                s.push('…');
                s
            } else {
                cur_full_display.clone()
            };

            ui.horizontal(|ui| {
                ui.label(RichText::new("Module:").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color()));
                let mod_w = (ui.available_width() - 4.0).max(90.0);
                egui::ComboBox::from_id_source("modern_inspector_node_selector")
                    .width(mod_w)
                    .selected_text(RichText::new(cur_display).font(FontId::proportional(10.0)).color(crate::theme::primary_text(ui)))
                    .show_ui(ui, |ui| {
                        for desc in registry.list_all() {
                            let is_sel = state.selected_node_kind.as_deref() == Some(&desc.kind_id);
                            let label = format!("{} {}", desc.category.icon(), desc.display_name);
                            if ui.selectable_label(is_sel, label).clicked() {
                                state.selected_node_kind = Some(desc.kind_id.clone());
                                state.target_name = desc.display_name.clone();
                                if let Some(dev) = state.chain_devices.get_mut(state.selected_chain_idx) {
                                    dev.kind = desc.kind_id.clone();
                                    dev.display_name = desc.display_name.clone();
                                }
                                for (p_i, schema) in desc.params.iter().enumerate() {
                                    let def = match &schema.widget {
                                        crate::dsp_node_ui::DspWidgetKind::RotaryKnob { default, .. }
                                        | crate::dsp_node_ui::DspWidgetKind::VerticalFader { default, .. } => *default,
                                        _ => 0.5,
                                    };
                                    state.node_param_values.insert(schema.id.clone(), def);
                                    if let Some(bus) = param_bus {
                                        let pid = summoner_core::param_bus::ParamId(track_id as u32 * 1000 + 500 + p_i as u32);
                                        if bus.get(pid).is_some() {
                                            bus.set(pid, def);
                                        }
                                    }
                                }
                            }
                        }
                    });
            });

            ui.add_space(8.0);

            if let Some(ref node_kind) = state.selected_node_kind {
                if let Some(descriptor) = registry.get(node_kind) {
                    ui.allocate_ui_with_layout(
                        egui::vec2(inner_w, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_max_width(inner_w);
                            descriptor.render_pro_inspector(
                                ui,
                                &mut state.node_param_values,
                                param_bus,
                                track_id,
                                state.selected_chain_idx,
                            );
                        },
                    );
                }
            }
                            });
                        });
                });
        },
    );
}

#[cfg(feature = "gui")]
mod hud_launchers_a;
#[cfg(feature = "gui")]
mod hud_launchers_b;
#[cfg(feature = "gui")]
mod hud_launchers_c;
#[cfg(feature = "gui")]
mod hud_launchers_d;

#[cfg(test)]
mod tests;
