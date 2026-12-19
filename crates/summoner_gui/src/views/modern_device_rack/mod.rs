// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// AGPLv3 License

//! Reusable Device Box Primitive with Rotary Knobs, Faders, Live CRT Oscilloscope & Filter HUD.

#[cfg(feature = "gui")]
use eframe::egui::{self, Color32, FontId, Rect, RichText, Rounding, Stroke, Vec2};
use serde::{Deserialize, Serialize};

pub const MIN_KNOB_HIT_RADIUS: f32 = 22.0; // 44x44pt touch bounding target

/// A visual representation of a single DSP device slot in a track's processing chain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RackChainDeviceVisual {
    pub kind: String,
    pub display_name: String,
    pub is_bypassed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModernDeviceRackState {
    pub device_name: String,
    #[serde(default)]
    pub selected_node_kind: Option<String>,
    #[serde(default)]
    pub node_param_values: std::collections::HashMap<String, f32>,
    pub is_enabled: bool,
    pub is_minimized: bool,
    // Knobs
    pub cutoff: f32,
    pub resonance: f32,
    pub decay: f32,
    pub env_decay: f32,
    pub mod_amt: f32,
    pub drive: f32,
    // Faders
    pub osc_mix: f32,
    pub shape: f32,
    pub volume: f32,
    // Filter Curve Nodes (4 node frequencies 0.0..1.0 and gains)
    pub filter_nodes: [(f32, f32); 4],
    // LFO params
    pub lfo_speed: f32,
    pub lfo_depth: f32,
    #[serde(default)]
    pub is_expanded_params: bool,
    #[serde(default)]
    pub requested_automation_param: Option<String>,
    #[serde(default)]
    pub chain_devices: Vec<RackChainDeviceVisual>,
    #[serde(default)]
    pub selected_chain_idx: usize,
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
}

impl Default for ModernDeviceRackState {
    fn default() -> Self {
        Self {
            device_name: "Synth 1".to_string(),
            selected_node_kind: Some("AetherSynth".to_string()),
            node_param_values: std::collections::HashMap::new(),
            is_enabled: true,
            is_minimized: false,
            is_expanded_params: false,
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
            cutoff: 0.65,
            resonance: 0.45,
            decay: 0.50,
            env_decay: 0.35,
            mod_amt: 0.60,
            drive: 0.40,
            osc_mix: 0.75,
            shape: 0.50,
            volume: 0.85,
            filter_nodes: [(0.15, 0.70), (0.40, 0.65), (0.65, 0.55), (0.90, 0.20)],
            lfo_speed: 0.40,
            lfo_depth: 0.60,
        }
    }
}

