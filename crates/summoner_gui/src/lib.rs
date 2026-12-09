// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.

//! GPU-accelerated UI & LOD rendering engine for Summoner DAW.

#![allow(clippy::new_without_default)]
#![allow(clippy::approx_constant)]
#![allow(clippy::too_many_arguments)]

pub mod ascii_renderer;
pub mod docking_layout;
#[rustfmt::skip]
pub mod dsp_node_ui;
pub mod factory_presets;
pub mod gpu_waveform;
pub mod hud_overlay;
pub mod layout_math;
pub mod lod;
pub mod oscilloscope_view;
pub mod platform;
pub mod renderer;
pub mod state_audit;
pub mod touch_controls;
pub mod visualizer;
pub mod waveform_cache;

#[cfg(feature = "gui")]
pub mod app;
#[cfg(feature = "gui")]
pub mod app_state;
#[cfg(feature = "gui")]
pub mod command_palette;
pub mod patch_canvas;

pub use patch_canvas::*;
pub use state_audit::*;
#[cfg(feature = "gui")]
pub mod param_controls;
#[cfg(feature = "gui")]
pub mod patch_matrix;
#[cfg(feature = "gui")]
pub mod stage_view;
#[cfg(feature = "gui")]
pub mod theme;
#[cfg(feature = "gui")]
pub mod tier100_turn35_tests;
#[cfg(feature = "gui")]
pub mod tier101_turn36_tests;
pub mod tier102_turn37_tests;
pub mod tier103_turn38_tests;
pub mod tier104_turn39_tests;
pub mod tier105_turn40_tests;
pub mod tier106_turn41_tests;
pub mod tier107_turn42_tests;
pub mod tier108_turn43_tests;
pub mod tier109_turn44_tests;
pub mod tier110_turn45_tests;
pub mod tier111_turn46_tests;
pub mod tier112_turn47_tests;
pub mod tier113_turn48_tests;
#[cfg(feature = "gui")]
pub mod tier114_turn50_tests;
#[cfg(feature = "gui")]
pub mod tier115_turn51_tests;
#[cfg(feature = "gui")]
pub mod tier116_turn52_tests;
#[cfg(feature = "gui")]
pub mod tier117_turn53_tests;
#[cfg(feature = "gui")]
pub mod tier118_turn54_tests;
#[cfg(feature = "gui")]
pub mod tier119_turn55_tests;
#[cfg(feature = "gui")]
pub mod tier120_turn56_tests;
#[cfg(feature = "gui")]
pub mod tier121_turn57_tests;
#[cfg(feature = "gui")]
pub mod tier122_turn58_tests;
#[cfg(feature = "gui")]
pub mod tier123_turn59_tests;
#[cfg(feature = "gui")]
pub mod tier124_turn60_tests;
#[cfg(feature = "gui")]
pub mod tier125_turn61_tests;
#[cfg(feature = "gui")]
pub mod tier126_turn62_tests;
#[cfg(feature = "gui")]
pub mod tier127_turn63_tests;
#[cfg(feature = "gui")]
pub mod tier128_turn64_tests;
#[cfg(feature = "gui")]
pub mod tier129_turn65_tests;
#[cfg(feature = "gui")]
pub mod tier130_turn66_tests;
#[cfg(feature = "gui")]
pub mod tier131_turn67_tests;
#[cfg(feature = "gui")]
pub mod tier132_turn68_tests;
#[cfg(feature = "gui")]
pub mod tier133_turn69_tests;
#[cfg(feature = "gui")]
pub mod tier134_turn70_tests;
#[cfg(feature = "gui")]
pub mod tier135_turn71_tests;
#[cfg(feature = "gui")]
pub mod tier136_turn72_tests;
#[cfg(feature = "gui")]
pub mod tier137_turn73_tests;
#[cfg(feature = "gui")]
pub mod tier138_turn74_tests;
#[cfg(feature = "gui")]
pub mod tier139_turn75_tests;
#[cfg(feature = "gui")]
pub mod tier140_turn76_tests;
#[cfg(feature = "gui")]
pub mod tier141_turn77_tests;
#[cfg(feature = "gui")]
pub mod tier142_turn78_tests;
#[cfg(feature = "gui")]
pub mod tier143_turn79_tests;
#[cfg(feature = "gui")]
pub mod tier144_turn80_tests;
#[cfg(feature = "gui")]
pub mod tier145_turn81_tests;
#[cfg(feature = "gui")]
pub mod tier146_turn82_tests;
#[cfg(feature = "gui")]
pub mod tier147_turn83_tests;
#[cfg(feature = "gui")]
pub mod tier148_turn84_tests;
#[cfg(feature = "gui")]
pub mod tier149_turn85_tests;
#[cfg(feature = "gui")]
pub mod tier150_turn86_tests;
#[cfg(feature = "gui")]
pub mod tier151_turn87_tests;
#[cfg(feature = "gui")]
pub mod tier152_turn88_tests;
#[cfg(feature = "gui")]
pub mod tier153_turn89_tests;
#[cfg(feature = "gui")]
pub mod tier154_turn90_tests;
#[cfg(feature = "gui")]
pub mod tier155_turn91_tests;
#[cfg(feature = "gui")]
pub mod tier156_turn92_tests;
#[cfg(feature = "gui")]
pub mod tier157_turn93_tests;
#[cfg(feature = "gui")]
pub mod tier158_turn94_tests;
#[cfg(feature = "gui")]
pub mod tier159_turn96_tests;
#[cfg(feature = "gui")]
pub mod tier160_turn97_tests;
#[cfg(feature = "gui")]
pub mod tier161_turn98_tests;
#[cfg(feature = "gui")]
pub mod tier162_turn99_tests;
#[cfg(feature = "gui")]
pub mod tier163_turn100_tests;
#[cfg(feature = "gui")]
pub mod tier164_turn101_tests;
#[cfg(feature = "gui")]
pub mod tier165_turn102_tests;
#[cfg(feature = "gui")]
pub mod tier166_turn103_tests;
#[cfg(feature = "gui")]
pub mod tier167_turn104_tests;
#[cfg(feature = "gui")]
pub mod tier168_turn105_tests;
#[cfg(feature = "gui")]
pub mod tier169_turn106_tests;
#[cfg(feature = "gui")]
pub mod tier170_turn107_tests;
#[cfg(feature = "gui")]
pub mod tier171_turn108_tests;
#[cfg(feature = "gui")]
pub mod tier172_turn109_tests;
#[cfg(feature = "gui")]
pub mod tier173_turn110_tests;
#[cfg(feature = "gui")]
pub mod tier174_turn111_tests;
#[cfg(feature = "gui")]
pub mod tier175_turn112_tests;
#[cfg(feature = "gui")]
pub mod tier176_turn113_tests;
#[cfg(feature = "gui")]
pub mod tier177_turn114_tests;
#[cfg(feature = "gui")]
pub mod tier178_turn115_tests;
#[cfg(feature = "gui")]
pub mod tier179_turn116_tests;
#[cfg(feature = "gui")]
pub mod tier180_turn117_tests;
#[cfg(feature = "gui")]
pub mod tier181_turn118_tests;
#[cfg(feature = "gui")]
pub mod tier182_turn119_tests;
#[cfg(feature = "gui")]
pub mod tier183_turn120_tests;
#[cfg(feature = "gui")]
pub mod tier184_turn121_tests;
#[cfg(feature = "gui")]
pub mod tier185_turn122_tests;
#[cfg(feature = "gui")]
pub mod tier186_turn123_tests;
#[cfg(feature = "gui")]
pub mod tier187_turn124_tests;
#[cfg(feature = "gui")]
pub mod tier188_turn125_tests;
#[cfg(feature = "gui")]
pub mod tier189_turn126_tests;
#[cfg(feature = "gui")]
pub mod tier190_turn127_tests;
#[cfg(feature = "gui")]
pub mod tier32_tests;
#[cfg(feature = "gui")]
pub mod tier33_advanced_tests;
#[cfg(feature = "gui")]
pub mod tier33_tests;
#[cfg(feature = "gui")]
pub mod tier34_tests;
pub mod tier35_tests;
pub mod tier36_tests;
pub mod tier37_tests;
pub mod tier38_tests;
pub mod tier39_tests;
pub mod tier40_tests;
pub mod tier41_tests;
pub mod tier43_tests;
pub mod tier44_tests;
pub mod tier45_tests;
pub mod tier46_tests;
pub mod tier47_tests;
#[cfg(feature = "gui")]
pub mod tier48_tests;
#[cfg(feature = "gui")]
pub mod tier49_tests;
#[cfg(feature = "gui")]
pub mod tier50_tests;
#[cfg(feature = "gui")]
pub mod tier51_tests;
#[cfg(feature = "gui")]
pub mod tier52_tests;
#[cfg(feature = "gui")]
pub mod tier53_tests;
#[cfg(feature = "gui")]
pub mod tier54_tests;
#[cfg(feature = "gui")]
pub mod tier55_tests;
#[cfg(feature = "gui")]
pub mod tier56_tests;
#[cfg(feature = "gui")]
pub mod tier57_tests;
#[cfg(feature = "gui")]
pub mod tier58_tests;
#[cfg(feature = "gui")]
pub mod tier59_tests;
#[cfg(feature = "gui")]
pub mod tier60_tests;
#[cfg(feature = "gui")]
pub mod tier61_tests;
#[cfg(feature = "gui")]
pub mod tier62_tests;
#[cfg(feature = "gui")]
pub mod tier63_tests;
#[cfg(feature = "gui")]
pub mod tier64_tests;
#[cfg(feature = "gui")]
pub mod tier65_tests;
#[cfg(feature = "gui")]
pub mod tier66_tests;
#[cfg(feature = "gui")]
pub mod tier67_tests;
#[cfg(feature = "gui")]
pub mod tier68_tests;
#[cfg(feature = "gui")]
pub mod tier69_tests;
#[cfg(feature = "gui")]
pub mod tier70_tests;
#[cfg(feature = "gui")]
pub mod tier71_tests;
#[cfg(feature = "gui")]
pub mod tier72_tests;
#[cfg(feature = "gui")]
pub mod tier73_tests;
#[cfg(feature = "gui")]
pub mod tier74_tests;
#[cfg(feature = "gui")]
pub mod tier75_tests;
#[cfg(feature = "gui")]
pub mod tier76_tests;
#[cfg(feature = "gui")]
pub mod tier77_tests;
#[cfg(feature = "gui")]
pub mod tier78_tests;
#[cfg(feature = "gui")]
pub mod tier79_tests;
#[cfg(feature = "gui")]
pub mod tier80_redesign_tests;
#[cfg(feature = "gui")]
pub mod tier81_m33_tests;
pub mod tier82_turn2_tests;
pub mod tier83_turn3_tests;
pub mod tier84_turn6_tests;
pub mod tier85_turn11_tests;
pub mod tier86_turn16_tests;
#[cfg(feature = "gui")]
pub mod tier87_turn17_tests;
#[cfg(feature = "gui")]
pub mod tier88_turn19_tests;
#[cfg(feature = "gui")]
pub mod tier89_turn20_tests;
#[cfg(feature = "gui")]
pub mod tier90_turn21_tests;
#[cfg(feature = "gui")]
pub mod tier91_turn23_tests;
#[cfg(feature = "gui")]
pub mod tier92_turn26_tests;
#[cfg(feature = "gui")]
pub mod tier93_turn28_tests;
#[cfg(feature = "gui")]
pub mod tier94_turn29_tests;
#[cfg(feature = "gui")]
pub mod tier95_turn30_tests;
#[cfg(feature = "gui")]
pub mod tier96_turn31_tests;
#[cfg(feature = "gui")]
pub mod tier97_turn32_tests;
#[cfg(feature = "gui")]
pub mod tier98_turn33_tests;
#[cfg(feature = "gui")]
pub mod tier99_turn34_tests;
#[cfg(feature = "gui")]
pub mod touch_gestures;
#[cfg(feature = "gui")]
pub mod transport_bar;
#[cfg(feature = "gui")]
pub mod views;

