use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn handle_hud_open_requests_b(&mut self) {
        if self.inspector_state.requested_open_vari_mu_master_hud
            || self.device_rack_state.requested_open_vari_mu_master_hud
        {
            self.inspector_state.requested_open_vari_mu_master_hud = false;
            self.device_rack_state.requested_open_vari_mu_master_hud = false;
            self.open_vari_mu_master_hud();
        }
        if self.inspector_state.requested_open_through_zero_flanger_hud
            || self
                .device_rack_state
                .requested_open_through_zero_flanger_hud
        {
            self.inspector_state.requested_open_through_zero_flanger_hud = false;
            self.device_rack_state
                .requested_open_through_zero_flanger_hud = false;
            self.open_through_zero_flanger_hud();
        }
        if self.inspector_state.requested_open_multitap_delay_hud
            || self.device_rack_state.requested_open_multitap_delay_hud
        {
            self.inspector_state.requested_open_multitap_delay_hud = false;
            self.device_rack_state.requested_open_multitap_delay_hud = false;
            self.open_multitap_delay_hud();
        }
        if self.inspector_state.requested_open_frequency_shifter_hud
            || self.device_rack_state.requested_open_frequency_shifter_hud
        {
            self.inspector_state.requested_open_frequency_shifter_hud = false;
            self.device_rack_state.requested_open_frequency_shifter_hud = false;
            self.open_frequency_shifter_hud();
        }
        if self.inspector_state.requested_open_optical_compressor_hud
            || self.device_rack_state.requested_open_optical_compressor_hud
        {
            self.inspector_state.requested_open_optical_compressor_hud = false;
            self.device_rack_state.requested_open_optical_compressor_hud = false;
            self.open_optical_compressor_hud();
        }
        if self.inspector_state.requested_open_harmonic_exciter_hud
            || self.device_rack_state.requested_open_harmonic_exciter_hud
        {
            self.inspector_state.requested_open_harmonic_exciter_hud = false;
            self.device_rack_state.requested_open_harmonic_exciter_hud = false;
            self.open_harmonic_exciter_hud();
        }
        if self.inspector_state.requested_open_stereo_widener_hud
            || self.device_rack_state.requested_open_stereo_widener_hud
        {
            self.inspector_state.requested_open_stereo_widener_hud = false;
            self.device_rack_state.requested_open_stereo_widener_hud = false;
            self.open_stereo_widener_hud();
        }
        if self.inspector_state.requested_open_subharmonic_synth_hud
            || self.device_rack_state.requested_open_subharmonic_synth_hud
        {
            self.inspector_state.requested_open_subharmonic_synth_hud = false;
            self.device_rack_state.requested_open_subharmonic_synth_hud = false;
            self.open_subharmonic_synth_hud();
        }
        if self.inspector_state.requested_open_tape_flutter_hud
            || self.device_rack_state.requested_open_tape_flutter_hud
        {
            self.inspector_state.requested_open_tape_flutter_hud = false;
            self.device_rack_state.requested_open_tape_flutter_hud = false;
            self.open_tape_flutter_hud();
        }
        if self.inspector_state.requested_open_transient_designer_hud
            || self.device_rack_state.requested_open_transient_designer_hud
        {
            self.inspector_state.requested_open_transient_designer_hud = false;
            self.device_rack_state.requested_open_transient_designer_hud = false;
            self.open_transient_designer_hud();
        }
        if self.inspector_state.requested_open_upward_compressor_hud
            || self.device_rack_state.requested_open_upward_compressor_hud
        {
            self.inspector_state.requested_open_upward_compressor_hud = false;
            self.device_rack_state.requested_open_upward_compressor_hud = false;
            self.open_upward_compressor_hud();
        }
        if self.inspector_state.requested_open_resonance_suppressor_hud
            || self
                .device_rack_state
                .requested_open_resonance_suppressor_hud
        {
            self.inspector_state.requested_open_resonance_suppressor_hud = false;
            self.device_rack_state
                .requested_open_resonance_suppressor_hud = false;
            self.open_resonance_suppressor_hud();
        }
        if self.inspector_state.requested_open_fm_matrix_hud
            || self.device_rack_state.requested_open_fm_matrix_hud
        {
            self.inspector_state.requested_open_fm_matrix_hud = false;
            self.device_rack_state.requested_open_fm_matrix_hud = false;
            self.open_fm_matrix_hud();
        }
        if self.inspector_state.requested_open_spectral_deesser_hud
            || self.device_rack_state.requested_open_spectral_deesser_hud
        {
            self.inspector_state.requested_open_spectral_deesser_hud = false;
            self.device_rack_state.requested_open_spectral_deesser_hud = false;
            self.open_spectral_deesser_hud();
        }
        if self.inspector_state.requested_open_spectral_matching_eq_hud
            || self
                .device_rack_state
                .requested_open_spectral_matching_eq_hud
        {
            self.inspector_state.requested_open_spectral_matching_eq_hud = false;
            self.device_rack_state
                .requested_open_spectral_matching_eq_hud = false;
            self.open_spectral_matching_eq_hud();
        }
        if self.inspector_state.requested_open_multiband_saturator_hud
            || self
                .device_rack_state
                .requested_open_multiband_saturator_hud
        {
            self.inspector_state.requested_open_multiband_saturator_hud = false;
            self.device_rack_state
                .requested_open_multiband_saturator_hud = false;
            self.open_multiband_saturator_hud();
        }
        if self.inspector_state.requested_open_multiband_imager_hud
            || self.device_rack_state.requested_open_multiband_imager_hud
        {
            self.inspector_state.requested_open_multiband_imager_hud = false;
            self.device_rack_state.requested_open_multiband_imager_hud = false;
            self.open_multiband_imager_hud();
        }
        if self.inspector_state.requested_open_multiband_clipper_hud
            || self.device_rack_state.requested_open_multiband_clipper_hud
        {
            self.inspector_state.requested_open_multiband_clipper_hud = false;
            self.device_rack_state.requested_open_multiband_clipper_hud = false;
            self.open_multiband_clipper_hud();
        }
        if self.inspector_state.requested_open_multiband_expander_hud
            || self.device_rack_state.requested_open_multiband_expander_hud
        {
            self.inspector_state.requested_open_multiband_expander_hud = false;
            self.device_rack_state.requested_open_multiband_expander_hud = false;
            self.open_multiband_expander_hud();
        }
        if self
            .inspector_state
            .requested_open_multiband_decompressor_hud
            || self
                .device_rack_state
                .requested_open_multiband_decompressor_hud
        {
            self.inspector_state
                .requested_open_multiband_decompressor_hud = false;
            self.device_rack_state
                .requested_open_multiband_decompressor_hud = false;
            self.open_multiband_decompressor_hud();
        }
        if self.inspector_state.requested_open_dynamic_stereo_width_hud
            || self
                .device_rack_state
                .requested_open_dynamic_stereo_width_hud
        {
            self.inspector_state.requested_open_dynamic_stereo_width_hud = false;
            self.device_rack_state
                .requested_open_dynamic_stereo_width_hud = false;
            self.open_dynamic_stereo_width_hud();
        }
        if self.inspector_state.requested_open_dynamic_crest_shaper_hud
            || self
                .device_rack_state
                .requested_open_dynamic_crest_shaper_hud
        {
            self.inspector_state.requested_open_dynamic_crest_shaper_hud = false;
            self.device_rack_state
                .requested_open_dynamic_crest_shaper_hud = false;
            self.open_dynamic_crest_shaper_hud();
        }
        if self
            .inspector_state
            .requested_open_linear_phase_crossover_hud
            || self
                .device_rack_state
                .requested_open_linear_phase_crossover_hud
        {
            self.inspector_state
                .requested_open_linear_phase_crossover_hud = false;
            self.device_rack_state
                .requested_open_linear_phase_crossover_hud = false;
            self.open_linear_phase_crossover_hud();
        }
        if self
            .inspector_state
            .requested_open_parallel_transient_saturator_hud
            || self
                .device_rack_state
                .requested_open_parallel_transient_saturator_hud
        {
            self.inspector_state
                .requested_open_parallel_transient_saturator_hud = false;
            self.device_rack_state
                .requested_open_parallel_transient_saturator_hud = false;
            self.open_parallel_transient_saturator_hud();
        }
        if self.inspector_state.requested_open_midside_focuser_hud
            || self.device_rack_state.requested_open_midside_focuser_hud
        {
            self.inspector_state.requested_open_midside_focuser_hud = false;
            self.device_rack_state.requested_open_midside_focuser_hud = false;
            self.open_midside_focuser_hud();
        }
        if self.inspector_state.requested_open_transient_clipper_hud
            || self.device_rack_state.requested_open_transient_clipper_hud
        {
            self.inspector_state.requested_open_transient_clipper_hud = false;
            self.device_rack_state.requested_open_transient_clipper_hud = false;
            self.open_transient_clipper_hud();
        }
        if self.inspector_state.requested_open_tape_flux_master_hud
            || self.device_rack_state.requested_open_tape_flux_master_hud
        {
            self.inspector_state.requested_open_tape_flux_master_hud = false;
            self.device_rack_state.requested_open_tape_flux_master_hud = false;
            self.open_tape_flux_master_hud();
        }
        if self.inspector_state.requested_open_transient_declicker_hud
            || self
                .device_rack_state
                .requested_open_transient_declicker_hud
        {
            self.inspector_state.requested_open_transient_declicker_hud = false;
            self.device_rack_state
                .requested_open_transient_declicker_hud = false;
            self.open_transient_declicker_hud();
        }
        if self.inspector_state.requested_open_transient_gate_hud
            || self.device_rack_state.requested_open_transient_gate_hud
        {
            self.inspector_state.requested_open_transient_gate_hud = false;
            self.device_rack_state.requested_open_transient_gate_hud = false;
            self.open_transient_gate_hud();
        }
        if self.inspector_state.requested_open_dialog_gating_hud
            || self.device_rack_state.requested_open_dialog_gating_hud
        {
            self.inspector_state.requested_open_dialog_gating_hud = false;
            self.device_rack_state.requested_open_dialog_gating_hud = false;
            self.open_dialog_gating_hud();
        }
        if self
            .inspector_state
            .requested_open_transient_reconstructor_hud
            || self
                .device_rack_state
                .requested_open_transient_reconstructor_hud
        {
            self.inspector_state
                .requested_open_transient_reconstructor_hud = false;
            self.device_rack_state
                .requested_open_transient_reconstructor_hud = false;
            self.open_transient_reconstructor_hud();
        }
        if self.inspector_state.requested_open_transient_unwrapper_hud
            || self
                .device_rack_state
                .requested_open_transient_unwrapper_hud
        {
            self.inspector_state.requested_open_transient_unwrapper_hud = false;
            self.device_rack_state
                .requested_open_transient_unwrapper_hud = false;
            self.open_transient_unwrapper_hud();
        }
        if self.inspector_state.requested_open_spectral_unmasker_hud
            || self.device_rack_state.requested_open_spectral_unmasker_hud
        {
            self.inspector_state.requested_open_spectral_unmasker_hud = false;
            self.device_rack_state.requested_open_spectral_unmasker_hud = false;
            self.open_spectral_unmasker_hud();
        }
        if self.inspector_state.requested_open_spectral_debleed_hud
            || self.device_rack_state.requested_open_spectral_debleed_hud
        {
            self.inspector_state.requested_open_spectral_debleed_hud = false;
            self.device_rack_state.requested_open_spectral_debleed_hud = false;
            self.open_spectral_debleed_hud();
        }
        if self.inspector_state.requested_open_spectral_reshaper_hud
            || self.device_rack_state.requested_open_spectral_reshaper_hud
        {
            self.inspector_state.requested_open_spectral_reshaper_hud = false;
            self.device_rack_state.requested_open_spectral_reshaper_hud = false;
            self.open_spectral_reshaper_hud();
        }
        if self.inspector_state.requested_open_cassotto_chamber_hud
            || self.device_rack_state.requested_open_cassotto_chamber_hud
        {
            self.inspector_state.requested_open_cassotto_chamber_hud = false;
            self.device_rack_state.requested_open_cassotto_chamber_hud = false;
            self.open_cassotto_chamber_hud();
        }
        if self.inspector_state.requested_open_zero_gravity_fluid_hud
            || self.device_rack_state.requested_open_zero_gravity_fluid_hud
        {
            self.inspector_state.requested_open_zero_gravity_fluid_hud = false;
            self.device_rack_state.requested_open_zero_gravity_fluid_hud = false;
            self.open_zero_gravity_fluid_hud();
        }
        if self.inspector_state.requested_open_horn_reflection_hud
            || self.device_rack_state.requested_open_horn_reflection_hud
        {
            self.inspector_state.requested_open_horn_reflection_hud = false;
            self.device_rack_state.requested_open_horn_reflection_hud = false;
            self.open_horn_reflection_hud();
        }
        if self.inspector_state.requested_open_glottal_pulse_hud
            || self.device_rack_state.requested_open_glottal_pulse_hud
        {
            self.inspector_state.requested_open_glottal_pulse_hud = false;
            self.device_rack_state.requested_open_glottal_pulse_hud = false;
            self.open_glottal_pulse_hud();
        }
        if self.inspector_state.requested_open_hammer_strike_hud
            || self.device_rack_state.requested_open_hammer_strike_hud
        {
            self.inspector_state.requested_open_hammer_strike_hud = false;
            self.device_rack_state.requested_open_hammer_strike_hud = false;
            self.open_hammer_strike_hud();
        }
        if self.inspector_state.requested_open_console_emulation_hud
            || self.device_rack_state.requested_open_console_emulation_hud
        {
            self.inspector_state.requested_open_console_emulation_hud = false;
            self.device_rack_state.requested_open_console_emulation_hud = false;
            self.open_console_emulation_hud();
        }
        if self.inspector_state.requested_open_biwa_sawari_hud
            || self.device_rack_state.requested_open_biwa_sawari_hud
        {
            self.inspector_state.requested_open_biwa_sawari_hud = false;
            self.device_rack_state.requested_open_biwa_sawari_hud = false;
            self.open_biwa_sawari_hud();
        }
        if self.inspector_state.requested_open_schottky_wavefolder_hud
            || self
                .device_rack_state
                .requested_open_schottky_wavefolder_hud
        {
            self.inspector_state.requested_open_schottky_wavefolder_hud = false;
            self.device_rack_state
                .requested_open_schottky_wavefolder_hud = false;
            self.open_schottky_wavefolder_hud();
        }
        if self.inspector_state.requested_open_windchest_reservoir_hud
            || self
                .device_rack_state
                .requested_open_windchest_reservoir_hud
        {
            self.inspector_state.requested_open_windchest_reservoir_hud = false;
            self.device_rack_state
                .requested_open_windchest_reservoir_hud = false;
            self.open_windchest_reservoir_hud();
        }
        if self.inspector_state.requested_open_tape_stop_glitch_hud
            || self.device_rack_state.requested_open_tape_stop_glitch_hud
        {
            self.inspector_state.requested_open_tape_stop_glitch_hud = false;
            self.device_rack_state.requested_open_tape_stop_glitch_hud = false;
            self.open_tape_stop_glitch_hud();
        }
        if self.inspector_state.requested_open_quantum_bloch_sphere_hud
            || self
                .device_rack_state
                .requested_open_quantum_bloch_sphere_hud
        {
            self.inspector_state.requested_open_quantum_bloch_sphere_hud = false;
            self.device_rack_state
                .requested_open_quantum_bloch_sphere_hud = false;
            self.open_quantum_bloch_sphere_hud();
        }
        if self.inspector_state.requested_open_chaotic_attractor_hud
            || self.device_rack_state.requested_open_chaotic_attractor_hud
        {
            self.inspector_state.requested_open_chaotic_attractor_hud = false;
            self.device_rack_state.requested_open_chaotic_attractor_hud = false;
            self.open_chaotic_attractor_hud();
        }
        if self.inspector_state.requested_open_spectrogram_art_hud
            || self.device_rack_state.requested_open_spectrogram_art_hud
        {
            self.inspector_state.requested_open_spectrogram_art_hud = false;
            self.device_rack_state.requested_open_spectrogram_art_hud = false;
            self.open_spectrogram_art_hud();
        }
        if self.inspector_state.requested_open_bci_eeg_decoder_hud
            || self.device_rack_state.requested_open_bci_eeg_decoder_hud
        {
            self.inspector_state.requested_open_bci_eeg_decoder_hud = false;
            self.device_rack_state.requested_open_bci_eeg_decoder_hud = false;
            self.open_bci_eeg_decoder_hud();
        }
        if self.inspector_state.requested_open_ring_mod_hud
            || self.device_rack_state.requested_open_ring_mod_hud
        {
            self.inspector_state.requested_open_ring_mod_hud = false;
            self.device_rack_state.requested_open_ring_mod_hud = false;
            self.open_ring_mod_hud();
        }
        if self.inspector_state.requested_open_dither_quantizer_hud
            || self.device_rack_state.requested_open_dither_quantizer_hud
        {
            self.inspector_state.requested_open_dither_quantizer_hud = false;
            self.device_rack_state.requested_open_dither_quantizer_hud = false;
            self.open_dither_quantizer_hud();
        }
        if self.inspector_state.requested_open_air_reed_hud
            || self.device_rack_state.requested_open_air_reed_hud
        {
            self.inspector_state.requested_open_air_reed_hud = false;
            self.device_rack_state.requested_open_air_reed_hud = false;
            self.open_air_reed_hud();
        }
        if self.inspector_state.requested_open_stem_separator_hud
            || self.device_rack_state.requested_open_stem_separator_hud
        {
            self.inspector_state.requested_open_stem_separator_hud = false;
            self.device_rack_state.requested_open_stem_separator_hud = false;
            self.open_stem_separator_hud();
        }
        if self.inspector_state.requested_open_chromatic_tuner_hud
            || self.device_rack_state.requested_open_chromatic_tuner_hud
        {
            self.inspector_state.requested_open_chromatic_tuner_hud = false;
            self.device_rack_state.requested_open_chromatic_tuner_hud = false;
            self.open_chromatic_tuner_hud();
        }
        if self.inspector_state.requested_open_drum_machine_hud
            || self.device_rack_state.requested_open_drum_machine_hud
        {
            self.inspector_state.requested_open_drum_machine_hud = false;
            self.device_rack_state.requested_open_drum_machine_hud = false;
            self.open_drum_machine_hud();
        }
        if self
            .inspector_state
            .requested_open_live_session_recorder_hud
            || self
                .device_rack_state
                .requested_open_live_session_recorder_hud
        {
            self.inspector_state
                .requested_open_live_session_recorder_hud = false;
            self.device_rack_state
                .requested_open_live_session_recorder_hud = false;
            self.open_live_session_recorder_hud();
        }
        if self.inspector_state.requested_open_plugin_host_hud
            || self.device_rack_state.requested_open_plugin_host_hud
        {
            self.inspector_state.requested_open_plugin_host_hud = false;
            self.device_rack_state.requested_open_plugin_host_hud = false;
            self.open_plugin_host_hud();
        }
        if self
            .inspector_state
            .requested_open_ai_autonomous_mastering_hud
            || self
                .device_rack_state
                .requested_open_ai_autonomous_mastering_hud
        {
            self.inspector_state
                .requested_open_ai_autonomous_mastering_hud = false;
            self.device_rack_state
                .requested_open_ai_autonomous_mastering_hud = false;
            self.open_ai_autonomous_mastering_hud();
        }
        if self
            .inspector_state
            .requested_open_hardware_control_surface_hud
            || self
                .device_rack_state
                .requested_open_hardware_control_surface_hud
        {
            self.inspector_state
                .requested_open_hardware_control_surface_hud = false;
            self.device_rack_state
                .requested_open_hardware_control_surface_hud = false;
            self.open_hardware_control_surface_hud();
        }
        if self.inspector_state.requested_open_parametric_eq_hud
            || self.device_rack_state.requested_open_parametric_eq_hud
        {
            self.inspector_state.requested_open_parametric_eq_hud = false;
            self.device_rack_state.requested_open_parametric_eq_hud = false;
            self.open_parametric_eq_hud();
        }
        if self.inspector_state.requested_open_sfz_sampler_hud
            || self.device_rack_state.requested_open_sfz_sampler_hud
        {
            self.inspector_state.requested_open_sfz_sampler_hud = false;
            self.device_rack_state.requested_open_sfz_sampler_hud = false;
            self.open_sfz_sampler_hud();
        }
        if self.inspector_state.requested_open_aether_synth_hud
            || self.device_rack_state.requested_open_aether_synth_hud
        {
            self.inspector_state.requested_open_aether_synth_hud = false;
            self.device_rack_state.requested_open_aether_synth_hud = false;
            self.open_aether_synth_hud();
        }
        if self
            .inspector_state
            .requested_open_polyphase_oversampler_hud
            || self
                .device_rack_state
                .requested_open_polyphase_oversampler_hud
        {
            self.inspector_state
                .requested_open_polyphase_oversampler_hud = false;
            self.device_rack_state
                .requested_open_polyphase_oversampler_hud = false;
            self.open_polyphase_oversampler_hud();
        }
        if self.inspector_state.requested_open_simd_poly_wavetable_hud
            || self
                .device_rack_state
                .requested_open_simd_poly_wavetable_hud
        {
            self.inspector_state.requested_open_simd_poly_wavetable_hud = false;
            self.device_rack_state
                .requested_open_simd_poly_wavetable_hud = false;
            self.open_simd_poly_wavetable_hud();
        }
        if self.inspector_state.requested_open_multiband_compressor_hud
            || self
                .device_rack_state
                .requested_open_multiband_compressor_hud
        {
            self.inspector_state.requested_open_multiband_compressor_hud = false;
            self.device_rack_state
                .requested_open_multiband_compressor_hud = false;
            self.open_multiband_compressor_hud();
        }
    }
}
