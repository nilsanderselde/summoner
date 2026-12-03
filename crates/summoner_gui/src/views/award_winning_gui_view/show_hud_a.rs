use super::*;

impl AwardWinningGuiView {
    #[cfg(feature = "gui")]
    pub(super) fn handle_hud_open_requests_a(&mut self) {
        // Handle Physical Modeling HUD requests from Inspector or Device Rack
        if self.inspector_state.requested_open_crystal_hud
            || self.device_rack_state.requested_open_crystal_hud
        {
            self.inspector_state.requested_open_crystal_hud = false;
            self.device_rack_state.requested_open_crystal_hud = false;
            self.open_crystal_resonator_hud();
        }
        if self.inspector_state.requested_open_armonica_hud
            || self.device_rack_state.requested_open_armonica_hud
        {
            self.inspector_state.requested_open_armonica_hud = false;
            self.device_rack_state.requested_open_armonica_hud = false;
            self.open_glass_armonica_hud();
        }
        if self.inspector_state.requested_open_hurdy_gurdy_hud
            || self.device_rack_state.requested_open_hurdy_gurdy_hud
        {
            self.inspector_state.requested_open_hurdy_gurdy_hud = false;
            self.device_rack_state.requested_open_hurdy_gurdy_hud = false;
            self.open_hurdy_gurdy_hud();
        }
        if self.inspector_state.requested_open_trompette_hud
            || self.device_rack_state.requested_open_trompette_hud
        {
            self.inspector_state.requested_open_trompette_hud = false;
            self.device_rack_state.requested_open_trompette_hud = false;
            self.open_trompette_hud();
        }
        if self.inspector_state.requested_open_hoa5_radar_hud
            || self.device_rack_state.requested_open_hoa5_radar_hud
        {
            self.inspector_state.requested_open_hoa5_radar_hud = false;
            self.device_rack_state.requested_open_hoa5_radar_hud = false;
            self.open_hoa5_radar_hud();
        }
        if self.inspector_state.requested_open_neural_morph_hud
            || self.device_rack_state.requested_open_neural_morph_hud
        {
            self.inspector_state.requested_open_neural_morph_hud = false;
            self.device_rack_state.requested_open_neural_morph_hud = false;
            self.open_neural_morph_hud();
        }
        if self.inspector_state.requested_open_stems_export_modal
            || self.device_rack_state.requested_open_stems_export_modal
        {
            self.inspector_state.requested_open_stems_export_modal = false;
            self.device_rack_state.requested_open_stems_export_modal = false;
            self.open_stems_export_modal();
        }
        if self.inspector_state.requested_open_bowed_string_hud
            || self.device_rack_state.requested_open_bowed_string_hud
        {
            self.inspector_state.requested_open_bowed_string_hud = false;
            self.device_rack_state.requested_open_bowed_string_hud = false;
            self.open_bowed_string_hud();
        }
        if self.inspector_state.requested_open_shakuhachi_hud
            || self.device_rack_state.requested_open_shakuhachi_hud
        {
            self.inspector_state.requested_open_shakuhachi_hud = false;
            self.device_rack_state.requested_open_shakuhachi_hud = false;
            self.open_shakuhachi_hud();
        }
        if self.inspector_state.requested_open_sitar_hud
            || self.device_rack_state.requested_open_sitar_hud
        {
            self.inspector_state.requested_open_sitar_hud = false;
            self.device_rack_state.requested_open_sitar_hud = false;
            self.open_sitar_hud();
        }
        if self.inspector_state.requested_open_turkish_ney_hud
            || self.device_rack_state.requested_open_turkish_ney_hud
        {
            self.inspector_state.requested_open_turkish_ney_hud = false;
            self.device_rack_state.requested_open_turkish_ney_hud = false;
            self.open_turkish_ney_hud();
        }
        if self.inspector_state.requested_open_steelpan_hud
            || self.device_rack_state.requested_open_steelpan_hud
        {
            self.inspector_state.requested_open_steelpan_hud = false;
            self.device_rack_state.requested_open_steelpan_hud = false;
            self.open_steelpan_hud();
        }
        if self.inspector_state.requested_open_mbira_hud
            || self.device_rack_state.requested_open_mbira_hud
        {
            self.inspector_state.requested_open_mbira_hud = false;
            self.device_rack_state.requested_open_mbira_hud = false;
            self.open_mbira_hud();
        }
        if self.inspector_state.requested_open_koto_hud
            || self.device_rack_state.requested_open_koto_hud
        {
            self.inspector_state.requested_open_koto_hud = false;
            self.device_rack_state.requested_open_koto_hud = false;
            self.open_koto_hud();
        }
        if self.inspector_state.requested_open_gamelan_hud
            || self.device_rack_state.requested_open_gamelan_hud
        {
            self.inspector_state.requested_open_gamelan_hud = false;
            self.device_rack_state.requested_open_gamelan_hud = false;
            self.open_gamelan_hud();
        }
        if self.inspector_state.requested_open_dulcimer_hud
            || self.device_rack_state.requested_open_dulcimer_hud
        {
            self.inspector_state.requested_open_dulcimer_hud = false;
            self.device_rack_state.requested_open_dulcimer_hud = false;
            self.open_dulcimer_hud();
        }
        if self.inspector_state.requested_open_clavinet_hud
            || self.device_rack_state.requested_open_clavinet_hud
        {
            self.inspector_state.requested_open_clavinet_hud = false;
            self.device_rack_state.requested_open_clavinet_hud = false;
            self.open_clavinet_hud();
        }
        if self.inspector_state.requested_open_grand_piano_hud
            || self.device_rack_state.requested_open_grand_piano_hud
        {
            self.inspector_state.requested_open_grand_piano_hud = false;
            self.device_rack_state.requested_open_grand_piano_hud = false;
            self.open_grand_piano_hud();
        }
        if self.inspector_state.requested_open_pipe_organ_hud
            || self.device_rack_state.requested_open_pipe_organ_hud
        {
            self.inspector_state.requested_open_pipe_organ_hud = false;
            self.device_rack_state.requested_open_pipe_organ_hud = false;
            self.open_pipe_organ_hud();
        }
        if self.inspector_state.requested_open_electric_piano_hud
            || self.device_rack_state.requested_open_electric_piano_hud
        {
            self.inspector_state.requested_open_electric_piano_hud = false;
            self.device_rack_state.requested_open_electric_piano_hud = false;
            self.open_electric_piano_hud();
        }
        if self.inspector_state.requested_open_tonewheel_organ_hud
            || self.device_rack_state.requested_open_tonewheel_organ_hud
        {
            self.inspector_state.requested_open_tonewheel_organ_hud = false;
            self.device_rack_state.requested_open_tonewheel_organ_hud = false;
            self.open_tonewheel_organ_hud();
        }
        if self.inspector_state.requested_open_waveguide_brass_hud
            || self.device_rack_state.requested_open_waveguide_brass_hud
        {
            self.inspector_state.requested_open_waveguide_brass_hud = false;
            self.device_rack_state.requested_open_waveguide_brass_hud = false;
            self.open_waveguide_brass_hud();
        }
        if self.inspector_state.requested_open_vocal_tract_hud
            || self.device_rack_state.requested_open_vocal_tract_hud
        {
            self.inspector_state.requested_open_vocal_tract_hud = false;
            self.device_rack_state.requested_open_vocal_tract_hud = false;
            self.open_vocal_tract_hud();
        }
        if self.inspector_state.requested_open_rotary_speaker_hud
            || self.device_rack_state.requested_open_rotary_speaker_hud
        {
            self.inspector_state.requested_open_rotary_speaker_hud = false;
            self.device_rack_state.requested_open_rotary_speaker_hud = false;
            self.open_rotary_speaker_hud();
        }
        if self.inspector_state.requested_open_free_reed_hud
            || self.device_rack_state.requested_open_free_reed_hud
        {
            self.inspector_state.requested_open_free_reed_hud = false;
            self.device_rack_state.requested_open_free_reed_hud = false;
            self.open_free_reed_hud();
        }
        if self.inspector_state.requested_open_granular_cloud_hud
            || self.device_rack_state.requested_open_granular_cloud_hud
        {
            self.inspector_state.requested_open_granular_cloud_hud = false;
            self.device_rack_state.requested_open_granular_cloud_hud = false;
            self.open_granular_cloud_hud();
        }
        if self.inspector_state.requested_open_spring_lattice_hud
            || self.device_rack_state.requested_open_spring_lattice_hud
        {
            self.inspector_state.requested_open_spring_lattice_hud = false;
            self.device_rack_state.requested_open_spring_lattice_hud = false;
            self.open_spring_lattice_hud();
        }
        if self.inspector_state.requested_open_waveguide_mesh_hud
            || self.device_rack_state.requested_open_waveguide_mesh_hud
        {
            self.inspector_state.requested_open_waveguide_mesh_hud = false;
            self.device_rack_state.requested_open_waveguide_mesh_hud = false;
            self.open_waveguide_mesh_hud();
        }
        if self.inspector_state.requested_open_plucked_string_hud
            || self.device_rack_state.requested_open_plucked_string_hud
        {
            self.inspector_state.requested_open_plucked_string_hud = false;
            self.device_rack_state.requested_open_plucked_string_hud = false;
            self.open_plucked_string_hud();
        }
        if self.inspector_state.requested_open_bellows_hud
            || self.device_rack_state.requested_open_bellows_hud
        {
            self.inspector_state.requested_open_bellows_hud = false;
            self.device_rack_state.requested_open_bellows_hud = false;
            self.open_bellows_hud();
        }
        if self.inspector_state.requested_open_jawari_bridge_hud
            || self.device_rack_state.requested_open_jawari_bridge_hud
        {
            self.inspector_state.requested_open_jawari_bridge_hud = false;
            self.device_rack_state.requested_open_jawari_bridge_hud = false;
            self.open_jawari_bridge_hud();
        }
        if self.inspector_state.requested_open_soundboard_hud
            || self.device_rack_state.requested_open_soundboard_hud
        {
            self.inspector_state.requested_open_soundboard_hud = false;
            self.device_rack_state.requested_open_soundboard_hud = false;
            self.open_soundboard_hud();
        }
        if self.inspector_state.requested_open_sympathetic_hud
            || self.device_rack_state.requested_open_sympathetic_hud
        {
            self.inspector_state.requested_open_sympathetic_hud = false;
            self.device_rack_state.requested_open_sympathetic_hud = false;
            self.open_sympathetic_hud();
        }
        if self.inspector_state.requested_open_woodwind_jet_hud
            || self.device_rack_state.requested_open_woodwind_jet_hud
        {
            self.inspector_state.requested_open_woodwind_jet_hud = false;
            self.device_rack_state.requested_open_woodwind_jet_hud = false;
            self.open_woodwind_jet_hud();
        }
        if self.inspector_state.requested_open_tonehole_matrix_hud
            || self.device_rack_state.requested_open_tonehole_matrix_hud
        {
            self.inspector_state.requested_open_tonehole_matrix_hud = false;
            self.device_rack_state.requested_open_tonehole_matrix_hud = false;
            self.open_tonehole_matrix_hud();
        }
        if self.inspector_state.requested_open_plate_dispersion_hud
            || self.device_rack_state.requested_open_plate_dispersion_hud
        {
            self.inspector_state.requested_open_plate_dispersion_hud = false;
            self.device_rack_state.requested_open_plate_dispersion_hud = false;
            self.open_plate_dispersion_hud();
        }
        if self.inspector_state.requested_open_membrane_cavity_hud
            || self.device_rack_state.requested_open_membrane_cavity_hud
        {
            self.inspector_state.requested_open_membrane_cavity_hud = false;
            self.device_rack_state.requested_open_membrane_cavity_hud = false;
            self.open_membrane_cavity_hud();
        }
        if self.inspector_state.requested_open_embouchure_angle_hud
            || self.device_rack_state.requested_open_embouchure_angle_hud
        {
            self.inspector_state.requested_open_embouchure_angle_hud = false;
            self.device_rack_state.requested_open_embouchure_angle_hud = false;
            self.open_embouchure_angle_hud();
        }
        if self.inspector_state.requested_open_friction_orbit_hud
            || self.device_rack_state.requested_open_friction_orbit_hud
        {
            self.inspector_state.requested_open_friction_orbit_hud = false;
            self.device_rack_state.requested_open_friction_orbit_hud = false;
            self.open_friction_orbit_hud();
        }
        if self.inspector_state.requested_open_rank_voicing_hud
            || self.device_rack_state.requested_open_rank_voicing_hud
        {
            self.inspector_state.requested_open_rank_voicing_hud = false;
            self.device_rack_state.requested_open_rank_voicing_hud = false;
            self.open_rank_voicing_hud();
        }
        if self.inspector_state.requested_open_tine_resonator_hud
            || self.device_rack_state.requested_open_tine_resonator_hud
        {
            self.inspector_state.requested_open_tine_resonator_hud = false;
            self.device_rack_state.requested_open_tine_resonator_hud = false;
            self.open_tine_resonator_hud();
        }
        if self.inspector_state.requested_open_spring_reverb_hud
            || self.device_rack_state.requested_open_spring_reverb_hud
        {
            self.inspector_state.requested_open_spring_reverb_hud = false;
            self.device_rack_state.requested_open_spring_reverb_hud = false;
            self.open_spring_reverb_hud();
        }
        if self.inspector_state.requested_open_comb_resonator_hud
            || self.device_rack_state.requested_open_comb_resonator_hud
        {
            self.inspector_state.requested_open_comb_resonator_hud = false;
            self.device_rack_state.requested_open_comb_resonator_hud = false;
            self.open_comb_resonator_hud();
        }
        if self.inspector_state.requested_open_wavefront_reflection_hud
            || self
                .device_rack_state
                .requested_open_wavefront_reflection_hud
        {
            self.inspector_state.requested_open_wavefront_reflection_hud = false;
            self.device_rack_state
                .requested_open_wavefront_reflection_hud = false;
            self.open_wavefront_reflection_hud();
        }
        if self
            .inspector_state
            .requested_open_diffractive_propagation_hud
            || self
                .device_rack_state
                .requested_open_diffractive_propagation_hud
        {
            self.inspector_state
                .requested_open_diffractive_propagation_hud = false;
            self.device_rack_state
                .requested_open_diffractive_propagation_hud = false;
            self.open_diffractive_propagation_hud();
        }
        if self.inspector_state.requested_open_membrane_resonator_hud
            || self.device_rack_state.requested_open_membrane_resonator_hud
        {
            self.inspector_state.requested_open_membrane_resonator_hud = false;
            self.device_rack_state.requested_open_membrane_resonator_hud = false;
            self.open_membrane_resonator_hud();
        }
        if self.inspector_state.requested_open_membrane_plate_hud
            || self.device_rack_state.requested_open_membrane_plate_hud
        {
            self.inspector_state.requested_open_membrane_plate_hud = false;
            self.device_rack_state.requested_open_membrane_plate_hud = false;
            self.open_membrane_plate_hud();
        }
        if self.inspector_state.requested_open_idiophone_spectrum_hud
            || self.device_rack_state.requested_open_idiophone_spectrum_hud
        {
            self.inspector_state.requested_open_idiophone_spectrum_hud = false;
            self.device_rack_state.requested_open_idiophone_spectrum_hud = false;
            self.open_idiophone_spectrum_hud();
        }
        if self.inspector_state.requested_open_sonar_hydrophone_hud
            || self.device_rack_state.requested_open_sonar_hydrophone_hud
        {
            self.inspector_state.requested_open_sonar_hydrophone_hud = false;
            self.device_rack_state.requested_open_sonar_hydrophone_hud = false;
            self.open_sonar_hydrophone_hud();
        }
        if self.inspector_state.requested_open_hoa5_binaural_hud
            || self.device_rack_state.requested_open_hoa5_binaural_hud
        {
            self.inspector_state.requested_open_hoa5_binaural_hud = false;
            self.device_rack_state.requested_open_hoa5_binaural_hud = false;
            self.open_hoa5_binaural_hud();
        }
        if self.inspector_state.requested_open_mpegh_3d_hud
            || self.device_rack_state.requested_open_mpegh_3d_hud
        {
            self.inspector_state.requested_open_mpegh_3d_hud = false;
            self.device_rack_state.requested_open_mpegh_3d_hud = false;
            self.open_mpegh_3d_hud();
        }
        if self.inspector_state.requested_open_atmos_916_hud
            || self.device_rack_state.requested_open_atmos_916_hud
        {
            self.inspector_state.requested_open_atmos_916_hud = false;
            self.device_rack_state.requested_open_atmos_916_hud = false;
            self.open_atmos_916_spatializer_hud();
        }
        if self.inspector_state.requested_open_auro3d_hud
            || self.device_rack_state.requested_open_auro3d_hud
        {
            self.inspector_state.requested_open_auro3d_hud = false;
            self.device_rack_state.requested_open_auro3d_hud = false;
            self.open_auro3d_spatializer_hud();
        }
        if self.inspector_state.requested_open_nhk222_hud
            || self.device_rack_state.requested_open_nhk222_hud
        {
            self.inspector_state.requested_open_nhk222_hud = false;
            self.device_rack_state.requested_open_nhk222_hud = false;
            self.open_nhk222_spatializer_hud();
        }
        if self.inspector_state.requested_open_wfs_array_hud
            || self.device_rack_state.requested_open_wfs_array_hud
        {
            self.inspector_state.requested_open_wfs_array_hud = false;
            self.device_rack_state.requested_open_wfs_array_hud = false;
            self.open_wfs_array_spatializer_hud();
        }
        if self.inspector_state.requested_open_binaural_panner_hud
            || self.device_rack_state.requested_open_binaural_panner_hud
        {
            self.inspector_state.requested_open_binaural_panner_hud = false;
            self.device_rack_state.requested_open_binaural_panner_hud = false;
            self.open_binaural_panner_hud();
        }
        if self.inspector_state.requested_open_binaural_brir_hud
            || self.device_rack_state.requested_open_binaural_brir_hud
        {
            self.inspector_state.requested_open_binaural_brir_hud = false;
            self.device_rack_state.requested_open_binaural_brir_hud = false;
            self.open_binaural_brir_hud();
        }
        if self.inspector_state.requested_open_continuous_doppler_hud
            || self.device_rack_state.requested_open_continuous_doppler_hud
        {
            self.inspector_state.requested_open_continuous_doppler_hud = false;
            self.device_rack_state.requested_open_continuous_doppler_hud = false;
            self.open_continuous_doppler_hud();
        }
        if self.inspector_state.requested_open_spatial_room_hud
            || self.device_rack_state.requested_open_spatial_room_hud
        {
            self.inspector_state.requested_open_spatial_room_hud = false;
            self.device_rack_state.requested_open_spatial_room_hud = false;
            self.open_spatial_room_hud();
        }
        if self.inspector_state.requested_open_rotary_doppler_hud
            || self.device_rack_state.requested_open_rotary_doppler_hud
        {
            self.inspector_state.requested_open_rotary_doppler_hud = false;
            self.device_rack_state.requested_open_rotary_doppler_hud = false;
            self.open_rotary_doppler_hud();
        }
        if self.inspector_state.requested_open_raytraced_reverb_hud
            || self.device_rack_state.requested_open_raytraced_reverb_hud
        {
            self.inspector_state.requested_open_raytraced_reverb_hud = false;
            self.device_rack_state.requested_open_raytraced_reverb_hud = false;
            self.open_raytraced_reverb_hud();
        }
        if self.inspector_state.requested_open_atmos_surround_hud
            || self.device_rack_state.requested_open_atmos_surround_hud
        {
            self.inspector_state.requested_open_atmos_surround_hud = false;
            self.device_rack_state.requested_open_atmos_surround_hud = false;
            self.open_atmos_surround_hud();
        }
        if self.inspector_state.requested_open_atmos_proximity_hud
            || self.device_rack_state.requested_open_atmos_proximity_hud
        {
            self.inspector_state.requested_open_atmos_proximity_hud = false;
            self.device_rack_state.requested_open_atmos_proximity_hud = false;
            self.open_atmos_proximity_hud();
        }
        if self.inspector_state.requested_open_mpegh_trajectory_hud
            || self.device_rack_state.requested_open_mpegh_trajectory_hud
        {
            self.inspector_state.requested_open_mpegh_trajectory_hud = false;
            self.device_rack_state.requested_open_mpegh_trajectory_hud = false;
            self.open_mpegh_trajectory_hud();
        }
        if self.inspector_state.requested_open_nhk222_immersion_hud
            || self.device_rack_state.requested_open_nhk222_immersion_hud
        {
            self.inspector_state.requested_open_nhk222_immersion_hud = false;
            self.device_rack_state.requested_open_nhk222_immersion_hud = false;
            self.open_nhk222_immersion_hud();
        }
        if self.inspector_state.requested_open_hoa4_spatializer_hud
            || self.device_rack_state.requested_open_hoa4_spatializer_hud
        {
            self.inspector_state.requested_open_hoa4_spatializer_hud = false;
            self.device_rack_state.requested_open_hoa4_spatializer_hud = false;
            self.open_hoa4_spatializer_hud();
        }
        if self.inspector_state.requested_open_mpegh_spatializer_hud
            || self.device_rack_state.requested_open_mpegh_spatializer_hud
        {
            self.inspector_state.requested_open_mpegh_spatializer_hud = false;
            self.device_rack_state.requested_open_mpegh_spatializer_hud = false;
            self.open_mpegh_spatializer_hud();
        }
        if self.inspector_state.requested_open_spatial_trajectory_hud
            || self.device_rack_state.requested_open_spatial_trajectory_hud
        {
            self.inspector_state.requested_open_spatial_trajectory_hud = false;
            self.device_rack_state.requested_open_spatial_trajectory_hud = false;
            self.open_spatial_trajectory_hud();
        }
        if self.inspector_state.requested_open_ambisonic_radar_hud
            || self.device_rack_state.requested_open_ambisonic_radar_hud
        {
            self.inspector_state.requested_open_ambisonic_radar_hud = false;
            self.device_rack_state.requested_open_ambisonic_radar_hud = false;
            self.open_ambisonic_radar_hud();
        }
        if self.inspector_state.requested_open_hoa_spatializer_hud
            || self.device_rack_state.requested_open_hoa_spatializer_hud
        {
            self.inspector_state.requested_open_hoa_spatializer_hud = false;
            self.device_rack_state.requested_open_hoa_spatializer_hud = false;
            self.open_hoa_spatializer_hud();
        }
        if self.inspector_state.requested_open_neural_timbre_morph_hud
            || self
                .device_rack_state
                .requested_open_neural_timbre_morph_hud
        {
            self.inspector_state.requested_open_neural_timbre_morph_hud = false;
            self.device_rack_state
                .requested_open_neural_timbre_morph_hud = false;
            self.open_neural_timbre_morph_hud();
        }
        if self.inspector_state.requested_open_neural_radiance_hud
            || self.device_rack_state.requested_open_neural_radiance_hud
        {
            self.inspector_state.requested_open_neural_radiance_hud = false;
            self.device_rack_state.requested_open_neural_radiance_hud = false;
            self.open_neural_radiance_hud();
        }
        if self
            .inspector_state
            .requested_open_neural_vocal_stylizer_hud
            || self
                .device_rack_state
                .requested_open_neural_vocal_stylizer_hud
        {
            self.inspector_state
                .requested_open_neural_vocal_stylizer_hud = false;
            self.device_rack_state
                .requested_open_neural_vocal_stylizer_hud = false;
            self.open_neural_vocal_stylizer_hud();
        }
        if self
            .inspector_state
            .requested_open_neural_speech_to_singing_hud
            || self
                .device_rack_state
                .requested_open_neural_speech_to_singing_hud
        {
            self.inspector_state
                .requested_open_neural_speech_to_singing_hud = false;
            self.device_rack_state
                .requested_open_neural_speech_to_singing_hud = false;
            self.open_neural_speech_to_singing_hud();
        }
        if self.inspector_state.requested_open_neural_choir_formant_hud
            || self
                .device_rack_state
                .requested_open_neural_choir_formant_hud
        {
            self.inspector_state.requested_open_neural_choir_formant_hud = false;
            self.device_rack_state
                .requested_open_neural_choir_formant_hud = false;
            self.open_neural_choir_formant_hud();
        }
        if self.inspector_state.requested_open_neural_vocoder_morph_hud
            || self
                .device_rack_state
                .requested_open_neural_vocoder_morph_hud
        {
            self.inspector_state.requested_open_neural_vocoder_morph_hud = false;
            self.device_rack_state
                .requested_open_neural_vocoder_morph_hud = false;
            self.open_neural_vocoder_morph_hud();
        }
        if self.inspector_state.requested_open_neural_wavetable_hud
            || self.device_rack_state.requested_open_neural_wavetable_hud
        {
            self.inspector_state.requested_open_neural_wavetable_hud = false;
            self.device_rack_state.requested_open_neural_wavetable_hud = false;
            self.open_neural_wavetable_hud();
        }
        if self.inspector_state.requested_open_neural_phoneme_hud
            || self.device_rack_state.requested_open_neural_phoneme_hud
        {
            self.inspector_state.requested_open_neural_phoneme_hud = false;
            self.device_rack_state.requested_open_neural_phoneme_hud = false;
            self.open_neural_phoneme_hud();
        }
        if self.inspector_state.requested_open_neural_dereverb_hud
            || self.device_rack_state.requested_open_neural_dereverb_hud
        {
            self.inspector_state.requested_open_neural_dereverb_hud = false;
            self.device_rack_state.requested_open_neural_dereverb_hud = false;
            self.open_neural_dereverb_hud();
        }
        if self
            .inspector_state
            .requested_open_neural_super_resolution_hud
            || self
                .device_rack_state
                .requested_open_neural_super_resolution_hud
        {
            self.inspector_state
                .requested_open_neural_super_resolution_hud = false;
            self.device_rack_state
                .requested_open_neural_super_resolution_hud = false;
            self.open_neural_super_resolution_hud();
        }
        if self.inspector_state.requested_open_nam_amp_hud
            || self.device_rack_state.requested_open_nam_amp_hud
        {
            self.inspector_state.requested_open_nam_amp_hud = false;
            self.device_rack_state.requested_open_nam_amp_hud = false;
            self.open_nam_amp_hud();
        }
        if self.inspector_state.requested_open_neural_inpaint_hud
            || self.device_rack_state.requested_open_neural_inpaint_hud
        {
            self.inspector_state.requested_open_neural_inpaint_hud = false;
            self.device_rack_state.requested_open_neural_inpaint_hud = false;
            self.open_neural_inpaint_hud();
        }
        if self.inspector_state.requested_open_neural_timbre_hud
            || self.device_rack_state.requested_open_neural_timbre_hud
        {
            self.inspector_state.requested_open_neural_timbre_hud = false;
            self.device_rack_state.requested_open_neural_timbre_hud = false;
            self.open_neural_timbre_hud();
        }
        if self.inspector_state.requested_open_bitcrusher_morph_hud
            || self.device_rack_state.requested_open_bitcrusher_morph_hud
        {
            self.inspector_state.requested_open_bitcrusher_morph_hud = false;
            self.device_rack_state.requested_open_bitcrusher_morph_hud = false;
            self.open_bitcrusher_morph_hud();
        }
        if self.inspector_state.requested_open_bbd_chorus_hud
            || self.device_rack_state.requested_open_bbd_chorus_hud
        {
            self.inspector_state.requested_open_bbd_chorus_hud = false;
            self.device_rack_state.requested_open_bbd_chorus_hud = false;
            self.open_bbd_chorus_hud();
        }
        if self.inspector_state.requested_open_tube_bias_hud
            || self.device_rack_state.requested_open_tube_bias_hud
        {
            self.inspector_state.requested_open_tube_bias_hud = false;
            self.device_rack_state.requested_open_tube_bias_hud = false;
            self.open_tube_bias_hud();
        }
        if self.inspector_state.requested_open_tape_saturation_hud
            || self.device_rack_state.requested_open_tape_saturation_hud
        {
            self.inspector_state.requested_open_tape_saturation_hud = false;
            self.device_rack_state.requested_open_tape_saturation_hud = false;
            self.open_tape_saturation_hud();
        }
        if self.inspector_state.requested_open_ladder_filter_hud
            || self.device_rack_state.requested_open_ladder_filter_hud
        {
            self.inspector_state.requested_open_ladder_filter_hud = false;
            self.device_rack_state.requested_open_ladder_filter_hud = false;
            self.open_ladder_filter_hud();
        }
        if self.inspector_state.requested_open_granular_freeze_hud
            || self.device_rack_state.requested_open_granular_freeze_hud
        {
            self.inspector_state.requested_open_granular_freeze_hud = false;
            self.device_rack_state.requested_open_granular_freeze_hud = false;
            self.open_granular_freeze_hud();
        }
        if self.inspector_state.requested_open_auto_wah_hud
            || self.device_rack_state.requested_open_auto_wah_hud
        {
            self.inspector_state.requested_open_auto_wah_hud = false;
            self.device_rack_state.requested_open_auto_wah_hud = false;
            self.open_auto_wah_hud();
        }
        if self.inspector_state.requested_open_formant_filter_hud
            || self.device_rack_state.requested_open_formant_filter_hud
        {
            self.inspector_state.requested_open_formant_filter_hud = false;
            self.device_rack_state.requested_open_formant_filter_hud = false;
            self.open_formant_filter_hud();
        }
        if self.inspector_state.requested_open_oversampled_limiter_hud
            || self
                .device_rack_state
                .requested_open_oversampled_limiter_hud
        {
            self.inspector_state.requested_open_oversampled_limiter_hud = false;
            self.device_rack_state
                .requested_open_oversampled_limiter_hud = false;
            self.open_oversampled_limiter_hud();
        }
    }
}
