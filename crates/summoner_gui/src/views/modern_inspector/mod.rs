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
mod render;
#[cfg(feature = "gui")]
pub use render::{show_modern_inspector, show_modern_inspector_with_context};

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