pub use dsp_node_ui::*;
#[cfg(feature = "gui")]
pub use views::accessibility_announcer::AccessibilityAnnouncerView;
#[cfg(feature = "gui")]
pub use views::aether_synth_view::{
    AetherSynthPreset, AetherSynthView, CompositeSynthVoiceMode, AETHER_SYNTH_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::ai_autonomous_mastering_view::{
    AiAutonomousMasteringView, AiMasteringPreset, MasteringTargetCurve,
    AI_MASTERING_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::air_reed_view::{AirReedPreset, AirReedView, AIR_REED_PUCK_HIT_RADIUS};
#[cfg(feature = "gui")]
pub use views::ambisonic_radar_view::AmbisonicRadarView;
#[cfg(feature = "gui")]
pub use views::atmos_916_spatializer_view::Atmos916SpatializerView;
#[cfg(feature = "gui")]
pub use views::atmos_proximity_view::AtmosProximityView;
#[cfg(feature = "gui")]
pub use views::atmos_surround_view::AtmosSurroundView;
#[cfg(feature = "gui")]
pub use views::auditory_roughness_view::AuditoryRoughnessView;
#[cfg(feature = "gui")]
pub use views::auro3d_spatializer_view::Auro3dSpatializerView;
#[cfg(feature = "gui")]
pub use views::auto_wah_view::*;
#[cfg(feature = "gui")]
pub use views::award_winning_gui_view::*;
#[cfg(feature = "gui")]
pub use views::bbd_chorus_view::BbdChorusView;
#[cfg(feature = "gui")]
pub use views::bellows_view::*;
#[cfg(feature = "gui")]
pub use views::bezier_automation_editor::BezierAutomationEditorView;
#[cfg(feature = "gui")]
pub use views::binaural_brir_view::BinauralBrirView;
#[cfg(feature = "gui")]
pub use views::binaural_panner_view::BinauralPannerView;
#[cfg(feature = "gui")]
pub use views::bitcrusher_morph_view::BitcrusherMorphView;
#[cfg(feature = "gui")]
pub use views::bowed_string_view::BowedStringView;
#[cfg(feature = "gui")]
pub use views::cadence_flow_view::CadenceFlowView;
#[cfg(feature = "gui")]
pub use views::chromatic_tuner_view::{
    ChromaticTunerPreset, ChromaticTunerView, CHROMATIC_TUNER_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::clavinet_view::*;
#[cfg(feature = "gui")]
pub use views::comb_resonator_view::CombResonatorView;
#[cfg(feature = "gui")]
pub use views::concordance_lattice_view::ConcordanceLatticeView;
#[cfg(feature = "gui")]
pub use views::convolution_impulse_view::ConvolutionImpulseView;
#[cfg(feature = "gui")]
pub use views::convolution_morph_view::ConvolutionMorphView;
#[cfg(feature = "gui")]
pub use views::crystal_resonator_view::{CrystalMaterialProfile, CrystalResonatorView};
#[cfg(feature = "gui")]
pub use views::detachable_window_manager::DetachableWindowManagerView;
#[cfg(feature = "gui")]
pub use views::device_catalog::*;
#[cfg(feature = "gui")]
pub use views::dialog_gating_view::DialogGatingView;
#[cfg(feature = "gui")]
pub use views::diffractive_propagation_view::DiffractivePropagationView;
#[cfg(feature = "gui")]
pub use views::dither_quantizer_view::{
    DitherMode, DitherPreset, DitherQuantizerView, DITHER_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::dpi_scale_panel::DpiScalePanelView;
#[cfg(feature = "gui")]
pub use views::drum_machine_view::{
    DrumMachinePadView, DrumMachinePreset, DrumPadSlotConfig, DRUM_MACHINE_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::dsp_rack_dock::DspRackDockView;
#[cfg(feature = "gui")]
pub use views::dulcimer_cimbalom_view::DulcimerCimbalomView;
#[cfg(feature = "gui")]
pub use views::dynamic_crest_shaper_view::{CrestTopology, DynamicCrestShaperView};
#[cfg(feature = "gui")]
pub use views::dynamic_stereo_width_view::DynamicStereoWidthView;
#[cfg(feature = "gui")]
pub use views::ebu_loudness_radar_view::EbuLoudnessRadarView;
#[cfg(feature = "gui")]
pub use views::embouchure_angle_view::EmbouchureAngleView;
#[cfg(feature = "gui")]
pub use views::envelope_follower_view::EnvelopeFollowerView;
#[cfg(feature = "gui")]
pub use views::equal_loudness_contour_view::EqualLoudnessContourView;
#[cfg(feature = "gui")]
pub use views::fm_matrix_view::FmMatrixView;
#[cfg(feature = "gui")]
pub use views::formant_filter_view::FormantFilterView;
#[cfg(feature = "gui")]
pub use views::free_reed_view::*;
#[cfg(feature = "gui")]
pub use views::frequency_shifter_view::FrequencyShifterView;
#[cfg(feature = "gui")]
pub use views::friction_orbit_view::FrictionOrbitView;
#[cfg(feature = "gui")]
pub use views::gamelan_gender_view::GamelanGenderView;
#[cfg(feature = "gui")]
pub use views::glass_armonica_view::GlassArmonicaView;
#[cfg(feature = "gui")]
pub use views::grand_piano_view::GrandPianoView;
#[cfg(feature = "gui")]
pub use views::granular_cloud_view::GranularCloudView;
#[cfg(feature = "gui")]
pub use views::granular_freeze_view::GranularFreezeView;
#[cfg(feature = "gui")]
pub use views::granular_pitch_shifter_view::GranularPitchShifterView;
#[cfg(feature = "gui")]
pub use views::hardware_control_surface_view::{
    HardwareControlPreset, HardwareControlSurfaceView, HardwareControllerProtocol,
    HARDWARE_SURFACE_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::harmonic_exciter_view::HarmonicExciterView;
#[cfg(feature = "gui")]
pub use views::harmonic_tension_map::HarmonicTensionMapView;
#[cfg(feature = "gui")]
pub use views::hoa4_spatializer_view::Hoa4SpatializerView;
#[cfg(feature = "gui")]
pub use views::hoa5_binaural_view::Hoa5BinauralView;
#[cfg(feature = "gui")]
pub use views::hoa5_radar_view::*;
#[cfg(feature = "gui")]
pub use views::hoa_spatializer_view::HoaSpatializerView;
#[cfg(feature = "gui")]
pub use views::hurdy_gurdy_view::*;
#[cfg(feature = "gui")]
pub use views::idiophone_spectrum_view::IdiophoneSpectrumView;
#[cfg(feature = "gui")]
pub use views::isomorphic_lattice_view::IsomorphicLatticeView;
#[cfg(feature = "gui")]
pub use views::isomorphic_tuning_keyboard::IsomorphicTuningKeyboardView;
#[cfg(feature = "gui")]
pub use views::jawari_bridge_view::*;
#[cfg(feature = "gui")]
pub use views::ji_bridge_view::*;
#[cfg(feature = "gui")]
pub use views::k_system_meter_view::KSystemMeterView;
#[cfg(feature = "gui")]
pub use views::keybinding_editor::KeybindingEditorView;
#[cfg(feature = "gui")]
pub use views::koto_view::*;
#[cfg(feature = "gui")]
pub use views::ladder_filter_view::LadderFilterView;
#[cfg(feature = "gui")]
pub use views::linear_phase_crossover_view::{CrossoverSlope, LinearPhaseCrossoverView};
#[cfg(feature = "gui")]
pub use views::live_macro_rack::LiveMacroRackView;
#[cfg(feature = "gui")]
pub use views::live_session_recorder_view::{
    LiveRecordDiskFormat, LiveRecorderPreset, LiveSessionRecorderView,
    LIVE_RECORDER_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::loop_slicer_view::LoopSlicerView;
#[cfg(feature = "gui")]
pub use views::macro_rotary_dial::MacroRotaryDialView;
#[cfg(feature = "gui")]
pub use views::master_limiter_radar_view::MasterLimiterRadarView;
#[cfg(feature = "gui")]
pub use views::mastering_meter::*;
#[cfg(feature = "gui")]
pub use views::mbira_kalimba_view::MbiraKalimbaView;
#[cfg(feature = "gui")]
pub use views::membrane_cavity_view::MembraneCavityView;
#[cfg(feature = "gui")]
pub use views::membrane_plate_view::MembranePlateView;
#[cfg(feature = "gui")]
pub use views::membrane_resonator_view::MembraneResonatorView;
#[cfg(feature = "gui")]
pub use views::meter_bridge_view::MeterBridgeView;
#[cfg(feature = "gui")]
pub use views::midside_focuser_view::MidSideFocuserView;
#[cfg(feature = "gui")]
pub use views::modern_asset_browser::*;
#[cfg(feature = "gui")]
pub use views::modern_device_rack::*;
#[cfg(feature = "gui")]
pub use views::modern_inspector::*;
#[cfg(feature = "gui")]
pub use views::modern_top_bar::*;
#[cfg(feature = "gui")]
pub use views::mpe_editor::{MpeCurveNode, MpeDimension, MpeEditorView, MpeNoteBlock};
#[cfg(feature = "gui")]
pub use views::mpegh_3d_spatializer_view::Mpegh3DSpatializerView;
#[cfg(feature = "gui")]
pub use views::mpegh_spatializer_view::MpeghSpatializerView;
#[cfg(feature = "gui")]
pub use views::mpegh_trajectory_view::MpeghTrajectoryView;
#[cfg(feature = "gui")]
pub use views::multiband_clipper_view::MultibandClipperView;
#[cfg(feature = "gui")]
pub use views::multiband_compressor_view::{
    MultibandCompBandSlot, MultibandCompressorPreset, MultibandCompressorView,
    MULTIBAND_COMP_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::multiband_decompressor_view::MultibandDecompressorView;
#[cfg(feature = "gui")]
pub use views::multiband_expander_view::MultibandExpanderView;
#[cfg(feature = "gui")]
pub use views::multiband_imager_view::MultibandImagerView;
#[cfg(feature = "gui")]
pub use views::multiband_saturator_view::MultibandSaturatorView;
#[cfg(feature = "gui")]
pub use views::multiband_spatial_view::MultibandSpatialView;
#[cfg(feature = "gui")]
pub use views::multiband_visualizer::{
    BandVisualizerState, MultibandVisualizerState, MultibandVisualizerView,
};
#[cfg(feature = "gui")]
pub use views::multitap_delay_view::MultitapDelayView;
#[cfg(feature = "gui")]
pub use views::nam_amp_view::NamAmpView;
#[cfg(feature = "gui")]
pub use views::neural_choir_formant_view::NeuralChoirFormantView;
#[cfg(feature = "gui")]
pub use views::neural_dereverb_view::NeuralDereverbView;
#[cfg(feature = "gui")]
pub use views::neural_inpaint_view::NeuralInpaintView;
#[cfg(feature = "gui")]
pub use views::neural_phoneme_view::NeuralPhonemeView;
#[cfg(feature = "gui")]
pub use views::neural_radiance_view::NeuralRadianceView;
#[cfg(feature = "gui")]
pub use views::neural_speech_to_singing_view::NeuralSpeechToSingingView;
#[cfg(feature = "gui")]
pub use views::neural_super_resolution_view::NeuralSuperResolutionView;
#[cfg(feature = "gui")]
pub use views::neural_timbre_morph_view::NeuralTimbreMorphView;
#[cfg(feature = "gui")]
pub use views::neural_timbre_view::NeuralTimbreView;
#[cfg(feature = "gui")]
pub use views::neural_vocal_stylizer_view::NeuralVocalStylizerView;
#[cfg(feature = "gui")]
pub use views::neural_vocoder_morph_view::NeuralVocoderMorphView;
#[cfg(feature = "gui")]
pub use views::neural_wavetable_view::NeuralWavetableView;
#[cfg(feature = "gui")]
pub use views::nhk222_immersion_view::Nhk222ImmersionView;
#[cfg(feature = "gui")]
pub use views::nhk222_spatializer_view::Nhk222SpatializerView;
#[cfg(feature = "gui")]
pub use views::optical_compressor_view::OpticalCompressorView;
#[cfg(feature = "gui")]
pub use views::oversampled_limiter_view::OversampledLimiterView;
#[cfg(feature = "gui")]
pub use views::parallel_transient_saturator_view::ParallelTransientSaturatorView;
#[cfg(feature = "gui")]
pub use views::parametric_eq_view::{
    BiquadFilterMode, ParametricBandConfig, ParametricEqPreset, ParametricEqView,
    PARAMETRIC_EQ_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::phase_align_view::PhaseAlignView;
#[cfg(feature = "gui")]
pub use views::pipe_organ_view::PipeOrganView;
#[cfg(feature = "gui")]
pub use views::pitch_corrector_view::PitchCorrectorView;
#[cfg(feature = "gui")]
pub use views::plate_dispersion_view::{
    PlateDispersionView, PlateReverbViewProfile, PLATE_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::plucked_string_view::PluckedStringView;
#[cfg(feature = "gui")]
pub use views::plugin_host_view::{
    HostedPluginFormat, PluginHostPreset, PluginHostView, PLUGIN_HOST_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::polar_phase_correlator_view::PolarPhaseCorrelatorView;
#[cfg(feature = "gui")]
pub use views::polyphase_oversampler_view::{
    OversampleFactorMode, PolyphaseOversamplerPreset, PolyphaseOversamplerView, FIR_TAPS_COUNT,
    HALF_BAND_FIR_COEFFS, OVERSAMPLER_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::rank_voicing_view::*;
#[cfg(feature = "gui")]
pub use views::raytraced_reverb_view::RaytracedReverbView;
#[cfg(feature = "gui")]
pub use views::resonance_suppressor_view::ResonanceSuppressorView;
#[cfg(feature = "gui")]
pub use views::reverb_space_view::ReverbSpaceView;
#[cfg(feature = "gui")]
pub use views::ribbon_controller_view::RibbonControllerView;
#[cfg(feature = "gui")]
pub use views::ring_mod_view::{
    RingModPreset, RingModulatorView, RingWaveformShape, RING_MOD_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::rotary_doppler_view::RotaryDopplerView;
#[cfg(feature = "gui")]
pub use views::rotary_speaker_view::RotarySpeakerView;
#[cfg(feature = "gui")]
pub use views::sample_editor_view;
#[cfg(feature = "gui")]
pub use views::sample_editor_view::SampleEditorView;
#[cfg(feature = "gui")]
pub use views::sfz_sampler_view::{
    SfzLoopTopology, SfzRegionSlot, SfzSamplerPreset, SfzSamplerView, SFZ_SAMPLER_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::shakuhachi_view::ShakuhachiView;
#[cfg(feature = "gui")]
pub use views::sidechain_matrix_view::SidechainMatrixView;
#[cfg(feature = "gui")]
pub use views::simd_poly_wavetable_view::{
    SimdPolyWavetablePreset, SimdPolyWavetableView, WavetableFrameShape, MAX_SIMD_POLY_VOICES,
    SIMD_POLY_WAVETABLE_PUCK_HIT_RADIUS, WAVETABLE_FRAME_SIZE,
};
#[cfg(feature = "gui")]
pub use views::sitar_view::SitarView;
#[cfg(feature = "gui")]
pub use views::sonar_hydrophone_view::SonarHydrophoneView;
#[cfg(feature = "gui")]
pub use views::soundboard_bridge_view::SoundboardBridgeView;
#[cfg(feature = "gui")]
pub use views::spatial_panner_view::SpatialPannerView;
#[cfg(feature = "gui")]
pub use views::spatial_trajectory_view::{SpatialGrainParticle, SpatialTrajectoryView};
#[cfg(feature = "gui")]
pub use views::spectral_aligner_view::SpectralAlignerView;
#[cfg(feature = "gui")]
pub use views::spectral_brush_editor::SpectralBrushEditorView;
#[cfg(feature = "gui")]
pub use views::spectral_debleed_view::SpectralDebleedView;
#[cfg(feature = "gui")]
pub use views::spectral_deesser_view::SpectralDeEsserView;
#[cfg(feature = "gui")]
pub use views::spectral_flatness_view::SpectralFlatnessView;
#[cfg(feature = "gui")]
pub use views::spectral_grain_cloud_view::SpectralGrainCloudView;
#[cfg(feature = "gui")]
pub use views::spectral_masking_view::SpectralMaskingView;
#[cfg(feature = "gui")]
pub use views::spectral_matching_eq_view::SpectralMatchingEqView;
#[cfg(feature = "gui")]
pub use views::spectral_morph_view::SpectralMorphView;
#[cfg(feature = "gui")]
pub use views::spectral_reshaper_view::SpectralReshaperView;
#[cfg(feature = "gui")]
pub use views::spectral_resynthesis_view::SpectralResynthesisView;
#[cfg(feature = "gui")]
pub use views::spectral_tilt_view::SpectralTiltView;
#[cfg(feature = "gui")]
pub use views::spectral_unmasker_view::SpectralUnmaskerView;
#[cfg(feature = "gui")]
pub use views::spectrogram_3d_view::Spectrogram3DView;
#[cfg(feature = "gui")]
pub use views::spring_lattice_view::{
    SpringLatticeView, SpringLatticeViewProfile, SPRING_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::spring_reverb_view::SpringReverbView;
#[cfg(feature = "gui")]
pub use views::steelpan_drum_view::SteelpanDrumView;
#[cfg(feature = "gui")]
pub use views::stem_separator_view::{
    StemChannelConfig, StemSeparatorPreset, StemSeparatorView, STEM_SEPARATOR_PUCK_HIT_RADIUS,
};
#[cfg(feature = "gui")]
pub use views::step_sequencer_matrix::StepSequencerMatrixView;
#[cfg(feature = "gui")]
pub use views::stereo_vectorscope_view::StereoVectorscopeView;
#[cfg(feature = "gui")]
pub use views::stereo_widener_view::StereoWidenerView;
#[cfg(feature = "gui")]
pub use views::subharmonic_synth_view::SubharmonicSynthView;
#[cfg(feature = "gui")]
pub use views::sympathetic_coupling_view::SympatheticCouplingView;
#[cfg(feature = "gui")]
pub use views::tape_emulator_view::TapeEmulatorView;
#[cfg(feature = "gui")]
pub use views::tape_flutter_view::TapeFlutterView;
#[cfg(feature = "gui")]
pub use views::tape_flux_master_view::TapeFluxMasterView;
#[cfg(feature = "gui")]
pub use views::tape_saturation_view::{TapeSaturationView, TapeViewSpeed};
#[cfg(feature = "gui")]
pub use views::through_zero_flanger_view::ThroughZeroFlangerView;
#[cfg(feature = "gui")]
pub use views::tonehole_matrix_view::ToneholeMatrixView;
#[cfg(feature = "gui")]
pub use views::tonewheel_organ_view::TonewheelOrganView;
#[cfg(feature = "gui")]
pub use views::transient_clipper_view::TransientClipperView;
#[cfg(feature = "gui")]
pub use views::transient_declicker_view::TransientDeclickerView;
#[cfg(feature = "gui")]
pub use views::transient_designer_view::TransientDesignerView;
#[cfg(feature = "gui")]
pub use views::transient_gate_view::TransientGateView;
#[cfg(feature = "gui")]
pub use views::transient_reconstructor_view::TransientReconstructorView;
#[cfg(feature = "gui")]
pub use views::transient_shaper_view::TransientShaperView;
#[cfg(feature = "gui")]
pub use views::transient_unwrapper_view::TransientUnwrapperView;
#[cfg(feature = "gui")]
pub use views::transient_warp_editor::TransientWarpEditorView;
#[cfg(feature = "gui")]
pub use views::trompette_bridge_view::*;
#[cfg(feature = "gui")]
pub use views::tube_bias_view::TubeBiasView;
#[cfg(feature = "gui")]
pub use views::turkish_ney_view::TurkishNeyView;
#[cfg(feature = "gui")]
pub use views::upward_compressor_view::UpwardCompressorView;
#[cfg(feature = "gui")]
pub use views::vari_mu_master_view::VariMuMasterView;
#[cfg(feature = "gui")]
pub use views::vocal_tract_view::VocalTractView;
#[cfg(feature = "gui")]
pub use views::vocoder_matrix_view::VocoderMatrixView;
#[cfg(feature = "gui")]
pub use views::vowel_space_view::VowelSpaceView;
#[cfg(feature = "gui")]
pub use views::wavefront_reflection_view::WavefrontReflectionView;
#[cfg(feature = "gui")]
pub use views::waveguide_brass_view::WaveguideBrassView;
#[cfg(feature = "gui")]
pub use views::waveguide_mesh_view::WaveguideMeshView;
#[cfg(feature = "gui")]
pub use views::wfs_array_spatializer_view::WfsArraySpatializerView;
#[cfg(feature = "gui")]
pub use views::woodwind_jet_view::WoodwindJetView;

#[cfg(feature = "gui")]
pub fn launch(
    project: summoner_project::schema::ProjectConfig,
    param_bus: std::sync::Arc<summoner_core::param_bus::ParamBus>,
) {
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1024.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Summoner DAW",
        native_options,
        Box::new(|_cc| {
            let mut app = app::SummonerApp::new(project, param_bus);
            app.start_live_audio();
            Ok(Box::new(app))
        }),
    )
    .unwrap();
}

/// Launch Summoner DAW in GPU screenshot-tour mode, saving rendered PNGs of key screens
/// into `out_dir` and closing cleanly when finished.
#[cfg(feature = "gui")]
pub fn launch_screenshot_tour(
    mut project: summoner_project::schema::ProjectConfig,
    param_bus: std::sync::Arc<summoner_core::param_bus::ParamBus>,
    out_dir: std::path::PathBuf,
) -> Result<(), String> {
    if project.tracks.len() <= 1 {
        project = summoner_project::create_project_from_template(
            "Summoner Studio Session",
            "Synth + Drums",
        );
    }
    if let Some(track) = project.tracks.first_mut() {
        if let Some(ref mut seq) = track.sequence {
            let chord = [60.0, 64.0, 67.0, 71.0];
            for (idx, step) in seq.steps.iter_mut().enumerate() {
                step.active = true;
                step.note = chord[idx % chord.len()];
                step.velocity = 0.85;
                step.gate = 0.75;
            }
        }
    }
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1024.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Summoner DAW — Visual Tour",
        native_options,
        Box::new(|_cc| {
            let mut app = app::SummonerApp::new(project, param_bus);
            app.dark_theme = true;
            app.high_contrast_mode = false;
            app.show_patch_browser = false;
            app.track_header_width = 225.0;
            app.show_first_run_wizard = false;
            app.show_crash_recovery_dialog = false;
            app.screenshot_tour = Some(app::screenshot_tour::ScreenshotTourState::new(out_dir));
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| format!("Failed to launch eframe screenshot tour: {}", e))
}
