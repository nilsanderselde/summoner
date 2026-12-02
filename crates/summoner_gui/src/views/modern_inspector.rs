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
    egui::Frame::none()
        .fill(Color32::from_rgb(14, 20, 32))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(28, 40, 60)))
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(10.0, 10.0))
        .show(ui, |ui| {
            ui.set_width(panel_w);
            ui.set_height(ui.available_height());

            egui::ScrollArea::vertical()
                .id_source("modern_inspector_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Header
            ui.horizontal(|ui| {
                ui.label(RichText::new("Inspector").font(FontId::proportional(12.0)).strong().color(Color32::from_rgb(241, 245, 249)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("▶").clicked() {
                        state.is_collapsed = true;
                    }
                });
            });

            ui.add_space(8.0);

            // Active Track Target Box
            egui::Frame::none()
                .fill(Color32::from_rgb(20, 28, 44))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
                .rounding(Rounding::same(4.0))
                .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                .show(ui, |ui| {
                    ui.label(RichText::new(&state.target_name).font(FontId::proportional(12.0)).strong().color(Color32::from_rgb(56, 189, 248)));
                });

            ui.add_space(12.0);

            // Properties Section
            ui.label(RichText::new("Properties").font(FontId::proportional(11.0)).strong().color(Color32::from_rgb(200, 215, 235)));
            ui.add_space(4.0);

            // Gain Fader
            ui.horizontal(|ui| {
                ui.label(RichText::new("Gain Fader").font(FontId::proportional(10.0)).color(Color32::from_rgb(148, 163, 184)));
                if ui.small_button(RichText::new("📈").font(FontId::proportional(9.0))).on_hover_text("Open Live Bézier Automation Lane for Volume Gain").clicked() {
                    state.requested_automation_param = Some("gain".to_string());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.1}dB", state.gain_db)).font(FontId::proportional(10.0)).color(Color32::from_rgb(56, 189, 248)));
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
                ui.label(RichText::new("Pan").font(FontId::proportional(10.0)).color(Color32::from_rgb(148, 163, 184)));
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
                    ui.label(RichText::new(pan_text).font(FontId::proportional(10.0)).color(Color32::from_rgb(56, 189, 248)));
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
                let mute_btn = ui.add(
                    egui::Button::new(RichText::new("Mute").font(FontId::proportional(11.0)).color(if state.is_muted { Color32::from_rgb(234, 179, 8) } else { Color32::from_rgb(148, 163, 184) }))
                        .fill(if state.is_muted { Color32::from_rgb(45, 38, 15) } else { Color32::from_rgb(24, 34, 52) })
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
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
                    egui::Button::new(RichText::new("Solo").font(FontId::proportional(11.0)).color(if state.is_soloed { Color32::from_rgb(56, 189, 248) } else { Color32::from_rgb(148, 163, 184) }))
                        .fill(if state.is_soloed { Color32::from_rgba_unmultiplied(56, 189, 248, 30) } else { Color32::from_rgb(24, 34, 52) })
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(36, 50, 74)))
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
                    egui::Button::new(RichText::new("Arm").font(FontId::proportional(11.0)).strong().color(if state.is_armed { Color32::from_rgb(239, 68, 68) } else { Color32::from_rgb(148, 163, 184) }))
                        .fill(if state.is_armed { Color32::from_rgb(50, 20, 25) } else { Color32::from_rgb(24, 34, 52) })
                        .stroke(Stroke::new(1.0_f32, if state.is_armed { Color32::from_rgb(239, 68, 68) } else { Color32::from_rgb(36, 50, 74) }))
                        .rounding(Rounding::same(4.0))
                );
                if arm_btn.clicked() {
                    state.is_armed = !state.is_armed;
                }
            });

            ui.add_space(8.0);

            // Phase Invert ([Ø]) & Input Trim (-18.0 .. +18.0 dB)
            ui.horizontal(|ui| {
                ui.label(RichText::new("Input Trim").font(FontId::proportional(10.0)).color(Color32::from_rgb(148, 163, 184)));
                if ui.small_button(RichText::new("📈").font(FontId::proportional(9.0))).on_hover_text("Open Live Bézier Automation Lane for Input Trim").clicked() {
                    state.requested_automation_param = Some("trim".to_string());
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.1}dB", state.input_trim_db)).font(FontId::proportional(10.0)).color(Color32::from_rgb(56, 189, 248)));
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
                let phase_col = if state.phase_inverted { Color32::from_rgb(245, 158, 11) } else { Color32::from_rgb(148, 163, 184) };
                let phase_bg = if state.phase_inverted { Color32::from_rgba_unmultiplied(245, 158, 11, 40) } else { Color32::from_rgb(24, 34, 52) };
                let phase_btn = ui.add(
                    egui::Button::new(RichText::new(if state.phase_inverted { "Ø Phase Inverted" } else { "Ø Phase Normal" }).font(FontId::proportional(10.0)).color(phase_col))
                        .fill(phase_bg)
                        .stroke(Stroke::new(1.0_f32, if state.phase_inverted { Color32::from_rgb(245, 158, 11) } else { Color32::from_rgb(36, 50, 74) }))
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

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(6.0);

            // Microtonal Tuning Section
            ui.label(RichText::new("Microtonal Tuning").font(FontId::proportional(11.0)).strong().color(Color32::from_rgb(200, 215, 235)));
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Scale").font(FontId::proportional(10.0)).color(Color32::from_rgb(148, 163, 184)));
                egui::ComboBox::from_id_source("inspector_scale_combo")
                    .selected_text(RichText::new(&state.scale_name).font(FontId::proportional(10.0)).color(Color32::from_rgb(56, 189, 248)))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut state.scale_name, "A Minor Pentatonic".to_string(), "A Minor Pentatonic");
                        ui.selectable_value(&mut state.scale_name, "19-EDO Equal".to_string(), "19-EDO Equal");
                        ui.selectable_value(&mut state.scale_name, "31-EDO Fokker".to_string(), "31-EDO Fokker");
                        ui.selectable_value(&mut state.scale_name, "Bohlen-Pierce".to_string(), "Bohlen-Pierce");
                        ui.selectable_value(&mut state.scale_name, "Just Intonation 5-Limit".to_string(), "Just Intonation 5-Limit");
                    });
            });

            ui.add_space(8.0);

            // Ratio Grid
            ui.horizontal(|ui| {
                egui::Frame::none()
                    .fill(Color32::from_rgb(20, 28, 44))
                    .rounding(Rounding::same(4.0))
                    .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("Ratio").font(FontId::proportional(9.0)).color(Color32::from_rgb(100, 116, 139)));
                            ui.label(RichText::new(format!("{}:{}", state.scale_ratio_num, state.scale_ratio_den)).font(FontId::proportional(10.0)).color(Color32::from_rgb(241, 245, 249)));
                        });
                    });

                egui::Frame::none()
                    .fill(Color32::from_rgb(20, 28, 44))
                    .rounding(Rounding::same(4.0))
                    .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("Ratio").font(FontId::proportional(9.0)).color(Color32::from_rgb(100, 116, 139)));
                            ui.label(RichText::new(format!("{:.0}", state.root_ratio)).font(FontId::proportional(10.0)).color(Color32::from_rgb(241, 245, 249)));
                        });
                    });

                egui::Frame::none()
                    .fill(Color32::from_rgb(20, 28, 44))
                    .rounding(Rounding::same(4.0))
                    .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("Octave").font(FontId::proportional(9.0)).color(Color32::from_rgb(100, 116, 139)));
                            ui.label(RichText::new(format!("{}", state.octave_offset)).font(FontId::proportional(10.0)).color(Color32::from_rgb(241, 245, 249)));
                        });
                    });
            });

            // Surgical DSP Node Inspector Section
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            state.ensure_chain();
            let registry = crate::dsp_node_ui::DspNodeRegistry::new();

            ui.horizontal(|ui| {
                ui.label(RichText::new("DSP Parameter Inspector").font(FontId::proportional(11.0)).strong().color(Color32::from_rgb(200, 215, 235)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("📈 Auto").font(FontId::proportional(9.0)).color(Color32::from_rgb(234, 179, 8)))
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
            let active_kind = state.selected_device_kind().unwrap_or_default();
            if active_kind == "CrystalResonator" || active_kind.contains("Crystal") || active_kind.contains("Bowl") {
                if ui.add(
                    egui::Button::new(RichText::new("🔮 Open Crystal Resonator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(18, 30, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive 2D stick-slip friction radar, hydro-acoustic water level & modal resonance doublets HUD").clicked() {
                    state.requested_open_crystal_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind == "GlassArmonica" || active_kind == "FranklinGlassArmonica" || active_kind == "ArmonicaChassisResonator" || active_kind.contains("Armonica") {
                if ui.add(
                    egui::Button::new(RichText::new("🍷 Open Glass Armonica HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(38, 28, 16))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive 2D spindle speed, wet finger friction & circular modal ring HUD").clicked() {
                    state.requested_open_armonica_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind == "FrenchHurdyGurdy" || active_kind.contains("HurdyGurdy") || active_kind.contains("Vielle") {
                if ui.add(
                    egui::Button::new(RichText::new("🎻 Open Hurdy-Gurdy HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(16, 185, 129)))
                        .fill(Color32::from_rgb(16, 36, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive rosined crank wheel speed, coup de poignet pulse & bourdon drone HUD").clicked() {
                    state.requested_open_hurdy_gurdy_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind == "TrompetteChienBridge" || active_kind == "TrompetteBridge" || active_kind.contains("Trompette") || active_kind.contains("Chien") {
                if ui.add(
                    egui::Button::new(RichText::new("🐕 Open Trompette Chien Bridge HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(239, 68, 68)))
                        .fill(Color32::from_rgb(42, 18, 20))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(239, 68, 68)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive chattering chien buzzing dog bridge obstacle collision phase canvas").clicked() {
                    state.requested_open_trompette_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind == "AmbisonicRadarSpatializer" || active_kind == "HoaSpatializer" || active_kind == "Hoa5BinauralSpatializer" || active_kind == "Hoa5RadarView" || active_kind.contains("Ambisonic") || active_kind.contains("Hoa") {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open 5th-Order Ambisonic Radar HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(14, 28, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive 3D spherical elevation/azimuth polar projection radar canvas & wavefront ripples HUD").clicked() {
                    state.requested_open_hoa5_radar_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Neural") || active_kind.contains("Timbre") || active_kind.contains("Latent") || active_kind.contains("Resynthesizer") || active_kind == "NeuralMorphOrbView" || active_kind == "NeuralTimbreMorph" || active_kind == "NeuralWavetable" {
                if ui.add(
                    egui::Button::new(RichText::new("🧬 Open 2D Neural Timbre Morph HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(244, 63, 94)))
                        .fill(Color32::from_rgb(38, 16, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(244, 63, 94)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive 2D latent space timbre morphing orb & spectral trajectory HUD").clicked() {
                    state.requested_open_neural_morph_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Export") || active_kind.contains("Stem") || active_kind.contains("Batch") || active_kind == "ExportPreset" || active_kind == "StemExportFormat" {
                if ui.add(
                    egui::Button::new(RichText::new("📦 Open Multi-Track Stems Export Modal").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(14, 165, 233)))
                        .fill(Color32::from_rgb(14, 28, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(14, 165, 233)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open production multi-track batch stem export modal and loudness compliance inspector").clicked() {
                    state.requested_open_stems_export_modal = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Bowed") || active_kind.contains("Violin") || active_kind.contains("Cello") || active_kind == "BowedStringNode" || active_kind == "BowedString" {
                if ui.add(
                    egui::Button::new(RichText::new("🎻 Open Bowed String Acoustic Friction HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(18, 30, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive 2D stick-slip friction radar, Helmholtz resonance & Schelleng limits HUD").clicked() {
                    state.requested_open_bowed_string_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Shakuhachi") || active_kind.contains("BambooFlute") || active_kind == "ShakuhachiNode" || active_kind == "Shakuhachi" {
                if ui.add(
                    egui::Button::new(RichText::new("🎍 Open Shakuhachi Bamboo Flute HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(52, 211, 153)))
                        .fill(Color32::from_rgb(16, 38, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Utaguchi blowing edge chiff, jet velocity & Meri/Kari pitch-bend HUD").clicked() {
                    state.requested_open_shakuhachi_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Sitar") || active_kind == "SitarNode" || active_kind == "SitarModel" || active_kind.contains("Jawari") {
                if ui.add(
                    egui::Button::new(RichText::new("🪕 Open Sitar Curved Jawari Bridge HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(38, 28, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive curved Jawari buzz bridge, sympathetic Tarab bleed & lateral Meend pull HUD").clicked() {
                    state.requested_open_sitar_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TurkishNey") || active_kind.contains("Ney") || active_kind.contains("WoodwindJet") || active_kind == "TurkishNeyNode" || active_kind == "WoodwindJetNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🪈 Open Turkish Ney Flute Embouchure HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(45, 212, 191)))
                        .fill(Color32::from_rgb(14, 35, 35))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 212, 191)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Baspare horn lip jet vortex, acoustic bore circulation & octave overblowing HUD").clicked() {
                    state.requested_open_turkish_ney_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Steelpan") || active_kind.contains("SteelDrum") || active_kind == "SteelpanNode" || active_kind == "SteelpanModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🛢 Open Caribbean Steelpan Annular Resonance HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 28, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Caribbean steelpan concave oil barrel bowl, annular ring resonance & modal strike HUD").clicked() {
                    state.requested_open_steelpan_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Mbira") || active_kind.contains("Kalimba") || active_kind == "MbiraNode" || active_kind == "KalimbaNode" || active_kind == "MbiraKalimbaModel" || active_kind == "MbiraModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🎵 Open Lamellophone Mbira & Kalimba Tine HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
                        .fill(Color32::from_rgb(38, 20, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive lamellophone mbira & kalimba tine modal dispersion, acoustic buzz & pluck force HUD").clicked() {
                    state.requested_open_mbira_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Koto") || active_kind.contains("Guzheng") || active_kind == "KotoNode" || active_kind == "KotoSynthesizer" || active_kind == "KotoStringVoice" || active_kind == "KotoSoundboard" {
                if ui.add(
                    egui::Button::new(RichText::new("箏 Open Japanese Koto 13-String Zither HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(38, 28, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Japanese 13-string Koto Paulownia zither, movable Ji bridges & Oshi-Ite string tension HUD").clicked() {
                    state.requested_open_koto_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Gamelan") || active_kind.contains("Gender") || active_kind.contains("Jegogan") || active_kind.contains("Metallophone") || active_kind == "GamelanGender" || active_kind == "AcousticBalineseGamelanJegoganBronzeBar" {
                if ui.add(
                    egui::Button::new(RichText::new("🔔 Open Balinese Gamelan Gender Metallophone HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(52, 211, 153)))
                        .fill(Color32::from_rgb(12, 38, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Balinese Gamelan Gender bronze bar modal inharmonicity, bamboo resonator & ombak beating HUD").clicked() {
                    state.requested_open_gamelan_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Dulcimer") || active_kind.contains("Cimbalom") || active_kind.contains("Santur") || active_kind.contains("Yangqin") || active_kind.contains("Psaltery") || active_kind == "DulcimerCimbalomModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🎼 Open Hammered Dulcimer & Cimbalom String Dispersion HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
                        .fill(Color32::from_rgb(38, 20, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Hammered Dulcimer & Cimbalom trapezoidal soundboard, dual bridges & hammer strike HUD").clicked() {
                    state.requested_open_dulcimer_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Clavinet") || active_kind.contains("Clav") || active_kind == "ClavinetNode" || active_kind == "ClavinetD6" {
                if ui.add(
                    egui::Button::new(RichText::new("⚡ Open Electromechanical Clavinet D6 String-Anvil HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(249, 115, 22)))
                        .fill(Color32::from_rgb(38, 22, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(249, 115, 22)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Electromechanical Clavinet D6 rubber anvil contact, dual pickups & 4-way tone switches HUD").clicked() {
                    state.requested_open_clavinet_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ElectricPiano") || active_kind == "ElectricPianoModel" || active_kind == "ElectricPianoProfile" || active_kind.contains("Rhodes") || active_kind.contains("Wurlitzer") {
                if ui.add(
                    egui::Button::new(RichText::new("⚡ Open Tine & Reed Electric Piano HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(251, 191, 36)))
                        .fill(Color32::from_rgb(38, 30, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(251, 191, 36)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Electromechanical Rhodes/Wurlitzer tine tip alignment, pickup air-gap & barking overdrive HUD").clicked() {
                    state.requested_open_electric_piano_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Tonewheel") || active_kind == "TonewheelOrgan" || active_kind == "TonewheelOrganModel" || active_kind == "TonewheelOrganNode" || active_kind == "TonewheelOrganProfile" || active_kind.contains("Hammond") || active_kind.contains("Drawbar") {
                if ui.add(
                    egui::Button::new(RichText::new("🎹 Open 9-Drawbar Tonewheel Organ HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 34, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Hammond B3 9-drawbar harmonic register, percussion & scanner vibrato HUD").clicked() {
                    state.requested_open_tonewheel_organ_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Piano") || active_kind.contains("GrandPiano") || active_kind == "GrandPianoModel" || active_kind == "ConcertGrandPianoNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🎹 Open Concert Grand Piano HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(229, 169, 60)))
                        .fill(Color32::from_rgb(38, 28, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(229, 169, 60)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Concert Grand Piano 3-string unison prompt/aftersound phase portrait & felt dynamics HUD").clicked() {
                    state.requested_open_grand_piano_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("PipeOrgan") || active_kind.contains("Organ") || active_kind.contains("Windchest") || active_kind == "PipeOrganModel" {
                if ui.add(
                    egui::Button::new(RichText::new("⛪ Open Pipe Organ Windchest HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 180, 50)))
                        .fill(Color32::from_rgb(38, 26, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 50)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Pipe Organ windchest fluid jet dynamics, cutup ratio & 8-harmonic spectrum HUD").clicked() {
                    state.requested_open_pipe_organ_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("WaveguideBrass") || active_kind.contains("BrassInstrument") || active_kind.contains("AcousticBrass") || active_kind == "WaveguideBrassModel" || active_kind == "WaveguideBrassNode" || active_kind == "BrassInstrumentProfile" {
                if ui.add(
                    egui::Button::new(RichText::new("🎺 Open Waveguide Brass Acoustic Lip-Reed HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(38, 32, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Waveguide Brass Bernoulli lip-reed embouchure, 3-valve acoustic bore & bell radiation HUD").clicked() {
                    state.requested_open_waveguide_brass_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("VocalTract") || active_kind.contains("VocalTractModel") || active_kind.contains("VowelSpace") || active_kind.contains("VocalFormant") || active_kind == "VocalTractNode" || active_kind == "VocalTractProfile" {
                if ui.add(
                    egui::Button::new(RichText::new("🗣 Open Vocal Tract 44-Cylinder Area Function HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(52, 211, 153)))
                        .fill(Color32::from_rgb(12, 38, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Vocal Tract 44-cylinder area function, 9 vowel formant presets & articulatory tongue space HUD").clicked() {
                    state.requested_open_vocal_tract_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Rotary") || active_kind.contains("Leslie") || active_kind.contains("DopplerSpeaker") || active_kind == "RotarySpeakerNode" || active_kind == "DualRotorLeslieDopplerSpeaker" || active_kind == "RotaryCabinetModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🌪 Open Vintage Rotary Speaker Cabinet & Doppler HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 34, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Vintage Rotary Speaker dual horn/drum Doppler acceleration, rotor braking & stereo mic HUD").clicked() {
                    state.requested_open_rotary_speaker_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("FreeReed") || active_kind.contains("Harmonium") || active_kind.contains("Accordion") || active_kind.contains("Bandoneon") || active_kind.contains("Bayan") || active_kind.contains("Cassotto") || active_kind == "FreeReedNode" || active_kind == "FreeReedVoice" || active_kind == "FreeReedOscillator" {
                if ui.add(
                    egui::Button::new(RichText::new("🪗 Open Free-Reed Aeroelastic Phase Portrait HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(16, 185, 129)))
                        .fill(Color32::from_rgb(12, 38, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Aeroelastic Free-Reed phase portrait, cassotto aperture vs stiffness & 5-rank musette beating HUD").clicked() {
                    state.requested_open_free_reed_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Granular") || active_kind.contains("Grain") || active_kind == "GranularSynthNode" || active_kind == "GranularFreezeNode" || active_kind == "GranularPitchShifter" {
                if ui.add(
                    egui::Button::new(RichText::new("☁ Open Granular Cloud Synthesis HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 34, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Granular Cloud Synthesis grain dispersion, pitch jitter & spray envelope HUD").clicked() {
                    state.requested_open_granular_cloud_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Spring") || active_kind.contains("Lattice") || active_kind == "SpringLatticeNode" || active_kind == "SpringReverb" || active_kind == "SpringTankModel" || active_kind == "SpringMassLattice" {
                if ui.add(
                    egui::Button::new(RichText::new("🌀 Open Spring-Mass Lattice Deformation HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 170, 0)))
                        .fill(Color32::from_rgb(38, 26, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Spring-Mass Lattice 6x6 wireframe displacement, Duffing non-linearity & dispersion HUD").clicked() {
                    state.requested_open_spring_lattice_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("WaveguideMesh") || active_kind.contains("MeshPlate") || active_kind.contains("MeshMembrane") || active_kind == "WaveguideMeshNode" || active_kind == "WaveguideMesh2D" || active_kind == "RectilinearWaveguideMesh" || active_kind == "WaveguideMeshBoundary" || active_kind == "WaveguideMesh" {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open 2D Physical Waveguide Resonator Mesh HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 30, 44))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive 2D Physical Waveguide Mesh 3D wireframe displacement, strike puck & boundary reflection HUD").clicked() {
                    state.requested_open_waveguide_mesh_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("PluckedString") || active_kind.contains("CommutedPlucked") || active_kind == "PluckedStringNode" || active_kind == "CommutedPluckedStringNode" || active_kind == "CommutedPluckedString" || active_kind == "PluckedStringWaveguide" || active_kind == "KarplusStrong" {
                if ui.add(
                    egui::Button::new(RichText::new("🎸 Open Plucked & Struck Waveguide String HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(44, 36, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Karplus-Strong Plucked String hammer/plectrum contact force, triangular deflection & dual polarization HUD").clicked() {
                    state.requested_open_plucked_string_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Bellows") || active_kind.contains("Cassotto") || active_kind == "PneumaticBellows" || active_kind == "CassottoChamber" || active_kind == "AccordionBellows" || active_kind == "BellowsDynamics" {
                if ui.add(
                    egui::Button::new(RichText::new("🪗 Open Bellows Compression Dynamics HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(217, 119, 6)))
                        .fill(Color32::from_rgb(38, 28, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(217, 119, 6)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Pneumatic Bellows chamber pressure force, pallet valve velocity & push/pull airflow HUD").clicked() {
                    state.requested_open_bellows_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Jawari") || active_kind.contains("Tarab") || active_kind == "JawariBridge" || active_kind == "TarabResonatorBank" || active_kind == "TarabStringResonator" || active_kind == "SitarGourdBody" || active_kind == "SitarBridge" {
                if ui.add(
                    egui::Button::new(RichText::new("🪕 Open Sitar Curved Jawari Bridge HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(38, 28, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive curved Jawari buzz bridge clearance gap, cotton Jiva thread & 13-string Tarab sympathetic spectrum HUD").clicked() {
                    state.requested_open_jawari_bridge_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Soundboard") || active_kind.contains("SoundboardBridge") || active_kind == "SoundboardBridgeModel" || active_kind == "PianoSoundboard" || active_kind == "SpruceSoundboard" {
                if ui.add(
                    egui::Button::new(RichText::new("🪵 Open Spruce Soundboard & Bridge HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(16, 185, 129)))
                        .fill(Color32::from_rgb(16, 40, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Spruce Soundboard modal vibration heatmap, bridge mechanical impedance & decay scale HUD").clicked() {
                    state.requested_open_soundboard_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Sympathetic") || active_kind.contains("SympatheticCoupling") || active_kind == "SympatheticCouplingModel" || active_kind == "SympatheticStringMatrix" || active_kind == "DroneStrings" {
                if ui.add(
                    egui::Button::new(RichText::new("✨ Open Sympathetic Resonance Coupling HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 34, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Multi-String Sympathetic Resonance Energy Transfer Matrix (Cij) & open string excitation HUD").clicked() {
                    state.requested_open_sympathetic_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("WoodwindJet") || active_kind.contains("FluteJet") || active_kind.contains("AirJet") || active_kind.contains("WoodwindModel") || active_kind == "WoodwindJetView" || active_kind == "AeroacousticFluteJetExciter" || active_kind == "AcousticConcertFluteAirJetModel" || active_kind == "WoodwindJetNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🌬 Open Woodwind Air-Jet Embouchure HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 34, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Physical Modeling Woodwind Air-Jet Embouchure & Tonehole Radiation Impedance HUD").clicked() {
                    state.requested_open_woodwind_jet_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Tonehole") || active_kind.contains("BoreModel") || active_kind == "ToneholeMatrixView" || active_kind == "ToneholeMatrix" || active_kind == "ToneholeGrid" || active_kind == "WoodwindToneholeGrid" || active_kind == "ToneholeLattice" {
                if ui.add(
                    egui::Button::new(RichText::new("🕳 Open Woodwind 6-Tonehole Radiation HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
                        .fill(Color32::from_rgb(38, 20, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Woodwind 6-Tonehole Acoustic Radiation Matrix & Bore Standing Wave HUD").clicked() {
                    state.requested_open_tonehole_matrix_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("PlateTank") || active_kind.contains("PlateReverb") || active_kind.contains("PlateDispersion") || active_kind == "PlateTankNode" || active_kind == "PlateDispersionView" || active_kind == "PlateReverbNode" || active_kind.contains("EMT140") {
                if ui.add(
                    egui::Button::new(RichText::new("🛸 Open Plate Dispersion & APDN Reverb HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 34, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Mechanical Plate Dispersion & Allpass Delay Network Reverb HUD").clicked() {
                    state.requested_open_plate_dispersion_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("PercussionMembrane") || active_kind.contains("MembranePercussion") || active_kind.contains("MembraneCavity") || active_kind.contains("MembraneResonator") || active_kind == "PercussionMembrane" || active_kind == "MembraneCavityView" || active_kind == "MembranePercussionModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🥁 Open Membrane Cavity & Drum Displacement HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 170, 0)))
                        .fill(Color32::from_rgb(38, 28, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Membrane Cavity Phase Canvas & 2D Drum Displacement HUD").clicked() {
                    state.requested_open_membrane_cavity_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("EmbouchureAngle") || active_kind.contains("ShakuhachiEmbouchure") || active_kind.contains("FluteEmbouchure") || active_kind == "EmbouchureAngleView" || active_kind == "EmbouchureAngle" || active_kind.contains("MeriKari") || active_kind.contains("Utaguchi") {
                if ui.add(
                    egui::Button::new(RichText::new("🎋 Open Shakuhachi Embouchure & Meri/Kari HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 34, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Shakuhachi Embouchure splitting angle, Bernoulli blowing pressure & Meri/Kari radiation HUD").clicked() {
                    state.requested_open_embouchure_angle_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("FrictionOrbit") || active_kind.contains("StickSlip") || active_kind.contains("BowedFriction") || active_kind == "FrictionOrbitView" || active_kind == "FrictionOrbit" || active_kind.contains("RosinHysteresis") || active_kind.contains("HelmholtzOrbit") {
                if ui.add(
                    egui::Button::new(RichText::new("🎻 Open Bowed String Stick-Slip Friction & Orbit HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
                        .fill(Color32::from_rgb(38, 20, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Bowed String stick-slip friction characteristic, Helmholtz phase orbit & Rosin hysteresis HUD").clicked() {
                    state.requested_open_friction_orbit_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("RankVoicing") || active_kind.contains("PipeOrganFlute") || active_kind.contains("OrganRank") || active_kind == "RankVoicingView" || active_kind == "RankVoicing" || active_kind.contains("FlueCutup") || active_kind.contains("PneumaticPipeOrganFluteRank") {
                if ui.add(
                    egui::Button::new(RichText::new("⛪ Open Pipe Organ Rank Voicing & Flue Cutup HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 180, 50)))
                        .fill(Color32::from_rgb(38, 28, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 50)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Pipe Organ Rank Voicing mouth cutup, toe hole regulation aperture & acoustic radiation HUD").clicked() {
                    state.requested_open_rank_voicing_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TineResonator") || active_kind.contains("TinePickup") || active_kind.contains("TineResonatorPickup") || active_kind == "TineResonatorView" || active_kind == "TineResonator" || active_kind.contains("EpArticulation") || active_kind.contains("ElectricPiano") {
                if ui.add(
                    egui::Button::new(RichText::new("🎹 Open Electric Piano Tine & Tremolo Orbit HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 183, 3)))
                        .fill(Color32::from_rgb(36, 26, 8))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 183, 3)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Electric Piano Tine Resonator cantilever deflection, tonebar coupling & optical tremolo orbit HUD").clicked() {
                    state.requested_open_tine_resonator_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SpringReverb") || active_kind.contains("SpringTank") || active_kind.contains("AnalogSpring") || active_kind.contains("SpringMass") || active_kind == "SpringReverbView" || active_kind == "AnalogSpringReverbTank" || active_kind == "NonlinearSpringReverbTank" {
                if ui.add(
                    egui::Button::new(RichText::new("🌀 Open Spring Reverb Tank & Mechanical Dispersion HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 28, 44))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Spring Reverb Tank helical coil simulation & mechanical boing chirp dispersion HUD").clicked() {
                    state.requested_open_spring_reverb_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("CombResonator") || active_kind.contains("CombFilter") || active_kind.contains("ResonantComb") || active_kind == "CombResonatorView" || active_kind == "CombResonatorNode" || active_kind == "ResonantPhasedCombArray" {
                if ui.add(
                    egui::Button::new(RichText::new("🪮 Open Spectral Comb Resonator & Matrix HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(40, 32, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Dynamic Spectral Comb Resonator harmonic teeth transfer curve & polarity matrix HUD").clicked() {
                    state.requested_open_comb_resonator_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("WavefrontReflection") || active_kind.contains("Wavefront") || active_kind.contains("RaytracedEarlyReflection") || active_kind == "WavefrontReflectionView" || active_kind == "WavefrontReflectionNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🌊 Open Wavefront Reflection Raytracing HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 28, 44))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Neural Acoustic Wavefront Boundary Reflection Raytracing & Impulse Decay HUD").clicked() {
                    state.requested_open_wavefront_reflection_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("DiffractivePropagation") || active_kind.contains("Diffraction") || active_kind == "DiffractivePropagationView" || active_kind == "DiffractivePropagationNode" {
                if ui.add(
                    egui::Button::new(RichText::new("📐 Open Diffractive Wave Propagation HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 180, 0)))
                        .fill(Color32::from_rgb(38, 28, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Neural Acoustic Continuous Latent Diffractive Wave Propagation HUD").clicked() {
                    state.requested_open_diffractive_propagation_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MembraneResonator") || active_kind.contains("MembranePercussion") || active_kind == "MembraneResonatorView" || active_kind == "MembraneResonatorNode" || active_kind == "MembranePercussionModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🥁 Open Elastic Drumhead Membrane Resonator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 170, 0)))
                        .fill(Color32::from_rgb(38, 26, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Physical Modeling Acoustic Membrane Percussion & Strike Velocity Resonance HUD").clicked() {
                    state.requested_open_membrane_resonator_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MembranePlate") || active_kind.contains("PlateResonator") || active_kind == "MembranePlateView" || active_kind == "MembranePlateModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🍽 Open Coupled 2D Membrane & Plate Resonator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 28, 44))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Physical Modeling Acoustic Membrane/Plate Percussion & Boundary Strike Impedance HUD").clicked() {
                    state.requested_open_membrane_plate_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Idiophone") || active_kind.contains("Marimba") || active_kind.contains("Xylophone") || active_kind.contains("Vibraphone") || active_kind == "IdiophoneSpectrum" || active_kind == "StruckIdiophoneResonatorNode" || active_kind == "IdiophoneResonator" || active_kind == "ModalIdiophoneResonator" || active_kind == "ModalIdiophoneChimeBank" {
                if ui.add(
                    egui::Button::new(RichText::new("🎵 Open Struck Idiophone Modal Resonator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 190, 40)))
                        .fill(Color32::from_rgb(38, 28, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 190, 40)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Physical Modeling Struck Idiophone Resonator Bank & Mallet Dynamics HUD").clicked() {
                    state.requested_open_idiophone_spectrum_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Sonar") || active_kind.contains("Hydrophone") || active_kind == "SonarHydrophoneNode" || active_kind == "SonarHydrophoneView" {
                if ui.add(
                    egui::Button::new(RichText::new("🌊 Open Underwater Acoustic Sonar & Hydrophone HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 210, 255)))
                        .fill(Color32::from_rgb(10, 28, 44))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 210, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Physical Modeling Underwater Acoustic Sonar & Ocean Hydrophone Cavitation HUD").clicked() {
                    state.requested_open_sonar_hydrophone_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Hoa5") || active_kind.contains("Ambisonic5") || active_kind.contains("HOA5") || active_kind == "Hoa5BinauralView" || active_kind == "Hoa5BinauralNode" || active_kind == "Ambisonics5thOrderDecoder" || active_kind.contains("HigherOrderAmbisonics") || active_kind.contains("Hoa5thOrder") {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open 5th-Order Ambisonics HOA5 Binaural HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(157, 78, 221)))
                        .fill(Color32::from_rgb(28, 14, 44))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(157, 78, 221)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Broadcast Mastering Immersive 5th-Order (36-Channel) Higher-Order Ambisonics Spherical Virtualizer HUD").clicked() {
                    state.requested_open_hoa5_binaural_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Mpegh") || active_kind.contains("MPEG-H") || active_kind.contains("MpegH") || active_kind == "Mpegh3DSpatializerView" || active_kind == "Mpegh3DSpatializerNode" || active_kind == "Mpegh3DObjectSpatializer" || active_kind.contains("MpeghSpatializer") {
                if ui.add(
                    egui::Button::new(RichText::new("🎧 Open MPEG-H 3D Immersive Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(10, 36, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Broadcast Mastering Immersive MPEG-H 3D Audio Object Metadata Spatializer HUD").clicked() {
                    state.requested_open_mpegh_3d_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Atmos916") || active_kind.contains("DolbyAtmos") || active_kind == "Atmos916Spatializer" || active_kind == "Atmos916SpatializerView" || active_kind.contains("AtmosBed") || active_kind.contains("AtmosSpatializer") {
                if ui.add(
                    egui::Button::new(RichText::new("🎬 Open Dolby Atmos 9.1.6 3D Room Raytracer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 36, 26))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Broadcast Mastering Dolby Atmos 9.1.6 3D Acoustic Room Raytracing HUD").clicked() {
                    state.requested_open_atmos_916_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Auro3d") || active_kind.contains("Auro-3D") || active_kind.contains("Auro131") || active_kind == "Auro3dSpatializer" || active_kind == "Auro3dSpatializerView" || active_kind.contains("AuroSpatializer") {
                if ui.add(
                    egui::Button::new(RichText::new("🏔 Open Auro-3D 13.1 Tri-Level Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 171, 0)))
                        .fill(Color32::from_rgb(38, 28, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 171, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Broadcast Mastering Auro-3D 13.1 Tri-Level Height Elevation Spatializer HUD").clicked() {
                    state.requested_open_auro3d_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Nhk222") || active_kind.contains("NHK222") || active_kind == "Nhk222Spatializer" || active_kind == "Nhk222SpatializerView" || active_kind.contains("NhkSpatializer") {
                if ui.add(
                    egui::Button::new(RichText::new("🛰 Open NHK 22.2 Super Hi-Vision Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 32, 45))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Broadcast Mastering NHK 22.2 Super Hi-Vision Hemispherical Spatializer HUD").clicked() {
                    state.requested_open_nhk222_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("WfsArray") || active_kind.contains("WfsAcoustic") || active_kind.contains("WfsPlanar") || active_kind == "WfsArraySpatializerNode" || active_kind == "WfsArraySpatializerView" || active_kind.contains("WaveFieldSynthesis") {
                if ui.add(
                    egui::Button::new(RichText::new("🌊 Open WFS Holographic Acoustic Array HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 38, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Broadcast Mastering Wave Field Synthesis (WFS) Holographic Linear Array HUD").clicked() {
                    state.requested_open_wfs_array_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("BinauralSpatialPanner") || active_kind.contains("BinauralPanner") || active_kind == "BinauralPannerView" || active_kind == "BinauralSpatialPannerNode" || active_kind.contains("BinauralHrtf") || active_kind.contains("HrtfPanner") {
                if ui.add(
                    egui::Button::new(RichText::new("🎧 Open Binaural HRTF 3D Orbit Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 32, 45))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Spatial Binaural Head-Related Transfer Function (HRTF) 3D Orbit Spatializer HUD").clicked() {
                    state.requested_open_binaural_panner_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("BinauralBrir") || active_kind.contains("PartitionedBinauralHrtfConvolver") || active_kind == "BinauralBrirView" || active_kind.contains("BrirSpatializer") || active_kind.contains("RoomImpulseResponse") || active_kind.contains("BinauralRoom") {
                if ui.add(
                    egui::Button::new(RichText::new("🏛 Open Binaural BRIR Room Impulse Response HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 38, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Multi-Source Binaural Room Impulse Response (BRIR) Acoustic Spatializer HUD").clicked() {
                    state.requested_open_binaural_brir_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ContinuousSpatialPanner") || active_kind.contains("DistanceDoppler") || active_kind.contains("DopplerSpatializer") || active_kind == "ContinuousSpatialPannerDoppler3D" || active_kind == "ContinuousDopplerView" || active_kind.contains("BinauralDoppler") || active_kind.contains("AmbisonicBFormatDoppler") {
                if ui.add(
                    egui::Button::new(RichText::new("🚀 Open Continuous 3D Doppler Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(12, 30, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Continuous 3D Kinematic Spatializer & Doppler Shift Engine HUD").clicked() {
                    state.requested_open_continuous_doppler_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SpatialRoom") || active_kind.contains("ImageSourceRoom") || active_kind == "SpatialRoomNode" || active_kind == "SpatialRoomView" || active_kind.contains("RoomAcousticModel") || active_kind.contains("ShoeboxRoom") {
                if ui.add(
                    egui::Button::new(RichText::new("🏛️ Open 3D Shoebox Room Acoustics & Reverb HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 38, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive 3D Shoebox Room Acoustics & 6-Wall Early Reflection / Diffuse FDN Reverb HUD").clicked() {
                    state.requested_open_spatial_room_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("RotaryDualHorn") || active_kind.contains("RotaryDualDrum") || active_kind.contains("RotarySpeakerAcousticDeflector") || active_kind.contains("RotaryDoppler") || active_kind.contains("RotaryCabinet") || active_kind.contains("DualRotorLeslie") || active_kind == "RotaryDopplerView" {
                if ui.add(
                    egui::Button::new(RichText::new("🌪️ Open Stereo Rotary Doppler & Acoustic Visualizer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 32, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Stereo Rotary Speaker Horn/Drum Doppler Acceleration & Dual-Mic Distance Visualizer HUD").clicked() {
                    state.requested_open_rotary_doppler_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("VolumetricRaytracedRoomAcoustics") || active_kind.contains("BinauralRaytracedEarlyReflection") || active_kind.contains("RaytracedReverb") || active_kind == "RaytracedReverbView" || active_kind.contains("RaytracedEarlyReflection") || active_kind.contains("RaytracedRoom") {
                if ui.add(
                    egui::Button::new(RichText::new("⚡ Open Acoustic Early Reflections Raytracer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(40, 32, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open interactive Acoustic Early Reflections Stochastic Raytracer & Binaural Distance Attenuation HUD").clicked() {
                    state.requested_open_raytraced_reverb_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("AtmosSurround") || active_kind.contains("SurroundStemSplitterBedObject") || active_kind.contains("SurroundDownmixer") || active_kind == "AtmosSurroundNode" || active_kind == "AtmosSurroundView" {
                if ui.add(
                    egui::Button::new(RichText::new("🌌 Open 7.1.4 Dolby Atmos Surround Bed HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 28, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Master Broadcast 7.1.4 Dolby Atmos 3D Immersive Bed & Object Panning Radar HUD").clicked() {
                    state.requested_open_atmos_surround_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("AtmosProximity") || active_kind.contains("Atmos916Spatializer") || active_kind == "AtmosProximityNode" || active_kind == "AtmosProximityView" {
                if ui.add(
                    egui::Button::new(RichText::new("📡 Open 7.1.4 Dolby Atmos Spherical Proximity HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 180, 0)))
                        .fill(Color32::from_rgb(44, 32, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Broadcast Mastering Immersive 3D 7.1.4 Dolby Atmos Binaural Distance Compensation HUD").clicked() {
                    state.requested_open_atmos_proximity_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MpeghTrajectory") || active_kind.contains("MpegHTrajectory") || active_kind == "MpeghTrajectoryView" || active_kind == "MpeghTrajectoryNode" || active_kind == "MpeghTrajectorySpatializer" {
                if ui.add(
                    egui::Button::new(RichText::new("💫 Open MPEG-H 3D Dynamic Trajectory HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 28, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Broadcast Mastering Immersive MPEG-H 3D Dynamic Object-Based Audio Trajectory Panner HUD").clicked() {
                    state.requested_open_mpegh_trajectory_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Nhk222Immersion") || active_kind.contains("NHK222Immersion") || active_kind == "Nhk222ImmersionView" || active_kind == "Nhk222ImmersionNode" || active_kind == "Nhk222Spatializer" {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open NHK 22.2 3-Layer Spherical Immersion HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(10, 38, 30))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Broadcast Mastering Immersive 22.2 Multichannel Audio (NHK 22.2) 3-Layer Spherical Listener Immersion HUD").clicked() {
                    state.requested_open_nhk222_immersion_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Hoa4") || active_kind.contains("HOA4") || active_kind == "Hoa4SpatializerView" || active_kind == "Hoa4Spatializer" || active_kind.contains("Ambisonics4thOrder") || active_kind.contains("Hoa4Sphere") {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open HOA 4th-Order 25-ch Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 28, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Broadcast Mastering Immersive Higher-Order Ambisonics 4th-Order 25-ch 3D Energy Density HUD").clicked() {
                    state.requested_open_hoa4_spatializer_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MpeghSpatializer") || active_kind.contains("MPEGHSpatializer") || active_kind == "MpeghSpatializerView" || active_kind == "MpeghSpatializerNode" || active_kind.contains("MpeghHrtf") || active_kind == "MpeghSpatialAudio" {
                if ui.add(
                    egui::Button::new(RichText::new("📡 Open MPEG-H 3D Spatial Audio & HRTF HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(10, 38, 30))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Broadcast Mastering Immersive MPEG-H 3D Spatial Audio & Personalized HRTF Profile HUD").clicked() {
                    state.requested_open_mpegh_spatializer_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SpatialTrajectory") || active_kind == "SpatialTrajectoryView" || active_kind.contains("TrajectorySpline") || active_kind == "SpatialTrajectoryNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🚀 Open 3D Spatial Trajectory & Granular HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 28, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 3D Spatial Trajectory Polar Canvas & Granular Grain Cloud Density HUD").clicked() {
                    state.requested_open_spatial_trajectory_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("AmbisonicRadar") || active_kind == "AmbisonicRadarView" || active_kind.contains("AmbisonicPanner") || active_kind == "AmbisonicRadarNode" || active_kind.contains("SurroundPanner") {
                if ui.add(
                    egui::Button::new(RichText::new("📡 Open 3D Ambisonic Trajectory Radar HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(10, 38, 30))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 3D Ambisonic Trajectory Radar & Multi-Channel Surround Sound Panner HUD").clicked() {
                    state.requested_open_ambisonic_radar_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("HoaSpatializer") || active_kind == "HoaSpatializerView" || active_kind == "HoaSpatializerNode" || active_kind.contains("DolbyAtmos714") {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open HOA 7.1.4 3D Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 28, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Dolby Atmos HOA 7.1.4 3D Spatializer & Binaural Head-Tracking HUD").clicked() {
                    state.requested_open_hoa_spatializer_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralTimbreMorph") || active_kind.contains("TimbreMorph") || active_kind == "NeuralTimbreMorphView" || active_kind == "NeuralTimbreMorphNode" || active_kind == "NeuralTimbreMorphSynthesizer" || active_kind.contains("DiffusionVocoder") {
                if ui.add(
                    egui::Button::new(RichText::new("🧬 Open Neural Timbre Morph HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(180, 90, 255)))
                        .fill(Color32::from_rgb(28, 14, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Timbre Morphing Diffusion Vocoder & Resynthesizer HUD").clicked() {
                    state.requested_open_neural_timbre_morph_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralRadiance") || active_kind.contains("NeRFAcoustic") || active_kind == "NeuralRadianceView" || active_kind == "NeuralRadianceNode" || active_kind.contains("ContinuousRadiance") {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open Neural Radiance Field HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(157, 78, 221)))
                        .fill(Color32::from_rgb(26, 14, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(157, 78, 221)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Acoustic HRTF/BRIR Continuous Radiance Field HUD").clicked() {
                    state.requested_open_neural_radiance_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralVocalStylizer") || active_kind.contains("VocalStylizer") || active_kind == "NeuralVocalStylizerView" || active_kind == "NeuralVocalStylizerNode" || active_kind.contains("VocalExpression") || active_kind.contains("MelismaResynthesizer") {
                if ui.add(
                    egui::Button::new(RichText::new("🎤 Open Neural Vocal Stylizer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 93, 143)))
                        .fill(Color32::from_rgb(48, 14, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 93, 143)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Polyphonic Vocal Stylizer & Microtonal Ornament Resynthesizer HUD").clicked() {
                    state.requested_open_neural_vocal_stylizer_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralSpeechToSinging") || active_kind.contains("SpeechToSinging") || active_kind == "NeuralSpeechToSingingView" || active_kind == "NeuralSpeechToSingingNode" || active_kind.contains("SingingVoice") || active_kind.contains("ProsodyIntonation") {
                if ui.add(
                    egui::Button::new(RichText::new("🎙 Open Speech-to-Singing HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 36, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Speech-to-Singing Synthesis & Pitch Retuning HUD").clicked() {
                    state.requested_open_neural_speech_to_singing_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralChoirFormant") || active_kind.contains("ChoirFormant") || active_kind == "NeuralChoirFormantView" || active_kind == "NeuralChoirFormantNode" || active_kind.contains("ChoirEnsemble") || active_kind.contains("VowelTrajectory") {
                if ui.add(
                    egui::Button::new(RichText::new("👥 Open Choir Formant HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(48, 42, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Polyphonic Choir Formant Morpher & Vowel Space HUD").clicked() {
                    state.requested_open_neural_choir_formant_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralVocoderMorph") || active_kind.contains("VocoderMorph") || active_kind == "NeuralVocoderMorphView" || active_kind == "NeuralVocoderMorphNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🎙 Open Vocoder Morpher HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 36, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Multi-Stage Neural Vocoder Formant Morpher HUD").clicked() {
                    state.requested_open_neural_vocoder_morph_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralWavetable") || active_kind.contains("DifferentialWavetable") || active_kind == "NeuralWavetableView" || active_kind == "NeuralDifferentialWavetableLatentOscillator" || active_kind.contains("LatentWavetable") || active_kind == "NeuralDifferentiableLatentWavetableSynthesizer" {
                if ui.add(
                    egui::Button::new(RichText::new("🌊 Open Neural Wavetable HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(180, 90, 255)))
                        .fill(Color32::from_rgb(32, 16, 48))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Wavetable Morphing Synthesizer HUD").clicked() {
                    state.requested_open_neural_wavetable_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralPhoneme") || active_kind.contains("PhonemeMorph") || active_kind == "NeuralPhonemeView" || active_kind == "NeuralPhonemeNode" || active_kind.contains("Phoneme") {
                if ui.add(
                    egui::Button::new(RichText::new("🗣 Open Phoneme Morpher HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(180, 90, 255)))
                        .fill(Color32::from_rgb(28, 16, 42))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Audio Latent Style Transfer & Phoneme Morphing Vocoder HUD").clicked() {
                    state.requested_open_neural_phoneme_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralDereverb") || active_kind.contains("Dereverb") || active_kind == "NeuralDereverbView" || active_kind == "NeuralDereverbNode" || active_kind.contains("Deconvolution") {
                if ui.add(
                    egui::Button::new(RichText::new("🏛 Open Neural Dereverb HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 245, 212)))
                        .fill(Color32::from_rgb(10, 32, 36))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 245, 212)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Acoustic Blind Dereverberation & Deconvolution HUD").clicked() {
                    state.requested_open_neural_dereverb_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralSuperResolution") || active_kind.contains("SuperResolution") || active_kind == "NeuralSuperResolutionView" || active_kind == "NeuralSuperResolutionNode" || active_kind.contains("SuperRes") {
                if ui.add(
                    egui::Button::new(RichText::new("✨ Open Super-Resolution HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(15, 23, 42))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Audio Super-Resolution & Bandwidth Extension HUD").clicked() {
                    state.requested_open_neural_super_resolution_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NamAmp") || active_kind.contains("NamModel") || active_kind == "NamAmpView" || active_kind == "NamAmpNode" || active_kind.contains("NeuralAmp") || active_kind.contains("WaveNet") {
                if ui.add(
                    egui::Button::new(RichText::new("🎸 Open NAM Amp HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(36, 24, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Amp Modeler (NAM) WaveNet Guitar & Bass Amplifier HUD").clicked() {
                    state.requested_open_nam_amp_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralInpaint") || active_kind.contains("Inpaint") || active_kind == "NeuralInpaintView" || active_kind == "NeuralInpaintNode" || active_kind.contains("SpectralRepair") {
                if ui.add(
                    egui::Button::new(RichText::new("🩹 Open Inpainter HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 30, 36))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Diffusion Audio Inpainter & Generative Spectral Repair HUD").clicked() {
                    state.requested_open_neural_inpaint_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("NeuralTimbre") || active_kind.contains("TimbreTransfer") || active_kind == "NeuralTimbreView" || active_kind == "NeuralTimbreNode" || active_kind.contains("LatentFlow") {
                if ui.add(
                    egui::Button::new(RichText::new("🧬 Open Timbre HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(244, 63, 94)))
                        .fill(Color32::from_rgb(36, 12, 20))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(244, 63, 94)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural Timbre Transfer Morphing Resynthesizer HUD").clicked() {
                    state.requested_open_neural_timbre_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Bitcrusher") || active_kind.contains("BitCrush") || active_kind == "BitcrusherMorphView" || active_kind == "BitcrusherNode" || active_kind.contains("SampleRateReduction") {
                if ui.add(
                    egui::Button::new(RichText::new("🎛 Open Bitcrusher Morphology HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
                        .fill(Color32::from_rgb(28, 20, 16))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Tactile Bitcrusher & Quantization Morphology HUD").clicked() {
                    state.requested_open_bitcrusher_morph_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("BbdChorus") || active_kind.contains("Chorus") || active_kind == "BbdChorusView" || active_kind == "EffectChorus" || active_kind.contains("BucketBrigade") || active_kind.contains("LissajousChorus") {
                if ui.add(
                    egui::Button::new(RichText::new("📻 Open BBD Chorus HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(16, 28, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Multi-Voice Analog Bucket-Brigade (BBD) Chorus Matrix HUD").clicked() {
                    state.requested_open_bbd_chorus_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Tube") || active_kind.contains("Vacuum") || active_kind.contains("Triode") || active_kind == "TubeBiasView" || active_kind == "TubeSaturation" || active_kind.contains("TubeAmp") {
                if ui.add(
                    egui::Button::new(RichText::new("⚡ Open Vacuum Tube Bias HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(32, 26, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Physical Vacuum Tube Triode Bias & Harmonic Distortion HUD").clicked() {
                    state.requested_open_tube_bias_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Tape") || active_kind.contains("Hysteresis") || active_kind == "TapeSaturationView" || active_kind == "TapeSaturation" || active_kind.contains("TapeWarmth") || active_kind.contains("ReelToReel") {
                if ui.add(
                    egui::Button::new(RichText::new("📼 Open Tape Saturation HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 179, 0)))
                        .fill(Color32::from_rgb(30, 24, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 179, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Analog Reel-to-Reel Tape Saturation & Magnetic Hysteresis HUD").clicked() {
                    state.requested_open_tape_saturation_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Ladder") || active_kind.contains("Moog") || active_kind.contains("Tb303") || active_kind == "LadderFilterView" || active_kind == "LadderFilter" || active_kind.contains("FilterLadder") {
                if ui.add(
                    egui::Button::new(RichText::new("🎛 Open Ladder Filter HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 28, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Analog Ladder 24dB/oct Diode/Transistor Filter & Self-Oscillation HUD").clicked() {
                    state.requested_open_ladder_filter_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Granular") || active_kind.contains("Freeze") || active_kind.contains("Grain") || active_kind == "GranularFreezeView" || active_kind == "GranularFreeze" || active_kind.contains("CloudFreeze") {
                if ui.add(
                    egui::Button::new(RichText::new("❄ Open Granular Freeze HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 32, 26))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Granular Spectral Cloud Freeze & Grain Trajectory HUD").clicked() {
                    state.requested_open_granular_freeze_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("AutoWah") || active_kind.contains("Wah") || active_kind == "AutoWahView" || active_kind == "AutoWahNode" || active_kind.contains("WahFilter") {
                if ui.add(
                    egui::Button::new(RichText::new("🎛 Open Auto-Wah HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(6, 214, 160)))
                        .fill(Color32::from_rgb(12, 32, 26))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(6, 214, 160)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Dynamic Resonant Auto-Wah Filter HUD").clicked() {
                    state.requested_open_auto_wah_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Formant") || active_kind.contains("Vowel") || active_kind == "FormantFilterView" || active_kind == "FormantFilterNode" || active_kind.contains("FormantFilter") {
                if ui.add(
                    egui::Button::new(RichText::new("🗣 Open Formant Filter HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(32, 28, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 5-Vowel Phonetic Formant Filter Resonator HUD").clicked() {
                    state.requested_open_formant_filter_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Limiter") || active_kind.contains("TruePeak") || active_kind == "OversampledLimiterNode" || active_kind == "TruePeakOversampledLimiter" || active_kind.contains("PeakLimiter") {
                if ui.add(
                    egui::Button::new(RichText::new("🛡️ Open True-Peak Limiter HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 28, 40))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering True-Peak 8x Oversampled Limiter & Noise Shaping HUD").clicked() {
                    state.requested_open_oversampled_limiter_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("VariMu") || active_kind.contains("VariableMu") || active_kind == "VariMuMasterNode" || active_kind == "VariMuMasterLimiter" || active_kind == "MasterStereoVariMuLimiter" || active_kind.contains("ValveLimiter") {
                if ui.add(
                    egui::Button::new(RichText::new("📻 Open Vari-Mu Compressor HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 170, 50)))
                        .fill(Color32::from_rgb(38, 24, 18))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 50)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Dual-Mono Variable-Mu Vacuum Tube Optical Compressor HUD").clicked() {
                    state.requested_open_vari_mu_master_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ThroughZero") || active_kind.contains("Flanger") || active_kind == "ThroughZeroFlangerNode" || active_kind == "EffectFlanger" || active_kind.contains("TapeFlanger") {
                if ui.add(
                    egui::Button::new(RichText::new("🌀 Open Through-Zero Flanger HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 28, 40))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Analog Tape Flanger & Feedback Through-Zero Delay Modulator HUD").clicked() {
                    state.requested_open_through_zero_flanger_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Multitap") || active_kind.contains("MultiTap") || active_kind == "MultitapDelayNode" || active_kind.contains("TapDelay") || active_kind == "MultiTapModulatedDiffuser" {
                if ui.add(
                    egui::Button::new(RichText::new("🎛️ Open Multi-Tap Delay HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(16, 26, 42))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Multi-Tap Delay Matrix & Stereo Spatial Tap-Tempo Bounce Editor HUD").clicked() {
                    state.requested_open_multitap_delay_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("FrequencyShift") || active_kind.contains("FreqShift") || active_kind == "FrequencyShifterNode" || active_kind == "FrequencyShifter" || active_kind == "FrequencyShifterRingModulator" {
                if ui.add(
                    egui::Button::new(RichText::new("🎛 Open Frequency Shifter HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 28, 40))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Frequency Shifter & SSB Quadrature Modulator HUD").clicked() {
                    state.requested_open_frequency_shifter_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("OpticalCompressor") || active_kind.contains("OptoComp") || active_kind == "OpticalCompressorNode" || active_kind.contains("VactrolCompressor") || active_kind == "OpticalTubeCompressorLimiter" || active_kind == "OptoelectronicVactrolOptocoupler" || active_kind == "OpticalVactrolPeakMasterCompressor" {
                if ui.add(
                    egui::Button::new(RichText::new("💡 Open Optical Compressor HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(38, 34, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Vintage Optical & VCA Compressor Knee & Gain Transfer Curve HUD").clicked() {
                    state.requested_open_optical_compressor_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("HarmonicExciter") || active_kind.contains("Exciter") || active_kind == "HarmonicExciterNode" || active_kind == "AuralExciter" || active_kind.contains("TapeExciter") {
                if ui.add(
                    egui::Button::new(RichText::new("✨ Open Harmonic Exciter HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 28, 40))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Dynamic Harmonic Exciter & Psychoacoustic Brilliance HUD").clicked() {
                    state.requested_open_harmonic_exciter_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("DynamicStereoWidth") || active_kind.contains("MasteringDynamicStereoWidthImager") || active_kind.contains("EllipticalBassMono") || active_kind == "DynamicStereoWidthNode" || active_kind.contains("SidePhaseUnmasker") {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open Dynamic Stereo Width HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(28, 24, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Dynamic Stereo Width & Bass Mono HUD").clicked() {
                    state.requested_open_dynamic_stereo_width_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("StereoWidener") || active_kind.contains("StereoWidth") || active_kind == "StereoWidenerNode" || active_kind.contains("HaasWidener") || active_kind.contains("TransientSplayStereoWidener") {
                if ui.add(
                    egui::Button::new(RichText::new("↔ Open Stereo Widener HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 32, 26))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Psychoacoustic Stereo Widener & Vector Scope HUD").clicked() {
                    state.requested_open_stereo_widener_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Subharmonic") || active_kind.contains("SubBass") || active_kind == "SubharmonicSynthNode" || active_kind == "SubharmonicGenerator" || active_kind.contains("SubSynth") {
                if ui.add(
                    egui::Button::new(RichText::new("🔊 Open Subharmonic Synth HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(180, 90, 255)))
                        .fill(Color32::from_rgb(28, 16, 40))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Psychoacoustic Subharmonic Synth & Phase Alignment HUD").clicked() {
                    state.requested_open_subharmonic_synth_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TapeFlutter") || active_kind.contains("TapeWow") || active_kind == "TapeFlutterNode" || active_kind == "TapeWowFlutter" || active_kind.contains("ReelFlutter") {
                if ui.add(
                    egui::Button::new(RichText::new("📼 Open Tape Wow/Flutter HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
                        .fill(Color32::from_rgb(38, 20, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Analog Tape Wow/Flutter & Hysteresis Saturation HUD").clicked() {
                    state.requested_open_tape_flutter_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TransientDesigner") || active_kind.contains("TransientShaper") || active_kind == "TransientDesignerNode" || active_kind == "TransientShaperNode" || active_kind.contains("TransientPunch") {
                if ui.add(
                    egui::Button::new(RichText::new("💥 Open Transient Designer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 28, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Tactile Transient Designer & Harmonic Punch HUD").clicked() {
                    state.requested_open_transient_designer_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("UpwardCompressor") || active_kind.contains("MultibandUpward") || active_kind.contains("OttCompressor") || active_kind == "UpwardCompressorNode" || active_kind.contains("MultibandOtt") {
                if ui.add(
                    egui::Button::new(RichText::new("⬆ Open Upward OTT HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 35, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Multiband Upward Compressor (OTT) HUD").clicked() {
                    state.requested_open_upward_compressor_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ResonanceSuppressor") || active_kind.contains("ResonanceNotch") || active_kind == "ResonanceSuppressorNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🎯 Open Resonance Suppressor HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 28, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Multi-Band Dynamic Resonance Suppressor & Notch HUD").clicked() {
                    state.requested_open_resonance_suppressor_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("FmMatrix") || active_kind.contains("FmSynthesizer") || active_kind.contains("Dx7") || active_kind == "FmMatrixNode" || active_kind == "FmMatrixSynthesizer" {
                if ui.add(
                    egui::Button::new(RichText::new("🎛 Open FM Matrix HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(38, 30, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 6-Operator FM Matrix Synthesizer HUD").clicked() {
                    state.requested_open_fm_matrix_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SpectralDeEsser") || active_kind.contains("DeEsser") || active_kind.contains("Deesser") || active_kind == "SpectralDeEsserNode" || active_kind == "DynamicSpectralDeEsser" || active_kind == "LinearPhaseDeEsser" {
                if ui.add(
                    egui::Button::new(RichText::new("🎙 Open Spectral De-Esser HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 28, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Dynamic Spectral De-Esser & Sibilance Reduction HUD").clicked() {
                    state.requested_open_spectral_deesser_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SpectralMatchingEq") || active_kind.contains("MatchingEq") || active_kind == "SpectralMatchingEqNode" || active_kind.contains("SpectrumMatching") {
                if ui.add(
                    egui::Button::new(RichText::new("📊 Open Spectral Matching EQ HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 35, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 64-Band Dynamic Linear-Phase Spectral Matching Equalizer HUD").clicked() {
                    state.requested_open_spectral_matching_eq_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MultibandSaturator") || active_kind.contains("MultibandSaturation") || active_kind == "MultibandSaturatorNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🔥 Open Multiband Saturator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
                        .fill(Color32::from_rgb(38, 18, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Master Bus Dynamic Multiband Saturator & Harmonic Warmth HUD").clicked() {
                    state.requested_open_multiband_saturator_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MultibandImager") || active_kind.contains("MultibandStereoImager") || active_kind.contains("StereoImager") || active_kind == "MultibandImagerNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open Multiband Imager HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 28, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Multiband Stereo Imager & Spectral Correlation Matrix HUD").clicked() {
                    state.requested_open_multiband_imager_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MultibandClipper") || active_kind.contains("MasteringClipper") || active_kind == "MultibandClipperNode" || active_kind == "TriBandMasteringClipper" {
                if ui.add(
                    egui::Button::new(RichText::new("✂ Open Multiband Clipper HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 26, 36))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Linear-Phase Dynamic Multiband Clipper HUD").clicked() {
                    state.requested_open_multiband_clipper_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MultibandExpander") || active_kind.contains("MasteringMidSideMultibandExpander") || active_kind == "MultibandExpanderNode" || active_kind.contains("MidSideMultibandExpander") {
                if ui.add(
                    egui::Button::new(RichText::new("📈 Open Multiband Expander HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(10, 32, 24))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 4-Band Dynamic Expander & Noise Gate HUD").clicked() {
                    state.requested_open_multiband_expander_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MultibandDecompressor") || active_kind.contains("DynamicDecompressor") || active_kind == "MultibandDecompressorNode" || active_kind.contains("UpwardDecompressor") || active_kind.contains("MasteringDecompressor") {
                if ui.add(
                    egui::Button::new(RichText::new("📈 Open Multiband De-Compressor HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(10, 28, 36))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Linear-Phase Multiband Upward De-Compressor HUD").clicked() {
                    state.requested_open_multiband_decompressor_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("DynamicCrestShaper") || active_kind.contains("CrestShaper") || active_kind == "DynamicCrestShaperNode" || active_kind.contains("PunchLeveler") || active_kind.contains("MasteringCrestShaper") {
                if ui.add(
                    egui::Button::new(RichText::new("💥 Open Dynamic Crest Shaper HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(217, 70, 239)))
                        .fill(Color32::from_rgb(28, 12, 34))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(217, 70, 239)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Multi-Band Dynamic Crest Shaper & Punch Leveler HUD").clicked() {
                    state.requested_open_dynamic_crest_shaper_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("LinearPhaseCrossover") || active_kind.contains("LinPhaseCrossover") || active_kind == "LinearPhaseCrossoverNode" || active_kind.contains("MultibandCrossover") || active_kind.contains("LinearPhaseLimiter") {
                if ui.add(
                    egui::Button::new(RichText::new("🎚 Open Linear-Phase Crossover HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 34, 26))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Dynamic Linear-Phase Crossover & Multiband Limiter HUD").clicked() {
                    state.requested_open_linear_phase_crossover_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ParallelTransientSaturator") || active_kind.contains("TransientSaturator") || active_kind == "ParallelTransientSaturatorNode" || active_kind.contains("ParallelSaturator") {
                if ui.add(
                    egui::Button::new(RichText::new("🔥 Open Parallel Transient Saturator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
                        .fill(Color32::from_rgb(34, 18, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Multi-Bus Parallel Dynamic Transient/Body Saturator HUD").clicked() {
                    state.requested_open_parallel_transient_saturator_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MidSideFocuser") || active_kind.contains("SideFocuser") || active_kind == "MidSideFocuserNode" || active_kind.contains("MonoBassFocuser") || active_kind.contains("MidPunchFocuser") {
                if ui.add(
                    egui::Button::new(RichText::new("🎯 Open Mid/Side Focuser HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(12, 28, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Linear-Phase Stereo Mid/Side Dynamic Punch & Multiband Mono-Bass Focuser HUD").clicked() {
                    state.requested_open_midside_focuser_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TransientClipper") || active_kind.contains("ClipperNode") || active_kind == "TransientClipperNode" || active_kind.contains("DynamicClipper") || active_kind.contains("MasterClipper") {
                if ui.add(
                    egui::Button::new(RichText::new("💥 Open Transient Clipper HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 107)))
                        .fill(Color32::from_rgb(36, 16, 18))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 107)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Multi-Band Dynamic Transient Clipper & Oversampled Ceiling HUD").clicked() {
                    state.requested_open_transient_clipper_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TapeFlux") || active_kind.contains("TapeFluxMaster") || active_kind == "TapeFluxMasterNode" || active_kind.contains("MasteringTape") || active_kind.contains("MagneticTape") {
                if ui.add(
                    egui::Button::new(RichText::new("📼 Open Tape Flux Master HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(235, 94, 40)))
                        .fill(Color32::from_rgb(34, 18, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(235, 94, 40)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Mastering Multi-Stage Magnetic Tape Flux Saturation & HF Hysteresis HUD").clicked() {
                    state.requested_open_tape_flux_master_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Declick") || active_kind.contains("DeClick") || active_kind.contains("VinylRestoration") || active_kind.contains("TransientDeclicker") || active_kind == "TransientDeclickerNode" || active_kind.contains("ClickRepair") {
                if ui.add(
                    egui::Button::new(RichText::new("🧹 Open Transient De-Clicker HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 24, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Linear-Phase Dynamic Transient De-Clicker & Vinyl Restoration HUD").clicked() {
                    state.requested_open_transient_declicker_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TransientGate") || active_kind.contains("SidechainGate") || active_kind.contains("NoiseGate") || active_kind == "TransientGateNode" || active_kind.contains("HysteresisGate") || active_kind.contains("TransientExpanderGate") {
                if ui.add(
                    egui::Button::new(RichText::new("⚡ Open Transient Gate HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(14, 32, 26))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Dynamic Transient Sidechain Expander/Gate & Hysteresis HUD").clicked() {
                    state.requested_open_transient_gate_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("DialogGating") || active_kind.contains("DialogGate") || active_kind.contains("LoudnessGating") || active_kind == "DialogGatingNode" || active_kind.contains("SpeechNormalization") || active_kind.contains("BS1770") || active_kind.contains("ItuLoudness") {
                if ui.add(
                    egui::Button::new(RichText::new("🎙 Open Dialog Gating HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 24, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Broadcast Mastering ITU-R BS.1770-4 Dialog Gating HUD").clicked() {
                    state.requested_open_dialog_gating_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TransientReconstructor") || active_kind.contains("TransientReconstruct") || active_kind == "TransientReconstructorNode" || active_kind.contains("CrestFactor") || active_kind.contains("AttackReconstructor") || active_kind.contains("MultibandTransient") {
                if ui.add(
                    egui::Button::new(RichText::new("💥 Open Transient Reconstructor HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 180, 0)))
                        .fill(Color32::from_rgb(32, 26, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Multiband Linear-Phase Transient Reconstructor & Crest Expander HUD").clicked() {
                    state.requested_open_transient_reconstructor_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TransientUnwrapper") || active_kind.contains("Unwrapper") || active_kind == "TransientUnwrapperNode" || active_kind.contains("DynamicUnwrapper") || active_kind.contains("DeCompression") {
                if ui.add(
                    egui::Button::new(RichText::new("🌐 Open Transient Unwrapper HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 24, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Psychoacoustic Stereo Transient Unwrapper & Spatial Depth HUD").clicked() {
                    state.requested_open_transient_unwrapper_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SpectralUnmasker") || active_kind.contains("Unmasker") || active_kind == "SpectralUnmaskerNode" || active_kind.contains("IntelligentSpectral") || active_kind.contains("SidechainUnmask") {
                if ui.add(
                    egui::Button::new(RichText::new("🌊 Open Spectral Unmasker HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
                        .fill(Color32::from_rgb(12, 32, 24))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Master Bus Multi-Point Spectral Dynamics Unmasker HUD").clicked() {
                    state.requested_open_spectral_unmasker_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SpectralDebleed") || active_kind.contains("Debleed") || active_kind == "SpectralDebleedNode" || active_kind.contains("AcousticBleed") || active_kind.contains("LeakageSeparator") {
                if ui.add(
                    egui::Button::new(RichText::new("🧹 Open Spectral De-Bleed HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 24, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Psychoacoustic Multi-Band Spectral Transient De-Bleed & Leakage Separator HUD").clicked() {
                    state.requested_open_spectral_debleed_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SpectralReshaper") || active_kind.contains("Reshaper") || active_kind == "SpectralReshaperNode" || active_kind.contains("SpectralEnvelope") || active_kind.contains("FormantReshaper") {
                if ui.add(
                    egui::Button::new(RichText::new("🎛 Open Spectral Reshaper HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
                        .fill(Color32::from_rgb(32, 20, 16))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Multi-Band Transient Spectral Reshaper & Formant Envelope HUD").clicked() {
                    state.requested_open_spectral_reshaper_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Cassotto") || active_kind.contains("ToneChamber") || active_kind.contains("Soundbox") || active_kind == "CassottoChamber" || active_kind == "CassottoToneChamberResonator" {
                if ui.add(
                    egui::Button::new(RichText::new("🪗 Open Cassotto Chamber HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(32, 24, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Physical Modeling Wooden Cassotto Tone Chamber & Resonant Soundbox HUD").clicked() {
                    state.requested_open_cassotto_chamber_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ZeroGravity") || active_kind.contains("NavierStokes") || active_kind.contains("FluidAcoustic") || active_kind.contains("MolecularVibration") || active_kind == "NavierStokesFluidNode" || active_kind == "ZeroGravityFluidAcousticModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🌊 Open Zero-Gravity Fluid HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
                        .fill(Color32::from_rgb(14, 28, 42))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Zero-Gravity Navier-Stokes Acoustic Fluid Dynamics & Molecular Resonator HUD").clicked() {
                    state.requested_open_zero_gravity_fluid_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("HornReflection") || active_kind.contains("HornFlare") || active_kind.contains("WebsterHorn") || active_kind.contains("BrassBell") || active_kind == "HornReflectionNode" || active_kind == "AcousticHornReflection" {
                if ui.add(
                    egui::Button::new(RichText::new("🎺 Open Horn Flare HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
                        .fill(Color32::from_rgb(34, 28, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Acoustic Waveguide Brass Horn Flare Reflection & Webster Horn Impedance HUD").clicked() {
                    state.requested_open_horn_reflection_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("GlottalPulse") || active_kind.contains("GlottalFlow") || active_kind.contains("VocalFold") || active_kind.contains("RosenbergGlottal") || active_kind == "GlottalPulseNode" || active_kind == "GlottalFlowModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🗣 Open Glottal Pulse HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(52, 211, 153)))
                        .fill(Color32::from_rgb(14, 32, 24))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Acoustic Glottal Pulse Flow & Vocal Fold Vibration Phonation HUD").clicked() {
                    state.requested_open_glottal_pulse_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("HammerStrike") || active_kind.contains("FeltHammer") || active_kind.contains("Plectrum") || active_kind.contains("HammerExciter") || active_kind == "HammerStrikeModel" || active_kind == "NonlinearHammerStrike" {
                if ui.add(
                    egui::Button::new(RichText::new("🎹 Open Hammer Strike HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(251, 191, 36)))
                        .fill(Color32::from_rgb(36, 28, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(251, 191, 36)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Physical Modeling Non-Linear Felt Hammer Strike & Sympathetic Resonance Matrix HUD").clicked() {
                    state.requested_open_hammer_strike_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ConsoleEmulation") || active_kind.contains("ConsoleDesk") || active_kind.contains("NeveConsole") || active_kind.contains("SslDesk") || active_kind == "ConsoleEmulationNode" || active_kind == "ConsoleDeskModel" {
                if ui.add(
                    egui::Button::new(RichText::new("🎚 Open Console Desk HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(249, 115, 22)))
                        .fill(Color32::from_rgb(32, 20, 12))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(249, 115, 22)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Analog Mixing Console Desk Emulation & Transformer Character HUD").clicked() {
                    state.requested_open_console_emulation_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Biwa") || active_kind.contains("Sawari") || active_kind == "AcousticJapaneseBiwaSilkStringPlectrum" || active_kind == "BiwaSawariBridge" {
                if ui.add(
                    egui::Button::new(RichText::new("🪕 Open Biwa Sawari HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(38, 28, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Japanese Satsuma Biwa Silk String & Sawari Buzzing Bridge HUD").clicked() {
                    state.requested_open_biwa_sawari_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Schottky") || active_kind.contains("Wavefolder") || active_kind == "DiscreteSchottkyDiodeWavefolderOverdrive" || active_kind == "SchottkyWavefolder" {
                if ui.add(
                    egui::Button::new(RichText::new("⚡ Open Schottky Wavefolder HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(239, 68, 68)))
                        .fill(Color32::from_rgb(40, 20, 20))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(239, 68, 68)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Discrete Schottky Diode Multi-Stage Wavefolder & Overdrive HUD").clicked() {
                    state.requested_open_schottky_wavefolder_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Windchest") || active_kind.contains("Bellows") || active_kind.contains("OrganReservoir") || active_kind == "WindchestModel" || active_kind == "WindchestAerodynamicsNode" {
                if ui.add(
                    egui::Button::new(RichText::new("💨 Open Windchest Reservoir HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(6, 182, 212)))
                        .fill(Color32::from_rgb(10, 30, 40))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(6, 182, 212)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Pipe Organ Windchest Aerodynamics & Dynamic Reservoir HUD").clicked() {
                    state.requested_open_windchest_reservoir_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TapeStop") || active_kind.contains("Glitch") || active_kind.contains("TurntableBrake") || active_kind.contains("Stutter") || active_kind == "TapeStopEffect" || active_kind == "GlitchStutterNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🎛 Open Tape Stop & Stutter HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(40, 25, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Vinyl Turntable Inertial Motor Brake Tape Stop & Stutter HUD").clicked() {
                    state.requested_open_tape_stop_glitch_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Quantum") || active_kind.contains("Bloch") || active_kind.contains("Qubit") || active_kind == "QuantumStateVectorOscillator" || active_kind == "QuantumTomographyData" {
                if ui.add(
                    egui::Button::new(RichText::new("⚛ Open Quantum Bloch Sphere HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(168, 85, 247)))
                        .fill(Color32::from_rgb(30, 20, 45))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(168, 85, 247)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Quantum Bloch Sphere & Qubit State Tomography HUD").clicked() {
                    state.requested_open_quantum_bloch_sphere_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Chaotic") || active_kind.contains("Attractor") || active_kind.contains("Lorenz") || active_kind.contains("Rossler") || active_kind == "ChaoticFractalAttractorModulator" {
                if ui.add(
                    egui::Button::new(RichText::new("🦋 Open Chaotic Strange Attractor HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(234, 179, 8)))
                        .fill(Color32::from_rgb(40, 32, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(234, 179, 8)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Chaotic Fractal Attractor & Dynamic Systems Modulation HUD").clicked() {
                    state.requested_open_chaotic_attractor_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SpectrogramArt") || active_kind.contains("Spectrogram") || active_kind.contains("ImageSound") || active_kind == "SpectrogramArtNode" || active_kind == "SpectrogramArtEngine" || active_kind == "SpectrogramArtMorphNode" || active_kind == "SpectrogramArtConfig" {
                if ui.add(
                    egui::Button::new(RichText::new("🎨 Open Spectrogram Art HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(45, 212, 191)))
                        .fill(Color32::from_rgb(15, 35, 35))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 212, 191)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Visual Spectrogram Art & Sonification Engine HUD").clicked() {
                    state.requested_open_spectrogram_art_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Bci") || active_kind.contains("EEG") || active_kind.contains("Eeg") || active_kind.contains("Brainwave") || active_kind == "BciEegDecoderNode" || active_kind == "EegBands" || active_kind == "MentalImageryClassifier" {
                if ui.add(
                    egui::Button::new(RichText::new("🧠 Open BCI EEG Brainwave HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(34, 197, 94)))
                        .fill(Color32::from_rgb(15, 35, 20))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(34, 197, 94)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 10-20 BCI EEG Brainwave Decoder & Neuro-Feedback HUD").clicked() {
                    state.requested_open_bci_eeg_decoder_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("RingMod") || active_kind.contains("RingModulator") || active_kind.contains("RingModulation") || active_kind == "RingModulatorNode" || active_kind == "DiodeRingModulator" {
                if ui.add(
                    egui::Button::new(RichText::new("🔔 Open Ring Modulator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(251, 146, 60)))
                        .fill(Color32::from_rgb(35, 20, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(251, 146, 60)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Analog Diode-Ring Modulator & Quadrature Frequency Doubler HUD").clicked() {
                    state.requested_open_ring_mod_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Dither") || active_kind.contains("Quantizer") || active_kind.contains("BitDepth") || active_kind == "DitherNode" || active_kind == "PsychoacousticDither" {
                if ui.add(
                    egui::Button::new(RichText::new("🎚 Open Dither Quantizer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(10, 25, 40))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Psychoacoustic Shaped Noise Dither & Bit-Depth Truncation Radar HUD").clicked() {
                    state.requested_open_dither_quantizer_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("AirReed") || active_kind.contains("Utaguchi") || active_kind.contains("MuraiIki") || active_kind == "AirReedNode" || active_kind == "AirReedConfig" {
                if ui.add(
                    egui::Button::new(RichText::new("🎋 Open Air-Jet Reed HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(52, 211, 153)))
                        .fill(Color32::from_rgb(10, 28, 22))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Air-Jet Reed & Utaguchi Flue Vortex Aerodynamics HUD").clicked() {
                    state.requested_open_air_reed_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("StemSeparator") || active_kind.contains("StemRouter") || active_kind.contains("OnnxStem") || active_kind == "StemSeparatorNode" || active_kind == "MultiTrackAudioRouter" {
                if ui.add(
                    egui::Button::new(RichText::new("🧬 Open Stem Separator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(192, 132, 252)))
                        .fill(Color32::from_rgb(24, 14, 38))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(192, 132, 252)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Neural ONNX 4-Stem Spectral Separator & Multi-Track Router HUD").clicked() {
                    state.requested_open_stem_separator_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ChromaticTuner") || active_kind.contains("StrobeTuner") || active_kind == "TunerNode" || active_kind == "ChromaticTunerNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🎯 Open Chromatic Tuner HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(10, 22, 36))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Chromatic Autocorrelation Pitch Tuner & Strobe Phase Calibration HUD").clicked() {
                    state.requested_open_chromatic_tuner_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("DrumMachine") || active_kind.contains("DrumPad") || active_kind == "DrumMachineDevice" || active_kind == "DrumKitNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🥁 Open Drum Machine HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(249, 115, 22)))
                        .fill(Color32::from_rgb(28, 16, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(249, 115, 22)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open GM Multi-Pad Drum Machine & Per-Pad ADSR/VCA Synthesis HUD").clicked() {
                    state.requested_open_drum_machine_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("LiveSessionRecorder") || active_kind.contains("MasterRecorder") || active_kind == "SessionRecorderNode" {
                if ui.add(
                    egui::Button::new(RichText::new("⏺ Open Live Session Recorder HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(239, 68, 68)))
                        .fill(Color32::from_rgb(28, 10, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(239, 68, 68)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Master Output Live Session Recorder & Direct-to-Disk Capture HUD").clicked() {
                    state.requested_open_live_session_recorder_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("PluginHost") || active_kind.contains("PluginAudioNode") || active_kind.contains("Vst3") || active_kind.contains("ClapHost") || active_kind.contains("WasmDsp") {
                if ui.add(
                    egui::Button::new(RichText::new("🔌 Open Plugin Host HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(16, 185, 129)))
                        .fill(Color32::from_rgb(10, 26, 20))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open VST3 / CLAP / Wasm Sandboxed Plugin Host & Automap HUD").clicked() {
                    state.requested_open_plugin_host_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("AiAutonomousMastering") || active_kind.contains("AutonomousMastering") || active_kind.contains("DrumReplacer") || active_kind.contains("RoomAcousticMatcher") {
                if ui.add(
                    egui::Button::new(RichText::new("👑 Open AI Autonomous Mastering HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(28, 20, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open AI Autonomous Mastering, Drum Replacer & Room Acoustic Matcher HUD").clicked() {
                    state.requested_open_ai_autonomous_mastering_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("HardwareControl") || active_kind.contains("CvGate") || active_kind.contains("DinSync") || active_kind.contains("PushController") || active_kind.contains("McuController") || active_kind.contains("NksIntegration") {
                if ui.add(
                    egui::Button::new(RichText::new("🎛 Open Hardware Control & CV/Gate HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(10, 20, 32))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Hardware Control Surface, 1V/Oct CV/Gate & DIN Sync24 Bridge HUD").clicked() {
                    state.requested_open_hardware_control_surface_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ParametricEq") || active_kind.contains("FilterBiquad") || active_kind == "ParametricEqNode" || active_kind == "Eq8Band" {
                if ui.add(
                    egui::Button::new(RichText::new("🎚 Open 8-Band Parametric EQ HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(52, 211, 153)))
                        .fill(Color32::from_rgb(10, 24, 20))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 8-Band Parametric Equalizer & Biquad Magnitude Response HUD").clicked() {
                    state.requested_open_parametric_eq_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MultiSampler") || active_kind.contains("SfzSampler") || active_kind == "SamplerNode" || active_kind == "MultiSamplerNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🎹 Open Multi-Sample SFZ Mapper HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(192, 132, 252)))
                        .fill(Color32::from_rgb(20, 12, 30))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(192, 132, 252)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Multi-Sample SFZ Keyzone & Velocity Layer Mapper HUD").clicked() {
                    state.requested_open_sfz_sampler_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("AetherSynth") || active_kind.contains("GlitchAether") || active_kind.contains("CyberpunkSub") || active_kind.contains("AtmosphericPad") || active_kind.contains("GlitchPercussion") {
                if ui.add(
                    egui::Button::new(RichText::new("🌌 Open Aether Composite Synth HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
                        .fill(Color32::from_rgb(10, 18, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Aether Subtractive & Glitch Composite Synthesizer HUD").clicked() {
                    state.requested_open_aether_synth_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Oversampler") || active_kind.contains("PolyphaseFir") || active_kind.contains("HalfBandFir") || active_kind == "OversamplerNode" {
                if ui.add(
                    egui::Button::new(RichText::new("📈 Open Polyphase FIR Oversampler HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(24, 18, 10))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open Polyphase 12-Tap Half-Band FIR Anti-Aliasing Oversampler HUD").clicked() {
                    state.requested_open_polyphase_oversampler_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("SimdPolyWavetable") || active_kind.contains("OscWavetable") || active_kind == "SimdPolyWavetableOscillator" || active_kind == "PolyWavetableNode" {
                if ui.add(
                    egui::Button::new(RichText::new("🌊 Open SIMD Poly Wavetable HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(168, 85, 247)))
                        .fill(Color32::from_rgb(16, 12, 28))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(168, 85, 247)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open SIMD 4-Wide Polyphonic Wavetable Morphing & 4-Point Hermite Anti-Aliasing Oscillator HUD").clicked() {
                    state.requested_open_simd_poly_wavetable_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("MultibandCompressor") || active_kind == "MultibandCompressorNode" || active_kind == "ThreeBandCompressor" {
                if ui.add(
                    egui::Button::new(RichText::new("🎚 Open 3-Band Multiband Comp HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(16, 185, 129)))
                        .fill(Color32::from_rgb(10, 22, 18))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 3-Band SVF Crossover Multiband Compressor & Dynamic Envelope HUD").clicked() {
                    state.requested_open_multiband_compressor_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("TruePeakLimiter") || active_kind.contains("TruePeakDetector") || active_kind == "OversampledClipper" || active_kind == "TruePeakIspLimiter" {
                if ui.add(
                    egui::Button::new(RichText::new("🛡 Open True-Peak ISP Limiter HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(244, 63, 94)))
                        .fill(Color32::from_rgb(22, 10, 14))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(244, 63, 94)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open ITU-R BS.1770-4 4x Polyphase True-Peak ISP Limiter & Safety Clipper HUD").clicked() {
                    state.requested_open_true_peak_limiter_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("ModalSynthesis") || active_kind == "ModalSynthesisEngine" || active_kind == "ModalResonatorBank" {
                if ui.add(
                    egui::Button::new(RichText::new("🔔 Open 16-Mode Modal Synth HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
                        .fill(Color32::from_rgb(22, 16, 8))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                        .rounding(Rounding::same(4.0))
                ).on_hover_text("Open 16-Mode Dynamic Modal Synthesis Engine & Material Resonator Bank HUD").clicked() {
                    state.requested_open_modal_synthesis_hud = true;
                }
                ui.add_space(4.0);
            } else if active_kind.contains("Chiptune") {
                ui.group(|ui| {
                    let wf_labels = [
                        (0.0_f32, "12.5%"),
                        (1.0, "25%"),
                        (2.0, "50%"),
                        (3.0, "75%"),
                        (4.0, "Tri4"),
                        (5.0, "WavRAM"),
                        (6.0, "LFSR"),
                    ];
                    let wf = state.node_param_values.entry("waveform".to_string()).or_insert(1.0);
                    ui.label(RichText::new("👾 Chiptune Tracker Waveform & 0xy Arp").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(239, 68, 68)));
                    ui.horizontal_wrapped(|ui| {
                        for (idx, lbl) in wf_labels {
                            let selected = (*wf - idx).abs() < 0.5;
                            if ui.selectable_label(selected, RichText::new(lbl).font(FontId::proportional(9.5))).clicked() {
                                *wf = idx;
                            }
                        }
                    });
                    let a1 = *state.node_param_values.get("arp_offset_1").unwrap_or(&4.0);
                    let a2 = *state.node_param_values.get("arp_offset_2").unwrap_or(&7.0);
                    ui.label(RichText::new(format!("Effect: 0{:X}{:X} (Arp +{} / +{} st)", (a1.round() as u8).min(15), (a2.round() as u8).min(15), a1.round() as u8, a2.round() as u8)).font(FontId::proportional(9.5)).color(Color32::from_rgb(56, 189, 248)));
                    let arp1 = state.node_param_values.entry("arp_offset_1".to_string()).or_insert(4.0);
                    ui.add(egui::Slider::new(arp1, 0.0..=24.0).step_by(1.0).text("Arp 1 (st)"));
                    let arp2 = state.node_param_values.entry("arp_offset_2".to_string()).or_insert(7.0);
                    ui.add(egui::Slider::new(arp2, 0.0..=24.0).step_by(1.0).text("Arp 2 (st)"));
                    let porta = state.node_param_values.entry("portamento_rate".to_string()).or_insert(0.0);
                    ui.add(egui::Slider::new(porta, 0.0..=1.0).text("Portamento"));
                    let vib = state.node_param_values.entry("vibrato_depth".to_string()).or_insert(0.0);
                    ui.add(egui::Slider::new(vib, 0.0..=1.0).text("Vibrato"));
                });
                ui.add_space(4.0);
            }

            // Track Multi-Node Device Chain Strip
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Chain ({}):", state.chain_devices.len())).font(FontId::proportional(10.0)).strong().color(Color32::from_rgb(148, 163, 184)));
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

                    let border_col = if is_sel { d_accent } else { Color32::from_rgb(36, 50, 74) };
                    let bg_col = if is_sel { Color32::from_rgba_unmultiplied(dr, dg, db, 35) } else { Color32::from_rgb(18, 24, 36) };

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
                                let badge_text = format!("{} {}. {}", d_icon, d_i + 1, dev.display_name);
                                let badge_resp = ui.selectable_label(is_sel, RichText::new(badge_text).font(FontId::proportional(9.0)).strong().color(if is_sel { Color32::WHITE } else { Color32::from_rgb(200, 215, 235) }));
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
                ui.label(RichText::new("Add:").font(FontId::proportional(10.0)).color(Color32::from_rgb(148, 163, 184)));
                egui::ComboBox::from_id_source("inspector_add_device_combo")
                    .selected_text(RichText::new("➕ Add Device ▾").font(FontId::proportional(9.5)).color(Color32::from_rgb(56, 189, 248)))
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
                                ui.label(RichText::new(format!("{} {}", cat.icon(), cat.name())).font(FontId::proportional(9.0)).strong().color(Color32::from_rgb(148, 163, 184)));
                                for desc in cat_nodes.iter().take(8) {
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
            let cur_display = registry.get(&cur_selection).map(|d| format!("{} {}", d.category.icon(), d.display_name)).unwrap_or_else(|| cur_selection.clone());

            ui.horizontal(|ui| {
                ui.label(RichText::new("Module:").font(FontId::proportional(10.0)).color(Color32::from_rgb(148, 163, 184)));
                egui::ComboBox::from_id_source("modern_inspector_node_selector")
                    .selected_text(RichText::new(cur_display).font(FontId::proportional(10.0)).color(Color32::from_rgb(56, 189, 248)))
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
                    descriptor.render_pro_inspector(ui, &mut state.node_param_values, param_bus, track_id, state.selected_chain_idx);
                }
            }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modern_inspector_defaults() {
        let state = ModernInspectorState::default();
        assert_eq!(state.target_name, "Synth 1");
        assert_eq!(state.selected_node_kind.as_deref(), Some("AetherSynth"));
        assert_eq!(state.gain_db, 0.0);
        assert!(!state.is_collapsed);
    }

    #[test]
    #[cfg(feature = "gui")]
    fn test_modern_inspector_headless_rendering_with_context() {
        let mut state = ModernInspectorState::default();
        let ctx = egui::Context::default();
        let bus = summoner_core::param_bus::ParamBus::new();

        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                show_modern_inspector_with_context(ui, &mut state, Some(&bus), 2);
            });
        });

        assert!(!state.node_param_values.is_empty());
    }
}
