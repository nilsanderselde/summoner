// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "GainNode" => Box::new(
            GenericDspNodeUi::new("GainNode", "Precision Unity Gain & Polarity Inverter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("gain_db", "Gain Level", -60.0, 18.0, 0.0, "dB", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_bool("invert_phase", "Invert Phase (180 deg)", false, (255, 61, 113)))
                .with_param(DspParamDescriptor::new_bool("mute", "Channel Mute", false, (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("pan", "Stereo Balance Pan", -1.0, 1.0, 0.0, "pan", (0, 229, 255)))
        ),
        "ChromaticTunerNode" => Box::new(
            GenericDspNodeUi::new("ChromaticTunerNode", "Strobe Chromatic Instrument Pitch Tuner", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("reference_pitch_hz", "Concert Pitch A4", 415.0, 466.0, 440.0, "Hz", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("cents_tolerance", "Strobe Sensitivity", 1.0, 20.0, 5.0, "cents", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_bool("mute_on_tune", "Mute Audio While Tuning", false, (255, 171, 0)))
        ),
        "HardwareCvNode" => Box::new(
            GenericDspNodeUi::new("HardwareCvNode", "Eurorack Modular Control Voltage & Gate Interface", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_int("cv_channel", "Hardware CV Channel", 1, 16, 1, "ch", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_enum("voltage_range", "Output Voltage Range", vec!["0 to 10V (Unipolar)".into(), "-5 to +5V (Bipolar)".into(), "-10 to +10V (Modular Extended)".into()], 1, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("gate_high_volts", "Gate On Threshold", 1.0, 10.0, 5.0, "V", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("slew_time_ms", "Portamento Slew Time", 0.0, 100.0, 2.0, "ms", (255, 171, 0)))
        ),
        "ClapPluginHostNode" => Box::new(
            GenericDspNodeUi::new("ClapPluginHostNode", "CLAP/VST3 Audio Plugin Host Adapter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_int("plugin_slot", "Hosted Plugin Slot", 0, 15, 0, "slot", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_bool("bypass", "Plugin Bypass State", false, (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("dry_wet", "Plugin Dry / Wet Mix", 0.0, 1.0, 1.0, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("latency_comp_ms", "PDC Latency Offset", 0.0, 50.0, 0.0, "ms", (0, 230, 118)))
        ),
        "Vst3HostNode" => Box::new(
            GenericDspNodeUi::new("Vst3HostNode", "VST3 Plugin Host with Embedded GUI & Automation", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_int("plugin_slot_index", "VST3 Plugin Slot", 0, 15, 0, "slot", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_bool("bypass_plugin", "Host Bypass Plugin", false, (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("dry_wet_mix", "Plugin Wet / Dry Blend", 0.0, 1.0, 1.0, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("latency_compensation_ms", "Plugin Delay Compensation", 0.0, 100.0, 0.0, "ms", (0, 230, 118)))
        ),
        "PushControllerDriverNode" => Box::new(
            GenericDspNodeUi::new("PushControllerDriverNode", "Ableton Push 2/3 High-Speed Display & RGB Pad Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_int("display_frame_rate_fps", "LCD Frame Refresh Rate", 30, 120, 60, "fps", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("rgb_brightness_percent", "Pad Backlight Brightness", 10.0, 100.0, 85.0, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("touch_strip_pitch_bend_mode", "Touch Strip Action", vec!["Pitch Bend Centered".into(), "Modulation Wheel".into(), "Expression CC11".into()], 0, (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("pad_sensitivity_curve", "Velocity Curve Exponent", 0.5, 3.0, 1.2, "exp", (0, 230, 118)))
        ),
        "LaunchpadDriverNode" => Box::new(
            GenericDspNodeUi::new("LaunchpadDriverNode", "Novation Launchpad Pro RGB Session & Step Sequencer Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("session_mode_active", "Session Clip Matrix Mode", true, (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("velocity_response_curve", "Aftertouch Sensitivity", 0.1, 2.0, 1.0, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("led_color_palette", "RGB Color Palette", vec!["Novation Standard Palette".into(), "Vibrant DAW Matrix".into(), "Monochrome Studio".into()], 0, (255, 171, 0)))
                .with_param(DspParamDescriptor::new_int("midi_channel_out", "Controller Output Channel", 1, 16, 1, "ch", (0, 230, 118)))
        ),
        "KompleteKontrolDriverNode" => Box::new(
            GenericDspNodeUi::new("KompleteKontrolDriverNode", "Native Instruments NKS Light Guide & Encoder Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("light_guide_key_split", "Light Guide Key Split Colors", true, (180, 195, 215)))
                .with_param(DspParamDescriptor::new_bool("scale_guide_illumination", "Light Guide Scale Illumination", true, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("touch_strip_modulation_mode", "Modulation Strip Physics", vec!["Standard Free".into(), "Spring Return".into(), "Gravity Bounce".into()], 1, (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("encoder_sensitivity", "Rotary Encoder Slew Rate", 0.5, 3.0, 1.0, "x", (0, 230, 118)))
        ),
        "McuHardwareDriverNode" => Box::new(
            GenericDspNodeUi::new("McuHardwareDriverNode", "Mackie Control Universal 100mm Motorized Fader Surface", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("motor_fader_touch_sense", "Touch-Sensitive Fader Motor", true, (180, 195, 215)))
                .with_param(DspParamDescriptor::new_enum("v_pot_led_ring_mode", "V-Pot LED Ring Mode", vec!["Single Dot Center".into(), "Boost/Cut Bar".into(), "Wrap Around Fill".into()], 1, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("lcd_scribble_strip_contrast", "LCD Scribble Strip Contrast", 0.0, 100.0, 75.0, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_int("fader_bank_offset", "Fader Bank Track Offset", 0, 64, 0, "tracks", (0, 230, 118)))
        ),
        "OscControlMapperNode" => Box::new(
            GenericDspNodeUi::new("OscControlMapperNode", "Bidirectional Open Sound Control (OSC) Network Gateway", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_int("osc_udp_port_rx", "OSC Receiver UDP Port", 1024, 65535, 9000, "port", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_int("osc_udp_port_tx", "OSC Transmitter UDP Port", 1024, 65535, 9001, "port", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("ip_target_address", "Destination IP Host", vec!["127.0.0.1 (Localhost)".into(), "192.168.1.100 (LAN)".into(), "Broadcast (255.255.255.255)".into()], 0, (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("message_rate_limit_hz", "Max OSC Message Frequency", 10.0, 500.0, 120.0, "Hz", (0, 230, 118)))
        ),
        "MultiTrackAudioRouterNode" => Box::new(
            GenericDspNodeUi::new("MultiTrackAudioRouterNode", "64x64 Low-Latency Cross-Point Matrix Audio Router", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_int("source_channel_index", "Input Matrix Channel", 0, 63, 0, "in", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_int("destination_bus_index", "Output Destination Bus", 0, 63, 0, "out", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("cross_point_gain_db", "Cross-Point Gain", -60.0, 12.0, 0.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("phase_invert_route", "Invert Route Polarity", false, (255, 61, 113)))
        ),
        "WasmDspRuntimeNode" => Box::new(
            GenericDspNodeUi::new("WasmDspRuntimeNode", "Sandboxed WebAssembly Wasm DSP Custom Kernel Host", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_int("wasm_kernel_memory_mb", "Sandbox Memory Allocation", 1, 64, 8, "MB", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_int("instruction_budget_per_block", "Block Instruction Budget", 1000, 100000, 15000, "ops", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("execution_time_cap_us", "Hard Execution Watchdog", 10.0, 1000.0, 150.0, "us", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("hot_reload_kernel", "Auto Hot-Reload Wasm Binary", true, (0, 230, 118)))
        ),
        "HardwareMidiClockJitterFilterNode" => Box::new(
            GenericDspNodeUi::new("HardwareMidiClockJitterFilterNode", "Sub-Microsecond Phase-Locked Loop MIDI Clock Sync", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("pll_filter_damping", "PLL Phase Filter Damping", 0.1, 1.0, 0.707, "Q", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("jitter_tolerance_us", "Clock Jitter Window", 1.0, 500.0, 25.0, "us", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_int("clock_ppqn_multiplier", "Clock PPQN Multiplier", 24, 96, 24, "ppqn", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("hardware_latency_offset_ms", "Hardware Roundtrip Offset", -50.0, 50.0, 0.0, "ms", (0, 230, 118)))
        ),
        "PluginSandboxScannerNode" => Box::new(
            GenericDspNodeUi::new("PluginSandboxScannerNode", "Out-of-Process Crash-Proof Plugin Sandboxing & Scanner", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("isolation_process_mode", "Out-of-Process Sandboxing", true, (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("sandbox_timeout_ms", "Plugin Init Timeout", 500.0, 10000.0, 3000.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_int("ipc_shared_memory_mb", "IPC Ring Buffer Size", 2, 32, 8, "MB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("crash_auto_recover", "Auto-Restart Crashed Plugin", true, (0, 230, 118)))
        ),
        "PluginParamAutomapEngineNode" => Box::new(
            GenericDspNodeUi::new("PluginParamAutomapEngineNode", "AI Semantic Parameter Auto-Mapping & Grouping Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("parameter_semantic_model", "AI Grouping Semantic Model", vec!["Synthesizer 8-Macro Standard".into(), "Channel Strip EQ/Dynamics".into(), "Spatial 3D Soundfield".into(), "Mastering Chain".into()], 0, (180, 195, 215)))
                .with_param(DspParamDescriptor::new_int("macro_cluster_group_count", "Auto-Generated Macro Groups", 2, 8, 4, "macros", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("ai_grouping_confidence", "Semantic Confidence Threshold", 0.5, 1.0, 0.85, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("remap_triggers", "Auto-Learn Controller Hardware", true, (0, 230, 118)))
        ),
        "CvGateSignalGeneratorNode" => Box::new(
            GenericDspNodeUi::new("CvGateSignalGeneratorNode", "Modular Synth 1V/Oct CV Pitch & Gate Pulse Generator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("cv_voltage_output_volts", "1V/Oct Pitch Voltage", -5.0, 10.0, 0.0, "V", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("gate_pulse_width_ms", "Gate Pulse Duration", 1.0, 200.0, 25.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("gate_voltage_high_v", "Gate High Active Level", 1.0, 10.0, 5.0, "V", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("portamento_slew_ms", "Portamento Glide Slew", 0.0, 500.0, 0.0, "ms", (255, 171, 0)))
        ),
        "DinSync24PulseGeneratorNode" => Box::new(
            GenericDspNodeUi::new("DinSync24PulseGeneratorNode", "Roland DIN Sync 24 PPQN Hardware Clock Generator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_int("din_sync_ppqn", "DIN Sync Pulse Resolution", 24, 48, 24, "ppqn", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_bool("run_stop_gate_active", "DIN Run / Stop Voltage High", true, (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("pulse_width_duty_cycle", "Clock Duty Cycle", 0.1, 0.9, 0.5, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("swing_shuffle_percent", "Hardware Swing Timing", 50.0, 75.0, 50.0, "%", (255, 171, 0)))
        ),
        "BleMidiControllerDriverNode" => Box::new(
            GenericDspNodeUi::new("BleMidiControllerDriverNode", "Bluetooth Low Energy (BLE-MIDI) Low-Latency Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("ble_connection_interval_ms", "BLE Connection Latency", 7.5, 30.0, 11.25, "ms", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("packet_timestamp_align_us", "Timestamp Jitter Alignment", 10.0, 200.0, 50.0, "us", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("signal_rssi_indicator_dbm", "Wireless Signal RSSI", -100.0, -30.0, -55.0, "dBm", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_bool("auto_reconnect", "Auto-Reconnect Paired Device", true, (255, 171, 0)))
        ),
        "SupercriticalFluidNoiseNode" => Box::new(
            GenericDspNodeUi::new("SupercriticalFluidNoiseNode", "Supercritical Phase-Transition Acoustic Noise Generator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("fluid_critical_temp_k", "Critical Temperature (Tc)", 250.0, 600.0, 304.13, "K", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("fluid_critical_pressure_bar", "Critical Pressure (Pc)", 30.0, 150.0, 73.75, "bar", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("density_fluctuation_amplitude", "Phase Density Fluctuations", 0.0, 1.0, 0.7, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("output_noise_gain", "Acoustic Noise Output", 0.0, 1.0, 0.6, "%", (0, 230, 118)))
        ),
        "SonoluminescenceSonifierNode" => Box::new(
            GenericDspNodeUi::new("SonoluminescenceSonifierNode", "Ultrasonic Acoustic Cavitation Bubble Sonifier", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_log("ultrasound_drive_freq_khz", "Ultrasound Driver Frequency", 20.0, 100.0, 26.5, "kHz", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("cavitation_acoustic_pressure_atm", "Acoustic Drive Pressure", 0.5, 5.0, 1.4, "atm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("bubble_flash_intensity", "Picosecond Light Flash Energy", 0.0, 1.0, 0.75, "%", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("sparkle_audio_mix", "Cavitation Sparkle Level", 0.0, 1.0, 0.5, "%", (0, 230, 118)))
        ),
        "GravitationalWaveChirpNode" => Box::new(
            GenericDspNodeUi::new("GravitationalWaveChirpNode", "Binary Black Hole Inspiral Gravitational Wave Chirp", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("component_mass_m1_solar", "Black Hole Primary Mass (M1)", 5.0, 100.0, 36.0, "Msun", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("component_mass_m2_solar", "Black Hole Secondary Mass (M2)", 5.0, 100.0, 29.0, "Msun", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("coalescence_time_s", "Inspiral Coalescence Time", 0.1, 10.0, 1.5, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("strain_amplitude_h", "Gravitational Wave Strain H", 0.0, 1.0, 0.85, "%", (0, 230, 118)))
        ),
        "CasimirVacuumNoiseNode" => Box::new(
            GenericDspNodeUi::new("CasimirVacuumNoiseNode", "Quantum Vacuum Zero-Point Energy Fluctuation Noise", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("plate_separation_distance_nm", "Conducting Plate Distance", 1.0, 100.0, 15.0, "nm", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("planck_energy_scale", "Planck Energy Fluctuation Scale", 0.1, 5.0, 1.0, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("vacuum_polarization_factor", "Vacuum Polarization Bias", 0.0, 1.0, 0.45, "%", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("spectral_color_slope", "Quantum Noise Color Slope", -3.0, 3.0, 1.0, "dB/oct", (0, 230, 118)))
        ),
        "RelativisticDopplerShiftNode" => Box::new(
            GenericDspNodeUi::new("RelativisticDopplerShiftNode", "Lorentz Relativistic Velocity Doppler Time Dilation", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("velocity_fraction_c", "Relativistic Velocity (v/c)", 0.01, 0.99, 0.5, "c", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("lorentz_gamma_factor", "Lorentz Factor Gamma", 1.0, 10.0, 1.15, "gamma", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("source_trajectory_angle_deg", "Observer Angle Theta", 0.0, 180.0, 45.0, "deg", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("relativistic_aberration", "Relativistic Headlight Beaming", true, (0, 230, 118)))
        ),
        "StochasticQuantumDecoherenceNoise" => Box::new(
            GenericDspNodeUi::new("StochasticQuantumDecoherenceNoise", "Quantum Decoherence Lindblad Superoperator Noise", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("lindblad_dissipator_rate_gamma", "Lindblad Decoherence Rate (Gamma)", 0.01, 10.0, 1.2, "gamma", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("environmental_bath_temp_k", "Thermal Bath Temperature", 0.01, 300.0, 4.2, "K", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("pure_dephasing_rate", "Pure Dephasing Noise Rate", 0.0, 5.0, 0.65, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("quantum_noise_mix", "Decoherence Noise Audio Blend", 0.0, 1.0, 0.4, "%", (0, 230, 118)))
        ),
        "QuantumTeleportationAudioBufferBus" => Box::new(
            GenericDspNodeUi::new("QuantumTeleportationAudioBufferBus", "Zero-Latency Entangled State Audio Bus Interlink", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("epr_pair_fidelity", "EPR Entanglement Fidelity", 0.5, 1.0, 0.98, "%", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("bell_measurement_feedforward_gain", "Feedforward Recovery Gain", 0.0, 2.0, 1.0, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_int("teleportation_channel_id", "Teleportation Bus Channel ID", 0, 15, 0, "ch", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_bool("state_entanglement_bus", "Quantum Entanglement Linked", true, (0, 230, 118)))
        ),
        "QuantumPhaseEstimationPitchTracker" => Box::new(
            GenericDspNodeUi::new("QuantumPhaseEstimationPitchTracker", "Quantum Phase Estimation Sub-Cent Pitch Tracker", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_int("evaluation_qubits_count", "Phase Estimation Qubits", 4, 16, 10, "qubits", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("unitary_evolution_time_step", "Unitary Time Step Delta", 0.01, 1.0, 0.1, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("frequency_resolution_cents", "Sub-Cent Frequency Accuracy", 0.01, 5.0, 0.1, "cents", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("phase_lock_threshold", "Eigenphase Probability Lock", 0.5, 0.99, 0.9, "%", (0, 230, 118)))
        ),
        "QuantumDotTransducerNode" => Box::new(
            GenericDspNodeUi::new("QuantumDotTransducerNode", "Nanoscale Quantum Dot Optical-to-Audio Transducer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("optical_wavelength_nm", "Optical Wavelength", 200.0, 1100.0, 532.0, "nm", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("quantum_yield_efficiency", "Quantum Yield Efficiency", 0.1, 1.0, 0.9, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("fluorescence_lifetime_ns", "Carrier Lifetime Decay", 0.1, 50.0, 8.0, "ns", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("photocurrent_audio_gain", "Optoelectronic Audio Gain", 0.0, 2.0, 1.0, "x", (0, 230, 118)))
        ),
        "AcousticLevitationTrapNode" => Box::new(
            GenericDspNodeUi::new("AcousticLevitationTrapNode", "Gor'kov Ultrasound Acoustic Radiation Pressure Trap", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_log("ultrasound_carrier_freq_khz", "Ultrasound Carrier Frequency", 20.0, 100.0, 40.0, "kHz", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_int("standing_wave_trap_nodes", "Standing Wave Trapping Nodes", 1, 16, 4, "nodes", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("levitated_particle_mass_mg", "Particle Mass Scale", 0.1, 50.0, 2.0, "mg", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("radiation_pressure_gain", "Radiation Potential Force", 0.1, 10.0, 2.5, "x", (0, 230, 118)))
        ),
        "MathAdd" => Box::new(
            GenericDspNodeUi::new("MathAdd", "Signal Arithmetic Sum & Offset Scale", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("offset", "DC Offset Constant", -10.0, 10.0, 0.0, "", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("scale", "Scale Multiplier", 0.0, 5.0, 1.0, "x", (0, 229, 255)))
        ),
        "MathMult" => Box::new(
            GenericDspNodeUi::new("MathMult", "Signal Arithmetic Product & Modulation Scale", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("factor", "Multiplication Factor", -5.0, 5.0, 1.0, "x", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("bias", "Post-Multiplier Bias", -1.0, 1.0, 0.0, "", (0, 229, 255)))
        ),
        "VCA" => Box::new(
            GenericDspNodeUi::new("VCA", "Voltage-Controlled Amplifier Gain Block", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("gain", "Base VCA Gain", 0.0, 2.0, 1.0, "x", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("cv_amount", "CV Modulation Depth", 0.0, 1.0, 1.0, "%", (0, 229, 255)))
        ),
        "WsolaTimeStretcher" => Box::new(
            GenericDspNodeUi::new("WsolaTimeStretcher", "WSOLA Pitch-Preserving Time Stretch Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("stretch_ratio", "Time Stretch Ratio", 0.25, 4.0, 1.0, "x", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_linear("window_ms", "Synthesis Window Size", 10.0, 100.0, 40.0, "ms", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("seek_window_ms", "Cross-Correlation Seek Window", 5.0, 50.0, 15.0, "ms", (255, 171, 0)))
        ),
        "StemSeparator" => Box::new(
            GenericDspNodeUi::new("StemSeparator", "Neural 4-Stem Audio Source Separation Matrix", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("vocals_gain", "Vocals Stem Gain", 0.0, 2.0, 1.0, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("drums_gain", "Drums Stem Gain", 0.0, 2.0, 1.0, "x", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("bass_gain", "Bass Stem Gain", 0.0, 2.0, 1.0, "x", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("other_gain", "Instruments Stem Gain", 0.0, 2.0, 1.0, "x", (0, 230, 118)))
        ),
        "ElasticWarpEngine" => Box::new(
            GenericDspNodeUi::new("ElasticWarpEngine", "Real-time Elastic Audio Warp & Transient Pinning", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("time_ratio", "Elastic Stretch Ratio", 0.2, 5.0, 1.0, "x", (180, 195, 215)))
                .with_param(DspParamDescriptor::new_bool("transient_preserve", "Lock Beat Transients", true, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("grain_overlap", "Grain Overlap Factor", 0.1, 0.9, 0.5, "%", (0, 230, 118)))
        ),
        "Oversampler" => Box::new(
            GenericDspNodeUi::new("Oversampler", "Polyphase Anti-Aliasing Oversampling Filter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("factor", "Oversampling Factor", vec!["2x Oversampling".into(), "4x Oversampling".into(), "8x Oversampling".into(), "16x Oversampling".into()], 1, (180, 195, 215)))
                .with_param(DspParamDescriptor::new_bool("linear_phase", "Linear Phase Reconstruction", true, (0, 229, 255)))
        ),
        "PassthroughNode" => Box::new(
            GenericDspNodeUi::new("PassthroughNode", "Zero-Latency Transparent Buffer Relay", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("enabled", "Relay Active", true, (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("trim_db", "Relay Output Trim", -12.0, 12.0, 0.0, "dB", (180, 195, 215)))
        ),
        "LiveSessionRecorder" => Box::new(
            GenericDspNodeUi::new("LiveSessionRecorder", "Direct-to-Disk Master Live Session WAV Recorder", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("is_recording", "Record Armed", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("channels", "Channel Format", vec!["Stereo (2ch)".into(), "5.1 Surround".into(), "7.1.4 Atmos".into(), "Direct Stems".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gain_trim_db", "Master Record Trim", -24.0, 12.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("buffer_fill_pct", "Disk Cache Headroom", 0.0, 100.0, 15.0, "%", (16, 185, 129)))
        ),
        "MultiTrackAudioRouter" => Box::new(
            GenericDspNodeUi::new("MultiTrackAudioRouter", "Multi-Track Audio Stem Matrix & Bus Dispatcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("stem_count", "Active Stems", 1.0, 32.0, 8.0, "stems", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("bus_destination", "Primary Bus Target", vec!["Master Out".into(), "Stems Submix".into(), "Headphone Cue".into(), "Sidechain Send".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stem_trim_db", "Stem Level Trim", -36.0, 12.0, 0.0, "dB", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_bool("solo_bus", "Solo Stem Bus", false, (239, 68, 68)))
        ),
        "AdaptiveBufferScaler" => Box::new(
            GenericDspNodeUi::new("AdaptiveBufferScaler", "Dynamic Buffer Size Auto-Scaling & Latency Controller", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_latency_ms", "Target Roundtrip Latency", 1.0, 50.0, 5.8, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("min_frames", "Min Buffer Frames", 32.0, 512.0, 64.0, "frames", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_frames", "Max Buffer Frames", 128.0, 4096.0, 1024.0, "frames", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("safety_headroom_pct", "XRun Safety Headroom", 5.0, 50.0, 20.0, "%", (16, 185, 129)))
        ),
        "VisualizerIntegrationEngine" => Box::new(
            GenericDspNodeUi::new("VisualizerIntegrationEngine", "Real-Time Audio Visualizer Analysis & Telemetry Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("target_fps", "Telemetry Target FPS", 30.0, 144.0, 60.0, "FPS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("fft_resolution", "FFT Analysis Size", vec!["256 points".into(), "512 points".into(), "1024 points".into(), "2048 points".into(), "4096 points".into()], 2, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("decay_slew_db_s", "Meter Ballistic Slew", 0.5, 20.0, 3.5, "dB/s", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("spectral_tilt_db_oct", "Analyzer Spectral Tilt", 0.0, 6.0, 4.5, "dB/oct", (16, 185, 129)))
        ),
        "ClapHostEngine" => Box::new(
            GenericDspNodeUi::new("ClapHostEngine", "Sandboxed CLAP External Plugin Host Container", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("mpe_support", "MPE Polyphonic Modulation", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("sample_accurate", "Sample-Accurate Automation", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("voice_capacity", "Host Voice Capacity", 1.0, 64.0, 16.0, "voices", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("dry_wet_mix", "Plugin Wet/Dry Balance", 0.0, 1.0, 1.0, "%", (16, 185, 129)))
        ),
        "WasmDspRuntime" => Box::new(
            GenericDspNodeUi::new("WasmDspRuntime", "WebAssembly (WASM) Sandboxed Real-Time DSP Runtime", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("memory_limit_mb", "Linear Memory Cap", 4.0, 128.0, 16.0, "MB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("instruction_budget", "Execution Budget", 1000.0, 100000.0, 20000.0, "ops", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("subsample_div", "Clock Subsampling", vec!["1x (Full Rate)".into(), "2x Subsample".into(), "4x Subsample".into()], 0, (236, 72, 153)))
                .with_param(DspParamDescriptor::new_bool("jit_opt", "Cranelift JIT Acceleration", true, (16, 185, 129)))
        ),
        "AudioAlignmentTool" => Box::new(
            GenericDspNodeUi::new("AudioAlignmentTool", "Automatic Phase & Transient Micro-Delay Alignment", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_search_lag_ms", "Max Search Lag Window", 1.0, 50.0, 10.0, "ms", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("cross_corr_threshold", "Correlation Match Threshold", 0.10, 1.0, 0.50, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("auto_polarity_invert", "Auto 180 Polarity Invert", vec!["Disabled".into(), "Enabled".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phase_align_amount", "Phase Alignment Blend", 0.0, 1.0, 1.0, "%", (16, 185, 129)))
        ),
        "TruePeakDetector" => Box::new(
            GenericDspNodeUi::new("TruePeakDetector", "ITU-R BS.1770 4x Oversampled True-Peak Detector", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("oversample_factor", "Oversampling Factor", vec!["4x (Standard ITU)".into(), "8x (Mastering Grade)".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("peak_hold_time_ms", "Peak Meter Hold Time", 50.0, 3000.0, 1000.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dbtp_ceiling", "Max True-Peak Threshold", -3.0, 1.0, -1.0, "dBTP", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("intersample_clip_alarm", "Inter-Sample Clip Alarm", vec!["Disabled".into(), "Enabled".into()], 1, (16, 185, 129)))
        ),
        "EurorackCvGateInterface" => Box::new(
            GenericDspNodeUi::new("EurorackCvGateInterface", "Eurorack 4-Channel 1V/Oct CV & Gate Hardware Interface", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("cv_scale_v_oct", "Pitch Standard", 0.5, 2.0, 1.0, "V/Oct", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gate_voltage", "Gate Pulse Level", 3.3, 12.0, 5.0, "V", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cv_port_offset", "DAC Trimming Offset", -0.5, 0.5, 0.0, "V", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("sample_hold_mode", "CV Sample & Hold", vec!["Direct Track".into(), "Quantized S&H".into(), "Glide Slew".into()], 0, (99, 102, 241)))
        ),
        "PushControllerDriver" => Box::new(
            GenericDspNodeUi::new("PushControllerDriver", "Ableton Push 2/3 Hardware Surface Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("pad_sensitivity", "Pad Velocity Sensitivity", 0.1, 2.0, 1.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("encoder_accel", "Encoder Acceleration", 1.0, 5.0, 2.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mpe_pitch_bend_st", "MPE Pad Pitch Bend Range", 1.0, 48.0, 12.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("display_fps", "Display Frame Rate", vec!["30 FPS".into(), "60 FPS".into()], 1, (16, 185, 129)))
        ),
        "LaunchpadProDriver" => Box::new(
            GenericDspNodeUi::new("LaunchpadProDriver", "Novation Launchpad Pro RGB Grid Controller", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("pad_threshold", "Pad Trigger Threshold", 1.0, 30.0, 8.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("aftertouch_mode", "Pressure Mode", vec!["Channel Aftertouch".into(), "Polyphonic Aftertouch".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("led_brightness", "RGB LED Brightness", 0.1, 1.0, 0.85, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("velocity_curve", "Velocity Curve", vec!["Linear".into(), "Soft".into(), "Hard".into(), "Fixed 127".into()], 0, (99, 102, 241)))
        ),
        "NksIntegrationDriver" => Box::new(
            GenericDspNodeUi::new("NksIntegrationDriver", "Native Instruments NKS Light Guide & Control Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("light_guide_brightness", "Light Guide Brightness", 0.1, 1.0, 0.80, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("active_page", "Parameter Page Index", 0.0, 15.0, 0.0, "pg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("scale_highlight_mode", "Light Guide Scale Mode", vec!["Key Root & Notes".into(), "Root Only".into(), "Chords & Voicing".into(), "Off".into()], 0, (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("automapper_sensitivity", "Auto-Mapper Parameter Depth", 0.0, 1.0, 0.70, "%", (239, 68, 68)))
        ),
        "McuControllerDriver" => Box::new(
            GenericDspNodeUi::new("McuControllerDriver", "Mackie Control Universal (MCU) Motorized Fader Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("fader_motor_speed", "Motorized Fader Slew Rate", 10.0, 200.0, 60.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vpot_sensitivity", "V-Pot Resolution", 0.5, 3.0, 1.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("touch_sense_threshold", "Touch Capacitance Threshold", 0.1, 1.0, 0.40, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("fader_bank_offset", "Track Bank Channel Offset", 0.0, 56.0, 0.0, "ch", (99, 102, 241)))
        ),
        "MidiClockCalibrator" => Box::new(
            GenericDspNodeUi::new("MidiClockCalibrator", "Hardware MIDI Clock Jitter Calibrator & PLL Lock", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("latency_offset_ms", "Manual Latency Offset", -50.0, 50.0, 0.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pll_bandwidth_hz", "PLL Filter Bandwidth", 0.1, 10.0, 1.2, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("jitter_threshold_ms", "Jitter Warning Threshold", 0.5, 10.0, 2.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("clock_source", "Sync Master Reference", vec!["Internal Master".into(), "DIN UART External".into(), "USB MIDI In".into(), "Network OSC".into()], 0, (99, 102, 241)))
        ),
        "CvGateGenerator" => Box::new(
            GenericDspNodeUi::new("CvGateGenerator", "Audio-Rate CV & Gate Pulse Generator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("volts_per_octave", "Volts Per Octave", 0.5, 2.0, 1.0, "V", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gate_high_voltage", "Gate High Pulse Level", 3.0, 10.0, 5.0, "V", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("glide_time_ms", "Portamento Glide Slew", 0.0, 500.0, 15.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dc_offset_trim", "DAC DC Trim Voltage", -1.0, 1.0, 0.0, "V", (99, 102, 241)))
        ),
        "DinSyncGenerator" => Box::new(
            GenericDspNodeUi::new("DinSyncGenerator", "DIN Sync 24 PPQN Clock Pulse Generator", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("bpm", "Sync Tempo BPM", 40.0, 300.0, 120.0, "BPM", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pulse_width_percent", "Pulse Duty Cycle", 10.0, 90.0, 50.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("swing_shuffle", "Sync24 Shuffle Swing", 50.0, 75.0, 50.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("run_mode", "Transport Control Mode", vec!["DAW Linked".into(), "Manual Run".into(), "Gated Burst".into()], 0, (16, 185, 129)))
        ),
        "BleMidiController" => Box::new(
            GenericDspNodeUi::new("BleMidiController", "Bluetooth Low Energy Wireless BLE-MIDI Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("connection_interval_ms", "BLE Connection Interval", 7.5, 30.0, 11.25, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mtu_payload_size", "MTU Packet Payload", 23.0, 256.0, 128.0, "bytes", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("packet_timeout_ms", "Drop Timeout Window", 50.0, 500.0, 150.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("timestamp_compensation", "High-Resolution Timestamps", vec!["Disabled".into(), "Enabled".into()], 1, (99, 102, 241)))
        ),
        "OledDisplayDriver" => Box::new(
            GenericDspNodeUi::new("OledDisplayDriver", "128x64 Monochrome OLED Telemetry Display Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("contrast", "OLED Panel Contrast", 0.0, 1.0, 0.80, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("screen_mode", "Active Telemetry Screen", vec!["Oscilloscope CRT".into(), "Stereo VU Meters".into(), "Patch Info & Presets".into(), "CPU & Temperature".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("refresh_rate_hz", "Display Refresh Rate", 10.0, 60.0, 30.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("inverse_video", "Invert Black/White Pixels", vec!["Normal".into(), "Inverted".into()], 0, (99, 102, 241)))
        ),
        "GpioDriver" => Box::new(
            GenericDspNodeUi::new("GpioDriver", "Raspberry Pi GPIO Button & Rotary Encoder Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("debounce_ms", "Switch Debounce Window", 1.0, 50.0, 15.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hold_threshold_ms", "Long-Press Hold Time", 200.0, 2000.0, 600.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("encoder_quadrature_div", "Encoder Quadrature Division", vec!["Full Step (4 edges)".into(), "Half Step (2 edges)".into(), "Single Edge".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("pull_resistor_mode", "Internal Pin Pull Resistor", vec!["Pull-Up (Active Low)".into(), "Pull-Down (Active High)".into(), "Floating (External)".into()], 0, (99, 102, 241)))
        ),
        "BatteryMonitor" => Box::new(
            GenericDspNodeUi::new("BatteryMonitor", "Embedded Battery Level & Power Telemetry Monitor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("battery_critical_volts", "Critical Voltage Cutoff", 2.8, 3.6, 3.3, "V", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("polling_interval_s", "Telemetry Polling Rate", 1.0, 60.0, 5.0, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("temperature_alert_c", "Cell Thermal Alert Ceiling", 45.0, 80.0, 65.0, "°C", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("low_battery_auto_save", "Auto-Save on Low Battery", vec!["Disabled".into(), "Enabled".into()], 1, (16, 185, 129)))
        ),
        "HapticTransducerNode" => Box::new(
            GenericDspNodeUi::new("HapticTransducerNode", "Sub-Sensory Tactile Haptic Bass Transducer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_log("sub_cutoff_hz", "Haptic Sub Cutoff", 20.0, 120.0, 65.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("saturation_drive", "Transducer Saturation Drive", 0.5, 4.0, 1.5, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("impact_boost", "Transient Attack Punch", 0.0, 12.0, 3.5, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transducer_gain", "Transducer Output Gain", 0.0, 2.0, 1.0, "%", (99, 102, 241)))
        ),
        "QuantumTeleportationBufferBus" => Box::new(
            GenericDspNodeUi::new("QuantumTeleportationBufferBus", "Zero-Latency Quantum Teleportation Audio Buffer Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_depth_samples", "Buffer Pipeline Depth", 32.0, 1024.0, 128.0, "smp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("channel_isolation_db", "Channel Quantum Isolation", 60.0, 120.0, 96.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jitter_compensation", "Jitter Compensation Window", 0.0, 10.0, 1.5, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("lock_free_atomic", "Lock-Free Atomic Mode", vec!["Atomic Ring Buffer".into(), "Direct Memory Mutex".into()], 0, (99, 102, 241)))
        ),
        "QuantumErrorCorrectionCodec" => Box::new(
            GenericDspNodeUi::new("QuantumErrorCorrectionCodec", "Automated Quantum Error Correction Codec", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("code_distance", "Shor Code Distance", 3.0, 9.0, 3.0, "d", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("syndrome_rate_hz", "Syndrome Measurement Rate", 100.0, 48000.0, 12000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("phase_flip_recovery", "Phase-Flip Correction Gain", 0.0, 1.0, 0.95, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("stabilizer_telemetry", "Stabilizer Error Stream", vec!["Silent Recovery".into(), "Verbose Telemetry".into()], 1, (99, 102, 241)))
        ),
        "StemMetadataParser" => Box::new(
            GenericDspNodeUi::new("StemMetadataParser", "Broadcast WAV & iXML Multi-Track Stem Metadata Exporter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("normalize_stems_db", "Stem Normalization Ceiling", -12.0, 0.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("ixml_chunk_embed", "Embed iXML Metadata", true, (16, 185, 129)))
                .with_param(DspParamDescriptor::new_bool("tempo_metadata_embed", "Embed Tempo Map & Timecode", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("cue_export_split", "Export Headphone Cue Bus", false, (245, 158, 11)))
        ),
        "HardwareControlEditorState" => Box::new(
            GenericDspNodeUi::new("HardwareControlEditorState", "Hardware Control Surface Mapping & Bi-Directional Motorized Fader Editor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("fader_bank_offset", "Fader Bank Offset", 0.0, 64.0, 0.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rotary_acceleration", "Rotary Acceleration", 0.5, 5.0, 1.5, "x", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rgb_brightness", "RGB Pad Brightness", 0.1, 1.0, 0.80, "%", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_bool("sysex_handshake", "Bi-Directional Sysex Feedback", true, (239, 68, 68)))
        ),
        "IsolatedPluginScanner" => Box::new(
            GenericDspNodeUi::new("IsolatedPluginScanner", "Crash-Isolated VST3 & CLAP Out-of-Process Plugin Sandbox & Scanner", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("scan_timeout_s", "Plugin Probe Timeout", 1.0, 60.0, 10.0, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("buffer_capacity_samples", "IPC Ring Buffer Size", 32.0, 4096.0, 256.0, "smp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("crash_quarantine", "Auto-Quarantine Unstable DLLs", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("isolate_threading", "Separate Thread Affinity", true, (16, 185, 129)))
        ),
        "NativeAudioDriverTuner" => Box::new(
            GenericDspNodeUi::new("NativeAudioDriverTuner", "Low-Latency Native Audio Driver Backend Configuration & Performance Tuner", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_size_samples", "Requested Buffer Size", 32.0, 2048.0, 128.0, "smp", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("exclusive_mode_lock", "Exclusive Hardware Access", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("mmcss_priority", "MMCSS Real-Time Priority", true, (16, 185, 129)))
                .with_param(DspParamDescriptor::new_bool("glitch_recovery", "Seamless Driver Reset", true, (239, 68, 68)))
        ),
        "HardwareWatchdogService" => Box::new(
            GenericDspNodeUi::new("HardwareWatchdogService", "Real-Time Audio Buffer Xrun Detector & Fail-Safe Auto-Recovery Supervisor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("watchdog_timeout_ms", "Heartbeat Timeout", 10.0, 500.0, 100.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("consecutive_xrun_limit", "Xrun Trip Threshold", 1.0, 20.0, 5.0, "xruns", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("auto_recovery_retry", "Auto-Restart Audio Stream", true, (16, 185, 129)))
                .with_param(DspParamDescriptor::new_bool("anti_thump_mute", "Anti-Thump Hard Mute", true, (239, 68, 68)))
        ),
        "ThermalThrottlingListener" => Box::new(
            GenericDspNodeUi::new("ThermalThrottlingListener", "Embedded Hardware CPU Temperature & Dynamic Thermal Throttling Daemon", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("critical_temp_c", "Critical Temperature", 60.0, 105.0, 85.0, "°C", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("poll_frequency_hz", "Thermal Polling Rate", 0.5, 10.0, 2.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("fan_pwm_override", "Active Cooling Duty Cycle", 0.0, 1.0, 0.70, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("shed_polyphony", "Dynamic Voice Shedding", true, (16, 185, 129)))
        ),
        "BypassRelayTrigger" => Box::new(
            GenericDspNodeUi::new("BypassRelayTrigger", "Hardware True-Bypass Mechanical GPIO Relay Driver & Anti-Thump Controller", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("gpio_pin", "Hardware GPIO Pin", 0.0, 31.0, 4.0, "pin", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("debounce_settle_ms", "Mechanical Settle Time", 1.0, 50.0, 15.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("hardware_bypass_engaged", "True Mechanical Bypass", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("invert_relay_logic", "Invert Relay Polarity", false, (16, 185, 129)))
        ),
        "RotaryEncoderDebouncer" => Box::new(
            GenericDspNodeUi::new("RotaryEncoderDebouncer", "Hardware Rotary Quadrature Optical/Mechanical Debouncer & Acceleration", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("sample_rate_hz", "Debounce Sample Rate", 100.0, 10000.0, 1000.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chatter_thresh_ms", "Contact Chatter Filter", 0.5, 15.0, 3.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("detents_per_rev", "Detents Per Revolution", 12.0, 48.0, 24.0, "ppr", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("dynamic_acceleration", "Dynamic Knob Acceleration", true, (16, 185, 129)))
        ),
        "MultiTenantRenderQueue" => Box::new(
            GenericDspNodeUi::new("MultiTenantRenderQueue", "Multi-Tenant Asynchronous Audio Render Job Scheduler & Resource Guard", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("worker_threads", "Worker Thread Pool", 1.0, 64.0, 8.0, "thrd", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("job_priority_weight", "Live Audio Priority Weight", 0.1, 10.0, 1.0, "wt", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("memory_quota_mb", "Memory Quota Per Job", 64.0, 4096.0, 512.0, "MB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("pause_on_heavy_load", "Yield During High Playback Load", true, (16, 185, 129)))
        ),
        "BellowsBus" => Box::new(
            GenericDspNodeUi::new("BellowsBus", "Lock-Free Atomic Bellows State & Pressure Dispatch Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_log("bus_pressure_pa", "Atomic Airway Pressure", 20.0, 4000.0, 950.0, "Pa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bus_airflow_lps", "Throughput Airflow Rate", 0.0, 5.0, 1.2, "L/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bellows_direction", "Direction (-1=Push, +1=Pull)", -1.0, 1.0, 1.0, "dir", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("bus_active_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "ArticulationBus" => Box::new(
            GenericDspNodeUi::new("ArticulationBus", "Lock-Free Atomic Bowing Articulation Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("technique_index", "Bowing Technique Mode", 0.0, 9.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("bow_velocity_mps", "Bow Velocity", 0.01, 2.5, 0.35, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("bow_force_n", "Normal Bow Force", 0.05, 8.0, 1.2, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bridge_proximity_beta", "Bridge Distance Beta", 0.02, 0.40, 0.12, "beta", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "BreathBus" => Box::new(
            GenericDspNodeUi::new("BreathBus", "Lock-Free Atomic Woodwind Breath Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_log("blowing_pressure_pa", "Airway Blowing Pressure", 10.0, 8000.0, 1200.0, "Pa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jet_distance_mm", "Lip-to-Labium Jet Distance", 1.0, 20.0, 5.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("embouchure_angle_deg", "Embouchure Angle Offset", -45.0, 45.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tonehole_bitmask", "Tonehole Bitmask (0-63)", 0.0, 63.0, 0.0, "mask", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "CadenceBus" => Box::new(
            GenericDspNodeUi::new("CadenceBus", "Lock-Free Harmonic Progression & Cadence Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("harmonic_tension", "Harmonic Tension Score", 0.0, 1.0, 0.25, "tension", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resolution_urgency", "Cadence Resolution Urgency", 0.0, 1.0, 0.10, "urgency", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("voice_leading_cost", "Voice-Leading Distance Cost", 0.0, 10.0, 1.5, "cost", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("predicted_cadence_mode", "Target Cadence Mode", 0.0, 4.0, 0.0, "mode", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_progression_active", "Autonomous Progression", false, (16, 185, 129)))
        ),
        "ClavinetBus" => Box::new(
            GenericDspNodeUi::new("ClavinetBus", "Lock-Free Atomic Clavinet Tangent Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("key_tangent_velocity", "Key Tangent Velocity", 0.0, 1.0, 0.70, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("anvil_gap_microns", "Tangent-to-Anvil Gap", 10.0, 500.0, 85.0, "um", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pickup_coil_balance", "Pickup Coil Balance", -1.0, 1.0, 0.0, "pan", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("yarn_damping_force", "Yarn String Damping", 0.0, 1.0, 0.35, "damp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "EpBus" => Box::new(
            GenericDspNodeUi::new("EpBus", "Lock-Free Electric Piano Tine Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("tine_excitation_force", "Tine Strike Velocity", 0.0, 1.0, 0.65, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pickup_gap_mm", "Magnetic Pickup Gap", 0.2, 8.0, 1.8, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonebar_coupling_db", "Tonebar Coupling", -36.0, 0.0, -12.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bark_saturation", "Asymmetric Tine Saturation", 0.0, 1.0, 0.40, "sat", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "FormantBus" => Box::new(
            GenericDspNodeUi::new("FormantBus", "Lock-Free Vocal Tract Resonator Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_log("formant_f1_hz", "Formant F1 Frequency", 150.0, 1200.0, 500.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("formant_f2_hz", "Formant F2 Frequency", 500.0, 3500.0, 1500.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("formant_f3_hz", "Formant F3 Frequency", 1500.0, 4500.0, 2500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("nasal_coupling_ratio", "Nasal Cavity Coupling", 0.0, 1.0, 0.05, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("vocal_tract_sync", "Real-Time Resonator Sync", true, (16, 185, 129)))
        ),
        "GlassBus" => Box::new(
            GenericDspNodeUi::new("GlassBus", "Lock-Free Glass Armonica Friction Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("rim_angular_vel_rads", "Bowl Angular Velocity", 0.5, 30.0, 8.5, "rad/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("finger_moisture_ratio", "Finger Moisture", 0.01, 1.0, 0.75, "moist", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("normal_contact_force_n", "Rim Contact Force", 0.02, 5.0, 0.8, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("water_level_detune_cents", "Water Pitch Detune", -200.0, 0.0, -25.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "GrandPianoBus" => Box::new(
            GenericDspNodeUi::new("GrandPianoBus", "Lock-Free Concert Grand Escapement Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Key Strike Velocity", 0.0, 1.0, 0.70, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("damper_pedal_pos", "Sustain Damper Lift", 0.0, 1.0, 0.0, "pedal", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("una_corda_shift", "Una Corda Shift", 0.0, 1.0, 0.0, "shift", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("duplex_resonance_db", "Duplex Scale Resonance", -48.0, 0.0, -18.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("soundboard_bridge_sync", "Bridge Waveguide Sync", true, (16, 185, 129)))
        ),
        "HurdyGurdyBus" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyBus", "Lock-Free Hurdy Gurdy Rosin Wheel Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("crank_wheel_rpm", "Crank Wheel RPM", 0.0, 300.0, 75.0, "RPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chien_pressure_gf", "Chien Bridge Pressure", 0.0, 200.0, 45.0, "gf", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("drone_tangent_mute", "Drone Tangent Mask", 0.0, 7.0, 0.0, "mask", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rosin_dust_buildup", "Wheel Rosin Grittiness", 0.0, 1.0, 0.50, "rosin", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "KotoBus" => Box::new(
            GenericDspNodeUi::new("KotoBus", "Lock-Free Koto Ji Bridge & String Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("ji_bridge_position_cm", "Ji Bridge Position", 10.0, 150.0, 65.0, "cm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("oshite_bend_cents", "Oshite Lateral Bend", 0.0, 400.0, 0.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tsume_pick_hardness", "Tsume Pick Hardness", 0.1, 1.0, 0.85, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("paulownia_resonance_db", "Paulownia Body Coupling", -36.0, 0.0, -9.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "MalletBus" => Box::new(
            GenericDspNodeUi::new("MalletBus", "Lock-Free Tuned Mallet Dynamics Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("mallet_velocity", "Mallet Impact Velocity", 0.0, 1.0, 0.75, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("core_hardness_shore", "Mallet Shore Hardness", 20.0, 90.0, 55.0, "shore", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("strike_point_ratio", "Nodal Strike Ratio", 0.05, 0.50, 0.22, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_log("tube_resonator_tune_hz", "Resonator Tube Tuning", 50.0, 4000.0, 440.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "PipeOrganBus" => Box::new(
            GenericDspNodeUi::new("PipeOrganBus", "Lock-Free Pipe Organ Windchest Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_log("windchest_pressure_mmws", "Windchest Pressure", 40.0, 250.0, 90.0, "mmWS", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pallet_opening_ratio", "Tracker Pallet Opening", 0.0, 1.0, 1.0, "open", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("valve_chuff_decay_ms", "Chuff Inrush Transient", 5.0, 120.0, 25.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tremulant_mod_freq_hz", "Tremulant Valve Frequency", 1.0, 8.0, 3.5, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("windchest_air_sync", "Windchest Airway Sync", true, (16, 185, 129)))
        ),
        "PlectrumBus" => Box::new(
            GenericDspNodeUi::new("PlectrumBus", "Lock-Free Plucked String Plectrum Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("attack_velocity", "Plectrum Attack Velocity", 0.0, 1.0, 0.70, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pick_angle_deg", "Plectrum Attack Angle", -60.0, 60.0, 15.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("snap_release_force_n", "String Release Snap Force", 0.1, 20.0, 3.5, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strike_point_beta", "Pluck Position Beta", 0.05, 0.50, 0.18, "beta", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "RotaryBus" => Box::new(
            GenericDspNodeUi::new("RotaryBus", "Lock-Free Rotary Speaker Kinematics Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("horn_rotor_speed_mode", "Rotor Speed Mode", 0.0, 2.0, 1.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("horn_target_rpm", "Treble Horn Speed", 10.0, 500.0, 380.0, "RPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("bass_target_rpm", "Bass Rotor Speed", 10.0, 450.0, 340.0, "RPM", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("doppler_dispersion_depth", "Doppler Modulation Depth", 0.0, 1.0, 0.80, "depth", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("inertial_physics_sync", "Dual Rotor Inertia Sync", true, (16, 185, 129)))
        ),
        "ShakuhachiBus" => Box::new(
            GenericDspNodeUi::new("ShakuhachiBus", "Lock-Free Bamboo Flute Embouchure Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("meri_kari_chin_tilt_cents", "Meri/Kari Chin Tilt", -300.0, 100.0, 0.0, "cents", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("blowing_jet_velocity_mps", "Breath Air Jet Velocity", 2.0, 60.0, 18.0, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("muraiki_burst_depth", "Muraiki Breath Burst", 0.0, 1.0, 0.20, "burst", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("madake_bamboo_bore_taper", "Madake Root Bore Taper", 0.5, 2.0, 1.15, "taper", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "SitarBus" => Box::new(
            GenericDspNodeUi::new("SitarBus", "Lock-Free Sitar Meend & Jawari Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("meend_pull_semitones", "Meend Lateral Pull", 0.0, 7.0, 0.0, "st", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mizrab_strike_velocity", "Mizrab Stroke Velocity", 0.0, 1.0, 0.75, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("jawari_bridge_curvature", "Jawari Bridge Curvature", 0.1, 1.0, 0.88, "buzz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chikari_high_drone_gain", "Chikari High Drone Gain", -36.0, 6.0, 0.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "SpringBus" => Box::new(
            GenericDspNodeUi::new("SpringBus", "Lock-Free Spring Reverb Transducer Bus", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("transducer_input_drive", "Drive Coil Level", 0.0, 1.0, 0.60, "drv", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("spring_damping_factor", "Helical Spring Damping", 0.1, 10.0, 1.2, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tank_chassis_kick_impulse", "Chassis Kick Impulse", 0.0, 1.0, 0.0, "thump", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chirp_dispersion_ratio", "Chirp Dispersion Ratio", 0.0, 1.0, 0.85, "chirp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("atomic_bus_sync", "Atomic State Broadcast", true, (16, 185, 129)))
        ),
        "BootToSynthEngine" => Box::new(
            GenericDspNodeUi::new("BootToSynthEngine", "Hardware Appliance Instant Boot-to-Synth Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("boot_profile_mode", "Boot Profile Mode", 0.0, 2.0, 0.0, "profile", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("startup_gain_db", "Startup Gain Ceiling", -60.0, 0.0, 0.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("fast_boot_bypass_ms", "Fast-Boot Bypass Period", 50.0, 2000.0, 250.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("kiosk_mode_locked", "Embedded Kiosk Lock", true, (16, 185, 129)))
        ),
        "MidiUsbGadgetMode" => Box::new(
            GenericDspNodeUi::new("MidiUsbGadgetMode", "USB Composite Class-Compliant Audio/MIDI Gadget", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("usb_buffer_size", "USB Gadget DMA Buffer", 32.0, 512.0, 128.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("midi_port_count", "Virtual MIDI Cables", 1.0, 8.0, 2.0, "ports", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("high_speed_usb2", "USB 2.0 High-Speed 480Mbps", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("gadget_link_active", "Gadget Endpoint Active", true, (16, 185, 129)))
        ),
        "MultiBusEventRouter" => Box::new(
            GenericDspNodeUi::new("MultiBusEventRouter", "Multi-Bus Sidechain & Auxiliary Event Router", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("source_bus_index", "Source Bus Channel", 0.0, 15.0, 0.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_bus_index", "Target Bus Channel", 0.0, 15.0, 1.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("send_gain_db", "Aux Send Gain Trim", -60.0, 12.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ducking_threshold_db", "Sidechain Ducking Threshold", -60.0, 0.0, -24.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("sidechain_active", "Sidechain Cross-Coupling", true, (16, 185, 129)))
        ),
        "Vst3WindowEmbedder" => Box::new(
            GenericDspNodeUi::new("Vst3WindowEmbedder", "VST3 Native GUI Window Embedding Bridge", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("embed_scale_factor", "HiDPI Display Scale", 0.5, 3.0, 1.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_fps", "Target GUI Frame Rate", 15.0, 120.0, 60.0, "fps", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("window_width", "Container Width", 320.0, 3840.0, 1024.0, "px", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("window_height", "Container Height", 240.0, 2160.0, 768.0, "px", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("gpu_compositing", "Direct GPU Compositing", true, (16, 185, 129)))
        ),
        "ParameterAutomapper" => Box::new(
            GenericDspNodeUi::new("ParameterAutomapper", "Heuristic Plugin Parameter Auto-Mapper", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("mapping_confidence", "Match Confidence Threshold", 0.1, 1.0, 0.85, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("macro_slot_count", "Hardware Macro Slots", 4.0, 16.0, 8.0, "slots", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("auto_learn_sensitivity", "Auto-Learn Sensitivity", 0.01, 1.0, 0.5, "sens", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("prefer_frequency_knobs", "Prioritize Frequency Knobs", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("bidirectional_sync", "Motor Fader Sync", true, (16, 185, 129)))
        ),
        "TruePeakMeter" => Box::new(
            GenericDspNodeUi::new("TruePeakMeter", "ITU-R BS.1770 4x Oversampled True Peak Meter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("peak_ceiling_dbfs", "True Peak Ceiling", -12.0, 0.0, -0.1, "dBTP", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("hold_time_ms", "Peak Hold Decay Time", 100.0, 10000.0, 2000.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("oversample_factor", "Oversampling Factor", 1.0, 8.0, 4.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("clipping_alarm_count", "Consecutive Clip Alarm", 1.0, 10.0, 3.0, "samples", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("dbtp_display_mode", "True dBTP Mode", true, (16, 185, 129)))
        ),
        "MpeRouter" => Box::new(
            GenericDspNodeUi::new("MpeRouter", "Lock-Free MPE Voice Allocation & Expression Router", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("mpe_zone_mode", "MPE Zone Layout", 0.0, 2.0, 0.0, "zone", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pitch_bend_range_st", "Per-Note Bend Range", 1.0, 96.0, 48.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pressure_curve_gamma", "Aftertouch Response Gamma", 0.2, 3.0, 1.0, "gamma", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("timbre_cc_number", "Slide CC Assignment", 1.0, 127.0, 74.0, "CC", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("voice_stealing_policy", "Voice Stealing Policy", 0.0, 2.0, 1.0, "policy", (16, 185, 129)))
        ),
        "MidiUartSerialDriver" => Box::new(
            GenericDspNodeUi::new("MidiUartSerialDriver", "Hardware Serial DIN-5 MIDI UART Interface Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("baud_rate_bps", "UART Baud Rate", 9600.0, 115200.0, 31250.0, "baud", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("dma_fifo_depth", "DMA FIFO Depth", 16.0, 512.0, 128.0, "bytes", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("running_status_opt", "MIDI Running Status", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("hardware_flow_control", "RTS/CTS Flow Control", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("tx_rx_loopback_test", "Self-Diagnostic Loopback", false, (16, 185, 129)))
        ),
        "EepromPresetStore" => Box::new(
            GenericDspNodeUi::new("EepromPresetStore", "Hardware Appliance EEPROM Preset Storage Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("active_bank_index", "EEPROM Bank Index", 0.0, 15.0, 0.0, "bank", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("active_preset_slot", "Preset Slot Index", 0.0, 127.0, 0.0, "slot", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wear_level_cycles", "Wear Level Count", 0.0, 100000.0, 1240.0, "cycles", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("write_protect_locked", "Hardware Write Protect", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("crc32_checksum_verify", "CRC32 Integrity Check", true, (16, 185, 129)))
        ),
        "WebConfigDashboard" => Box::new(
            GenericDspNodeUi::new("WebConfigDashboard", "Embedded Web Server Remote Configuration Dashboard", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("http_server_port", "HTTP Server Port", 1024.0, 65535.0, 8080.0, "port", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("websocket_telemetry_rate_hz", "Telemetry Stream Rate", 1.0, 60.0, 30.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("max_ws_clients", "Max Connected Clients", 1.0, 16.0, 4.0, "clients", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("authentication_required", "Token Authentication", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("ssl_tls_encryption", "TLS/HTTPS Encryption", true, (16, 185, 129)))
        ),
        "WasapiDriver" => Box::new(
            GenericDspNodeUi::new("WasapiDriver", "Windows WASAPI Exclusive Mode High-Precision Audio Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_frame_size", "Hardware Buffer Size", 32.0, 1024.0, 128.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Master Clock Rate", 44.1, 192.0, 48.0, "kHz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("event_driven_mode", "MMCSS Event Driven", true, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bit_depth_format", "Audio Stream Bit Depth", 16.0, 32.0, 32.0, "bits", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("exclusive_lock", "Exclusive Mode Lock", true, (16, 185, 129)))
        ),
        "AlsaDriver" => Box::new(
            GenericDspNodeUi::new("AlsaDriver", "Linux ALSA Direct Hardware PCM Audio Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("period_size_frames", "Period Frame Size", 32.0, 1024.0, 64.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("periods_count", "Ring Buffer Periods", 2.0, 8.0, 2.0, "periods", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Hardware Clock Rate", 44.1, 192.0, 48.0, "kHz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("mmap_transfer_enabled", "MMAP DMA Transfer", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("realtime_priority", "SCHED_FIFO Priority", 1.0, 99.0, 90.0, "prio", (16, 185, 129)))
        ),
        "AudioUnitDriver" => Box::new(
            GenericDspNodeUi::new("AudioUnitDriver", "Apple CoreAudio / AudioUnit Low-Latency Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_frame_capacity", "I/O Buffer Capacity", 32.0, 1024.0, 128.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Master Clock Rate", 44.1, 192.0, 48.0, "kHz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("voice_processing_io", "Voice Processing I/O", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("aggregate_device_sync", "Aggregate Device Sync", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("safety_offset_frames", "Safety Offset Margin", 0.0, 64.0, 16.0, "frames", (16, 185, 129)))
        ),
        "AAudioDriver" => Box::new(
            GenericDspNodeUi::new("AAudioDriver", "Android AAudio High-Performance Realtime Stream Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("buffer_burst_frames", "Burst Frame Size", 32.0, 512.0, 192.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Hardware Sample Rate", 44.1, 96.0, 48.0, "kHz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("performance_mode", "Performance Mode", 0.0, 2.0, 0.0, "mode", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("sharing_mode_exclusive", "Exclusive Hardware Access", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("usage_media_type", "Media Usage Stream", 0.0, 2.0, 0.0, "type", (16, 185, 129)))
        ),
        "AsapiDriver" => Box::new(
            GenericDspNodeUi::new("AsapiDriver", "Low-Latency High-Performance Streaming Audio Driver", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("preferred_buffer_size", "Hardware Buffer Size", 32.0, 2048.0, 128.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("clock_source", "Clock Source", 0.0, 3.0, 0.0, "clock", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sample_rate_khz", "Master Sample Rate", 44.1, 384.0, 96.0, "kHz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("direct_monitoring_enabled", "Hardware Direct Monitor", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("driver_reset_watchdog", "Underrun Watchdog Recovery", true, (16, 185, 129)))
        ),
        "BleMidiPeripheral" => Box::new(
            GenericDspNodeUi::new("BleMidiPeripheral", "Bluetooth Low Energy MIDI 2.0 Peripheral Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("connection_interval_ms", "Connection Interval", 7.5, 40.0, 11.25, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mtu_payload_bytes", "GATT MTU Payload", 23.0, 512.0, 247.0, "bytes", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ble_tx_power_dbm", "RF Transmit Power", -20.0, 8.0, 4.0, "dBm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("midi2_ump_protocol", "Universal MIDI Packet", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("low_latency_mode", "High-Speed Priority", true, (16, 185, 129)))
        ),
        "HardwareEmulationHarness" => Box::new(
            GenericDspNodeUi::new("HardwareEmulationHarness", "Hardware-in-the-Loop Simulation & Emulation Harness", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("simulated_cpu_load_pct", "Simulated CPU Load", 0.0, 100.0, 35.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("thermal_temp_celsius", "Junction Temperature", 20.0, 95.0, 42.0, "°C", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("jitter_injection_us", "DMA Jitter Injection", 0.0, 500.0, 12.0, "μs", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("simulated_brownout", "Simulated Brownout", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("fault_injection_mode", "Fault Injection Mode", false, (16, 185, 129)))
        ),
        "MidiClockGenerator" => Box::new(
            GenericDspNodeUi::new("MidiClockGenerator", "High-Precision Master MIDI Clock Generator with Jitter Filter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("bpm_tempo", "Master Tempo BPM", 20.0, 300.0, 120.0, "BPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("shuffle_swing_pct", "16th-Note Swing Ratio", 50.0, 75.0, 50.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("jitter_smoothing", "Jitter Smoothing", 0.0, 1.0, 0.85, "coeff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("start_stop_transport", "Emit Start/Stop Messages", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("song_position_pointer", "Emit Song Position Pointer", true, (16, 185, 129)))
        ),
        "MidiClockReceiver" => Box::new(
            GenericDspNodeUi::new("MidiClockReceiver", "Phase-Locked Loop MIDI Clock Receiver & Tempo Follower", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("pll_damping", "Loop Damping Ratio", 0.1, 2.0, 0.707, "zeta", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pll_bandwidth_hz", "Loop Bandwidth", 0.1, 10.0, 1.5, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("flywheel_timeout_ms", "Flywheel Pulse Timeout", 50.0, 500.0, 150.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_transport_sync", "Slave DAW Transport", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tempo_display_smoothing", "Tempo Readout Averaging", 0.1, 5.0, 1.0, "s", (16, 185, 129)))
        ),
        "MidiInputFilter" => Box::new(
            GenericDspNodeUi::new("MidiInputFilter", "Multi-Channel MIDI Message Event Filter & Velocity Processor", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("filter_channel", "Input Channel Gate", 0.0, 16.0, 0.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("remap_channel", "Output Channel Remap", 0.0, 16.0, 0.0, "ch", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("min_velocity", "Min Velocity Cutoff", 1.0, 127.0, 1.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("velocity_curve_gamma", "Velocity Response Gamma", 0.2, 3.0, 1.0, "gamma", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("filter_pitch_bend", "Filter Pitch Bend", false, (16, 185, 129)))
        ),
        "KeyboardSplit" => Box::new(
            GenericDspNodeUi::new("KeyboardSplit", "Multi-Zone Keyboard Splitter & Transpose Router", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("split_key_note", "Split Note Key", 21.0, 108.0, 60.0, "MIDI", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lower_transpose_st", "Lower Transposition", -36.0, 36.0, 0.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("upper_transpose_st", "Upper Transposition", -36.0, 36.0, 0.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("lower_midi_channel", "Lower Zone Channel", 1.0, 16.0, 1.0, "ch", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("upper_midi_channel", "Upper Zone Channel", 1.0, 16.0, 2.0, "ch", (16, 185, 129)))
        ),
        "KeyboardLayering" => Box::new(
            GenericDspNodeUi::new("KeyboardLayering", "Polyphonic Keyboard Layering & Velocity Switcher", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("layer_mode", "Stacking Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("velocity_split_threshold", "Velocity Threshold", 1.0, 127.0, 80.0, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("layer_detune_cents", "Layer Detune", -50.0, 50.0, 6.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("layer_delay_ms", "Onset Time Offset", 0.0, 100.0, 0.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("active_layer_count", "Active Voice Layers", 1.0, 4.0, 2.0, "layers", (16, 185, 129)))
        ),
        "TrackStereoCorrelationMeter" => Box::new(
            GenericDspNodeUi::new("TrackStereoCorrelationMeter", "Pearson Stereo Phase Correlation & Mono Compatibility Meter", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_log("integration_time_ms", "Meter Ballistics Integration", 10.0, 1000.0, 300.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("correlation_coefficient", "Phase Correlation r", -1.0, 1.0, 1.0, "r", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mono_sum_penalty_db", "Mono Cancellation Attenuation", -36.0, 0.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("phase_inversion_flip", "Invert Polarity (Phase Flip)", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("side_mute", "Audition Mono Difference (Side)", false, (16, 185, 129)))
        ),
        "MasterBusTrim" => Box::new(
            GenericDspNodeUi::new("MasterBusTrim", "Master Output Precision Gain Trim, Balance & Polarity Control", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("trim_gain_db", "Master Trim Gain", -24.0, 24.0, 0.0, "dB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pan_balance", "Stereo Balance", -1.0, 1.0, 0.0, "bal", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("phase_flip_left", "Invert Left Polarity", false, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("phase_flip_right", "Invert Right Polarity", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("mono_sum", "Sum to Mono", false, (16, 185, 129)))
        ),
        "MemoryEstimator" => Box::new(
            GenericDspNodeUi::new("MemoryEstimator", "Deterministic Embedded RAM & Heap Memory Budget Inspector", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_heap_budget_mb", "RAM Footprint Ceiling", 16.0, 1024.0, 128.0, "MB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("audio_buffer_reserve_mb", "DMA Audio Ring Buffer Pool", 1.0, 64.0, 8.0, "MB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sample_cache_budget_mb", "Wavetable & Sample Cache", 4.0, 512.0, 32.0, "MB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enforce_zero_allocation", "Enforce AllocGuard in Audio Loop", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("telemetry_poll_interval_ms", "Memory Telemetry Poll Period", 10.0, 1000.0, 100.0, "ms", (16, 185, 129)))
        ),
        "CadenceGraph" => Box::new(
            GenericDspNodeUi::new("CadenceGraph", "Harmonic Cadence Directed Graph Progression Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("root_key", "Root Key Center", vec!["C".into(), "C#".into(), "D".into(), "D#".into(), "E".into(), "F".into(), "F#".into(), "G".into(), "G#".into(), "A".into(), "A#".into(), "B".into()], 0, (148, 163, 184)))
                .with_param(DspParamDescriptor::new_enum("scale_mode", "Scale Mode", vec!["Major / Ionian".into(), "Natural Minor / Aeolian".into(), "Dorian".into(), "Mixolydian".into(), "Harmonic Minor".into(), "Lydian".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cadence_branching", "Branching Entropy", 0.0, 1.0, 0.40, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tension_threshold", "Tension Release Threshold", 0.1, 1.0, 0.75, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("progression_length", "Cadence Step Length", 2.0, 16.0, 8.0, "steps", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("voice_smoothness", "Voice Smoothness Weight", 0.0, 1.0, 0.85, "%", (16, 185, 129)))
        ),
        "HarmonicTensionAnalyzer" => Box::new(
            GenericDspNodeUi::new("HarmonicTensionAnalyzer", "Harmonic Tension & Dissonance Energy Analyzer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("roughness_weight", "Sensory Roughness Weight", 0.0, 1.0, 0.65, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonal_stability", "Tonal Center Stability", 0.0, 1.0, 0.80, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("integration_window_ms", "Tension Window Size", 10.0, 1000.0, 150.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("peak_hold_decay_s", "Peak Hold Decay Time", 0.1, 5.0, 1.2, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("color_saturation", "Tension Meter Glow Intensity", 0.0, 1.0, 0.90, "%", (148, 163, 184)))
        ),
        "IsomorphicRouter" => Box::new(
            GenericDspNodeUi::new("IsomorphicRouter", "Hexagonal Wicki-Hayden Isomorphic Note Router", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("row_axis_semitones", "Horizontal Axis Interval", 1.0, 12.0, 2.0, "st", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("col_axis_semitones", "Diagonal Axis Interval", 1.0, 12.0, 7.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("layout_preset", "Coordinate Layout Preset", vec!["Wicki-Hayden".into(), "Janko".into(), "Harmonic Table".into(), "Bosanquist".into()], 0, (148, 163, 184)))
                .with_param(DspParamDescriptor::new_bool("quantize_to_scale", "Quantize to Active Scale", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("octave_wrap", "Grid Octave Range", 1.0, 7.0, 4.0, "oct", (239, 68, 68)))
        ),
        "EdoTuning" => Box::new(
            GenericDspNodeUi::new("EdoTuning", "Equal Temperament EDO Microtonal Tuning Scale Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("divisions_per_octave", "EDO Divisions Count", 5.0, 72.0, 19.0, "edo", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("reference_pitch_hz", "Reference Concert A4", 415.0, 466.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("root_offset_cents", "Root Offset Deviation", -100.0, 100.0, 0.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stretch_factor", "Octave Stretch Ratio", 0.95, 1.05, 1.000, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("generator_interval", "Generator Step Interval", 1.0, 36.0, 7.0, "steps", (148, 163, 184)))
        ),
        "SclTuning" => Box::new(
            GenericDspNodeUi::new("SclTuning", "Scala .scl Microtonal Tuning & Just Intonation Synthesizer", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("scale_size", "Degrees in Scale", 1.0, 128.0, 12.0, "notes", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("fundamental_hz", "Scale Fundamental Root", 20.0, 1000.0, 261.63, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("just_intonation_bias", "Just Intonation Pull", 0.0, 1.0, 0.75, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pure_fifth_cents", "Fifth Interval Width", 690.0, 715.0, 701.955, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("temperament_mode", "Historical Temperament", vec!["Pure Just Intonation".into(), "Quarter-Comma Meantone".into(), "Werckmeister III".into(), "Kirnberger III".into()], 0, (148, 163, 184)))
        ),
        "KbmMapping" => Box::new(
            GenericDspNodeUi::new("KbmMapping", "KBM Keyboard Microtonal Frequency Remapping Matrix", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("middle_key_midi", "Middle Reference Note", 0.0, 127.0, 60.0, "MIDI", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("scale_degree_map", "Starting Scale Degree", 0.0, 72.0, 0.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("octave_key_span", "Physical Key Interval Repeat", 1.0, 24.0, 12.0, "keys", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("linear_transpose", "Linear Transposition", -24.0, 24.0, 0.0, "st", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("white_keys_only", "Map Exclusively to White Keys", false, (148, 163, 184)))
        ),
        "HarmonicBusBridge" => Box::new(
            GenericDspNodeUi::new("HarmonicBusBridge", "Real-Time Harmonic Bus Audio/MIDI Synchronization Bridge", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("broadcast_channel", "Harmonic Bus Channel ID", 1.0, 16.0, 1.0, "ch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("send_level", "Harmonic Influence Weight", 0.0, 1.0, 1.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("latency_compensation_us", "Bus Latency Compensation", 0.0, 5000.0, 0.0, "us", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("quantize_incoming", "Force Followers to Bus Scale", true, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tension_damping", "Tension Transmission Slew", 0.01, 2.0, 0.25, "s", (148, 163, 184)))
        ),
        "TimelineArranger" => Box::new(
            GenericDspNodeUi::new("TimelineArranger", "Sample-Accurate Multi-Track Linear Arranger Engine", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("playback_speed", "Timeline Speed Factor", 0.25, 4.0, 1.0, "x", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("loop_start_bar", "Cycle Loop Region Start", 1.0, 128.0, 1.0, "bar", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loop_length_bars", "Cycle Loop Length", 1.0, 64.0, 4.0, "bars", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("punch_recording", "Punch In / Punch Out Active", false, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("metronome_gain", "Arranger Metronome Level", 0.0, 1.0, 0.70, "%", (148, 163, 184)))
        ),
        "CadenceFlow" => Box::new(
            GenericDspNodeUi::new("CadenceFlow", "Harmonic Cadence Flow & Voice-Leading Path Resolver HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("start_root", "Starting Chord Root Key", 0.0, 11.0, 2.0, "key", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("start_quality", "Starting Chord Quality", vec!["Major".into(), "Minor".into(), "Diminished".into(), "Augmented".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("target_root", "Target Chord Root Key", 0.0, 11.0, 0.0, "key", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("target_quality", "Target Chord Quality", vec!["Major".into(), "Minor".into(), "Diminished".into(), "Augmented".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("voice_leading_weight", "Parsimonious Voice-Leading Weight", 0.0, 1.0, 0.85, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("tension_threshold", "Cadence Resolution Tension Threshold", 0.1, 1.0, 0.75, "%", (14, 165, 233)))
        ),
        "ConcordanceLattice" => Box::new(
            GenericDspNodeUi::new("ConcordanceLattice", "Psychoacoustic Just Intonation Concordance Lattice HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("tuning_system", "Harmonic Concordance Tuning System", vec!["12-TET Equal Temperament".into(), "5-Limit Just Intonation".into(), "Pythagorean 3-Limit".into(), "1/4-Comma Meantone".into(), "53-TET Ottoman Maqam".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("interval_cents", "Analyzed Interval Width Cents", 0.0, 1200.0, 701.955, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("root_fundamental_hz", "Root Fundamental Frequency", 55.0, 880.0, 220.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("partial_count", "Harmonic Overtones Analyzed", 2.0, 32.0, 8.0, "partials", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("beating_critical_band_bark", "Plomp-Levelt Critical Bandwidth", 0.1, 4.0, 1.25, "Bark", (34, 197, 94)))
        ),
        "HarmonicTensionMap" => Box::new(
            GenericDspNodeUi::new("HarmonicTensionMap", "Chord Progression Builder & Sensory Dissonance Heatmap HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("tension_threshold", "Harmonic Tension Climax Threshold", 0.0, 1.0, 0.70, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sensory_roughness_weight", "Psychoacoustic Roughness Weight", 0.0, 1.0, 0.65, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cadence_anticipation_beats", "Tonal Center Anticipation Window", 0.5, 8.0, 2.0, "beats", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("voice_leading_smoothness", "Smooth Stepwise Voice Motion Preference", 0.0, 1.0, 0.80, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("root_motion_fifths_bias", "Circle-of-Fifths Pull Factor", 0.0, 1.0, 0.75, "%", (34, 197, 94)))
        ),
        "IsomorphicLattice" => Box::new(
            GenericDspNodeUi::new("IsomorphicLattice", "Wicki-Hayden Hexagonal Isomorphic Pitch Lattice HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("layout_type", "Isomorphic Hex Coordinate Layout", vec!["Wicki-Hayden".into(), "Janko".into(), "Harmonic Table".into(), "Bosanquist".into(), "Baxis".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("row_axis_semitones", "Horizontal Axis Interval Semitones", 1.0, 12.0, 2.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("diagonal_axis_semitones", "Diagonal Axis Interval Semitones", 1.0, 12.0, 7.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hex_radius_pt", "Tactile Hex Puck Size", 16.0, 48.0, 24.0, "pt", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("scale_quantize", "Quantize Touch to Selected Musical Scale", true, (16, 185, 129)))
        ),
        "IsomorphicTuningKeyboard" => Box::new(
            GenericDspNodeUi::new("IsomorphicTuningKeyboard", "Microtonal Scala SCL/KBM Dynamic Touch Keyboard HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("tuning_system", "Microtonal EDO / Scala Tuning", vec!["12-EDO Equal".into(), "19-EDO Harmonic".into(), "31-EDO Fokker".into(), "53-EDO Ottoman".into(), "Custom Scala SCL".into()], 2, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("reference_hz", "Concert Pitch A4 Center", 415.0, 466.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("octave_divisions", "Octave Pitch Subdivisions", 5.0, 72.0, 31.0, "edo", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("key_columns", "Displayed Keyboard Column Span", 4.0, 32.0, 12.0, "cols", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("velocity_sensitive", "Polyphonic MPE Vertical Key Velocity", true, (34, 197, 94)))
        ),
        "PhaseAlign" => Box::new(
            GenericDspNodeUi::new("PhaseAlign", "Multi-Microphone Sub-Sample Phase Alignment & Allpass HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("mic_pair", "Microphone Pair Calibration", vec!["Drum Kick In/Out".into(), "Snare Top/Bottom".into(), "Overheads Left/Right".into(), "Bass DI & Amp".into(), "Acoustic Guitar Dual".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("delay_ms", "Sub-Sample Delay Alignment Offset", -50.0, 50.0, 2.45, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_log("allpass_freq_hz", "Phase Rotation Allpass Center", 20.0, 20000.0, 85.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("allpass_q", "Allpass Filter Q Bandwidth", 0.1, 10.0, 1.0, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("invert_polarity", "Polarity 180° Inversion Switch", false, (16, 185, 129)))
        ),
        "Vst3HostConfig" => Box::new(
            GenericDspNodeUi::new("Vst3HostConfig", "VST3 Plugin Host Bridge & Sandboxed Lifecycle HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("sandbox_isolation", "Process Isolation Sandboxing Mode", vec!["In-Process Zero Latency".into(), "Out-of-Process Shared Memory".into(), "Sub-Process IPC Safe".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("buffer_chunk_frames", "Audio Process Buffer Chunk Size", vec!["32 Frames".into(), "64 Frames".into(), "128 Frames".into(), "256 Frames".into(), "512 Frames".into()], 2, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tail_flush_seconds", "Plugin Reverb/Delay Tail Flush Time", 0.0, 10.0, 2.0, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_enum("gui_frame_rate", "Embedded Plugin GUI Target Refresh Rate", vec!["30 Hz".into(), "60 Hz Native".into(), "120 Hz Pro".into(), "144 Hz Gaming".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("denormal_flush_zero", "Hardware Denormal Flush to Zero (DAZ/FTZ)", true, (34, 197, 94)))
        ),
        "QuantumTomographyVisualizer" => Box::new(
            GenericDspNodeUi::new("QuantumTomographyVisualizer", "Quantum Audio State Reconstruction & Density Matrix HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("tomography_bins", "Quantum State Matrix Discretization Grid", vec!["32x32 Grid".into(), "64x64 Grid".into(), "128x128 High-Res".into(), "256x256 Deep".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("wigner_cutoff_order", "Wigner Quasi-Probability Harmonic Order", vec!["Order 2 Harmonic".into(), "Order 4 Quadrupole".into(), "Order 8 Octupole".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("entropy_scale", "Quantum Coherence Entropy Calculation", vec!["Von Neumann Entropy".into(), "Rényi Order-2".into(), "Shannon Classical".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("decoherence_compensation", "Thermal Decoherence Compensation Filter", 0.0, 1.0, 0.15, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("view_mode", "HUD 3D Quantum Topology Projection Mode", vec!["Wigner 2D Heatmap".into(), "3D Density Surface".into(), "Bloch Sphere Projection".into()], 0, (34, 197, 94)))
        ),
        "OscMappingRouter" => Box::new(
            GenericDspNodeUi::new("OscMappingRouter", "OSC Open Sound Control Parameter Mapping & Router HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("udp_port", "OSC Inbound Network UDP Socket Port", 1024.0, 65535.0, 8000.0, "port", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("address_pattern_filter", "OSC Address Namespace Routing Filter", vec!["/summoner/* (All)".into(), "/macro/* (Macros)".into(), "/track/* (Tracks)".into(), "/dsp/* (Nodes)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("interpolation_slew_ms", "Network Jitter Compensation Slew Rate", 0.0, 100.0, 8.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("bidirectional_feedback", "Bidirectional Controller Feedback Echo", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("bundle_timetag_alignment", "OSC Bundle Timetag Sample Alignment", true, (168, 85, 247)))
        ),
        "MaskingCollisionAnalyzer" => Box::new(
            GenericDspNodeUi::new("MaskingCollisionAnalyzer", "Psychoacoustic Multi-Track Frequency Collision HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("bark_scale_resolution", "Psychoacoustic Bark Critical Band Grid", vec!["24 Critical Bands".into(), "48 Sub-Bands".into(), "96 Precision Bins".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("masking_threshold_db", "Auditory Masking Detection Sensitivity Threshold", -60.0, 0.0, -18.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("temporal_integration_ms", "Spectral Energy Temporal Integration Window", 10.0, 500.0, 120.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("collision_highlight_sensitivity", "Visual Collision Heatmap Sensitivity Ratio", 0.1, 2.0, 1.0, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("recommended_eq_cut_auto_apply", "Automatic Dynamic EQ Complementary Notch", false, (34, 197, 94)))
        ),
        "AiMixRecommendationEngine" => Box::new(
            GenericDspNodeUi::new("AiMixRecommendationEngine", "AI Mix Assistant & Spectral Balance Advisor HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("target_genre_profile", "Target Genre Master Reference Target", vec!["Electronic / Bass Music".into(), "Acoustic / Orchestral".into(), "Modern Pop / Trap".into(), "Jazz / Audiophile".into(), "Heavy Rock / Metal".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("target_integrated_lufs", "Target Integrated Loudness Level (LUFS)", -24.0, -6.0, -14.0, "LUFS", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("crest_factor_target_db", "Target Dynamic Crest Factor Range", 6.0, 20.0, 12.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stereo_correlation_min", "Minimum Acceptable Stereo Phase Correlation", 0.0, 1.0, 0.65, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("ai_suggestion_confidence", "Mix Recommendation Confidence Filter", vec!["Conservative Safe".into(), "Balanced Creative".into(), "Aggressive Modern".into()], 1, (34, 197, 94)))
        ),
        "SimdVoiceAllocator" => Box::new(
            GenericDspNodeUi::new("SimdVoiceAllocator", "SIMD 16-Lane Vectorized Polyphonic Voice Allocator HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("voice_capacity", "Maximum Polyphonic Voice Engine Capacity", vec!["8 Voices (Low CPU)".into(), "16 Voices (1 AVX Chunk)".into(), "32 Voices (2 Chunks)".into(), "64 Voices (Full Poly)".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("stealing_algorithm", "Dynamic Voice Stealing Heuristic Strategy", vec!["Oldest Note".into(), "Lowest Amplitude Envelope".into(), "Furthest Pitch Distance".into(), "Quiet Note Fade".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("unison_voice_count", "Polyphonic Unison Voice Multiplier", vec!["1 Single".into(), "2 Voices".into(), "4 Voices".into(), "8 Voices Unison".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("unison_detune_cents", "Unison Pitch Spread Detuning Width", 0.0, 100.0, 12.5, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("voice_fade_steal_time_ms", "Voice Stealing Anti-Click Fast Fade Duration", 0.5, 30.0, 4.0, "ms", (34, 197, 94)))
        ),
        "PluginSandbox" => Box::new(
            GenericDspNodeUi::new("PluginSandbox", "Zero-Latency Audio Plugin Isolation Sandbox HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("isolation_level", "Subprocess Memory Boundary Isolation Level", vec!["In-Process Protected".into(), "Separate Subprocess".into(), "Sandboxed Container".into(), "Full Hardened Jail".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("crash_watchdog_timeout_ms", "Processing Stall Watchdog Timeout", 5.0, 250.0, 25.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ipc_ringbuffer_size_kb", "Shared Memory IPC Stream Ringbuffer Size", 16.0, 1024.0, 128.0, "KB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("auto_bypass_on_fault", "Automatic Mute Bypass On Memory Fault", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_enum("sandbox_cpu_affinity", "Subprocess Worker Core CPU Affinity", vec!["Auto Affinity".into(), "Core 1-2 Audio".into(), "Isolated Dedicated Core".into(), "Efficiency Cores".into()], 0, (168, 85, 247)))
        ),
        "PluginLatencyCompensation" => Box::new(
            GenericDspNodeUi::new("PluginLatencyCompensation", "PDC Automatic Plugin Delay Compensation HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_delay_compensation_ms", "Maximum PDC Delay Compensation Window", 10.0, 2000.0, 500.0, "ms", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("sub_sample_delay_interpolation", "Sub-Sample Fractional Delay Resampling", vec!["Disabled (Round Int)".into(), "Linear 2-Point".into(), "Cubic Sinc 8-Tap".into(), "Bandlimited Sinc 32-Tap".into()], 2, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_bool("sidechain_pdc_alignment", "Sidechain Bus Signal PDC Offset Alignment", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_enum("live_armed_track_latency_mode", "Record-Armed Track Low-Latency Behavior", vec!["Strict Full PDC".into(), "Low-Latency Direct Bypass".into(), "Constrained Lookahead".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pdc_buffer_preallocation_mb", "Zero-Allocation PDC Ringbuffer Pre-allocation", 2.0, 128.0, 16.0, "MB", (168, 85, 247)))
        ),
        "PluginCrashGuard" => Box::new(
            GenericDspNodeUi::new("PluginCrashGuard", "Real-Time DSP Crash Interceptor & Watchdog HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("trap_action_policy", "Unhandled CPU Exception Intercept Policy", vec!["Silence & Log".into(), "Crossfade Bypass Dry".into(), "Reload Last Known State".into(), "Restart Sub-Graph".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_faults_before_blacklist", "Maximum Faults Before Automatic Blacklist", 1.0, 10.0, 3.0, "faults", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("snapshot_recovery_interval_sec", "Lock-Free Parameter Snapshot Interval", 1.0, 60.0, 5.0, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("nan_inf_scrubbing_enable", "Automatic NaN and Inf Sample Zero-Scrubbing", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("telemetry_silent_dump", "Silent Diagnostic Minidump Trace Logging", false, (168, 85, 247)))
        ),
        "AudioGraphBenchmarkSuite" => Box::new(
            GenericDspNodeUi::new("AudioGraphBenchmarkSuite", "DSP Audio Graph Stress & Latency Benchmark HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("benchmark_block_size", "Audio Processing Block Size Benchmark", vec!["32 Frames (Ultra Low)".into(), "64 Frames (Low)".into(), "128 Frames (Balanced)".into(), "256 Frames (Safe)".into(), "512 Frames (High)".into()], 2, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("synthetic_voice_multiplier", "Simulated Parallel Synth Voice Load Count", 1.0, 64.0, 16.0, "voices", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dsp_deadline_safety_margin_pct", "Real-Time Deadline Safety Headroom Margin", 5.0, 50.0, 20.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("simd_vector_utilization_check", "SIMD AVX2/NEON Vector Execution Verification", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("thread_concurrency_threads", "Parallel Graph Evaluator Worker Threads", 1.0, 32.0, 8.0, "threads", (168, 85, 247)))
        ),
        "ProjectAutoSaveManager" => Box::new(
            GenericDspNodeUi::new("ProjectAutoSaveManager", "Background Project Auto-Save & Snapshot HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("auto_save_interval_minutes", "Periodic Auto-Save Interval Cadence", 1.0, 30.0, 5.0, "min", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("max_snapshot_history_count", "Maximum Rolling Backup Snapshot Checkpoints", 5.0, 100.0, 25.0, "snapshots", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("delta_compression_level", "Snapshot Archive Delta Compression Algorithm", vec!["Uncompressed Fast".into(), "LZ4 Real-Time (Level 1)".into(), "Zstandard Balanced (Level 3)".into(), "Zstandard High (Level 9)".into()], 2, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("save_only_when_idle", "Defer Snapshot Writing Until Transport Idle", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("external_cloud_sync_trigger", "Notify Background Cloud Sync Daemon", false, (168, 85, 247)))
        ),
        "ScratchAudioCache" => Box::new(
            GenericDspNodeUi::new("ScratchAudioCache", "Scratchpad Audio Buffer & Preview Cache HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("cache_disk_budget_gb", "Scratch Storage Maximum Disk Capacity", 1.0, 50.0, 10.0, "GB", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("retention_ttl_hours", "Unaccessed Scratch File Expiration TTL", 1.0, 168.0, 24.0, "h", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("background_render_threads", "Background Render Thread Pool Capacity", 1.0, 16.0, 4.0, "threads", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("sample_bit_depth_cache", "Scratch Freeze Buffer Audio Bit Depth", vec!["16-bit Integer (Compact)".into(), "24-bit Integer".into(), "32-bit Float (Lossless Studio)".into(), "64-bit Double".into()], 2, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_purge_on_exit", "Purge Ephemeral Scratch Files Upon Exit", false, (34, 197, 94)))
        ),
        "WorkspaceDependencyAuditor" => Box::new(
            GenericDspNodeUi::new("WorkspaceDependencyAuditor", "DAW Workspace Security & Dependency Auditor HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_enum("minimum_vulnerability_severity", "Security Alert Severity Reporting Threshold", vec!["Low (All Alerts)".into(), "Medium".into(), "High (Urgent)".into(), "Critical Only".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("allow_unverified_crates", "Permit Unsigned Extension Modules", false, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("advisory_database_ttl_hours", "Advisory Database Cache Refresh Interval", 1.0, 168.0, 24.0, "h", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("license_compliance_strictness", "License Compliance Compatibility Policy", vec!["Permissive Only (MIT/Apache)".into(), "Copyleft Allowed (GPL/LGPL)".into(), "AGPLv3 Compatible".into(), "Any Open Source".into()], 2, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("auto_lockfile_integrity_verify", "Verify Cargo Lockfile SHA-256 Checksums", true, (34, 197, 94)))
        ),
        "CrashDumpAnalyzer" => Box::new(
            GenericDspNodeUi::new("CrashDumpAnalyzer", "Offline Crash Dump & Minidump Diagnostic HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("max_stack_frame_depth", "Maximum Callstack Unwind Frame Depth", 10.0, 200.0, 64.0, "frames", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_bool("symbol_server_lookup_enable", "Query Local & Remote Debug Symbol Servers", true, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("crash_severity_filter", "Diagnostic Failure Mechanism Filter", vec!["All Crash Reports".into(), "Panic Unwinds Only".into(), "Access Violations / Segfaults".into(), "Watchdog Deadlocks".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("anonymize_local_paths", "Anonymize User File Paths in Reports", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("memory_snapshot_preview_kb", "Faulting Instruction Memory Dump Window", 4.0, 128.0, 32.0, "KB", (168, 85, 247)))
        ),
        "DistributedRenderFarm" => Box::new(
            GenericDspNodeUi::new("DistributedRenderFarm", "Cluster & Cloud Distributed Audio Render HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_linear("cluster_chunk_size_bars", "Distributed Timeline Chunk Length", 1.0, 64.0, 8.0, "bars", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("remote_worker_timeout_sec", "Remote Render Worker Timeout Window", 5.0, 300.0, 30.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("network_bandwidth_limit_mbps", "Stem Network Upload/Download Throughput Cap", 10.0, 1000.0, 250.0, "Mbps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("cluster_lossless_codec", "Intermediate Network Audio Streaming Codec", vec!["Raw 32-bit Float PCM".into(), "FLAC High-Speed (Level 1)".into(), "WavPack Lossless Fast".into(), "LZ4 Encoded Buffer".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("verify_chunk_sha256_checksum", "Verify Chunk SHA-256 Hash Integrity", true, (34, 197, 94)))
        ),
        "CloudPresetHub" => Box::new(
            GenericDspNodeUi::new("CloudPresetHub", "Collaborative Cloud Preset & Patch Repository HUD", DspNodeCategory::Utility)
                .with_param(DspParamDescriptor::new_bool("auto_cloud_sync_favorites", "Auto-Upload Starred Patches to Private Cloud", true, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("preset_version_history_depth", "Retained Revision Checkpoint History Depth", 1.0, 50.0, 10.0, "revs", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("community_rating_filter_min", "Minimum Community Star Rating Filter", 1.0, 5.0, 3.5, "stars", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("cloud_asset_preview_streaming", "Stream High-Fidelity Audio Preview Audition", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_enum("patch_diff_algorithm", "Patch Variation Comparison Diffing Engine", vec!["Key-Value Property Diff".into(), "Hierarchical Graph Tree Diff".into(), "Binary Byte Hash".into(), "Semantic Sound Character".into()], 0, (168, 85, 247)))
        ),
        _ => return None,
    };
    Some(node)
}