impl ModernDeviceRackState {
    /// Ensure the chain has at least one device matching the currently selected node kind.
    pub fn ensure_chain(&mut self) {
        if self.chain_devices.is_empty() {
            let kind = self
                .selected_node_kind
                .clone()
                .unwrap_or_else(|| "AetherSynth".to_string());
            let name = self.device_name.clone();
            self.chain_devices.push(RackChainDeviceVisual {
                kind,
                display_name: name,
                is_bypassed: !self.is_enabled,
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
            self.device_name = dev.display_name.clone();
            self.is_enabled = !dev.is_bypassed;
            true
        } else {
            false
        }
    }

    /// Add a new DSP device module to the end of the track chain and select it.
    pub fn add_device(&mut self, kind: &str, display_name: &str) -> usize {
        self.ensure_chain();
        self.chain_devices.push(RackChainDeviceVisual {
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
            if idx == self.selected_chain_idx {
                self.is_enabled = !dev.is_bypassed;
            }
            true
        } else {
            false
        }
    }

    /// Request live parameter automation for a given parameter ID (e.g. from right-click or auto button).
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

    /// Reset standard device rack knobs to factory default values.
    pub fn reset_knob_defaults(&mut self) {
        self.cutoff = 0.65;
        self.resonance = 0.45;
        self.decay = 0.50;
        self.env_decay = 0.35;
        self.mod_amt = 0.60;
        self.drive = 0.40;
        self.osc_mix = 0.75;
        self.shape = 0.50;
        self.volume = 0.85;
        self.lfo_speed = 0.40;
        self.lfo_depth = 0.60;
    }
}

#[cfg(feature = "gui")]
pub fn show_modern_device_rack(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    oscilloscope_data: Option<&[f32]>,
) {
    show_modern_device_rack_with_context(ui, state, oscilloscope_data, None, 1);
}

#[cfg(feature = "gui")]
pub fn show_modern_device_rack_with_context(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    oscilloscope_data: Option<&[f32]>,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) {
    state.ensure_chain();
    state
        .node_param_values
        .entry("cutoff".to_string())
        .or_insert(state.cutoff);
    state
        .node_param_values
        .entry("resonance".to_string())
        .or_insert(state.resonance);
    state
        .node_param_values
        .entry("decay".to_string())
        .or_insert(state.decay);
    state
        .node_param_values
        .entry("drive".to_string())
        .or_insert(state.drive);

    let registry = crate::dsp_node_ui::DspNodeRegistry::new();
    let cur_selection = state
        .selected_node_kind
        .clone()
        .unwrap_or_else(|| "AetherSynth".to_string());
    let opt_desc = registry.get(&cur_selection);
    let (r, g, b) = opt_desc
        .map(|d| d.category.color_rgb())
        .unwrap_or((56, 189, 248));
    let cat_accent = Color32::from_rgb(r, g, b);

    // Collapsed Drawer Mode (Click-to-Expand Pro Rack Drawer)
    if state.is_minimized {
        collapsed::show_collapsed_drawer(
            ui,
            state,
            &registry,
            &cur_selection,
            opt_desc,
            cat_accent,
            param_bus,
            track_id,
        );
        return;
    }

    let rack_height = if state.is_expanded_params {
        260.0
    } else {
        210.0
    };
    egui::Frame::none()
        .fill(ui.visuals().panel_fill)
        .stroke(Stroke::new(
            1.0_f32,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ))
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_height(rack_height);

            rack_header::show_device_box_header(
                ui,
                state,
                &registry,
                &cur_selection,
                opt_desc,
                cat_accent,
                param_bus,
                track_id,
            );
            rack_body::show_rack_chain_and_body(
                ui,
                state,
                &registry,
                &cur_selection,
                opt_desc,
                oscilloscope_data,
                cat_accent,
                param_bus,
                track_id,
            );
        });
}

#[cfg(feature = "gui")]
mod collapsed;
#[cfg(feature = "gui")]
mod drawer;
#[cfg(feature = "gui")]
mod drawer_01;
#[cfg(feature = "gui")]
mod drawer_02;
#[cfg(feature = "gui")]
mod drawer_03;
#[cfg(feature = "gui")]
mod drawer_04;
#[cfg(feature = "gui")]
mod drawer_05;
#[cfg(feature = "gui")]
mod drawer_06;
#[cfg(feature = "gui")]
mod drawer_07;
#[cfg(feature = "gui")]
mod drawer_08;
#[cfg(feature = "gui")]
mod drawer_09;
#[cfg(feature = "gui")]
mod drawer_10;
#[cfg(feature = "gui")]
mod drawer_11;
#[cfg(feature = "gui")]
mod drawer_11b;
#[cfg(feature = "gui")]
mod drawer_12;
#[cfg(feature = "gui")]
mod drawer_12b;
#[cfg(feature = "gui")]
mod drawer_13;
#[cfg(feature = "gui")]
mod drawer_13b;
#[cfg(feature = "gui")]
mod drawer_14;
#[cfg(feature = "gui")]
mod drawer_14b;
#[cfg(feature = "gui")]
mod drawer_15;
#[cfg(feature = "gui")]
mod drawer_flags;
#[cfg(feature = "gui")]
mod rack_body;
#[cfg(feature = "gui")]
mod rack_header;
#[cfg(feature = "gui")]
mod widgets;

#[cfg(test)]
mod tests;
