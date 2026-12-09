// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "GamelanGender" => Box::new(
            GenericDspNodeUi::new("GamelanGender", "Indonesian Gamelan Gendèr Metallophone & Bamboo Tubes", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mallet_hardness", "Mallet Hardness", 0.05, 1.0, 0.45, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("ombak_rate", "Ombak Beating Rate", 2.0, 12.0, 6.5, "Hz", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("bronze_thickness", "Bronze Thickness", 3.0, 20.0, 8.0, "mm", (0, 184, 217)))
                .with_param(DspParamDescriptor::new_linear("bamboo_q", "Bamboo Resonator Q", 5.0, 60.0, 28.0, "", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("grasp_damping", "Hand Damping (Mipil)", 0.0, 1.0, 0.0, "%", (255, 61, 113)))
        ),
        "HurdyGurdy" => Box::new(
            GenericDspNodeUi::new("HurdyGurdy", "Vielle à Roue Rosin Wheel, Melody Chanters & Chien Buzz", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wheel_speed", "Crank Wheel RPM", 0.0, 200.0, 90.0, "RPM", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("rosin_friction", "Rosin Stick-Slip", 0.1, 1.0, 0.65, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("chien_buzz", "Trompette Chien Buzz", 0.0, 1.0, 0.75, "%", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("drone_level", "Bourdon Drones", 0.0, 1.0, 0.8, "%", (0, 229, 255)))
        ),
        "SitarModel" => Box::new(
            GenericDspNodeUi::new("SitarModel", "Indian Sitar, Curved Jawari Bridge & Sympathetic Tarab Bank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jawari_curvature", "Jawari Bridge Arc", 0.01, 1.0, 0.35, "", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("tarab_coupling", "Tarab Resonance", 0.0, 1.0, 0.7, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("meend_bend", "Meend Microtonal Bend", -7.0, 7.0, 0.0, "st", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("mizrab_strike", "Mizrab Strike Force", 0.0, 1.0, 0.85, "%", (255, 171, 0)))
        ),
        "GrandPianoModel" => Box::new(
            GenericDspNodeUi::new("GrandPianoModel", "Concert Grand Piano, Soundboard Coupling & 3 Pedals", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_hardness", "Felt Hammer Hardness", 0.1, 1.0, 0.6, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("soundboard", "Soundboard Coupling", 0.0, 1.0, 0.75, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("duplex_scale", "Duplex Resonant Scale", 0.0, 1.0, 0.4, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("sustain_pedal", "Damper Sustain Pedal", 0.0, 1.0, 0.0, "%", (0, 230, 118)))
                .with_param(DspParamDescriptor::new_linear("una_corda", "Una Corda Soft Pedal", 0.0, 1.0, 0.0, "%", (153, 102, 255)))
        ),
        "ShakuhachiModel" => Box::new(
            GenericDspNodeUi::new("ShakuhachiModel", "Japanese Bamboo Flute & Air-Reed Vortex Aerodynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("blowing_pressure", "Blowing Pressure", 100.0, 2500.0, 650.0, "Pa", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("embouchure", "Embouchure Angle", -30.0, 30.0, 0.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("meri_kari", "Meri/Kari Micro-Pitch", -4.0, 2.0, 0.0, "st", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("turbulence", "Air-Reed Turbulence", 0.0, 1.0, 0.25, "%", (255, 171, 0)))
        ),
        "PipeOrganModel" => Box::new(
            GenericDspNodeUi::new("PipeOrganModel", "Cathedral Pipe Organ Windchest & Rank Voicing", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("windchest_press", "Windchest Pressure", 400.0, 2000.0, 850.0, "Pa", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("rank_mixture", "Principal / Flute Mixture", 0.0, 1.0, 0.6, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("chiff", "Attack Chiff Transient", 0.0, 1.0, 0.35, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("tremulant", "Tremulant LFO Rate", 0.0, 10.0, 4.2, "Hz", (153, 102, 255)))
        ),
        "ClavinetModel" => Box::new(
            GenericDspNodeUi::new("ClavinetModel", "Electromagnetic Rock Clavinet & Rubber Pluck Hammer", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pluck_pos", "Pluck Position", 0.05, 0.95, 0.15, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("rubber_damper", "Rubber Damper Pad", 0.0, 1.0, 0.3, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_enum("pickups", "Pickup Select", vec!["Neck (A)".into(), "Bridge (B)".into(), "Both (A+B)".into(), "Phase Inv (A-B)".into()], 2, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("snap", "Hammer Snap Tension", 0.0, 1.0, 0.7, "%", (255, 61, 113)))
        ),
        "ElectricPianoModel" => Box::new(
            GenericDspNodeUi::new("ElectricPianoModel", "Tine Rhodes / Wurlitzer Reed Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tine_coupling", "Tine-Tonebar Coupling", 0.0, 1.0, 0.65, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("pickup_dist", "Pickup Air Gap Distance", 0.5, 8.0, 2.0, "mm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("bell_decay", "Tine Bell Decay", 0.1, 5.0, 1.8, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("drive", "Preamp Overdrive", 0.0, 12.0, 2.5, "dB", (255, 61, 113)))
        ),
        "GlassArmonica" => Box::new(
            GenericDspNodeUi::new("GlassArmonica", "Franklin Glass Armonica Friction Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("finger_press", "Finger Contact Force", 0.05, 1.0, 0.4, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("spindle_rpm", "Spindle Speed", 10.0, 120.0, 55.0, "RPM", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("water_damp", "Water Level Damping", 0.0, 1.0, 0.2, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("bowl_q", "Crystal Bowl Q Factor", 10.0, 100.0, 45.0, "", (153, 102, 255)))
        ),
        "BowedStringModel" => Box::new(
            GenericDspNodeUi::new("BowedStringModel", "Stradivarius Violin / Cello Bow Friction", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bow_force", "Bow Pressure Force", 0.05, 1.0, 0.55, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("bow_vel", "Bow Stroke Velocity", 0.01, 2.0, 0.35, "m/s", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("bow_pos", "Bow Contact Point", 0.05, 0.5, 0.12, "pos", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("body_res", "Spruce Body Cavity", 0.0, 1.0, 0.8, "%", (153, 102, 255)))
        ),
        "SteelpanModel" => Box::new(
            GenericDspNodeUi::new("SteelpanModel", "Trinidad Steelpan Drum Membrane Shell", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("strike_vel", "Rubber Stick Strike", 0.0, 1.0, 0.7, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("shell_depth", "Oil Drum Shell Skirt", 5.0, 40.0, 18.0, "cm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("ring_res", "Overtone Ring Sympathy", 0.0, 1.0, 0.6, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("damping", "Perimeter Damping", 0.0, 1.0, 0.15, "%", (255, 61, 113)))
        ),
        "TurkishNeyModel" => Box::new(
            GenericDspNodeUi::new("TurkishNeyModel", "Turkish Ney End-Blown Cane Flute", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("angle", "Başpare Mouthpiece Angle", -25.0, 25.0, 0.0, "deg", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("lip_aperture", "Lip Aperture Width", 0.5, 5.0, 2.0, "mm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_enum("octave", "Register Mode", vec!["Rast (Low)".into(), "Neva (Mid)".into(), "Tiz (High)".into()], 1, (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("vortex", "Aerodynamic Vortex Blend", 0.0, 1.0, 0.3, "%", (255, 171, 0)))
        ),
        "WaveguideBrassModel" => Box::new(
            GenericDspNodeUi::new("WaveguideBrassModel", "Waveguide Lip-Reed Acoustic Brass & Flare", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("lip_tension", "Lip Reed Tension", 0.1, 1.0, 0.5, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_log("mouth_press", "Mouth Pressure", 200.0, 5000.0, 1200.0, "Pa", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("bell_flare", "Bell Flare Impedance", 0.1, 2.0, 1.0, "x", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_enum("mute", "Acoustic Mute", vec!["Open Bell".into(), "Straight Mute".into(), "Harmon / Wah".into(), "Cup Mute".into()], 0, (153, 102, 255)))
        ),
        "WoodwindJetModel" => Box::new(
            GenericDspNodeUi::new("WoodwindJetModel", "Flute Jet Instability & Aerodynamic Vortex", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jet_delay", "Jet Propagation Delay", 0.1, 10.0, 1.2, "ms", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("jet_gain", "Vortex Non-Linear Gain", 0.1, 5.0, 1.8, "", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("breath_noise", "Turbulent Breath Noise", 0.0, 1.0, 0.18, "%", (255, 171, 0)))
        ),
        "TonewheelOrganModel" => Box::new(
            GenericDspNodeUi::new("TonewheelOrganModel", "Hammond B3 Tonewheel Organ & 9 Drawbars", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_int("drawbar_16", "Sub Drawbar 16'", 0, 8, 8, "", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_int("drawbar_8", "Fund Drawbar 8'", 0, 8, 8, "", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_int("drawbar_4", "Harm Drawbar 4'", 0, 8, 6, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_int("drawbar_2", "Block Drawbar 2'", 0, 8, 4, "", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("key_click", "Mechanical Key Click", 0.0, 1.0, 0.4, "%", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_enum("vibrato", "Scanner Vibrato/Chorus", vec!["Off".into(), "V1".into(), "C1".into(), "V2".into(), "C2".into(), "V3".into(), "C3".into()], 5, (0, 230, 118)))
        ),
        "VocalTractNode" => Box::new(
            GenericDspNodeUi::new("VocalTractNode", "Kelly-Lochbaum Acoustic Vocal Tract & Formants", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("pitch", "Glottal Pitch", 50.0, 1000.0, 220.0, "Hz", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("tract_len", "Vocal Tract Length", 12.0, 22.0, 17.5, "cm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("lip_area", "Lip Area Opening", 0.1, 5.0, 1.5, "cm2", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("tongue_pos", "Tongue Height / Position", 0.0, 1.0, 0.5, "%", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("nasal", "Velum Nasal Cavity", 0.0, 1.0, 0.0, "%", (255, 61, 113)))
        ),
        "BambooResonatorBank" => Box::new(
            GenericDspNodeUi::new("BambooResonatorBank", "Coupled Bamboo Air-Column Tube Resonators", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("tube_tuning_hz", "Tube Resonant Freq", 50.0, 2000.0, 261.63, "Hz", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("cavity_q", "Air Column Q Factor", 5.0, 60.0, 30.0, "Q", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("air_column_len", "Bamboo Tube Length", 5.0, 80.0, 25.0, "cm", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("coupling", "Acoustic Air Coupling", 0.0, 1.0, 0.75, "%", (0, 230, 118)))
        ),
        "MizrabPluckModel" => Box::new(
            GenericDspNodeUi::new("MizrabPluckModel", "Wire Plectrum Transient Strike & Release Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("plectrum_angle", "Pluck Angle", -45.0, 45.0, 15.0, "deg", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("stroke_speed", "Stroke Velocity", 0.1, 5.0, 1.5, "m/s", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("wire_gauge", "Wire Gauge Thickness", 0.1, 1.0, 0.3, "mm", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("damping", "Post-Strike Damping", 0.0, 1.0, 0.1, "%", (255, 61, 113)))
        ),
        "JawariBridgeModel" => Box::new(
            GenericDspNodeUi::new("JawariBridgeModel", "Curved Flat Jawari Bridge Grazing Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bridge_arc_radius", "Bridge Curvature Radius", 0.01, 1.0, 0.35, "m", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("string_clearance", "String-to-Bridge Gap", 0.1, 3.0, 0.8, "mm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("buzz_decay", "Buzz Transient Decay", 0.1, 5.0, 1.5, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("harmonic_bleed", "Harmonic Cascade Bleed", 0.0, 1.0, 0.6, "%", (153, 102, 255)))
        ),
        "SoundboardBridgeModel" => Box::new(
            GenericDspNodeUi::new("SoundboardBridgeModel", "Spruce Soundboard & Rib Stiffness Impedance Bridge", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("soundboard_wood", "Soundboard Tonewood", vec!["Sitka Spruce".into(), "European Spruce".into(), "Red Cedar".into(), "Mahogany".into()], 0, (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("bridge_impedance", "Bridge Driving Impedance", 0.1, 5.0, 1.2, "x", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("rib_stiffness", "Spruce Rib Stiffness", 0.1, 3.0, 1.0, "x", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("decay_loss", "Soundboard Radiation Loss", 0.01, 0.5, 0.08, "", (0, 230, 118)))
        ),
        "TineResonatorModel" => Box::new(
            GenericDspNodeUi::new("TineResonatorModel", "Tuned Spring Steel Tine & Tonebar Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tine_length", "Steel Tine Length", 2.0, 20.0, 8.5, "cm", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("tonebar_mass", "Tonebar Cast Mass", 10.0, 200.0, 65.0, "g", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("magnetic_gap", "Pickup Air Gap", 0.5, 8.0, 2.0, "mm", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("reed_clack", "Hammer Reed Impact", 0.0, 1.0, 0.35, "%", (255, 61, 113)))
        ),
        "TrompetteChienModel" => Box::new(
            GenericDspNodeUi::new("TrompetteChienModel", "Vielle Trompette Buzzing Dog Bridge Mechanism", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("chien_pressure", "Trompette String Tension", 0.05, 1.0, 0.6, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("bridge_lift", "Loose Foot Bridge Lift", 0.1, 2.0, 0.5, "mm", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("buzz_threshold", "Crank Acceleration Threshold", 0.01, 0.5, 0.12, "g", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("rosin_drag", "Wheel Rosin Viscosity", 0.1, 1.0, 0.45, "%", (255, 171, 0)))
        ),
        "WindchestAerodynamicsModel" => Box::new(
            GenericDspNodeUi::new("WindchestAerodynamicsModel", "Pipe Organ Windchest Pallet Valve & Reservoir", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reservoir_pressure", "Bellows Pressure", 400.0, 3000.0, 950.0, "Pa", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("valve_inertia", "Pallet Valve Inertia", 0.01, 0.5, 0.08, "s", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("turbulence_vortex", "Channel Turbulence", 0.0, 1.0, 0.25, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("pipe_drag", "Pipe Foot Flow Drag", 0.01, 0.5, 0.1, "", (0, 230, 118)))
        ),
        "AirReedAcousticModel" => Box::new(
            GenericDspNodeUi::new("AirReedAcousticModel", "Aeroacoustic Air-Reed Jet Stream Instability", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("blowing_velocity", "Jet Velocity", 5.0, 60.0, 25.0, "m/s", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("jet_angle", "Flue Jet Strike Angle", -30.0, 30.0, 0.0, "deg", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("lip_distance", "Utaguchi Lip Distance", 1.0, 15.0, 4.5, "mm", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("edge_vortex_gain", "Vortex Splitting Gain", 0.1, 3.0, 1.2, "", (0, 230, 118)))
        ),
        "DigitalWaveguideNode" => Box::new(
            GenericDspNodeUi::new("DigitalWaveguideNode", "Bidirectional Delay-Line Digital Waveguide Core", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("delay_line_len", "Waveguide Length Delay", 0.5, 50.0, 5.0, "ms", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_log("loss_filter_cutoff", "Loss Filter High Cut", 500.0, 20000.0, 6000.0, "Hz", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("dispersion_allpass", "Dispersion Allpass", -0.9, 0.9, 0.3, "", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("pickup_pos", "Acoustic Pickup Position", 0.01, 0.99, 0.2, "%", (0, 230, 118)))
        ),
        "WaveguideMesh2D" => Box::new(
            GenericDspNodeUi::new("WaveguideMesh2D", "2D Triangular Mesh Wave Propagation Surface", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("grid_damping", "Mesh Damping Loss", 0.001, 0.1, 0.01, "", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("tension", "Membrane Surface Tension", 0.1, 1.0, 0.7, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("boundary_reflection", "Boundary Reflection", 0.5, 0.999, 0.95, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("strike_point", "Impulse Strike Point", 0.0, 1.0, 0.5, "pos", (0, 230, 118)))
        ),
        "RotarySpeakerModel" => Box::new(
            GenericDspNodeUi::new("RotarySpeakerModel", "Leslie Dual-Rotor Doppler & Cabinet Diffraction", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("horn_rpm", "Treble Horn RPM", 0.0, 450.0, 380.0, "RPM", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("drum_rpm", "Bass Drum RPM", 0.0, 400.0, 340.0, "RPM", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("doppler_depth", "Doppler Pitch Shift Depth", 0.0, 1.0, 0.7, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_log("crossover_hz", "Cabinet Crossover", 200.0, 2000.0, 800.0, "Hz", (153, 102, 255)))
                .with_param(DspParamDescriptor::new_linear("drive", "Tube Preamp Saturation", 0.0, 12.0, 3.0, "dB", (255, 61, 113)))
        ),
        "StruckIdiophoneResonatorNode" => Box::new(
            GenericDspNodeUi::new("StruckIdiophoneResonatorNode", "Xylophone/Marimba Tuned Bar Modal Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("bar_material", "Bar Material", vec!["Rosewood (Marimba)".into(), "Aluminum (Vibraphone)".into(), "Bronze (Glockenspiel)".into(), "Synthetic Polymer".into()], 0, (255, 215, 0)))
                .with_param(DspParamDescriptor::new_int("modal_density", "Active Modal Partials", 2, 16, 6, "modes", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("decay_t60", "Bar Ring Decay Time", 0.2, 10.0, 2.5, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("strike_location", "Mallet Strike Node", 0.05, 0.95, 0.25, "pos", (0, 230, 118)))
        ),
        "MembranePercussionModel" => Box::new(
            GenericDspNodeUi::new("MembranePercussionModel", "2D Drumhead Membrane & Air Cavity Coupling", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("head_tension", "Drumhead Lug Tension", 0.1, 1.0, 0.7, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("rim_shot_coupling", "Rim-to-Center Coupling", 0.0, 1.0, 0.4, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("air_cavity_depth", "Shell Air Cavity Depth", 5.0, 50.0, 20.0, "cm", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("snare_buzz", "Bottom Snare Wire Buzz", 0.0, 1.0, 0.5, "%", (255, 61, 113)))
        ),
        "GlottalPulseNode" => Box::new(
            GenericDspNodeUi::new("GlottalPulseNode", "Rosenberg Glottal Flow Waveform Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("f0_pitch", "Vocal Pitch F0", 40.0, 1000.0, 130.0, "Hz", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("open_quotient", "Glottal Open Quotient (OQ)", 0.3, 0.9, 0.6, "", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("asymmetry_coeff", "Glottal Asymmetry", 0.5, 0.95, 0.75, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("aspiration_noise", "Turbulent Aspiration Noise", 0.0, 1.0, 0.1, "%", (153, 102, 255)))
        ),
        "HammerStrikeModel" => Box::new(
            GenericDspNodeUi::new("HammerStrikeModel", "Non-linear Felt Hammer Strike Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_mass", "Hammer Head Mass", 1.0, 20.0, 8.0, "g", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("felt_elasticity", "Felt Non-linear Exponent", 0.1, 5.0, 1.8, "p", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Key Strike Velocity", 0.1, 10.0, 3.5, "m/s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("contact_duration", "String Contact Duration", 0.5, 10.0, 2.5, "ms", (0, 230, 118)))
        ),
        "ToneholeGridModel" => Box::new(
            GenericDspNodeUi::new("ToneholeGridModel", "Woodwind Tonehole Lattice & Acoustic Radiation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_int("open_holes", "Open Finger Holes", 0, 12, 4, "holes", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_bool("register_key", "Register / Speaker Key Active", false, (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("lattice_impedance", "Tonehole Lattice Impedance", 0.1, 3.0, 1.0, "x", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("bell_radiation", "End Bell Radiation", 0.1, 2.0, 0.8, "x", (0, 230, 118)))
        ),
        "FrictionModel" => Box::new(
            GenericDspNodeUi::new("FrictionModel", "Stick-Slip Rosin Tribological Friction Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("normal_force", "Bow / Rosin Normal Force", 0.01, 5.0, 1.0, "N", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("relative_velocity", "Relative Velocity", 0.001, 2.0, 0.2, "m/s", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("static_friction", "Static Friction Coeff", 0.1, 1.5, 0.8, "", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("dynamic_friction", "Dynamic Friction Coeff", 0.05, 1.0, 0.4, "", (255, 61, 113)))
        ),
        "ModalResonator" => Box::new(
            GenericDspNodeUi::new("ModalResonator", "Universal Multi-Modal Resonator Filter Bank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("freq", "Modal Base Frequency", 50.0, 8000.0, 440.0, "Hz", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("q_factor", "Modal Q Factor", 1.0, 100.0, 30.0, "Q", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("decay_s", "Resonance Decay Time", 0.1, 10.0, 2.0, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_enum("structure", "Modal Partials Spectrum", vec!["Harmonic String".into(), "Inharmonic Bar".into(), "Circular Membrane".into(), "Stiff Beam".into()], 0, (153, 102, 255)))
        ),
        "DulcimerCimbalomModel" => Box::new(
            GenericDspNodeUi::new("DulcimerCimbalomModel", "Hammered Dulcimer & Cimbalom Wire Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_felt_hardness", "Plectrum/Felt Hardness", 0.1, 1.0, 0.65, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("course_unison_detune", "Course Unison Detune", 0.0, 25.0, 3.5, "cents", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("bridge_soundboard_gain", "Maple Bridge Coupling", 0.1, 3.0, 1.2, "x", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("damping_pedal", "Damper Bar Attenuation", 0.0, 1.0, 0.0, "%", (0, 230, 118)))
        ),
        "MbiraKalimbaModel" => Box::new(
            GenericDspNodeUi::new("MbiraKalimbaModel", "African Mbira / Kalimba Plucked Lamellophone", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tongue_length_mm", "Spring Steel Key Length", 30.0, 120.0, 65.0, "mm", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("gourd_resonator_q", "Calabash Gourd Resonator Q", 5.0, 50.0, 22.0, "Q", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("bottlecap_buzz", "Bottlecap Jingler Buzz", 0.0, 1.0, 0.45, "%", (255, 61, 113)))
                .with_param(DspParamDescriptor::new_linear("pluck_velocity", "Thumb Pluck Force", 0.1, 1.0, 0.7, "%", (255, 171, 0)))
        ),
        "MembranePlateModel" => Box::new(
            GenericDspNodeUi::new("MembranePlateModel", "Coupled 2D Membrane & Thin Plate Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("membrane_tension", "Membrane Radial Tension", 0.1, 1.0, 0.75, "%", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("plate_elastic_modulus", "Brass Plate Stiffness", 0.1, 5.0, 1.8, "GPa", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("air_gap_coupling", "Air Chamber Coupling", 0.01, 1.0, 0.6, "%", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("edge_damping", "Clamped Rim Damping", 0.0, 1.0, 0.2, "%", (0, 230, 118)))
        ),
        "MembraneResonatorNode" => Box::new(
            GenericDspNodeUi::new("MembraneResonatorNode", "2D Elastic Drumhead Modal Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("radial_strike_pos", "Radial Strike Radius", 0.0, 1.0, 0.35, "r/R", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("membrane_tension_n", "Radial Skin Tension", 50.0, 2000.0, 450.0, "N/m", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("decay_t60_s", "Kettle Decay Time (T60)", 0.2, 8.0, 2.4, "s", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("rim_shot_mix", "Rim Edge Excitation Mix", 0.0, 1.0, 0.15, "%", (255, 61, 113)))
        ),
        "SympatheticCouplingModel" => Box::new(
            GenericDspNodeUi::new("SympatheticCouplingModel", "Sympathetic String Matrix Energy Coupling", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_int("string_count", "Sympathetic Drone Strings", 4, 16, 11, "strings", (255, 215, 0)))
                .with_param(DspParamDescriptor::new_linear("coupling_matrix_k", "Bridge Transfer Matrix (K)", 0.01, 1.0, 0.45, "%", (0, 229, 255)))
                .with_param(DspParamDescriptor::new_linear("tarab_resonance_gain", "Tarab Resonance Boost", 0.0, 18.0, 6.0, "dB", (255, 171, 0)))
                .with_param(DspParamDescriptor::new_linear("decay_time_s", "Sympathetic Ring Time", 0.5, 12.0, 4.5, "s", (0, 230, 118)))
        ),
        "PluckedStringNode" => Box::new(
            GenericDspNodeUi::new("PluckedStringNode", "Karplus-Strong Plucked Waveguide String", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("freq", "Frequency", 20.0, 5000.0, 220.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("decay", "Decay Sustain", 0.8, 0.999, 0.98, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("brightness", "Pluck Brightness", 0.0, 1.0, 0.75, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pluck_pos", "Pluck Position", 0.01, 0.99, 0.25, "%", (249, 115, 22)))
        ),
        "Windchest" => Box::new(
            GenericDspNodeUi::new("Windchest", "Pipe Organ Windchest Reservoir & Pallet Valve Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wind_pressure_kpa", "Reservoir Air Pressure", 0.5, 5.0, 1.2, "kPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bellows_leak", "Bellows Air Leakage", 0.0, 0.5, 0.02, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("valve_transit_ms", "Pallet Valve Transit", 1.0, 30.0, 8.0, "ms", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("tremulant_depth", "Tremulant Pulsation", 0.0, 1.0, 0.0, "%", (16, 185, 129)))
        ),
        "CassottoChamber" => Box::new(
            GenericDspNodeUi::new("CassottoChamber", "Accordion Cassotto Wooden Tone Chamber & Shutter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("aperture", "Chamber Shutter Aperture", 0.0, 1.0, 0.85, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wood_warmth", "Wooden Body Warmth", 0.0, 2.0, 0.85, "x", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("transmission_loss_db", "Cassotto HF Attenuation", 0.0, 24.0, 7.5, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("profile", "Cassotto Acoustic Geometry", vec!["Doble Cassotto Bandoneon".into(), "Classical Concert Accordion".into(), "Vintage Bayan".into(), "Bavarian Musette".into()], 0, (99, 102, 241)))
        ),
        "AirReed" => Box::new(
            GenericDspNodeUi::new("AirReed", "Fluid-Dynamic Air-Reed Acoustic Flue Jet Exciter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jet_speed_ms", "Flue Jet Speed", 5.0, 80.0, 28.0, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("labium_dist_mm", "Labium Distance", 1.0, 15.0, 4.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lip_angle_deg", "Embouchure Angle", 0.0, 60.0, 25.0, "deg", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("vortex_noise", "Turbulent Breath Noise", 0.0, 0.5, 0.08, "%", (16, 185, 129)))
        ),
        "HammerStrike" => Box::new(
            GenericDspNodeUi::new("HammerStrike", "Felt Piano & Rhodes Hammer Nonlinear Contact Striker", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_mass_g", "Hammer Mass", 2.0, 25.0, 8.5, "g", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("felt_exponent_p", "Felt Elasticity Exponent", 1.5, 4.0, 2.8, "p", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Key Strike Velocity", 0.1, 10.0, 3.2, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("contact_loss", "Felt Hysteresis Loss", 0.0, 1.0, 0.12, "%", (16, 185, 129)))
        ),
        "ToneholeLattice" => Box::new(
            GenericDspNodeUi::new("ToneholeLattice", "Woodwind Tonehole Lattice Waveguide Scattering Matrix", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("open_ratio", "Keypad Open Ratio", 0.0, 1.0, 0.50, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chimney_height_mm", "Chimney Wall Height", 1.0, 10.0, 3.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hole_radius_mm", "Tonehole Radius", 2.0, 12.0, 5.0, "mm", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("radiation_loss", "Acoustic Radiation Loss", 0.01, 0.5, 0.15, "%", (16, 185, 129)))
        ),
        "SpruceSoundboard" => Box::new(
            GenericDspNodeUi::new("SpruceSoundboard", "Sitka Spruce Acoustic Soundboard Modal Radiation Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("plate_area_m2", "Radiating Surface Area", 0.1, 2.5, 0.85, "m²", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("grain_stiffness_gpa", "Spruce Grain Stiffness", 8.0, 20.0, 14.5, "GPa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wood_damping", "Internal Wood Damping", 0.005, 0.05, 0.018, "eta", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("bridge_coupling", "Bridge Energy Transfer", 0.1, 1.0, 0.65, "%", (16, 185, 129)))
        ),
        "TrompetteChienJunction" => Box::new(
            GenericDspNodeUi::new("TrompetteChienJunction", "Hurdy-Gurdy Chien Buzzing Bridge Nonlinear Contact", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wheel_force_n", "Wheel Rosin Force", 0.5, 10.0, 3.2, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chien_clearance_um", "Bridge Foot Clearance", 10.0, 500.0, 85.0, "µm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rosin_friction", "Rosin Dynamic Friction", 0.2, 1.2, 0.75, "µ", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("buzz_amplitude", "Buzz Rattle Intensity", 0.0, 1.0, 0.70, "%", (16, 185, 129)))
        ),
        "SympatheticResonatorMatrix" => Box::new(
            GenericDspNodeUi::new("SympatheticResonatorMatrix", "Multi-String Sympathetic Coupling & Raga Resonance Bank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("string_count", "Resonant String Count", 4.0, 24.0, 13.0, "strings", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("coupling_gain", "Bridge Cross-Coupling", 0.01, 0.50, 0.15, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_decay_s", "Sympathetic Ring Decay", 0.5, 15.0, 4.5, "s", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_enum("tuning_bank", "Raga Scale Preset", vec!["Bhairav".into(), "Yaman".into(), "Todi".into(), "Kafi".into(), "Bhairavi".into(), "Darbari".into(), "Chromatic 12".into(), "Quartertone 24".into()], 0, (16, 185, 129)))
        ),
        "JiBridgeJunction" => Box::new(
            GenericDspNodeUi::new("JiBridgeJunction", "Asian Zither Movable Ji Bridge Acoustic Scattering Matrix", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("position_fraction", "Bridge Position", 0.15, 0.90, 0.65, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transmission", "Sympathetic Bleed", 0.01, 0.50, 0.12, "%", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("reflection", "Boundary Reflection", 0.50, 0.99, 0.88, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("body_coupling", "Soundboard Coupling", 0.05, 0.80, 0.35, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("profile", "Bridge Material", vec!["Paulownia Hardwood".into(), "Hard Maple".into(), "Ivory Bone".into(), "Synthetic Resin".into()], 0, (16, 185, 129)))
        ),
        "PaulowniaSoundboardBody" => Box::new(
            GenericDspNodeUi::new("PaulowniaSoundboardBody", "Paulownia Wood Koto Soundboard 8-Mode Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wood_gain", "Soundboard Gain", 0.0, 2.0, 0.85, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("helmholtz_hz", "Cavity Air Resonance", 100.0, 350.0, 185.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("plate_q", "Arched Plate Q", 5.0, 50.0, 22.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tsume_brightness", "Tsume Pick Brightness", 0.0, 1.0, 0.60, "%", (236, 72, 153)))
        ),
        "PercussionMembrane" => Box::new(
            GenericDspNodeUi::new("PercussionMembrane", "Physical Modeling 2D Bessel Drum Membrane & Cavity", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("fundamental_hz", "Fundamental Pitch", 30.0, 600.0, 146.83, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("radial_strike_pos", "Radial Strike Position", 0.0, 1.0, 0.70, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("air_cavity_depth", "Kettle Air Cavity", 0.0, 1.0, 0.85, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tension_pitch_drop", "Tension Pitch Drop", 0.0, 1.0, 0.12, "%", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_enum("instrument", "Instrument Profile", vec!["Timpani Kettle".into(), "Concert Bass Drum".into(), "Snare Drum".into(), "Tom-Tom".into(), "Bongos / Congas".into(), "Djembe / Frame Drum".into()], 0, (16, 185, 129)))
        ),
        "StruckIdiophoneResonator" => Box::new(
            GenericDspNodeUi::new("StruckIdiophoneResonator", "Physical Modeling Struck Idiophone Resonator Bank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("fundamental_hz", "Fundamental Pitch", 40.0, 4000.0, 261.63, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mallet_hardness", "Mallet Hardness", 0.0, 1.0, 0.50, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tube_mix", "Resonator Tube Level", 0.0, 1.0, 0.45, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tube_q", "Resonator Tube Q", 2.0, 30.0, 12.0, "Q", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_enum("instrument", "Instrument Profile", vec!["Marimba Wood".into(), "Xylophone Rosewood".into(), "Vibraphone Aluminum".into(), "Steelpan Trinidad".into(), "Kalimba / Mbira".into(), "Glockenspiel Bell".into()], 0, (16, 185, 129)))
        ),
        "HurdyGurdySoundboxBody" => Box::new(
            GenericDspNodeUi::new("HurdyGurdySoundboxBody", "Hurdy-Gurdy Vielle 8-Mode Resonant Soundbox Body", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("body_gain", "Soundbox Radiation Gain", 0.0, 2.0, 0.90, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("helmholtz_hz", "Helmholtz Cavity Mode", 80.0, 250.0, 135.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("body_q", "Soundbox Resonance Q", 4.0, 40.0, 18.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wood_damping", "Maple/Spruce Wood Damping", 0.005, 0.08, 0.022, "eta", (236, 72, 153)))
        ),
        "SitarSoundboxBody" => Box::new(
            GenericDspNodeUi::new("SitarSoundboxBody", "Sitar Kaddu Gourd & Tabli Soundboard Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("resonance_gain", "Gourd Body Gain", 0.0, 2.0, 0.85, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("gourd_volume_l", "Gourd Cavity Volume", 5.0, 35.0, 18.5, "L", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tabli_q", "Tabli Plate Q", 5.0, 45.0, 20.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tumba_decay_s", "Tumba Ring Decay", 0.5, 8.0, 3.2, "s", (236, 72, 153)))
        ),
        "BridgeWaveCoupler" => Box::new(
            GenericDspNodeUi::new("BridgeWaveCoupler", "Multi-Port Bridge Wave Scattering & Impedance Coupler", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bridge_impedance", "Bridge Wave Impedance", 50.0, 1500.0, 420.0, "kg/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("unison_bleed", "Unison Cross-Coupling", 0.01, 0.80, 0.35, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("reflection", "Boundary Wave Reflection", 0.50, 0.999, 0.92, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("absorption", "Bridge Contact Damping", 0.001, 0.10, 0.015, "%", (236, 72, 153)))
        ),
        "JawariBridge" => Box::new(
            GenericDspNodeUi::new("JawariBridge", "Sitar Curved Jawari Bridge & Unilateral Obstacle Boundary", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("clearance_gap_mm", "Apex Clearance Gap", 0.01, 1.5, 0.18, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("curvature_c", "Obstacle Curvature", 20.0, 400.0, 120.0, "m^-1", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("contact_stiffness_k", "Contact Stiffness", 1.0e6, 5.0e8, 4.5e7, "N/m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("jiva_thread_pos", "Jiva Thread Position", 0.0, 1.0, 0.45, "%", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("jiva_damping", "Jiva Thread Damping", 0.05, 1.0, 0.35, "mu", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_enum("profile", "Bridge Profile", vec!["Deer-Horn Curved".into(), "Camel-Bone Sharp".into(), "Ebony Hardwood".into(), "Synthetic Delrin".into(), "Electric Flat".into(), "Open Resonant Gourd".into()], 0, (249, 115, 22)))
        ),
        "TineResonator" => Box::new(
            GenericDspNodeUi::new("TineResonator", "Physical Modeling Electromechanical Tine & Reed Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("frequency", "Fundamental Frequency", 20.0, 2000.0, 261.63, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hammer_hardness", "Hammer Tip Hardness", 0.0, 1.0, 0.50, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bark_drive", "Inductive Bark Drive", 0.0, 1.0, 0.50, "%", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("air_gap_mm", "Pickup Air Gap", 0.4, 6.0, 1.8, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonebar_coupling", "Tonebar Mass Coupling", 0.0, 1.0, 0.65, "%", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("feedback_gain", "Sustain Feedback Gain", 0.90, 0.9999, 0.994, "%", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_enum("model", "Resonator Model", vec!["Rhodes Tine".into(), "Wurlitzer Reed".into()], 0, (236, 72, 153)))
        ),
        "FrictionWheelExciter" => Box::new(
            GenericDspNodeUi::new("FrictionWheelExciter", "Continuous Rosined Wheel Friction Exciter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("angular_velocity", "Crank Angular Velocity", 0.0, 12.56, 6.28, "rad/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wheel_pressure", "Normal Wheel Pressure", 0.01, 1.0, 0.70, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rosin_adhesion", "Rosin Adhesion Stickiness", 0.1, 1.0, 0.85, "%", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("wrist_acceleration", "Coup de Poignet Pulse", 0.0, 10.0, 0.0, "rad/s2", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("wheel_radius_m", "Wheel Outer Radius", 0.03, 0.15, 0.07, "m", (245, 158, 11)))
        ),
        "SnareRattleModel" => Box::new(
            GenericDspNodeUi::new("SnareRattleModel", "Non-Linear Snare Wire Rattle & Head Coupling", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("snare_tension", "Snare Wire Strain Tension", 0.0, 1.0, 0.50, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("snare_buzz_decay", "Wire Rattle Decay Rate", 0.80, 0.999, 0.992, "%", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("snare_threshold", "Chatter Collision Threshold", 0.001, 0.50, 0.05, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("buzz_gain", "Snare Buzz Level", 0.0, 2.0, 1.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("enabled", "Strainer Engaged", vec!["Off (Disengaged)".into(), "On (Engaged)".into()], 1, (16, 185, 129)))
        ),
        "ChikariDroneBank" => Box::new(
            GenericDspNodeUi::new("ChikariDroneBank", "4-String Rhythmic Chikari Drone Strummer", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("root_hz", "Kharaj Sa Root Pitch", 60.0, 300.0, 130.81, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strum_speed", "Mizrab Strum Stagger", 0.5, 10.0, 3.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("drone_resonance", "Drone Loop Resonance", 0.90, 0.999, 0.994, "%", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("chikari_gain", "Chikari Master Level", 0.0, 2.0, 0.85, "%", (239, 68, 68)))
        ),
        "ArmonicaChassisResonator" => Box::new(
            GenericDspNodeUi::new("ArmonicaChassisResonator", "Glass Armonica Mahogany Casing & Water Trough Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("master_chassis_gain", "Chassis Radiation Level", 0.0, 2.0, 0.75, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("helmholtz_hz", "Casing Helmholtz Mode", 80.0, 250.0, 135.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("soundboard_hz", "Soundboard Flexure Mode", 150.0, 450.0, 280.0, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_log("water_trough_hz", "Water Trough Fluid Mode", 300.0, 800.0, 510.0, "Hz", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_log("spindle_bearing_hz", "Spindle Bearing Mode", 500.0, 1500.0, 920.0, "Hz", (239, 68, 68)))
        ),
        "ClavinetAnvilModel" => Box::new(
            GenericDspNodeUi::new("ClavinetAnvilModel", "Clavinet Rubber Anvil Hammer Impact Compliance", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hardness", "Rubber Anvil Hardness", 0.0, 1.0, 0.80, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("velocity", "Strike Velocity", 0.0, 1.0, 0.85, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("exponent", "Contact Exponent", 1.0, 3.0, 1.60, "p", (245, 158, 11)))
        ),
        "WetStickSlipExciter" => Box::new(
            GenericDspNodeUi::new("WetStickSlipExciter", "Wet-Finger / Suede-Wand Rim Friction Exciter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wand_speed_rad_s", "Rotational Rubbing Speed", 0.0, 18.84, 2.5, "rad/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("normal_force_n", "Normal Contact Force", 0.01, 3.0, 0.45, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("moisture_film", "Moisture Lubrication", 0.1, 1.0, 0.85, "%", (249, 115, 22)))
                .with_param(DspParamDescriptor::new_linear("rim_radius_m", "Bowl Outer Rim Radius", 0.02, 0.40, 0.10, "m", (245, 158, 11)))
        ),
        "YarnDamper" => Box::new(
            GenericDspNodeUi::new("YarnDamper", "Clavinet Wool Yarn Key-Release Damper & Thud", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("damping_amount", "Wool Yarn Damping Ratio", 0.0, 1.0, 0.80, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("thud_volume", "Key-Release Clunk Level", 0.0, 2.0, 0.75, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("thud_decay", "Damper Thud Decay Slew", 0.70, 0.99, 0.90, "%", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_log("thud_freq", "Damper Thud Pitch", 100.0, 800.0, 320.0, "Hz", (245, 158, 11)))
        ),
        "GrandPianoFeltHammer" => Box::new(
            GenericDspNodeUi::new("GrandPianoFeltHammer", "Nonlinear Felt Hammer Contact Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("nonlin_stiffness", "Nonlinear Felt Stiffness", 1.0, 5.0, 2.5, "p", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hysteresis_loss", "Hysteresis Damping Loss", 0.0, 1.0, 0.35, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Hammer Strike Velocity", 0.0, 127.0, 80.0, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("una_corda_shift", "Una Corda Felt Shift", 0.0, 1.0, 0.0, "%", (99, 102, 241)))
        ),
        "SpruceSoundboardMode" => Box::new(
            GenericDspNodeUi::new("SpruceSoundboardMode", "Sitka Spruce Soundboard Orthotropic 2D Mode", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("modal_frequency", "Resonant Mode Frequency", 50.0, 2000.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("modal_q", "Soundboard Resonance Q", 1.0, 50.0, 15.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bridge_impedance", "Bridge Impedance Coupling", 0.1, 10.0, 2.0, "Z", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wood_loss_factor", "Spruce Grain Damping Loss", 0.001, 0.05, 0.015, "", (99, 102, 241)))
        ),
        "ToneholeJunction" => Box::new(
            GenericDspNodeUi::new("ToneholeJunction", "3-Port Acoustic Waveguide Tonehole Junction", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hole_radius", "Tonehole Bore Radius", 0.001, 0.02, 0.005, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("open_fraction", "Hole Open Fraction", 0.0, 1.0, 1.0, "%", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("radiation_shunting", "Acoustic Shunting Impedance", 0.1, 5.0, 1.0, "z", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chimney_height", "Tonehole Chimney Height", 0.001, 0.01, 0.003, "m", (99, 102, 241)))
        ),
        "CassottoBiquad" => Box::new(
            GenericDspNodeUi::new("CassottoBiquad", "Accordion Cassotto Wooden Chamber Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("chamber_cutoff", "Chamber Resonance Cutoff", 200.0, 5000.0, 950.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cavity_resonance_q", "Cavity Resonance Q", 0.5, 10.0, 2.8, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chamber_depth_atten", "Cassotto Tone Attenuation", 0.0, 18.0, 6.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wood_warmth", "Cavity Wooden Warmth", 0.0, 1.0, 0.70, "%", (99, 102, 241)))
        ),
        "AllpassDispersionStage" => Box::new(
            GenericDspNodeUi::new("AllpassDispersionStage", "String Stiffness Inharmonic Dispersion Allpass", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("dispersion_coeff", "Dispersion Warp Coefficient", -0.99, 0.99, 0.45, "", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pole_radius", "Filter Pole Radius", 0.50, 0.999, 0.92, "", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("inharmonic_warp", "Stiffness Inharmonicity Warp", 0.0, 1.0, 0.35, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stages", "Allpass Stage Count", 1.0, 16.0, 4.0, "stg", (99, 102, 241)))
        ),
        "ClavinetVoice" => Box::new(
            GenericDspNodeUi::new("ClavinetVoice", "Electromechanical Tangent String Clavinet Voice", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pickup_balance", "Pickup Neck/Bridge Blend", 0.0, 1.0, 0.50, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("pickup_phase", "Pickup Phase Relationship", vec!["In-Phase".into(), "Reverse Phase".into()], 0, (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("pluck_hardness", "Hammer Strike Hardness", 0.0, 1.0, 0.60, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("string_damping", "Yarn Damper Decay", 0.1, 5.0, 1.2, "s", (239, 68, 68)))
        ),
        "MalletStrikeGenerator" => Box::new(
            GenericDspNodeUi::new("MalletStrikeGenerator", "Hertzian Contact Mallet Strike Generator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mallet_hardness", "Mallet Tip Hardness", 0.0, 1.0, 0.50, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mallet_mass", "Effective Mallet Mass", 0.005, 0.15, 0.035, "kg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Impact Velocity", 0.1, 10.0, 3.5, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("contact_damping", "Tip Contact Damping Slew", 0.0, 1.0, 0.25, "%", (99, 102, 241)))
        ),
        "DamperClunk" => Box::new(
            GenericDspNodeUi::new("DamperClunk", "Grand Piano Damper Rail Mechanical Impact Noise", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("thud_gain", "Damper Clunk Transient Gain", 0.0, 1.0, 0.40, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("thud_decay", "Damper Felt Decay Time", 10.0, 300.0, 65.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("thud_pitch_hz", "Body Clunk Fundamental", 60.0, 400.0, 140.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pedal_down_resonance", "Damper Rail Acoustic Coupling", 0.0, 1.0, 0.50, "%", (99, 102, 241)))
        ),
        "TarabStringResonator" => Box::new(
            GenericDspNodeUi::new("TarabStringResonator", "Indian Classical Tarab Sympathetic String Bank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("coupling_strength", "Sympathetic Coupling Strength", 0.0, 1.0, 0.45, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("resonance_decay", "Sympathetic String Decay", 0.5, 12.0, 4.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("string_count", "Resonant String Count", 4.0, 16.0, 11.0, "str", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("chromatic_detune", "Microtonal Raga Detune", -50.0, 50.0, 0.0, "cents", (99, 102, 241)))
        ),
        "SitarGourdBody" => Box::new(
            GenericDspNodeUi::new("SitarGourdBody", "Calabash Gourd & Tabli Soundbox Cavity Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("gourd_volume", "Gourd Cavity Volume", 0.5, 10.0, 3.2, "L", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("helmholtz_freq", "Helmholtz Cavity Peak", 80.0, 350.0, 165.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tabli_stiffness", "Tabli Wooden Soundboard Stiffness", 0.1, 5.0, 1.4, "N/m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("acoustic_radiation", "Cavity Aperture Radiation Gain", 0.0, 1.0, 0.80, "%", (99, 102, 241)))
        ),
        "PianoStringWaveguide" => Box::new(
            GenericDspNodeUi::new("PianoStringWaveguide", "Dual-Polarization Orthogonal Piano Waveguide", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("horizontal_freq", "Horizontal Polarization Fundamental", 20.0, 4000.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vertical_detune_cents", "Vertical Polarization Split Detune", -10.0, 10.0, 0.8, "cents", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("loss_filter_decay", "String Internal Viscous Loss", 0.5, 30.0, 8.0, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("longitudinal_coupling", "Longitudinal Phantom Tone Gain", 0.0, 0.5, 0.08, "%", (239, 68, 68)))
        ),
        "PianoDispersionAllpass" => Box::new(
            GenericDspNodeUi::new("PianoDispersionAllpass", "Cascaded Inharmonicity Allpass Filter Network", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("inharmonicity_b", "Piano String Inharmonicity B-Factor", 0.00001, 0.005, 0.0003, "", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("allpass_corner_freq", "Dispersion Corner Frequency", 200.0, 8000.0, 1800.0, "Hz", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("cascade_depth", "Allpass Filter Cascade Depth", 1.0, 12.0, 4.0, "ord", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("stretch_tuning_compensation", "Stretch Tuning Offset", -50.0, 50.0, 5.0, "cents", (16, 185, 129)))
        ),
        "ClavinetFilterBank" => Box::new(
            GenericDspNodeUi::new("ClavinetFilterBank", "Hohner Clavinet D6 4-Rocker Analog Filter Bank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("switch_brilliant", "Brilliant High-Pass Filter", vec!["OFF".into(), "ON".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("switch_treble", "Treble Band-Pass Filter", vec!["OFF".into(), "ON".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("switch_medium", "Medium Low-Pass Filter", vec!["OFF".into(), "ON".into()], 0, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("switch_soft", "Soft High-Cut Filter", vec!["OFF".into(), "ON".into()], 0, (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("output_trim_db", "Filter Bank Output Trim", -12.0, 6.0, 0.0, "dB", (16, 185, 129)))
        ),
        "HurdyGurdyBodyMode" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyBodyMode", "Lute/Guitar Resonant Cavity Hurdy-Gurdy Body", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("soundbox_resonance", "Hurdy-Gurdy Soundbox Formant", 150.0, 1200.0, 380.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("modal_damping", "Rib and Table Damping Factor", 0.01, 0.30, 0.08, "", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wheel_chassis_coupling", "Resin Wheel Mechanical Coupling", 0.0, 1.0, 0.65, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drone_acoustic_gain", "Sympathetic Drone Cavity Blend", 0.0, 1.0, 0.50, "%", (99, 102, 241)))
        ),
        "KotoDispersionFilter" => Box::new(
            GenericDspNodeUi::new("KotoDispersionFilter", "Japanese Koto Silk String Dispersion & Oshide Bend", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("ji_bridge_stiffness", "Ji Movable Bridge Impedance", 0.1, 10.0, 2.5, "Z", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("silk_dispersion", "Silk / Tetron String Dispersion", 0.0, 1.0, 0.40, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("left_hand_bend_semitones", "Oshide Left-Hand Pitch Bend", 0.0, 4.0, 0.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bridge_friction_damping", "Bridge Contact Friction Loss", 0.001, 0.1, 0.02, "", (99, 102, 241)))
        ),
        "GrandPianoStringDuplexCoupler" => Box::new(
            GenericDspNodeUi::new("GrandPianoStringDuplexCoupler", "Steinway Aliquot Tuned Duplex Scaling Coupler", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("aliquot_scale_blend", "Aliquot Sympathetic Shimmer", 0.0, 1.0, 0.40, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bridge_bleed_gain", "Bridge Bleed Coupling Gain", 0.0, 1.0, 0.25, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("duplex_cutoff_hz", "Duplex High-Pass Cutoff", 1000.0, 12000.0, 3500.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("unmuted_resonance_q", "Aliquot Resonance Q", 1.0, 40.0, 18.0, "Q", (99, 102, 241)))
        ),
        "BellowsDynamicsCoupler" => Box::new(
            GenericDspNodeUi::new("BellowsDynamicsCoupler", "Pneumatic Bellows Air Chamber Aeroacoustic Coupler", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bellows_pressure_kpa", "Air Chamber Bellows Pressure", 0.1, 5.0, 1.2, "kPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("reed_displacement_limit", "Tongue Displacement Limit", 0.1, 2.0, 1.0, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pressure_hysteresis", "Bellows Motion Hysteresis", 0.0, 1.0, 0.30, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("acoustic_cavity_feed", "Chamber Air Feed Resonance", 0.0, 1.0, 0.60, "%", (99, 102, 241)))
        ),
        "BesselMembraneMode" => Box::new(
            GenericDspNodeUi::new("BesselMembraneMode", "2D Circular Drumhead Bessel Vibration Mode", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("freq_hz", "Modal Frequency", 20.0, 2000.0, 100.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("t60_sec", "Decay Time T60", 0.05, 10.0, 2.0, "s", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("amplitude", "Excitation Amplitude", 0.0, 1.0, 1.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("radial_order", "Radial Nodal Circle (n)", vec!["n=1 (Fundamental)".into(), "n=2 (First Overtone)".into(), "n=3 (Second Overtone)".into(), "n=4 (High Mode)".into()], 0, (245, 158, 11)))
        ),
        "KotoStringVoice" => Box::new(
            GenericDspNodeUi::new("KotoStringVoice", "Japanese Koto Silk String Waveguide Voice", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("nominal_freq_hz", "Open String Fundamental", 50.0, 1500.0, 261.63, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("oshi_ite_force_n", "Oshi-ite Left-Hand Force", 0.0, 50.0, 0.0, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hiki_iro_release", "Hiki-iro Pulling Release", 0.0, 1.0, 0.0, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loop_damping", "Silk String Damping", 0.001, 0.10, 0.015, "", (99, 102, 241)))
        ),
        "HurdyGurdyStringVoice" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyStringVoice", "Hurdy-Gurdy Bowed Friction Waveguide Voice", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("nominal_freq_hz", "Open String Fundamental", 50.0, 2000.0, 293.66, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tangent_semitone", "Tangent Key Offset", -12.0, 24.0, 0.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("loop_damping", "Gut String Loop Damping", 0.90, 0.999, 0.985, "", (99, 102, 241)))
                .with_param(DspParamDescriptor::new_linear("wheel_contact_n", "Wheel Down-Bearing Contact", 0.1, 10.0, 2.5, "N", (245, 158, 11)))
        ),
        "GlassArmonicaBowl" => Box::new(
            GenericDspNodeUi::new("GlassArmonicaBowl", "Franklin Glass Armonica Quartz Bowl", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("nominal_freq_hz", "Bowl Resonant Pitch", 100.0, 3000.0, 523.25, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("touch_force_n", "Wet Finger Touch Force", 0.02, 2.5, 0.40, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bowl_radius_m", "Bowl Hemispherical Radius", 0.04, 0.20, 0.10, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("water_damping", "Water Bath Viscous Damping", 0.0, 1.0, 0.25, "%", (99, 102, 241)))
        ),
        "FreeReedOscillator" => Box::new(
            GenericDspNodeUi::new("FreeReedOscillator", "Aeroelastic Free-Reed Tongue Oscillation & Pitch Sag", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reed_stiffness", "Reed Tongue Stiffness", 0.5, 3.0, 1.2, "k", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pressure_diff_pa", "Bellows Pressure Difference", 10.0, 2500.0, 450.0, "Pa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pitch_sag_cents", "Aeroelastic Pitch Sag", 0.0, 35.0, 8.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("stroke_mode", "Bellows Stroke Direction", vec!["Push (Compressing)".into(), "Pull (Expanding)".into()], 0, (99, 102, 241)))
        ),
        "PipeOrganStops" => Box::new(
            GenericDspNodeUi::new("PipeOrganStops", "Classical 8-Stop Pipe Organ Registration Console", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("principal_8", "Principal 8' Diapason", vec!["Off".into(), "On".into()], 1, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("bourdon_16", "Bourdon 16' Sub-Bass", vec!["Off".into(), "On".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_enum("octave_4", "Octave 4' Prestant", vec!["Off".into(), "On".into()], 1, (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("mixture_iv", "Fourniture Mixture IV", vec!["Off".into(), "On".into()], 1, (99, 102, 241)))
        ),
        "BodyResonatorMode" => Box::new(
            GenericDspNodeUi::new("BodyResonatorMode", "2nd-Order Resonant Bandpass Acoustic Body Formant", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("freq_hz", "Formant Peak Frequency", 20.0, 5000.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("q", "Resonance Quality Factor Q", 0.5, 50.0, 10.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gain", "Modal Radiance Gain", 0.0, 4.0, 1.0, "x", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("body_type", "Acoustic Body Type", vec!["Violin Stradivarius".into(), "Cello Montagnana".into(), "Acoustic Dreadnought".into(), "Archtop Jazz Guitar".into()], 0, (99, 102, 241)))
        ),
        "SitarStringWaveguide" => Box::new(
            GenericDspNodeUi::new("SitarStringWaveguide", "Digital Waveguide Baj Tar Playing String with Dispersion", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("loop_gain", "String Loop Reflection Gain", 0.90, 0.9999, 0.996, "", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("loss_cutoff_coeff", "HF Loss Filter Cutoff", 0.05, 0.95, 0.40, "", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispersion_allpass", "Stiffness Dispersion Warp", -0.99, 0.99, -0.42, "", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mizrab_pluck_sharpness", "Mizrab Wire Plectrum Sharpness", 0.0, 1.0, 0.70, "%", (99, 102, 241)))
        ),
        "GrandPianoVoice" => Box::new(
            GenericDspNodeUi::new("GrandPianoVoice", "Polyphonic Coupled 3-Unison Grand Piano String Voice", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("prompt_t60", "Prompt Initial Decay T60", 0.5, 8.0, 2.2, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("aftersound_t60", "Aftersound Sustained T60", 2.0, 30.0, 14.0, "s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("inharmonicity_b", "Inharmonicity B-Factor", 0.00001, 0.005, 0.00018, "", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("unison_detune_cents", "Trichord Unison Detuning", 0.0, 3.0, 0.75, "cents", (99, 102, 241)))
        ),
        "HurdyGurdyDispersionFilter" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyDispersionFilter", "Hurdy-Gurdy Rosined Gut String Inharmonic Dispersion Filter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("dispersion_warp", "Stiffness Dispersion Warp", -0.99, 0.99, -0.35, "", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("string_stiffness", "Gut String Inharmonic Stiffness", 0.0, 1.0, 0.45, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("loss_cutoff", "High-Frequency Loss Cutoff", 0.05, 0.95, 0.50, "", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tangent_damping", "Key Tangent Contact Loss", 0.0, 1.0, 0.15, "%", (99, 102, 241)))
        ),
        "BellowsGestureEngine" => Box::new(
            GenericDspNodeUi::new("BellowsGestureEngine", "Aeroacoustic Bellows Push-Pull Pressure & Trajectory Planner", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("bellows_pressure_pa", "Bellows Pressure", 50.0, 3000.0, 850.0, "Pa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("push_pull_symmetry", "Push-Pull Balance", -1.0, 1.0, 0.0, "bal", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("airflow_rate", "Volumetric Airflow", 0.0, 120.0, 35.0, "L/min", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("bellows_shake_accel", "Fast Bellows Shaking", false, (16, 185, 129)))
        ),
        "BowingGestureEngine" => Box::new(
            GenericDspNodeUi::new("BowingGestureEngine", "Dynamic Bowing Articulation Gesture Timeline & Trajectory Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bow_velocity_mps", "Transverse Bow Velocity", -2.0, 2.0, 0.35, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("bow_force_n", "Normal Clamping Force", 0.05, 5.0, 0.85, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bridge_proximity_beta", "Bridge Proximity Beta", 0.02, 0.50, 0.12, "beta", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("rosin_adhesion", "Rosin Stick-Slip Adhesion", true, (16, 185, 129)))
        ),
        "ClavinetGestureEngine" => Box::new(
            GenericDspNodeUi::new("ClavinetGestureEngine", "Electro-Acoustic Clavinet Key Strike & Pickup Gesture Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Hammer Strike Velocity", 0.0, 1.0, 0.75, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("release_damping_ms", "Yarn Damper Decay", 5.0, 300.0, 45.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pickup_balance", "Pickup Neck/Bridge Mix", 0.0, 1.0, 0.50, "bal", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("phase_reverse_switch", "Pickup Phase Inversion", false, (16, 185, 129)))
        ),
        "EpGestureEngine" => Box::new(
            GenericDspNodeUi::new("EpGestureEngine", "Electric Piano Tine Kinematics & Escapement Gesture Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tine_strikeline", "Tine Strikeline Position", 0.0, 1.0, 0.55, "pos", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("escapement_distance_mm", "Escapement Let-off Gap", 0.5, 8.0, 2.2, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pickup_distance_mm", "Pickup Pole Gap", 0.5, 10.0, 1.8, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("damper_felt_slap", "Damper Felt Slap Transient", true, (16, 185, 129)))
        ),
        "GlassGestureEngine" => Box::new(
            GenericDspNodeUi::new("GlassGestureEngine", "Glass Armonica Friction Orbit & Acoustic Wet-Slip Exciter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("orbital_pressure_kpa", "Finger Contact Pressure", 0.1, 50.0, 4.5, "kPa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spindle_rpm", "Spindle Rotation Speed", 30.0, 300.0, 115.0, "RPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("water_rim_damping", "Water Film Edge Damping", 0.0, 1.0, 0.15, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("slip_stick_chaos", "Stick-Slip Micro-Chaos", true, (16, 185, 129)))
        ),
        "GrandPianoGestureEngine" => Box::new(
            GenericDspNodeUi::new("GrandPianoGestureEngine", "Concert Grand Piano Escapement, Pedaling & Kinematics Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("damper_lift_pos", "Damper Half-Pedal Lift", 0.0, 1.0, 0.0, "lift", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("una_corda_shift", "Una Corda Soft Shift", 0.0, 1.0, 0.0, "shift", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hammer_felt_hardness", "Felt Hammer Hardness", 0.1, 1.0, 0.65, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("sympathetic_bleed_enable", "Sympathetic Soundboard Bleed", true, (16, 185, 129)))
        ),
        "HurdyGurdyGestureEngine" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyGestureEngine", "Vielle à Roue Crank Wheel & Trompette Chien Gesture Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("crank_wheel_rpm", "Crank Wheel Speed", 20.0, 240.0, 78.0, "RPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("chien_accent_force", "Coup-de-Poignet Force", 0.1, 10.0, 2.4, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("resin_friction_coeff", "Rosin Stick-Slip Coeff", 0.1, 1.0, 0.68, "coeff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("buzzing_bridge_active", "Chien Buzzing Bridge Active", true, (16, 185, 129)))
        ),
        "KotoGestureEngine" => Box::new(
            GenericDspNodeUi::new("KotoGestureEngine", "Traditional 13-String Koto Plectrum & Oshi-de Gesture Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("oshi_de_pull_cents", "Oshi-de Pitch Pull", 0.0, 400.0, 0.0, "cents", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tsume_strike_angle", "Tsume Plectrum Angle", 15.0, 90.0, 45.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ji_bridge_offset_mm", "Ji Bridge Position Offset", -30.0, 30.0, 0.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("tremolo_chirashizume", "Chirashizume Tremolo", false, (16, 185, 129)))
        ),
        "MalletGestureEngine" => Box::new(
            GenericDspNodeUi::new("MalletGestureEngine", "Percussion Mallet Strike Hardness & Motor Tremolo Gesture Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mallet_hardness", "Mallet Head Hardness", 0.1, 1.0, 0.55, "hard", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_node_offset", "Bar Strike Node Offset", 0.0, 0.5, 0.15, "pos", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("motor_fan_speed_hz", "Vibraphone Motor Speed", 0.0, 10.0, 4.2, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("damper_pedal_down", "Sustain Felt Damper Bar", false, (16, 185, 129)))
        ),
        "PipeOrganGestureEngine" => Box::new(
            GenericDspNodeUi::new("PipeOrganGestureEngine", "Tracker Action Pipe Organ Valve Acceleration & Pressure Drop Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("key_tracker_speed", "Tracker Action Velocity", 10.0, 500.0, 120.0, "mm/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("windchest_reservoir_pa", "Windchest Pressure", 200.0, 2500.0, 850.0, "Pa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("pipe_onset_chuff_ms", "Flue Speech Chuff Delay", 2.0, 80.0, 18.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("tremulant_active", "Organ Tremulant Valve", false, (16, 185, 129)))
        ),
        "PluckGestureEngine" => Box::new(
            GenericDspNodeUi::new("PluckGestureEngine", "Acoustic Pluck Dynamics, Plectrum Angle & String Release Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pluck_position_beta", "Pluck Position Beta", 0.05, 0.50, 0.18, "beta", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("pluck_force_n", "Initial Pluck Force", 0.1, 15.0, 2.5, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("nail_vs_flesh_ratio", "Nail vs Flesh Balance", 0.0, 1.0, 0.40, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("snap_release_bartok", "Bartók Snap Pizzicato", false, (16, 185, 129)))
        ),
        "ShakuhachiGestureEngine" => Box::new(
            GenericDspNodeUi::new("ShakuhachiGestureEngine", "Bamboo Shakuhachi Embouchure Meri/Kari & Muraiki Gesture Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("embouchure_tilt_cents", "Meri/Kari Chin Tilt", -300.0, 100.0, 0.0, "cents", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("breath_blowing_kpa", "Blowing Breath Pressure", 0.1, 10.0, 1.8, "kPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("muraiki_burst_depth", "Muraiki Breath Burst", 0.0, 1.0, 0.15, "burst", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("utaguchi_split_resonance", "Utaguchi Edge Splitting", true, (16, 185, 129)))
        ),
        "SitarGestureEngine" => Box::new(
            GenericDspNodeUi::new("SitarGestureEngine", "Hindustani Sitar Mizrab Stroke, Meend Deflection & Chikari Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("meend_pull_semitones", "Meend Lateral Pull", 0.0, 7.0, 0.0, "st", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mizrab_stroke_velocity", "Mizrab Stroke Velocity", 0.0, 1.0, 0.70, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("jawari_buzz_depth", "Jawari Buzz Curvature", 0.0, 1.0, 0.85, "buzz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("chikari_drone_accent", "Chikari High Drone Accent", false, (16, 185, 129)))
        ),
        "WoodwindFingeringEngine" => Box::new(
            GenericDspNodeUi::new("WoodwindFingeringEngine", "Acoustic Woodwind Tonehole Lattice & Cross-Fingering Matrix", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("open_toneholes_mask", "Toneholes Bitmask (0-63)", 0.0, 63.0, 0.0, "mask", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("register_vent_state", "Register Key Vent Ratio", 0.0, 1.0, 0.0, "vent", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("finger_transition_ms", "Finger Transition Slew", 1.0, 150.0, 22.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("cross_fingering_shading", "Fork Cross-Fingering Shading", true, (16, 185, 129)))
        ),
        "KarplusStrongString" => Box::new(
            GenericDspNodeUi::new("KarplusStrongString", "Karplus-Strong Waveguide Physical String Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("frequency_hz", "String Fundamental", 20.0, 4000.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("decay_damping", "Loop Sustain Decay", 0.01, 0.999, 0.985, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pluck_position", "Pluck Point Ratio", 0.01, 0.99, 0.18, "pos", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("string_stiffness", "Inharmonic Stiffness", 0.0, 0.5, 0.05, "stiff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("dual_polarization", "Dual Plane Polarization", true, (16, 185, 129)))
        ),
        "TonebarCoupling" => Box::new(
            GenericDspNodeUi::new("TonebarCoupling", "Electric Piano Tonebar Mechanical Coupling & Dispersion", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tonebar_mass_ratio", "Tonebar Mass Ratio", 1.0, 20.0, 8.5, "mass", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("coupling_stiffness", "Mounting Block Stiffness", 0.01, 1.0, 0.42, "k", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_bleed_db", "Sympathetic Bleed", -60.0, -6.0, -24.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_log("grommet_loss_factor", "Neoprene Grommet Loss", 0.01, 5.0, 0.25, "loss", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("phase_cancellation_sync", "Antipodal Phase Sync", true, (16, 185, 129)))
        ),
        "InductivePickup" => Box::new(
            GenericDspNodeUi::new("InductivePickup", "Variable-Reluctance Electromagnetic Pickup Transducer", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("air_gap_mm", "Pole Piece Air Gap", 0.5, 10.0, 2.0, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pole_curvature", "Field Gradient Curvature", 0.1, 2.0, 1.0, "curve", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("coil_inductance_henry", "Coil Inductance", 0.5, 10.0, 2.8, "H", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_log("cable_capacitance_pf", "Cable Capacitance", 50.0, 2000.0, 350.0, "pF", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("eddy_current_damping", "Eddy Current Softening", true, (16, 185, 129)))
        ),
        "HammerModel" => Box::new(
            GenericDspNodeUi::new("HammerModel", "Nonlinear Strike Contact Dynamic Hammer Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("hammer_stiffness_p", "Hertzian Stiffness K", 10000.0, 1000000000.0, 5000000.0, "N/m^p", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("nonlinear_exponent_p", "Force Exponent P", 1.5, 4.0, 2.5, "exp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("viscoelastic_hysteresis", "Viscoelastic Hysteresis", 0.0, 1.0, 0.35, "mu", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hammer_mass_grams", "Striking Tip Mass", 0.5, 25.0, 3.2, "g", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("una_corda_felt_shift", "Soft Felt Shift", false, (16, 185, 129)))
        ),
        "FreeReedVoice" => Box::new(
            GenericDspNodeUi::new("FreeReedVoice", "Free-Reed Acoustic Voice Model with Bellows & Variable Tongue Excitation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reed_frequency_hz", "Reed Fundamental Freq", 20.0, 5000.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bellows_pressure_kpa", "Bellows Wind Pressure", 0.0, 10.0, 3.5, "kPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tongue_damping_ratio", "Tongue Loss Damping", 0.001, 0.1, 0.015, "zeta", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chamber_acoustic_q", "Resonant Chamber Q", 1.0, 50.0, 12.0, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reed_asymmetry_factor", "Flow Asymmetry Factor", 0.0, 1.0, 0.35, "asym", (16, 185, 129)))
        ),
        "ArmonicaChassisMode" => Box::new(
            GenericDspNodeUi::new("ArmonicaChassisMode", "Glass Armonica Spindle Chassis Mode & Water Bath Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("spindle_angular_vel_rpm", "Spindle Speed", 10.0, 240.0, 60.0, "RPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("water_bath_damping", "Water Bath Damping", 0.01, 1.0, 0.25, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chassis_resonance_hz", "Chassis Center Freq", 40.0, 600.0, 185.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("friction_wetness_factor", "Finger Wetness Coupling", 0.0, 1.0, 0.80, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mechanical_bearing_rumble", "Bearing Rumble Noise", -60.0, 0.0, -36.0, "dB", (16, 185, 129)))
        ),
        "PaulowniaBodyMode" => Box::new(
            GenericDspNodeUi::new("PaulowniaBodyMode", "Koto Paulownia Wood Soundboard Modal Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wood_stiffness_longitudinal", "Grain Wood Stiffness", 0.5, 3.0, 1.25, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cavity_air_resonance_hz", "Cavity Air Resonance", 80.0, 400.0, 210.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundboard_loss_damping", "Soundboard Loss Damping", 0.005, 0.2, 0.045, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ji_bridge_coupling_gain", "Ji Bridge Transmittance", 0.0, 1.0, 0.85, "gain", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("modal_dispersion_tilt", "Modal Spectrum Tilt", -12.0, 12.0, 2.5, "dB", (16, 185, 129)))
        ),
        "BowedStringNode" => Box::new(
            GenericDspNodeUi::new("BowedStringNode", "Bi-Directional Waveguide Bowed String with Rosin Stick-Slip", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("fundamental_hz", "String Fundamental F0", 20.0, 2000.0, 440.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_pressure_n", "Bow Normal Force", 0.05, 5.0, 0.85, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bow_velocity_mps", "Bow Sliding Velocity", 0.01, 2.0, 0.25, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bow_position", "Bow Placement (Ponto/Tasto)", 0.02, 0.35, 0.12, "pos", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("string_damping", "Internal Viscous Loss", 0.0001, 0.05, 0.005, "loss", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("bridge_transmittance", "Bridge Wave Transmittance", 0.01, 1.0, 0.40, "%", (236, 72, 153)))
        ),
        "PercussionMembraneNode" => Box::new(
            GenericDspNodeUi::new("PercussionMembraneNode", "2D Circular Drumhead Membrane Radial Bessel Modal Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("fundamental_hz", "Membrane Fundamental F0", 30.0, 1000.0, 120.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rim_tension_kpa", "Tension Hoops Pressure", 10.0, 500.0, 85.0, "kPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("membrane_mass_g_m2", "Head Thickness Mass", 50.0, 600.0, 250.0, "g/m²", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("air_cavity_damping", "Kettle Air Loading Loss", 0.001, 0.1, 0.02, "damp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("strike_radius", "Stick Strike Radius", 0.0, 0.95, 0.45, "r", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("decay_time_s", "Resonance Decay Time", 0.1, 10.0, 2.5, "s", (236, 72, 153)))
        ),
        "PipeOrganNode" => Box::new(
            GenericDspNodeUi::new("PipeOrganNode", "Physical Pipe Organ Multi-Pipe Rank with Pallet Valve Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("pipe_frequency_hz", "Pipe Fundamental Freq", 16.0, 8000.0, 261.63, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("pipe_rank_type", "Pipe Rank Profile", vec!["Principal 8'".into(), "Flute 4'".into(), "Mixture IV".into(), "Trumpet Reed 8'".into(), "Gamba 8'".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pallet_open_speed_ms", "Pallet Valve Attack Time", 1.0, 80.0, 15.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("windchest_bleed_pa", "Wind Reservoir Dynamic Sag", 0.0, 100.0, 12.0, "Pa", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chiff_noise_mix", "Speech Chiff Attack Level", 0.0, 1.0, 0.35, "%", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("room_radiation_gain", "Acoustic Pipe Radiation", 0.0, 2.0, 1.0, "gain", (236, 72, 153)))
        ),
        "CommutedPluckedString" => Box::new(
            GenericDspNodeUi::new("CommutedPluckedString", "Commuted Waveguide Synthesis Dual-Delay Plucked String", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("pitch_hz", "String Pitch Freq", 30.0, 3000.0, 220.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pick_position", "Pluck Point Fraction", 0.05, 0.95, 0.20, "pos", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("loop_decay_factor", "Loop Decay Coefficient", 0.85, 0.9999, 0.992, "decay", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_log("loss_filter_cutoff_hz", "Loop Damping Filter Cutoff", 500.0, 20000.0, 6000.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("body_impulse_type", "Resonator Body Impulse", vec!["Steel Dreadnought".into(), "Nylon Classical".into(), "Archtop Jazz".into(), "Ukulele Hollow".into()], 0, (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("pick_hardness", "Plectrum Hardness", 0.0, 1.0, 0.60, "hard", (236, 72, 153)))
        ),
        "ShakuhachiVoice" => Box::new(
            GenericDspNodeUi::new("ShakuhachiVoice", "Complete Bamboo Shakuhachi Flute Physical Model & Embouchure Jet", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("bore_fundamental_hz", "Tube Resonant Fundamental", 100.0, 2000.0, 293.66, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("breath_pressure_pa", "Player Breath Pressure", 100.0, 4000.0, 850.0, "Pa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("meri_angle_cents", "Meri Pitch Droop (Embouchure Tilt)", -500.0, 100.0, 0.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("utaguchi_vortex_gain", "Utaguchi Vortex Noise Gain", 0.0, 1.0, 0.30, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bore_bell_radiation", "End Hole Radiation", 0.1, 1.0, 0.70, "rad", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_bool("murai_breath_active", "Murai-Iki Overblow Active", false, (236, 72, 153)))
        ),
        "SitarVoice" => Box::new(
            GenericDspNodeUi::new("SitarVoice", "North Indian Sitar Model with Jawari Bridge & Taraf Resonators", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("baj_frequency_hz", "Baj Playing String F0", 60.0, 600.0, 146.83, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jawari_curvature", "Jawari Buzz Curvature", 0.1, 5.0, 1.5, "curv", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("taraf_strings_count", "Active Sympathetic Taraf Strings", 5.0, 13.0, 11.0, "strings", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("taraf_coupling_gain", "Taraf Sympathetic Resonance Gain", 0.0, 1.0, 0.65, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("meend_bend_semitones", "Meend Lateral Pull Pitch Bend", 0.0, 7.0, 0.0, "st", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_enum("gourd_body_profile", "Tabli & Gourd Body Profile", vec!["Kalyan Gourd".into(), "Calcutta Round".into(), "Double Gourd Tumba".into()], 0, (236, 72, 153)))
        ),
        "WaveguideBrassNode" => Box::new(
            GenericDspNodeUi::new("WaveguideBrassNode", "Acoustic Lip-Reed Valve Brass Bore & Exponential Bell Radiator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("bore_fundamental_hz", "Tube Resonant Pitch F0", 40.0, 2000.0, 233.08, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("lip_tension_n_m", "Player Lip Embouchure Tension", 10.0, 2000.0, 350.0, "N/m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mouth_pressure_kpa", "Blowing Breath Pressure", 0.5, 20.0, 4.5, "kPa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bore_flare_exponent", "Exponential Bell Flare Factor", 1.0, 4.0, 2.2, "flare", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bell_radiation_cutoff", "Bell High-Pass Radiation", 500.0, 8000.0, 1800.0, "Hz", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_enum("mute_type", "Brass Acoustic Mute", vec!["Open Bell".into(), "Straight Mute".into(), "Cup Mute".into(), "Harmon Mute (Stem Out)".into(), "Bucket Mute".into()], 0, (236, 72, 153)))
        ),
        "WaveguideMeshNode" => Box::new(
            GenericDspNodeUi::new("WaveguideMeshNode", "2D Rectilinear Waveguide Mesh Membrane & Plate Scattering Lattice", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("mesh_geometry", "Mesh Grid Geometry", vec!["Rectangular 2D Mesh".into(), "Triangular Hexagonal".into(), "Circular Radial".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("grid_dimension_x", "Horizontal Junctions X", 8.0, 64.0, 24.0, "nodes", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("grid_dimension_y", "Vertical Junctions Y", 8.0, 64.0, 24.0, "nodes", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("boundary_reflection", "Edge Boundary Reflection", 0.5, 0.999, 0.96, "coeff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("surface_damping", "Air & Viscous Damping", 0.0001, 0.02, 0.002, "damp", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("dispersion_warp", "Structural Inharmonic Dispersion", 0.0, 1.0, 0.25, "%", (236, 72, 153)))
        ),
        "WoodwindJetNode" => Box::new(
            GenericDspNodeUi::new("WoodwindJetNode", "Non-Linear Flue Air Jet Fluid-Dynamic Woodwind Oscillator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jet_length_mm", "Flue Channel Gap Length", 0.5, 20.0, 3.5, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jet_velocity_mps", "Aero Jet Velocity", 5.0, 80.0, 24.0, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vortex_eddy_viscosity", "Turbulence Eddy Viscosity", 0.0, 1.0, 0.15, "loss", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("non_linear_saturation", "Jet Non-Linear Soft Clip", 0.1, 5.0, 1.2, "sat", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_log("pipe_feedback_freq_hz", "Acoustic Resonator Coupling", 50.0, 5000.0, 523.25, "Hz", (16, 185, 129)))
        ),
        "BowedString" => Box::new(
            GenericDspNodeUi::new("BowedString", "Digital Waveguide Bowed String Synthesizer", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("instrument", "Bowed Instrument Profile", vec!["Violin".into(), "Viola".into(), "Cello".into(), "Double Bass".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("frequency_hz", "Open String Pitch", 20.0, 2000.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bow_velocity", "Transverse Bow Velocity", 0.01, 2.0, 0.25, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bow_force", "Downward Bow Clamping Force", 0.05, 5.0, 0.85, "N", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bow_position", "Bow Placement (Ponto/Tasto)", 0.02, 0.50, 0.12, "pos", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("string_damping", "Internal Viscous Damping", 0.001, 1.0, 0.05, "loss", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("body_mix", "Acoustic Body Resonator Mix", 0.0, 1.0, 0.70, "%", (56, 189, 248)))
        ),
        "Clavinet" => Box::new(
            GenericDspNodeUi::new("Clavinet", "Electromechanical Clavinet D6 Physical Synthesizer", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("profile", "Clavinet Model Profile", vec!["Stevie Superstition".into(), "Classic Funk".into(), "Mellow Soul".into(), "Ragged Drive".into(), "Clean Dry".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("anvil_hardness", "Rubber Anvil Tip Hardness", 0.0, 1.0, 0.85, "hard", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("yarn_damping", "Yarn Wool Damping", 0.0, 1.0, 0.75, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("pickup_mode", "Electromagnetic Pickups", vec!["Neck Pickup".into(), "Bridge Pickup".into(), "Parallel In-Phase".into(), "Parallel Out-of-Phase".into()], 2, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pickup_blend", "Neck/Bridge Pickup Blend", 0.0, 1.0, 0.50, "pos", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("pickup_phase_deg", "Continuous Pickup Phase", 0.0, 180.0, 0.0, "deg", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("master_level", "Master Output Gain", 0.0, 2.0, 0.90, "gain", (56, 189, 248)))
        ),
        "ElectricPiano" => Box::new(
            GenericDspNodeUi::new("ElectricPiano", "Vintage Tine & Reed Electric Piano Physical Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("profile", "Electric Piano Profile", vec!["Classic Rhodes Suitcase".into(), "Stage 73 Bark".into(), "Dyno-My-Piano".into(), "Vintage Wurlitzer 200A".into(), "Mellow Chamber".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("model", "Resonator Mechanism", vec!["Rhodes Tine".into(), "Wurlitzer Reed".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hammer_hardness", "Neoprene Hammer Hardness", 0.0, 1.0, 0.50, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("air_gap_mm", "Tine-to-Pickup Air Gap", 0.5, 5.0, 1.8, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bark_drive", "Harmonic Bark Drive", 0.0, 1.0, 0.55, "drive", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("tonebar_coupling", "Tonebar Asymmetric Coupling", 0.0, 1.0, 0.70, "coup", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("damper_clunk_volume", "Key Release Damper Clunk", 0.0, 1.0, 0.35, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("master_gain", "Preamp Master Output Gain", 0.0, 2.0, 0.90, "gain", (245, 158, 11)))
        ),
        "FreeReed" => Box::new(
            GenericDspNodeUi::new("FreeReed", "Aero-Acoustic Free-Reed Accordion & Bandoneon Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("profile", "Instrument Profile", vec!["Bandoneon Tango".into(), "Musette Accordion".into(), "Concertina English".into(), "Harmonium Meditation".into(), "Bayan Virtuoso".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bellows_pressure_pa", "Bellows Wind Pressure", -1200.0, 1200.0, 350.0, "Pa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("reed_stiffness", "Brass Reed Tongue Stiffness", 0.2, 2.0, 1.0, "stiff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("musette_detune_cents", "Tremolo Musette Detune", 0.0, 35.0, 12.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("valve_slew_ms", "Pallet Valve Transient Speed", 2.0, 50.0, 12.0, "ms", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("cassotto_aperture", "Cassotto Shutter Aperture", 0.0, 1.0, 0.85, "%", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("master_gain", "Acoustic Radiation Gain", 0.0, 2.0, 1.0, "gain", (56, 189, 248)))
        ),
        "GlottalPulse" => Box::new(
            GenericDspNodeUi::new("GlottalPulse", "Liljencrants-Fant Glottal Pulse Vocal Flow Generator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("frequency_hz", "Vocal Pitch (F0)", 30.0, 1000.0, 140.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("mode", "Voicing Phonation Mode", vec!["Modal (Normal)".into(), "Breathy".into(), "Creaky (Vocal Fry)".into(), "Falsetto".into(), "Pressed (Strained)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("open_quotient", "Glottal Open Quotient (Oq)", 0.20, 0.95, 0.60, "Oq", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("speed_quotient", "Flow Speed Quotient (Sq)", 1.0, 4.0, 2.0, "Sq", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("aspiration_level", "Turbulent Aspiration Noise", 0.0, 0.5, 0.05, "%", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("jitter", "Frequency Micro-Jitter", 0.0, 0.1, 0.015, "%", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("shimmer", "Amplitude Micro-Shimmer", 0.0, 0.2, 0.03, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("voicing_amplitude", "Voicing Pulse Amplitude", 0.0, 2.0, 1.0, "amp", (245, 158, 11)))
        ),
        "ConcertGrandPiano" => Box::new(
            GenericDspNodeUi::new("ConcertGrandPiano", "88-Key Acoustic Concert Grand Piano Physical Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("profile", "Grand Piano Profile", vec!["Steinway D 9-Foot".into(), "Bösendorfer Imperial 290".into(), "Yamaha CFX Concert".into(), "Bechstein Warm Concert".into(), "Upright Honky-Tonk".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sustain_pedal", "Damper Pedal (Sustain)", 0.0, 1.0, 0.0, "pedal", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("una_corda_pedal", "Soft Pedal (Una Corda)", 0.0, 1.0, 0.0, "pedal", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("unison_detune_cents", "Trichord Unison Detuning", 0.0, 5.0, 1.2, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("string_inharmonicity_b", "Inharmonicity Factor B", 0.00001, 0.001, 0.00018, "B", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_bool("sostenuto_pedal", "Sostenuto Latch Pedal", false, (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("master_gain", "Master Piano Gain", 0.0, 2.0, 1.0, "gain", (56, 189, 248)))
        ),
        "Shakuhachi" => Box::new(
            GenericDspNodeUi::new("Shakuhachi", "Traditional Bamboo Shakuhachi Flute Physical Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("profile", "Shakuhachi Style Profile", vec!["Honkyoku Zen".into(), "Meditative Bamboo".into(), "Traditional Myoan".into(), "Breathy Murai-Iki".into(), "Modern Sharp Jinashi".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("flute_length", "Bore Length (Sun/Shaku)", vec!["Standard 1.8 Shaku (D4)".into(), "Long Bass 2.1 Shaku (B3)".into(), "Soprano 1.6 Shaku (E4)".into(), "Deep 2.4 Shaku (A3)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("blowing_pressure_pa", "Player Blowing Pressure", 20.0, 1200.0, 240.0, "Pa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("meri_kari_cents", "Meri / Kari Pitch Bend", -300.0, 200.0, 0.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("embouchure_angle_deg", "Utaguchi Lip Angle", 10.0, 70.0, 38.0, "deg", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("jet_distance_mm", "Lip-to-Edge Jet Distance", 1.0, 15.0, 4.2, "mm", (236, 72, 153)))
                .with_param(DspParamDescriptor::new_linear("murai_iki_intensity", "Murai-Iki Blast Breath", 0.0, 1.0, 0.25, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("master_gain", "Flute Acoustic Radiation", 0.0, 2.0, 0.85, "gain", (245, 158, 11)))
        ),
        "SitarNode" => Box::new(
            GenericDspNodeUi::new("SitarNode", "North Indian Classical Sitar Physical Synthesis Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("profile", "Sitar Acoustic Profile", vec!["Ravi Shankar Kharaj-Pancham".into(), "Vilayat Khan Gandhar-Pancham".into(), "Nikhil Banerjee Maihar".into(), "Dhrupad Deep Bass".into(), "Electric Sitar Fusion".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("raga_scale", "Tarab Raga Scale Tuning", vec!["Raga Yaman (Lydian)".into(), "Raga Bhairav (Double Harmonic)".into(), "Raga Kafi (Dorian)".into(), "Raga Bilawal (Major)".into(), "Raga Asavari (Natural Minor)".into(), "Raga Bhairavi (Phrygian)".into(), "Raga Todi (Altered Diminished)".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("meend_semitones", "Meend Lateral Pull Pitch Bend", 0.0, 5.0, 0.0, "st", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_log("root_freq_hz", "Sa Tonic Root Frequency", 80.0, 300.0, 146.83, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("body_resonance_gain", "Kaddu Gourd Resonator Gain", 0.0, 2.0, 1.0, "gain", (16, 185, 129)))
                .with_param(DspParamDescriptor::new_linear("master_gain", "Master Output Gain", 0.0, 2.0, 0.85, "gain", (236, 72, 153)))
        ),
        "VocalTract" => Box::new(
            GenericDspNodeUi::new("VocalTract", "44-Cylinder Kelly-Lochbaum Acoustic Vocal Tract", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tongue_position", "Tongue Articulation Position", 0.0, 1.0, 0.45, "pos", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tongue_height", "Tongue Palatal Constriction", 0.0, 1.0, 0.60, "height", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lip_opening", "Lip Aperture Area Scale", 0.1, 2.0, 1.0, "scale", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("velum_opening", "Velopharyngeal Nasal Port", 0.0, 1.0, 0.0, "port", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("master_gain", "Acoustic Radiation Level", 0.0, 2.0, 1.0, "gain", (16, 185, 129)))
        ),
        "SoundboardMode" => Box::new(
            GenericDspNodeUi::new("SoundboardMode", "Acoustic Wooden Soundboard Body Modal Filter", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_log("freq_hz", "Soundboard Modal Frequency", 20.0, 5000.0, 210.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("q", "Resonator Q Quality Factor", 0.5, 50.0, 8.0, "Q", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("gain", "Modal Radiation Gain", 0.0, 2.0, 1.0, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bandwidth_octaves", "Filter Bandwidth", 0.1, 3.0, 0.5, "oct", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damping_decay_ms", "Modal Decay Time Constant", 10.0, 2000.0, 250.0, "ms", (16, 185, 129)))
        ),
        "EmbouchureAngle" => Box::new(
            GenericDspNodeUi::new("EmbouchureAngle", "Shakuhachi Embouchure Splitting Angle & Air Jet HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("embouchure_angle_deg", "Utaguchi Blowing Edge Angle", 10.0, 60.0, 32.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("blowing_pressure_pa", "Bernoulli Mouth Blowing Pressure", 100.0, 3000.0, 750.0, "Pa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jet_aperture_mm", "Lip Jet Aperture Thickness", 0.2, 3.0, 1.2, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("meri_kari_cents", "Meri/Kari Head Tilt Pitch Offset", -300.0, 200.0, 0.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vortex_turbulence", "Acoustic Vortex Turbulence Ratio", 0.0, 1.0, 0.35, "%", (148, 163, 184)))
        ),
        "FrictionOrbit" => Box::new(
            GenericDspNodeUi::new("FrictionOrbit", "Bowed String Stick-Slip Friction Hysteresis & Bowing Orbit HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("rosin_profile", "Rosin Formulation Profile", vec!["Light Violin".into(), "Medium Cello".into(), "Dark Bass".into(), "Synthetic Clean".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bow_velocity_mps", "Relative Bow Drawing Velocity", 0.01, 2.00, 0.25, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_force_n", "Downward Bow Hair Force", 0.05, 5.00, 1.20, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bridge_proximity_beta", "Bridge Proximity Fraction", 0.02, 0.50, 0.12, "beta", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("thermal_adhesion_tau", "Rosin Thermal Melting Time Constant", 0.01, 1.0, 0.15, "s", (34, 197, 94)))
        ),
        "IdiophoneSpectrum" => Box::new(
            GenericDspNodeUi::new("IdiophoneSpectrum", "Idiophone Modal Bar Resonator & Mallet Strike HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("idiophone_profile", "Idiophone Bar Material Profile", vec!["Rosewood Marimba".into(), "Orchestral Xylophone".into(), "Concert Vibraphone".into(), "Trinidad Steelpan".into(), "Kalimba Mbira".into(), "Glockenspiel Bell".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mallet_hardness", "Mallet Core Hardness Felt-to-Brass", 0.0, 1.0, 0.45, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Mallet Impact Strike Velocity", 0.05, 1.00, 0.75, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tube_resonator_coupling", "Tuned Acoustic Pipe Resonator Mix", 0.0, 1.0, 0.85, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("motorized_tremolo_hz", "Vibraphone Rotating Butterfly Tremolo", 0.0, 10.0, 4.0, "Hz", (34, 197, 94)))
        ),
        "MembraneCavity" => Box::new(
            GenericDspNodeUi::new("MembraneCavity", "Circular Drum Membrane Bessel Modes & Air Cavity Loading HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("instrument_profile", "Membrane Shell Profile", vec!["Timpani Kettle".into(), "Concert Bass Drum".into(), "Snare Drum".into(), "Acoustic Tom-Tom".into(), "Bongos / Congas".into(), "Djembe / Frame Drum".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("radial_strike_pos", "Radial Strike Point Center-to-Rim", 0.0, 1.0, 0.65, "rad", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Stick Impact Velocity", 0.05, 1.00, 0.80, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("kettle_air_depth", "Acoustic Air Enclosure Cavity Depth", 0.1, 1.0, 0.85, "m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tension_envelope_drop", "Non-linear Strike Tension Pitch Drop", 0.0, 1.0, 0.15, "%", (34, 197, 94)))
        ),
        "ToneholeMatrix" => Box::new(
            GenericDspNodeUi::new("ToneholeMatrix", "Woodwind 6-Tonehole Acoustic Radiation Matrix & Standing Wave HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bore_length_m", "Acoustic Tube Bore Length", 0.20, 1.20, 0.60, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("lattice_cutoff_hz", "Tonehole High-Frequency Radiation Cutoff", 500.0, 6000.0, 1850.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("active_hole", "Primary Finger Transition Tonehole", 1.0, 6.0, 1.0, "hole", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hole_open_fraction", "Tonehole Open Acoustic Aperture", 0.0, 1.0, 1.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("end_reflection_loss", "Bell End Acoustic Reflection Radiation Loss", 0.0, 1.0, 0.12, "%", (34, 197, 94)))
        ),
        "TrompetteBridge" => Box::new(
            GenericDspNodeUi::new("TrompetteBridge", "Hurdy-Gurdy Buzzing Dog Chien Obstacle Collision HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("profile", "Chien Striking Material Profile", vec!["Maple on Bone".into(), "Ivory Plate".into(), "Ebony Hardwood".into(), "Synthetic Delrin".into(), "Vintage Fruitwood".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chien_gap_mm", "Chien Rocking Clearance Gap", 0.05, 1.20, 0.35, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_force_n", "Coup de Poignet Crank Strike Force", 0.0, 10.0, 3.5, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("body_resonance_mix", "Hurdy-Gurdy Soundbox Resonance Level", 0.0, 1.0, 0.70, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("buzz_pitch_stabilizer", "Tirant String Tension Fine-Tuner", 0.0, 1.0, 0.50, "%", (34, 197, 94)))
        ),
        "BellowsChamber" => Box::new(
            GenericDspNodeUi::new("BellowsChamber", "Accordion Bellows Compression Dynamics & Free-Reed Chamber HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("bellows_preset", "Bellows Articulation Style", vec!["Tango Bandoneon".into(), "French Musette".into(), "Russian Bayan".into(), "Vintage Harmonium".into(), "English Concertina".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bellows_pressure_pa", "Bellows Driving Pressure (Push/Pull)", -1200.0, 1200.0, 450.0, "Pa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("valve_velocity", "Pallet Valve Opening Velocity", 0.05, 1.0, 0.85, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cassotto_aperture", "Cassotto Wooden Tone Chamber Aperture", 0.0, 1.0, 0.40, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bellows_shake_hz", "Bellows Shake Tremolo Frequency", 0.0, 12.0, 0.0, "Hz", (34, 197, 94)))
        ),
        "AirReedConfig" => Box::new(
            GenericDspNodeUi::new("AirReedConfig", "Acoustic Flue Jet & Air-Reed Hydrodynamics HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("blowing_pressure_kpa", "Blowing Air Pressure Magnitude", 0.1, 10.0, 2.4, "kPa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jet_length_mm", "Acoustic Flue Jet Distance to Labium", 1.0, 25.0, 7.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("labium_offset_angle_deg", "Labium Edge Splitting Offset Angle", -15.0, 15.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("turbulence_vortex_noise", "Hydrodynamic Vortex Shedding Noise", 0.0, 1.0, 0.18, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("embouchure_hole_aperture", "Embouchure Hole Acoustic Aperture", 0.2, 2.0, 1.0, "ratio", (34, 197, 94)))
        ),
        _ => return None,
    };
    Some(node)
}
