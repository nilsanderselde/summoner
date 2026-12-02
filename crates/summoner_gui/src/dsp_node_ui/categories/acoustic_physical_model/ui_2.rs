// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::super::types::*;
use super::super::super::{DspNodeUi, GenericDspNodeUi};

pub(super) fn create_node_ui(target_name: &str) -> Option<Box<dyn DspNodeUi>> {
    let node: Box<dyn DspNodeUi> = match target_name {
        "WindchestReservoir" => Box::new(
            GenericDspNodeUi::new("WindchestReservoir", "Pipe Organ Windchest Pneumatic Reservoir HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reservoir_pressure_mmhg", "Static Windchest Air Column Pressure", 40.0, 180.0, 85.0, "mmHg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wind_sag_compliance", "Multi-Pipe Full Chord Air Pressure Sag", 0.0, 1.0, 0.28, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pallet_valve_speed_ms", "Pallet Valve Mechanical Travel Duration", 1.0, 60.0, 12.0, "ms", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tremulant_speed_hz", "Pneumatic Tremulant Bellows Cadence", 1.0, 12.0, 5.2, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tremulant_depth_percent", "Tremulant Pressure Modulation Depth", 0.0, 50.0, 15.0, "%", (34, 197, 94)))
        ),
        "StickSlipPhysicsModel" => Box::new(
            GenericDspNodeUi::new("StickSlipPhysicsModel", "Stick-Slip Bow Contact Friction Mechanics HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bow_velocity_mps", "Bow Hair Lateral Movement Velocity", 0.01, 2.0, 0.25, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_normal_force_n", "Bow Downward Contact Normal Force", 0.05, 3.0, 0.65, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rosin_grip_coefficient", "Rosin Static Friction Grip Coefficient", 0.2, 2.0, 1.2, "grip", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bow_contact_position_beta", "Bow Contact Point String Position Beta", 0.02, 0.30, 0.08, "beta", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bow_hair_ribbon_width_mm", "Bow Hair Ribbon Contact Width", 2.0, 20.0, 9.0, "mm", (34, 197, 94)))
        ),
        "PianoHammerMechanics" => Box::new(
            GenericDspNodeUi::new("PianoHammerMechanics", "Felt Piano Hammer Non-Linear Mechanics HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_stiffness_kn", "Piano Hammer Felt Dynamic Stiffness", 0.5, 20.0, 4.5, "kN/m^p", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stiffness_exponent_p", "Non-Linear Compression Power Exponent p", 1.5, 3.5, 2.3, "p", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("felt_hysteresis_damping", "Felt Compression Hysteresis Loss Ratio", 0.05, 0.80, 0.22, "damping", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hammer_mass_grams", "Piano Hammer Head Equivalent Mass", 5.0, 25.0, 10.2, "g", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("voicing_hardness_ratio", "Felt Needling Voicing Hardness Factor", 0.5, 2.0, 1.0, "voicing", (34, 197, 94)))
        ),
        "GlassArmonicaBus" => Box::new(
            GenericDspNodeUi::new("GlassArmonicaBus", "Glass Armonica & Crystal Singing Bowl Bus HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("spindle_speed_rad_s", "Spindle Rotation Angular Velocity", 0.0, 18.85, 6.28, "rad/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("normal_force_n", "Wetted Finger Contact Normal Force", 0.05, 2.50, 0.65, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("water_fill_level", "Chalice Water Fill Pitch Level", 0.0, 1.0, 0.35, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Soft Mallet Crystal Strike Impulse", 0.0, 1.5, 0.0, "vel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chassis_resonance", "Mahogany Acoustic Chassis Resonance", 0.0, 1.0, 0.45, "%", (34, 197, 94)))
        ),
        "ResonantBodyFormant" => Box::new(
            GenericDspNodeUi::new("ResonantBodyFormant", "Acoustic Instrument Soundboard & Hollow Body Resonator HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_enum("body_geometry_preset", "Instrument Enclosure Physical Acoustic Template", vec!["Concert Classical Guitar".into(), "Stradivarius Cello Cavity".into(), "Dreadnought Acoustic Wood".into(), "Upright Double Bass Chamber".into(), "Solid-Body Hardwood".into()], 0, (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("air_cavity_helmholtz_freq_hz", "F-Hole / Soundhole Fundamental Air Cavity Resonance", 60.0, 400.0, 110.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundboard_spruce_coupling", "Acoustic Bridge-to-Soundboard Wood Energy Transfer Ratio", 0.0, 1.0, 0.70, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("modal_damping_decay_ms", "Wood Fiber Modal Ringing Decay Duration", 50.0, 1500.0, 320.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("high_frequency_wood_absorption", "Cellular Wood Pore High-Frequency Acoustic Damping", 0.1, 1.0, 0.55, "%", (34, 197, 94)))
        ),
        "BellowsWaypoint" => Box::new(
            GenericDspNodeUi::new("BellowsWaypoint", "Free-Reed Bellows Pressure & Kinematic Velocity Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pneumatic_pressure_pascals", "Accordion Air Reservoir Differential Pressure", 0.0, 5000.0, 1200.0, "Pa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("bellows_direction", "Bellows Expansion/Compression Mechanical Direction", vec!["Pull (Expansion Inflow)".into(), "Push (Compression Outflow)".into(), "Directional Alternating".into()], 0, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("air_valve_aperture_bleed", "Deflation Purge Valve Acoustic Aperture Ratio", 0.0, 1.0, 0.10, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bellows_arm_mass_kg", "Performer Arm Virtual Inertial Mass Equivalent", 0.5, 10.0, 3.5, "kg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("dynamic_expression_accel", "Tremolo Shake Bellows Acceleration Slew Rate", 0.0, 5.0, 1.5, "m/s2", (34, 197, 94)))
        ),
        "BowingWaypoint" => Box::new(
            GenericDspNodeUi::new("BowingWaypoint", "Violin/Cello Bow Speed, Force & Rosin Friction Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bow_velocity_m_per_s", "Horsehair Ribbon Lateral Bowing Velocity", -1.5, 1.5, 0.35, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_force_newtons", "Perpendicular Bow Downward Normal Force", 0.01, 3.0, 0.85, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bridge_proximity_beta", "Bridge Relative Contact Distance Ratio (Beta)", 0.02, 0.25, 0.08, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("rosin_tackiness_profile", "Violin/Cello Rosin Static and Dynamic Friction Profile", vec!["French Dark Rosin (High Static Tack)".into(), "Italian Amber Classical (Balanced)".into(), "Light Gold Virtuoso (Silky Fast)".into(), "Colophony Powder".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bow_angle_tilt_degrees", "Bow Stick Rotational Tilt Angle (Hair Width Engagement)", 0.0, 45.0, 12.0, "deg", (34, 197, 94)))
        ),
        "KotoWaypoint" => Box::new(
            GenericDspNodeUi::new("KotoWaypoint", "Koto Silk String Bending & Pluck Articulation Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("left_hand_pitch_bend_cents", "Left-Hand Oshi-de String Tension Pitch Bend", 0.0, 400.0, 100.0, "cents", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plectrum_tsume_hardness", "Ivory/Plastic Tsume Plectrum Elastic Hardness", 0.1, 1.0, 0.85, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("plucking_angle_degrees", "String Attack Plucking Angle Relative to Bridge", 15.0, 90.0, 45.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_silk_resonance", "Sympathetic Silk String Acoustic Coupling Level", 0.0, 1.0, 0.45, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("scrape_tremolo_speed_hz", "Suri-tsume Glissando Scrape Repetition Rate", 2.0, 20.0, 8.0, "Hz", (34, 197, 94)))
        ),
        "GrandPianoWaypoint" => Box::new(
            GenericDspNodeUi::new("GrandPianoWaypoint", "Concert Piano Escapement Hammer Strike & Velocity Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("strike_velocity_m_per_s", "Piano Action Key Hammer Strike Impact Velocity", 0.2, 8.0, 2.8, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("felt_elasticity_nonlinearity", "Compressed Wool Felt Non-Linear Elasticity Exponent", 1.5, 3.5, 2.4, "power", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("escapement_letoff_distance_mm", "Escapement Jack Let-Off Distance from String", 0.5, 3.0, 1.2, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("trichord_string_voicing", "Three-String Trichord Micro-Unison Tuning Voicing", vec!["Concert Pitch Perfect".into(), "Subtle Beating Unison (+0.5c)".into(), "Warm Studio Spread (+1.2c)".into(), "Honky-Tonk Detuned (+6c)".into()], 1, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damper_felt_drop_duration_ms", "Damper Rail Gravity Return Decay Time", 20.0, 500.0, 110.0, "ms", (34, 197, 94)))
        ),
        "ClavinetWaypoint" => Box::new(
            GenericDspNodeUi::new("ClavinetWaypoint", "Clavinet Tangent Attack Dynamics & Anvil Contact Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tangent_strike_force", "Metal Tangent Strike Force Against String and Anvil", 0.1, 5.0, 1.8, "N", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rubber_pad_aging_hardness", "Rubber Tangent Tip Hardness & Degradation State", 0.0, 1.0, 0.55, "%", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("yarn_damper_damping_rate", "Woven Yarn Damper High-Frequency Attenuation", 10.0, 1000.0, 180.0, "1/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_enum("pickup_coil_selection", "Single-Coil Magnetic Pickup Phase and Position", vec!["Neck + Bridge In-Phase (Fat Funk)".into(), "Bridge Only (Bright Cutting)".into(), "Neck Only (Warm Mellow)".into(), "Both Pickups Out-of-Phase (Quack)".into()], 0, (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("string_rebound_clearance_mm", "Tangent Key Release Rest Clearance Gap", 0.2, 2.5, 0.8, "mm", (34, 197, 94)))
        ),
        "LatticePointMass" => Box::new(
            GenericDspNodeUi::new("LatticePointMass", "2D Physical Spring-Mass Resonator Nodal Point HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mass_grams", "Nodal Point Inertial Mass", 0.1, 100.0, 5.0, "g", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spring_constant_k", "Hooke Restorative Spring Stiffness", 10.0, 2000.0, 350.0, "N/m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("internal_damping", "Viscous Mechanical Friction Damping", 0.001, 0.10, 0.015, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("initial_displacement", "Strike Excitation Displacement", -10.0, 10.0, 1.5, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("boundary_fixity", "Lattice Edge Boundary Constraint", vec!["Free Floating".into(), "Fixed Anchor".into(), "Viscous Absorber".into()], 0, (34, 197, 94)))
        ),
        "GrandPianoBusSnapshot" => Box::new(
            GenericDspNodeUi::new("GrandPianoBusSnapshot", "Concert Grand Piano Physical Resonance Snapshot HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_hardness", "Felt Hammer Strike Hardness", 0.1, 2.0, 1.0, "mult", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("duplex_resonance", "Duplex String Sympathetic Scaling", 0.0, 1.0, 0.45, "norm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("soundboard_radiation", "Spruce Soundboard Radiation Factor", 0.0, 1.0, 0.75, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lid_position_angle", "Grand Piano Lid Opening Angle", 0.0, 90.0, 65.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("damper_pedal_state", "Damper Pedal Sustain Lift", 0.0, 1.0, 0.0, "bool", (34, 197, 94)))
        ),
        "PipeOrganBusSnapshot" => Box::new(
            GenericDspNodeUi::new("PipeOrganBusSnapshot", "Cathedral Pipe Organ Wind Chest & Tracker Snapshot HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wind_chest_pressure", "Pneumatic Wind Chest Air Pressure", 40.0, 120.0, 80.0, "mmAq", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tracker_action_noise", "Tracker Linkage Action Mechanical Noise", -60.0, 0.0, -36.0, "dB", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tremulant_speed", "Pneumatic Tremulant Pulsation Speed", 1.0, 8.0, 4.2, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("swell_box_open", "Swell Box Acoustic Shutter Aperture", 0.0, 100.0, 75.0, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_enum("reed_flue_blend", "Pipe Rank Voicing Balance", vec!["Pure Flue Foundations".into(), "Balanced Reed & Flue".into(), "Tutti Reed Dominant".into(), "Solo Cornet Mixture".into()], 1, (34, 197, 94)))
        ),
        "HurdyGurdyBusSnapshot" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyBusSnapshot", "Hurdy-Gurdy Rosin Crank & Drone Resonator HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wheel_rotational_speed", "Wooden Crank Wheel Rotation Rate", 0.2, 5.0, 1.8, "rps", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rosin_friction_coeff", "Wheel Rosin Stick-Slip Traction", 0.05, 1.0, 0.42, "mu", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("buzzing_bridge_chien", "Trompette Buzzing Bridge Sensitivity", 0.0, 1.0, 0.6, "buzz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("drone_resonance_mix", "Bourdon Low Drone Acoustic Mix", 0.0, 1.0, 0.35, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tangent_damping", "Keybed Wooden Tangent Release Damping", 0.01, 1.0, 0.15, "sec", (34, 197, 94)))
        ),
        "KotoBusSnapshot" => Box::new(
            GenericDspNodeUi::new("KotoBusSnapshot", "13-String Silk Bridge & Paulownia Acoustic Body Resonator HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("oshite_bend_tension", "Left-Hand Behind-Bridge Oshite Bend", 0.0, 4.0, 0.0, "semi", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plectrum_hardness", "Ivory Plectrum Attack Hardness", 0.1, 1.0, 0.8, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("paulownia_resonance", "Paulownia Soundboard Body Cavity Resonance", 0.0, 1.0, 0.65, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bridge_scatter_loss", "Movable Ji Bridge Transmission Loss", 0.01, 0.5, 0.08, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_ring", "Sibling String Sympathetic Coupling", 0.0, 1.0, 0.5, "norm", (34, 197, 94)))
        ),
        "ShakuhachiBusSnapshot" => Box::new(
            GenericDspNodeUi::new("ShakuhachiBusSnapshot", "Bamboo Bore Embouchure Angle & Turbulence Resonator HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("embouchure_angle", "Utaguchi Blowing Angle Alignment", -30.0, 30.0, 0.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jet_turbulence_noise", "Vortex Shedding Breath Jet Turbulence", 0.0, 1.0, 0.25, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("meri_kari_pitch_bend", "Meri/Kari Chin Tilt Pitch Expression", -3.0, 3.0, 0.0, "semi", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bore_root_flare", "Bamboo Root Flare Horn Impedance", 0.0, 1.0, 0.7, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("muraiki_breath_burst", "Muraiki Explosive Breath Burst", 0.0, 1.0, 0.0, "burst", (34, 197, 94)))
        ),
        "SitarBusSnapshot" => Box::new(
            GenericDspNodeUi::new("SitarBusSnapshot", "Curved Jawari Bridge Buzz & Tarafdar Drone Resonator HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jawari_buzz_depth", "Bone Jawari Bridge Grazing Buzz", 0.0, 1.0, 0.72, "buzz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("meend_pull_range", "Meend Lateral String Pull Width", 0.0, 7.0, 4.0, "semi", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mizrab_strike_angle", "Mizrab Wire Plectrum Strike Angle", 10.0, 90.0, 45.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tarafdar_drone_coupling", "Tarafdar Sympathetic Strings Coupling", 0.0, 1.0, 0.6, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tumba_gourd_resonance", "Calabash Tumba Gourd Acoustic Cavity", 0.0, 1.0, 0.55, "norm", (34, 197, 94)))
        ),
        "GlassArmonicaBusSnapshot" => Box::new(
            GenericDspNodeUi::new("GlassArmonicaBusSnapshot", "Quartz Glass Bowl Peripheral Friction Spindle Resonator HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("spindle_rpm", "Central Spindle Rotational Velocity", 20.0, 200.0, 85.0, "RPM", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("finger_moisture_lubricity", "Fingertip Water Film Lubricity", 0.01, 1.0, 0.68, "norm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("contact_pressure_force", "Perpendicular Rim Contact Force", 0.05, 5.0, 1.2, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("quartz_purity_q", "Quartz Crystal Modal Quality Q", 500.0, 10000.0, 4500.0, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bowl_size_diameter_cm", "Vibrating Bowl Rim Diameter", 5.0, 35.0, 18.0, "cm", (34, 197, 94)))
        ),
        "ClavinetBusSnapshot" => Box::new(
            GenericDspNodeUi::new("ClavinetBusSnapshot", "Vintage Clavinet Rubber Striker Hammer & Pickup Matrix HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_tip_elasticity", "Neoprene Rubber Hammer Tip Elasticity", 0.1, 2.0, 1.0, "elast", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("yarn_mute_damping", "Yarn String Mute Weave Damping", 0.0, 1.0, 0.25, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pickup_balance_mix", "Dual Single-Coil Pickup Balance", 0.0, 1.0, 0.5, "neck/brg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pickup_phase_invert", "Out-Of-Phase Reverse Pickup Wiring", 0.0, 1.0, 0.0, "bool", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("preamp_overdrive_gain", "Discrete Transistor Preamp Drive", 0.0, 36.0, 6.0, "dB", (34, 197, 94)))
        ),
        "BellowsBusSnapshot" => Box::new(
            GenericDspNodeUi::new("BellowsBusSnapshot", "Accordion Bellows Airflow Pressure & Reed Chamber Coupler HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bellows_air_pressure", "Bellows Compression Airflow Pressure", -100.0, 100.0, 40.0, "hPa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("reed_tongue_deflection", "Spring Steel Reed Non-Linear Deflection", 0.05, 1.0, 0.55, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("cassotto_chamber_filter", "Cassotto Tone Chamber Cutoff", 200.0, 8000.0, 1800.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tremolo_rank_detune", "Musette Tremolo Reed Frequency Offset", 0.0, 35.0, 12.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("valve_click_mechanical", "Pallet Valve & Keybed Mechanical Noise", -60.0, 0.0, -32.0, "dB", (34, 197, 94)))
        ),
        "MalletBusSnapshot" => Box::new(
            GenericDspNodeUi::new("MalletBusSnapshot", "Tuned Percussion Bar Strike & Motor Tremolo Modulator HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mallet_core_hardness", "Mallet Strike Core Hardness", 0.1, 1.0, 0.5, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("resonator_tube_tune", "Acoustic Resonator Tube Micro-Tune", -50.0, 50.0, 0.0, "cents", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("motor_tremolo_speed", "Rotating Baffle Disc Tremolo Speed", 0.0, 12.0, 4.8, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("damper_felt_decay", "Felt Damper Release Sustain Decay", 0.05, 8.0, 3.2, "sec", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("anharmonic_partial_2", "Bar Undercut Second Partial Ratio", 1.5, 6.0, 3.98, "ratio", (34, 197, 94)))
        ),
        "PlectrumBusSnapshot" => Box::new(
            GenericDspNodeUi::new("PlectrumBusSnapshot", "Plectrum & Quill Pluck Angle Attack Striker Model HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pick_thickness_gauge", "Plectrum Thickness Flex Gauge", 0.3, 2.5, 0.88, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pluck_position_ratio", "Pluck Position Ratio Along String", 0.05, 0.95, 0.18, "pos", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_attack_angle", "Attack Striking Angle Relative To String", 0.0, 90.0, 35.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("release_snap_velocity", "String Slip Release Snap Velocity", 0.1, 5.0, 1.8, "m/s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("string_scrape_grit", "Wound String Wire Scrape Grit", -60.0, 0.0, -28.0, "dB", (34, 197, 94)))
        ),
        "EpBusSnapshot" => Box::new(
            GenericDspNodeUi::new("EpBusSnapshot", "Vintage Electric Piano Tine Strike & Tonebar Sustain HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tine_pickup_proximity", "Tine-To-Pickup Air Gap Proximity", 0.2, 5.0, 1.1, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tonebar_sustain_mass", "Cast Tonebar Acoustic Resonant Mass", 0.5, 4.0, 1.5, "mass", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hammer_felt_hardness", "Neoprene Hammer Tip Elastic Hardness", 0.1, 1.0, 0.6, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("harmonic_bark_drive", "High-Velocity Tine Bark Overdrive", 0.0, 24.0, 4.5, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damper_felt_buzz", "Damper Felt Release Contact Buzz", -60.0, 0.0, -36.0, "dB", (34, 197, 94)))
        ),
        "AcousticProfile" => Box::new(
            GenericDspNodeUi::new("AcousticProfile", "Material Acoustic Impedance & Loss Factor Specifier HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("material_youngs_modulus", "Young's Modulus Elastic Stiffness", 1.0, 250.0, 12.5, "GPa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("material_density", "Volumetric Mass Density", 100.0, 15000.0, 450.0, "kg/m³", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("internal_loss_factor", "Viscoelastic Internal Damping Loss", 0.0001, 0.1, 0.005, "eta", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("radiation_efficiency", "Acoustic Energy Radiation Ratio", 0.0, 1.0, 0.7, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("poisson_ratio", "Transverse Poisson Strain Ratio", 0.1, 0.49, 0.35, "nu", (34, 197, 94)))
        ),
        "HammerParameters" => Box::new(
            GenericDspNodeUi::new("HammerParameters", "Non-Linear Felt Strike Compaction Hysteresis Engine HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_mass_grams", "Striker Mechanism Physical Mass", 1.0, 50.0, 8.5, "g", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("stiffness_exponent_p", "Non-Linear Felt Compliance Exponent", 1.5, 4.0, 2.5, "p", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hysteresis_loss_ratio", "Impact Compaction Energy Hysteresis Loss", 0.0, 0.8, 0.28, "loss", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("contact_duration_target", "String Physical Contact Duration", 0.5, 10.0, 2.8, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("felt_aging_wear", "Felt Surface Hardening & Wear", 0.0, 1.0, 0.2, "wear", (34, 197, 94)))
        ),
        "FrictionParameters" => Box::new(
            GenericDspNodeUi::new("FrictionParameters", "Stribeck Stick-Slip Rosin Friction & Softening Core HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("static_friction_coeff", "Static Grip Friction Coefficient", 0.2, 1.5, 0.8, "mu_s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("kinetic_friction_coeff", "Dynamic Sliding Kinetic Friction", 0.05, 0.8, 0.25, "mu_k", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("stribeck_velocity_decay", "Stribeck Velocity Transition Decay", 0.01, 1.0, 0.12, "v_s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rosin_thermal_softening", "Sliding Thermal Rosin Softening", 0.0, 1.0, 0.35, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bow_normal_force_newtons", "Perpendicular Downward Normal Force", 0.05, 5.0, 0.9, "N", (34, 197, 94)))
        ),
        "HurdyGurdyWaypoint" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyWaypoint", "Hurdy-Gurdy Continuous Rosin Crank Gesture Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("crank_speed_rad_s", "Crank Rotational Speed", 0.0, 12.566, 6.283, "rad/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wrist_acceleration_pulse", "Wrist Coup-de-Poignet Pulse", 0.0, 10.0, 1.5, "pulse", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wheel_pressure", "Wooden Wheel Normal Pressure", 0.01, 1.0, 0.45, "norm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chien_clearance_mm", "Buzzing Bridge Chien Clearance", 0.05, 1.20, 0.35, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("drone_melody_mix", "Bourdon Drone vs Chanterelle Mix", 0.0, 1.0, 0.30, "bal", (34, 197, 94)))
        ),
        "GlassWaypoint" => Box::new(
            GenericDspNodeUi::new("GlassWaypoint", "Glass Armonica Spindle Velocity & Wet Rim Gesture Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("spindle_speed_rad_s", "Spindle Rotational Speed", 0.0, 18.85, 8.5, "rad/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("normal_force_n", "Wet Fingertip Normal Force", 0.05, 2.50, 0.65, "N", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("water_fill_level", "Bowl Water Level Tuning", 0.0, 1.0, 0.25, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Padded Striker Impact Velocity", 0.0, 1.5, 0.0, "vel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("moisture_lubrication", "Fingertip Water Lubrication", 0.1, 1.0, 0.75, "mu", (34, 197, 94)))
        ),
        "PipeOrganWaypoint" => Box::new(
            GenericDspNodeUi::new("PipeOrganWaypoint", "Cathedral Pipe Organ Pneumatic Registration Gesture Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wind_pressure_mmh2o", "Windchest Pneumatic Pressure", 40.0, 160.0, 85.0, "mmH2O", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("cutup_ratio", "Mouth Cutup Height Ratio", 0.15, 0.50, 0.28, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chiff_duration_ms", "Pipe Chiff Transient Duration", 5.0, 80.0, 24.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tracker_velocity", "Key Tracker Linkage Speed", 0.0, 1.0, 0.80, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tremulant_pulsation_hz", "Tremulant Valve Frequency", 2.0, 10.0, 5.0, "Hz", (34, 197, 94)))
        ),
        "PluckWaypoint" => Box::new(
            GenericDspNodeUi::new("PluckWaypoint", "Acoustic Plucked & Struck String Dynamics Gesture Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pluck_position_beta", "String Strike Position Beta", 0.05, 0.95, 0.14, "beta", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Plectrum Pluck Velocity", 0.0, 1.0, 0.75, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hammer_hardness", "Pluck Plectrum Core Hardness", 0.0, 1.0, 0.65, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("palm_mute_damping", "Fleshy Palm Mute Damping", 0.0, 1.0, 0.0, "damp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_bleed", "Sympathetic Sibling String Coupling", 0.0, 0.50, 0.15, "bleed", (34, 197, 94)))
        ),
        "EpWaypoint" => Box::new(
            GenericDspNodeUi::new("EpWaypoint", "Vintage Electric Piano Tine & Pickup Gesture Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_hardness", "Neoprene Hammer Tip Hardness", 0.0, 1.0, 0.55, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("air_gap_mm", "Inductive Pickup Air-Gap", 0.5, 5.0, 1.8, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bark_drive", "Coil Bark Saturation Drive", 0.0, 1.0, 0.40, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonebar_coupling", "Tonebar Sustained Coupling", 0.0, 1.0, 0.70, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damper_clunk_volume", "Damper Felt Release Clunk", 0.0, 1.0, 0.25, "vol", (34, 197, 94)))
        ),
        "MalletWaypoint" => Box::new(
            GenericDspNodeUi::new("MalletWaypoint", "Tuned Percussion Bar & Membrane Strike Gesture Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("radial_strike_pos", "Radial Strike Offset from Center", 0.0, 1.0, 0.35, "r", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Mallet Strike Impact Velocity", 0.0, 1.0, 0.80, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mallet_hardness", "Mallet Core Yarn/Rubber Hardness", 0.0, 1.0, 0.50, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rimshot_damping", "Edge Rimshot Acoustic Damping", 0.0, 1.0, 0.15, "norm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("air_cavity_enclosure", "Kettle Air Cavity Resonance", 0.0, 1.0, 0.65, "norm", (34, 197, 94)))
        ),
        "ShakuhachiWaypoint" => Box::new(
            GenericDspNodeUi::new("ShakuhachiWaypoint", "Bamboo Flute Embouchure & Meri/Kari Gesture Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("blowing_pressure_pa", "Mouth Air Blowing Pressure", 50.0, 4000.0, 850.0, "Pa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("embouchure_angle_deg", "Utaguchi Horn Lip Angle", 10.0, 60.0, 35.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("meri_kari_cents", "Meri/Kari Chin Tilt Intonation", -300.0, 200.0, 0.0, "cents", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("jet_distance_mm", "Air Jet Lip-to-Edge Distance", 2.0, 25.0, 6.5, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("murai_iki_intensity", "Murai-Iki Explosive Breath Burst", 0.0, 1.0, 0.15, "burst", (34, 197, 94)))
        ),
        "SitarWaypoint" => Box::new(
            GenericDspNodeUi::new("SitarWaypoint", "Sitar Mizrab Strike & Meend Fret Pull Gesture Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mizrab_velocity", "Mizrab Wire Plectrum Velocity", 0.0, 1.0, 0.82, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("meend_pull_semitones", "Lateral Fret Meend Pitch Deflection", 0.0, 5.0, 1.5, "semi", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jawari_gap_mm", "Curved Bone Jawari Clearance Gap", 0.01, 1.5, 0.28, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("jiva_thread_pos", "Jiva Cotton Thread Buzz Position", 0.0, 1.0, 0.45, "pos", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tarab_bleed", "Tarab Sympathetic Resonance Bleed", 0.0, 1.0, 0.60, "norm", (34, 197, 94)))
        ),
        "WoodwindWaypoint" => Box::new(
            GenericDspNodeUi::new("WoodwindWaypoint", "Woodwind Bore Acoustic Jet & Fingering Gesture Waypoint HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("blowing_pressure_kpa", "Mouth Air Blowing Pressure", 0.05, 4.00, 1.25, "kPa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("jet_distance_mm", "Air Jet Splitter Distance", 1.5, 15.0, 5.0, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("embouchure_angle_rad", "Embouchure Jet Incidence Angle", -0.5, 0.5, 0.0, "rad", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vibrato_depth", "Diaphragm Breath Vibrato Depth", 0.0, 2.0, 0.35, "semi", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vibrato_rate_hz", "Breath Vibrato Modulation Rate", 0.5, 15.0, 5.6, "Hz", (34, 197, 94)))
        ),
        "ArticulationBusSnapshot" => Box::new(
            GenericDspNodeUi::new("ArticulationBusSnapshot", "Bowing Kinematics & String Articulation State Bus HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bow_velocity_mps", "Bowing Sliding Velocity", -2.0, 2.0, 0.45, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bow_force_n", "Downward Bow Normal Force", 0.0, 5.0, 1.20, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bridge_proximity_beta", "Bridge Relative Distance Beta", 0.02, 0.50, 0.12, "beta", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rosin_adhesion", "Rosin Dynamic Contact Adhesion", 0.0, 1.0, 0.80, "mu", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vibrato_depth", "Left-Hand Finger Vibrato Depth", 0.0, 2.0, 0.25, "semi", (34, 197, 94)))
        ),
        "ToneholeParams" => Box::new(
            GenericDspNodeUi::new("ToneholeParams", "Woodwind Tonehole Acoustic Impedance & Scattering Junction HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("position_ratio", "Bore Fractional Longitudinal Position", 0.05, 0.95, 0.50, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hole_radius_mm", "Tonehole Inner Radius", 1.0, 12.0, 4.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chimney_height_mm", "Tonehole Chimney Wall Thickness", 0.5, 10.0, 2.5, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bore_radius_mm", "Acoustic Bore Inner Radius", 4.0, 25.0, 9.5, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("open_fraction", "Continuous Half-Hole Opening Fraction", 0.0, 1.0, 1.0, "frac", (34, 197, 94)))
        ),
        "StrikeContactResult" => Box::new(
            GenericDspNodeUi::new("StrikeContactResult", "Piano Hammer Felt Dynamic Contact Physics HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("contact_force_n", "Instantaneous String Contact Force", 0.0, 50.0, 4.5, "N", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hammer_displacement_mm", "Hammer Tip Displacement from Equilibrium", -5.0, 15.0, 2.1, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hammer_velocity_mps", "Instantaneous Striker Velocity", -10.0, 10.0, -0.8, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("felt_compression_mm", "Piano Felt Dynamic Compression Depth", 0.0, 5.0, 0.65, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("contact_active", "String Physical Contact State", true, (34, 197, 94)))
        ),
        "ToneholeScatteringResult" => Box::new(
            GenericDspNodeUi::new("ToneholeScatteringResult", "Acoustic Tonehole 3-Port Scattering Junction HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reflected_upstream", "Reflected Pressure Wave Toward Mouthpiece", -1.0, 1.0, -0.35, "kPa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transmitted_downstream", "Transmitted Pressure Wave Toward Bell", -1.0, 1.0, 0.65, "kPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("radiated_pressure", "Radiated Acoustic Pressure Into Room", -1.0, 1.0, 0.20, "kPa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("reflection_coeff", "Acoustic Shunt Reflection Coefficient", -1.0, 1.0, -0.45, "coeff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transmission_coeff", "Acoustic Shunt Transmission Coefficient", 0.0, 1.0, 0.55, "coeff", (34, 197, 94)))
        ),
        "FrictionResult" => Box::new(
            GenericDspNodeUi::new("FrictionResult", "Bowed String Stick-Slip Rosin Friction HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("string_velocity_mps", "String Velocity at Bowing Contact Point", -2.0, 2.0, 0.35, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("out_nut_wave", "Outgoing Reflected Wave Toward Fingerboard Nut", -1.0, 1.0, 0.15, "norm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("out_bridge_wave", "Outgoing Reflected Wave Toward Bridge", -1.0, 1.0, 0.22, "norm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("friction_force_n", "Dynamic Bow-String Friction Force", 0.0, 10.0, 1.45, "N", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("relative_sliding_velocity", "Relative Sliding Velocity Delta", -5.0, 5.0, 0.05, "m/s", (34, 197, 94)))
        ),
        "WindchestConfig" => Box::new(
            GenericDspNodeUi::new("WindchestConfig", "Pipe Organ Aerodynamic Windchest Reservoir HUD", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("nominal_pressure_mmh2o", "Windchest Static Air Pressure", 40.0, 160.0, 80.0, "mmH2O", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("sag_coefficient", "Reservoir Bellows Pressure Sag", 0.001, 0.05, 0.0065, "coeff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("recovery_time_sec", "Reservoir Replenishment Blower Recovery", 0.01, 0.5, 0.08, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tremulant_rate_hz", "Pneumatic Tremulant Exhaust Rate", 2.0, 10.0, 5.5, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tremulant_depth", "Exhaust Tremulant Pulsation Depth", 0.0, 0.5, 0.12, "depth", (34, 197, 94)))
        ),
        "EpGesturePattern" => Box::new(
            GenericDspNodeUi::new("EpGesturePattern", "Electric Piano Tine Hammer Strike & Pickup Gesture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Rubber Hammer Dynamic Strike Velocity", 0.0, 127.0, 90.0, "vel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pickup_distance_mm", "Electromagnetic Pickup Air Gap Distance", 0.5, 10.0, 2.2, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tine_stiffness", "Spring Steel Tine Inharmonic Stiffness", 0.1, 5.0, 1.0, "stiff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damper_release_ms", "Damper Felt Cushion Release Decay", 50.0, 2000.0, 350.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bell_tone", "Asymmetric Tonebar Chime Bell Harmonic", 0.0, 1.0, 0.65, "tone", (34, 197, 94)))
        ),
        "BowingGesturePattern" => Box::new(
            GenericDspNodeUi::new("BowingGesturePattern", "Continuous Friction Bowing Physics & Rosin Slip Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bow_pressure_n", "Normal Bow Downward Contact Force", 0.05, 5.0, 1.2, "N", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_velocity_mps", "Longitudinal Bow Stroke Velocity", 0.01, 2.0, 0.35, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bow_position", "Bridge to Fingerboard Contact Position (Beta)", 0.02, 0.3, 0.1, "beta", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rosin_friction", "Rosin Dynamic Stick-Slip Friction Coefficient", 0.1, 1.0, 0.55, "mu", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("sul_ponticello", "Sul Ponticello Extreme Harmonic Scratch Mode", false, (34, 197, 94)))
        ),
        "KotoGesturePattern" => Box::new(
            GenericDspNodeUi::new("KotoGesturePattern", "Traditional Japanese 13-String Koto Plectrum Gesture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tsume_angle_deg", "Ivory Tsume Plectrum Attack Angle", 0.0, 90.0, 45.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pluck_force", "Plectrum String Snap Release Force", 0.0, 1.0, 0.75, "force", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("string_tension_n", "Silk String Tuning Fundamental Tension", 50.0, 400.0, 180.0, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("ji_bridge_pressure", "Movable Ji Bridge Soundboard Downbearing", 0.1, 5.0, 2.0, "bar", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("oshide_bend_semitones", "Left-Hand Oshide String Bending Depth", 0.0, 4.0, 0.0, "semi", (34, 197, 94)))
        ),
        "MalletGesturePattern" => Box::new(
            GenericDspNodeUi::new("MalletGesturePattern", "Idiophone Dual-Mallet Acoustic Strike & Roll Gesture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("strike_force", "Mallet Downward Strike Dynamic Force", 0.0, 1.0, 0.8, "force", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_enum("head_hardness", "Mallet Core & Wrap Hardness Material", vec!["Soft Yarn (Vibraphone)".into(), "Medium Rubber (Marimba)".into(), "Hard Phenolic (Xylophone)".into(), "Brass Ball (Glockenspiel)".into()], 1, (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("strike_position", "Bar Strike Coordinate (0 Node, 1 Center)", 0.0, 1.0, 0.85, "pos", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damping_viscosity", "Felt Damper Decay Time Constant", 10.0, 2000.0, 450.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("roll_frequency_hz", "Continuous Tremolo Mallet Roll Rate", 2.0, 30.0, 14.0, "Hz", (34, 197, 94)))
        ),
        "PipeOrganGesturePattern" => Box::new(
            GenericDspNodeUi::new("PipeOrganGesturePattern", "Pipe Organ Mechanical Tracker Key & Pallet Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pallet_speed", "Mechanical Pallet Valve Opening Speed", 0.01, 1.0, 0.45, "speed", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wind_pressure_mm", "Windchest Water Column Hydrostatic Pressure", 40.0, 150.0, 75.0, "mmAq", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tracker_elasticity", "Tracker Wire Mechanical Elasticity", 0.1, 2.0, 1.0, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("key_travel_mm", "Console Keyboard Key Travel Depth", 5.0, 15.0, 9.5, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_bool("chiff_articulation", "Transient Flue Edge Chiff Articulation Mode", true, (34, 197, 94)))
        ),
        "ShakuhachiGesturePattern" => Box::new(
            GenericDspNodeUi::new("ShakuhachiGesturePattern", "Bamboo Shakuhachi Breath Flow & Meri/Kari Gesture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("blowing_angle_deg", "Lip Stream Embouchure Blowing Angle", 15.0, 75.0, 42.0, "deg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("air_pressure_kpa", "Lung Exhalation Acoustic Air Pressure", 0.2, 3.5, 1.2, "kPa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("utaguchi_gap_mm", "Bamboo Utaguchi Sharp Blowing Edge Gap", 0.5, 5.0, 1.8, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("meri_kari_cents", "Head Tilt Meri (Down) / Kari (Up) Pitch Bend", -200.0, 150.0, 0.0, "cents", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("breath_turbulence", "Aperiodic Flute Jet Breath Turbulence", 0.0, 1.0, 0.35, "ratio", (34, 197, 94)))
        ),
        "SitarGesturePattern" => Box::new(
            GenericDspNodeUi::new("SitarGesturePattern", "North Indian Classical Sitar Meend Bend & Mizrab Gesture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("meend_bend_semitones", "Lateral Fret Pull Meend Pitch Bend", 0.0, 7.0, 0.0, "semi", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mizrab_angle_deg", "Finger Wire Mizrab Pluck Attack Angle", 10.0, 80.0, 45.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("jawari_buzz_depth", "Curved Bone Jawari Bridge Buzz Intensity", 0.0, 1.0, 0.8, "buzz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chikari_strike_force", "High Rhythmic Chikari Drone Strike Force", 0.0, 1.0, 0.6, "vel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_coupling", "Tarab Resonator Gourd Acoustic Coupling", 0.0, 1.0, 0.72, "ratio", (34, 197, 94)))
        ),
        "SpringGesturePattern" => Box::new(
            GenericDspNodeUi::new("SpringGesturePattern", "Mechanical Spring Reverb Tank Perturbation & Kick", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("kick_intensity", "Physical Enclosure Kick Perturbation Force", 0.0, 1.0, 0.0, "force", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spring_tension_n", "Helical Wire Longitudinal Spring Tension", 0.5, 25.0, 4.5, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispersion_skew", "Chirp Inharmonic Phase Dispersion Skew", 0.1, 3.0, 1.25, "skew", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("decay_time_s", "Reverberant Helical Wave Decay Duration", 0.5, 10.0, 3.5, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("viscous_damping", "Magnetic & Viscous Oil End Damping", 0.01, 1.0, 0.15, "damp", (34, 197, 94)))
        ),
        "WoodwindGesturePattern" => Box::new(
            GenericDspNodeUi::new("WoodwindGesturePattern", "Woodwind Tonehole Cross-Fingering & Air Jet Impedance", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jet_velocity_mps", "Air Column Excitation Jet Velocity", 5.0, 60.0, 24.0, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("reed_aperture_mm", "Excitation Flue/Reed Mouth Aperture", 0.1, 4.0, 1.1, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tonehole_uncover_ratio", "Acoustic Tonehole Key Uncover Area", 0.0, 1.0, 1.0, "area", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("finger_pad_damping", "Skin Pad Acoustic Impedance Damping", 0.01, 1.0, 0.25, "damp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("vortex_shedding_rate", "Blowing Lip Vortex Shedding Oscillation", 100.0, 8000.0, 1200.0, "Hz", (34, 197, 94)))
        ),
"BellowsGesturePattern" => Box::new(
            GenericDspNodeUi::new("BellowsGesturePattern", "Acoustic Physical Model Bellows Kinematics & Pressure Flow", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pressure_velocity", "Bellows Dynamic Compression Velocity", 0.0, 10.0, 2.5, "kPa/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("direction", "Bellows Mechanical Stroke Direction", 0.0, 3.0, 0.0, "dir", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("transition_smoothing_ms", "Push/Pull Direction Reversal Smoothing", 1.0, 200.0, 35.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("air_valve_bleed", "Silent Air Release Valve Flow Ratio", 0.0, 1.0, 0.05, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reed_excitation_gain", "Chamber Reed Acoustic Coupling Drive", 0.0, 2.0, 1.0, "gain", (34, 197, 94)))
        ),
        "ClavinetGesturePattern" => Box::new(
            GenericDspNodeUi::new("ClavinetGesturePattern", "Clavinet D6 Dynamic Rubber Tangent Strike & Mute Action", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tangent_strike_velocity", "Tangent Key Strike Impact Velocity", 0.0, 127.0, 95.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("release_damping_rate", "Damper Yarn Felt Release Decay Rate", 0.1, 50.0, 12.0, "s^-1", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pickup_flux_bias", "Dual-Coil Differential Magnetic Flux Bias", -1.0, 1.0, 0.2, "bias", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mute_slider_engagement", "Mechanical Sliding Mute Felt Engagement", 0.0, 1.0, 0.0, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tangent_rebound_damping", "Tangent Post-Impact Elastic Rebound Damping", 0.05, 1.0, 0.85, "damping", (34, 197, 94)))
        ),
        "GlassGesturePattern" => Box::new(
            GenericDspNodeUi::new("GlassGesturePattern", "Franklin Lead Crystal Armonica Rotational Friction Gesture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("rotational_rim_velocity", "Spindle Bowl Rim Peripheral Velocity", 0.1, 10.0, 1.5, "m/s", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("finger_friction_pressure", "Moistened Fingertip Contact Downforce", 0.01, 5.0, 0.6, "N", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("slip_stick_frequency", "Fundamental Boundary Slip-Stick Frequency", 50.0, 8000.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("contact_moistness", "Fingertip Fluid Lubrication Layer Ratio", 0.0, 1.0, 0.8, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("water_level_cent_detune", "Fluid Mass Loading Microtonal Detune", -50.0, 50.0, 0.0, "cents", (34, 197, 94)))
        ),
        "GrandPianoGesturePattern" => Box::new(
            GenericDspNodeUi::new("GrandPianoGesturePattern", "Concert Grand Escapement & Hammer Repetition Mechanics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hammer_strike_velocity", "Hammer Trichord Impact Strike Velocity", 0.0, 127.0, 100.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("let_off_distance_mm", "Escapement Let-Off Clearance Distance", 0.5, 4.0, 1.5, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("damper_lift_amount", "Sustain Damper Felt Elevation Ratio", 0.0, 1.0, 1.0, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hammer_felt_hardness", "Wool Hammer Felt Nonlinear Elasticity", 0.1, 2.0, 1.0, "coeff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("duplex_scale_coupling", "Aliquots & Duplex Sympathetic Coupling", 0.0, 1.0, 0.35, "ratio", (34, 197, 94)))
        ),
        "HurdyGurdyGesturePattern" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyGesturePattern", "Hurdy Gurdy Rosin Wheel & Coup de Poignet Buzz Gesture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("wheel_crank_rpm", "Wooden Crank Wheel Rotational Speed", 0.0, 240.0, 80.0, "RPM", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("rosin_friction_coeff", "Wheel-String Rosin Boundary Stick-Slip", 0.1, 1.0, 0.55, "mu", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("coup_de_poignet_accel", "Wrist Acceleration Coup-de-Poignet Pulse", 0.0, 50.0, 5.0, "rad/s^2", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("chien_gap_clearance", "Trompette Buzzing Dog Bridge Gap", 0.1, 3.0, 0.8, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tangent_impact_force", "Key Tangent Chanterelle Contact Force", 0.1, 5.0, 1.2, "N", (34, 197, 94)))
        ),
        "PluckGesturePattern" => Box::new(
            GenericDspNodeUi::new("PluckGesturePattern", "Plucked String Dynamics & Plectrum Angle Gesture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pick_displacement_mm", "Initial Lateral String Release Amplitude", 0.1, 10.0, 2.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pluck_position_ratio", "Relative String Length Pluck Position", 0.01, 0.5, 0.13, "pos", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pick_angle_degrees", "Plectrum Attack Angle Relative To String", 0.0, 90.0, 25.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("plectrum_stiffness", "Plectrum Material Hardness & Flexibility", 0.1, 2.0, 1.0, "stiff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("scrape_speed_ms", "Edge Scrape Duration Along Wire Wrap", 0.0, 200.0, 15.0, "ms", (34, 197, 94)))
        ),
        "ArmonicaProfile" => Box::new(
            GenericDspNodeUi::new("ArmonicaProfile", "Glass Armonica Acoustic & Physical Material Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("lead_crystal_content", "Lead Crystal Oxide Content Percentage", 0.0, 40.0, 24.0, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bowl_wall_thickness_mm", "Glass Bowl Wall Rim Radial Thickness", 0.5, 6.0, 2.2, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bowl_diameter_cm", "Outer Rim Outer Circular Diameter", 5.0, 40.0, 18.0, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("acoustic_q_factor", "Crystal Mechanical Resonance Q-Factor", 100.0, 10000.0, 3200.0, "Q", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("thermal_detune_ppm", "Thermal Expansion Drift Coefficient", -100.0, 100.0, 0.0, "ppm", (239, 68, 68)))
        ),
        "CassottoProfile" => Box::new(
            GenericDspNodeUi::new("CassottoProfile", "Accordion Cassotto Tone Chamber Acoustic Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("chamber_volume_liters", "Internal Wooden Cavity Air Volume", 0.2, 5.0, 1.2, "L", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("baffle_lpf_cutoff_hz", "Wood Soundbox Acoustic LPF Cutoff", 500.0, 8000.0, 2400.0, "Hz", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("absorption_coeff", "Aged Spruce Wall Acoustic Absorption", 0.05, 0.8, 0.22, "alpha", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispersion_angle_deg", "Grille Soundboard Dispersion Angle", 15.0, 180.0, 75.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("cavity_resonance_q", "Chamber Standing Wave Resonance Q", 0.5, 10.0, 2.8, "Q", (239, 68, 68)))
        ),
        "ChienMaterialProfile" => Box::new(
            GenericDspNodeUi::new("ChienMaterialProfile", "Trompette Buzzchien Hardwood & Bone Material Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("material_density", "Dog Bridge Foot Bulk Density", 500.0, 2500.0, 1350.0, "kg/m^3", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("restitution_coefficient", "Elastic Kinetic Impact Rebound Ratio", 0.2, 0.95, 0.78, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("foot_contact_area_mm2", "Soundboard Foot Grazing Footprint", 1.0, 25.0, 6.0, "mm^2", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("buzz_damping_rate", "Inter-Impact Buzz Vibration Damping", 1.0, 100.0, 18.0, "s^-1", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bending_compliance", "Dog Slender Tail Bending Compliance", 0.01, 2.0, 0.45, "mm/N", (34, 197, 94)))
        ),
        "ClavinetProfile" => Box::new(
            GenericDspNodeUi::new("ClavinetProfile", "Clavinet D6 Electro-Acoustic Hardware Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pickup_dc_resistance_kohm", "Pickup Coil Winding DC Resistance", 3.0, 15.0, 7.2, "kOhm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("magnetic_saturation_point", "Magnetic Core Flux Saturation Flux", 0.2, 2.5, 1.1, "T", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("string_gauge_tension", "Core String Gauge Static Tension", 40.0, 120.0, 72.0, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rubber_durometer_shore_a", "Neoprene Tangent Tip Hardness", 30.0, 95.0, 65.0, "Shore A", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("humbucking_cancellation_db", "Reverse-Wound Hum Rejection Ratio", 0.0, 60.0, 42.0, "dB", (34, 197, 94)))
        ),
        "ElectricPianoProfile" => Box::new(
            GenericDspNodeUi::new("ElectricPianoProfile", "Vintage Electromechanical Tine Piano Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tine_taper_mass_ratio", "Swaged Tine Mass Taper Gradient", 0.2, 1.0, 0.62, "ratio", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tonebar_resonance_hz", "Cast Iron Tonebar Resonant Tuning", 100.0, 4000.0, 880.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("pickup_air_gap_mm", "Tine-To-Pickup Pole Clearance Gap", 0.5, 5.0, 1.8, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hammer_tip_hardness", "Register Zone Hammer Tip Durometer", 20.0, 90.0, 55.0, "duro", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damper_decay_seconds", "Note-Off Damper Felt Muting Duration", 0.05, 2.0, 0.35, "s", (34, 197, 94)))
        ),
        "FreeReedProfile" => Box::new(
            GenericDspNodeUi::new("FreeReedProfile", "Free Reed Aerodynamics & Swedish Steel Metallurgy Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reed_thickness_mm", "Cold-Rolled Steel Reed Tongue Gauge", 0.05, 1.5, 0.35, "mm", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vent_clearance_microns", "Reed Plate Slot Milling Clearance", 5.0, 100.0, 25.0, "um", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("deflection_stiffness", "Clamped Root Bending Spring Constant", 10.0, 500.0, 120.0, "N/m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pressure_drop_threshold_pa", "Minimum Air Oscillation Excitation Pressure", 20.0, 500.0, 85.0, "Pa", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tongue_curvature_offset", "Pre-Voiced Upward Tip Arch Offset", -0.5, 0.5, 0.08, "mm", (34, 197, 94)))
        ),
        "CrystalMaterialProfile" => Box::new(
            GenericDspNodeUi::new("CrystalMaterialProfile", "High-Purity Fused Silica Crystal Material Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("silica_purity_percent", "Fused Silica Chemical Purity Ratio", 90.0, 100.0, 99.8, "%", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("shear_modulus_gpa", "Torsional Shear Modulus Elasticity", 10.0, 80.0, 31.0, "GPa", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("crystal_density_kg_m3", "Bulk Resonator Volumetric Density", 1500.0, 3500.0, 2200.0, "kg/m^3", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("surface_roughness_nm", "Optical Polish Root-Mean-Square Roughness", 1.0, 500.0, 15.0, "nm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("internal_loss_angle", "Intrinsic Mechanical Dissipation Loss", 0.00001, 0.01, 0.0002, "loss", (34, 197, 94)))
        ),
        "CrystallineLattice" => Box::new(
            GenericDspNodeUi::new("CrystallineLattice", "Zero-Gravity Acoustic Modal Crystal Lattice Network", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("lattice_node_count", "Discrete Point Masses In Simulation Lattice", 8.0, 512.0, 64.0, "nodes", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("inter_node_spring_stiff", "Inter-Nodal Spring Coupling Stiffness", 100.0, 10000.0, 2400.0, "N/m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("phonon_dispersion_velocity", "Acoustic Phonon Wavefront Velocity", 200.0, 6000.0, 1500.0, "m/s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lattice_spacing_angstroms", "Geometric Inter-Atomic Nodal Spacing", 1.0, 50.0, 12.0, "A", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("boundary_reflection_coeff", "Lattice Boundary Wall Energy Reflection", 0.0, 1.0, 0.88, "refl", (34, 197, 94)))
        ),
        "PipeOrganProfile" => Box::new(
            GenericDspNodeUi::new("PipeOrganProfile", "Baroque & Gothic Pipe Organ Registration & Scaling Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("registration_mode", "Pipe Organ Stop Registration Mode", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("plenum_mixture_rank", "Plenum Compound Mixture Ranks", 1.0, 8.0, 4.0, "ranks", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("windchest_pressure_mmws", "Tracker Windchest Air Pressure", 40.0, 250.0, 95.0, "mmWS", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pipe_scaling_ratio", "Normmensur Pipe Scaling Ratio", 0.6, 1.8, 1.0, "scale", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("reed_tongue_buzz", "Brass Reed Tongue Vibratory Buzz", 0.0, 1.0, 0.35, "buzz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("organo_pleno_sync", "Organo Pleno Multivoice Waveguide Sync", true, (16, 185, 129)))
        ),
        "PluckedInstrumentProfile" => Box::new(
            GenericDspNodeUi::new("PluckedInstrumentProfile", "Acoustic Plucked String Instrument Physics Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("instrument_type_mode", "Plucked Instrument Acoustic Mode", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("string_stiffness_b", "Inharmonic String Bending Stiffness", 0.0001, 0.05, 0.0015, "disp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("body_coupling_db", "Bridge-to-Soundboard Coupling Gain", -36.0, 0.0, -12.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("pluck_width_ratio", "Plectrum Contact Width Ratio", 0.01, 0.50, 0.15, "width", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_sustain_sec", "Sympathetic Open String Sustain", 0.1, 12.0, 3.5, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("bridge_polarization_sync", "Dual-Plane Polarization Coupling Sync", true, (16, 185, 129)))
        ),
        "MembraneInstrumentProfile" => Box::new(
            GenericDspNodeUi::new("MembraneInstrumentProfile", "Percussion Membrane Drum & Cavity Acoustic Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("membrane_type_mode", "Percussion Membrane Instrument Mode", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("kettle_air_volume_liters", "Acoustic Cavity Air Volume", 5.0, 250.0, 65.0, "L", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("head_tension_n_m", "Drum Skin Radial Tension", 500.0, 8000.0, 2400.0, "N/m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("snare_wire_rattle_gain", "Resonant Snare Wire Rattle Gain", 0.0, 1.0, 0.0, "rattle", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("nonlinear_pitch_drop_cents", "High-Displacement Pitch Drop Envelope", 0.0, 600.0, 120.0, "cents", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("dual_head_coupling_sync", "Batter & Resonant Head Air Coupling Sync", true, (16, 185, 129)))
        ),
        "MeshMaterialProfile" => Box::new(
            GenericDspNodeUi::new("MeshMaterialProfile", "2D Waveguide Resonator Physical Mesh Material Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mesh_geometry_mode", "Waveguide Mesh Material Geometry", 0.0, 2.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("propagation_wave_speed", "Transverse Wave Propagation Speed", 50.0, 2000.0, 340.0, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("junction_damping_coeff", "Inter-Junction Loss Dissipation Factor", 0.001, 0.20, 0.025, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rim_boundary_reflection", "Boundary Termination Reflection Coefficient", -1.0, 1.0, -0.98, "coeff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("inharmonic_stiffness_disp", "Biharmonic Plate Stiffness Dispersion", 0.0, 1.0, 0.15, "stiff", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("mesh_energy_conservation_sync", "Strict Energy Conservation Watchdog", true, (16, 185, 129)))
        ),
        "ShakuhachiProfile" => Box::new(
            GenericDspNodeUi::new("ShakuhachiProfile", "Japanese Traditional Shakuhachi Bamboo Flute Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("flute_tradition_mode", "Shakuhachi Tradition & Performance Style", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bore_length_shaku", "Nominal Flute Length in Shaku Units", 1.4, 3.0, 1.8, "shaku", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("blowing_edge_angle_deg", "Utaguchi Sharp Blowing Edge Angle", 20.0, 60.0, 38.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("breath_turbulence_ratio", "Muraiki Breath Noise Turbulence Level", 0.0, 1.0, 0.40, "noise", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("meri_kari_bend_cents", "Meri/Kari Chin Angle Pitch Bend", -300.0, 100.0, 0.0, "cents", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("madake_root_bore_sync", "Madake Bamboo Root Node Irregularity Sync", true, (16, 185, 129)))
        ),
        "SitarProfile" => Box::new(
            GenericDspNodeUi::new("SitarProfile", "Indian Classical Sitar & Jawari Bridge Acoustic Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("sitar_tradition_mode", "Classical Sitar Stylistic Tradition", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jawari_buzz_curvature", "Jawari Parabolic Bone Bridge Curvature", 0.1, 1.0, 0.85, "buzz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tarafdar_sympathetic_gain", "Tarafdar Sympathetic Resonance Gain", -36.0, 6.0, 0.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tabli_spruce_coupling", "Toon Wood Tabli Soundboard Coupling", 0.1, 1.0, 0.72, "couple", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("jiva_thread_position_mm", "Cotton Jiva Thread Fine Adjustment", 0.1, 10.0, 2.4, "mm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("gourd_resonator_phase_sync", "Upper Tumba & Lower Kaddu Gourd Phase Sync", true, (16, 185, 129)))
        ),
        "SoundboardProfile" => Box::new(
            GenericDspNodeUi::new("SoundboardProfile", "Concert Grand Piano Soundboard Acoustic Radiation Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("soundboard_model_mode", "Concert Grand Soundboard Model", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wood_density_kg_m3", "Sitka Spruce Soundboard Density", 300.0, 700.0, 420.0, "kg/m³", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bridge_admittance_scale", "Bridge Mechanical Admittance Scale", 0.1, 2.5, 1.0, "admit", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rib_stiffening_factor", "Transverse Soundboard Rib Stiffness", 0.5, 3.0, 1.4, "stiff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("prompt_aftersound_ratio", "Prompt Sound vs Lingering Aftersound Ratio", 0.1, 1.0, 0.55, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("soundboard_modal_matrix_sync", "Full Modal Admittance Matrix Sync", true, (16, 185, 129)))
        ),
        "TonewheelOrganProfile" => Box::new(
            GenericDspNodeUi::new("TonewheelOrganProfile", "Hammond Tonewheel Drawbar Organ Sound Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("drawbar_preset_mode", "Tonewheel Organ Registration Style", 0.0, 5.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("drawbar_16_sub", "16-Foot Sub-Octave Drawbar Level", 0.0, 8.0, 8.0, "step", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("drawbar_8_fundamental", "8-Foot Fundamental Unison Drawbar", 0.0, 8.0, 8.0, "step", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("drawbar_4_octave", "4-Foot Octave Harmonic Drawbar", 0.0, 8.0, 8.0, "step", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("percussion_harmonic_select", "Harmonic Percussion Transient Mode", 0.0, 3.0, 3.0, "mode", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("scanner_vibrato_chorus_sync", "Mechanical Scanner Vibrato/Chorus Sync", true, (16, 185, 129)))
        ),
        "WoodwindInstrumentProfile" => Box::new(
            GenericDspNodeUi::new("WoodwindInstrumentProfile", "Acoustic Woodwind Flute & Labium Jet Instrument Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("flute_instrument_mode", "Woodwind Acoustic Instrument Mode", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("embouchure_flue_distance", "Lip-to-Labium Flue Distance", 2.0, 15.0, 6.0, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("air_jet_velocity_mps", "Blowing Air Jet Streaming Speed", 5.0, 50.0, 22.0, "m/s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vortex_shedding_q", "Labium Vortex Shedding Quality Q", 2.0, 30.0, 12.0, "Q", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pipe_end_reflection_loss", "Open End Acoustic Radiation Loss", 0.01, 0.30, 0.08, "loss", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("fipple_split_jet_sync", "Hydrodynamic Jet Splicing Sync", true, (16, 185, 129)))
        ),
        "ToneholeGrid" => Box::new(
            GenericDspNodeUi::new("ToneholeGrid", "Acoustic Tonehole Impedance Lattice & Key Venting Grid", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("total_bore_length_m", "Nominal Acoustic Bore Length", 0.2, 1.5, 0.60, "m", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bore_radius_m", "Acoustic Bore Inner Radius", 0.003, 0.030, 0.0095, "m", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_log("lattice_cutoff_hz", "Tonehole Lattice Cutoff Frequency", 500.0, 12000.0, 2200.0, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("junction_loss", "Wall Viscous-Thermal Damping Factor", 0.95, 0.9999, 0.998, "factor", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("fingering_mask", "Active Fingering Key Mask Bitmask", 0.0, 5.0, 0.0, "mask", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("half_hole_vent_fraction", "Microtonal Half-Holing Shading Ratio", 0.0, 1.0, 0.0, "ratio", (16, 185, 129)))
        ),
        "IdiophoneResonator" => Box::new(
            GenericDspNodeUi::new("IdiophoneResonator", "Struck Idiophone Modal Resonator Bank & Mallet Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("instrument_profile", "Idiophone Instrument Profile", 0.0, 5.0, 0.0, "prof", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_log("fundamental_hz", "Resonator Fundamental Frequency", 20.0, 4000.0, 261.63, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("mallet_hardness", "Hertzian Mallet Contact Hardness", 0.05, 1.0, 0.5, "hard", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("strike_velocity", "Striking Impact Velocity", 0.0, 127.0, 100.0, "vel", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("decay_damping_time_s", "Modal Ring Decay Damping Time", 0.05, 15.0, 2.5, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("resonator_tube_coupling", "Tuned Acoustic Resonator Pipe Coupling", 0.0, 1.0, 0.8, "ratio", (16, 185, 129)))
        ),
        "GrandPianoArticulation" => Box::new(
            GenericDspNodeUi::new("GrandPianoArticulation", "Concert Grand Piano Hammer Strike & Escapement Articulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("touch_velocity_curve", "Hammer Strike Velocity Response Curve", 0.0, 3.0, 0.0, "curve", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("escapement_distance_mm", "Hammer Escapement Blow Distance", 1.0, 5.0, 2.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("una_corda_shift", "Una Corda Soft Pedal Hammer Offset", 0.0, 1.0, 0.0, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("damper_resonance_gain", "Sympathetic Duplex Damper Resonance Gain", 0.0, 2.0, 1.0, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_key_release_thud", "Synthesize Mechanical Key Release Thud", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("hammer_hardness_aging", "Felt Wear & Hardness Voicing Factor", 0.1, 2.0, 1.0, "factor", (249, 115, 22)))
        ),
        "PipeOrganArticulation" => Box::new(
            GenericDspNodeUi::new("PipeOrganArticulation", "Pipe Organ Pallet Valve Tracker Touch & Windchest Articulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("tracker_action_style", "Mechanical Tracker Valve Responsiveness", 0.0, 3.0, 0.0, "style", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pallet_opening_time_ms", "Pallet Valve Opening Velocity", 2.0, 80.0, 15.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("windchest_sag_depth", "Windchest Pressure Sag on Dense Chords", 0.0, 0.30, 0.08, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chif_transient_intensity", "Pipe Attack Transient Chif Intensity", 0.0, 1.5, 0.7, "intensity", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("swell_shutter_angle_deg", "Swell Chamber Enclosure Shutter Angle", 0.0, 90.0, 45.0, "deg", (34, 197, 94)))
        ),
        "MalletArticulation" => Box::new(
            GenericDspNodeUi::new("MalletArticulation", "Struck Idiophone Mallet Impact Dynamics & Articulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mallet_core_material", "Mallet Head Core Construction Material", 0.0, 4.0, 1.0, "core", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("contact_eccentricity", "Bar Strike Eccentricity Off-Center Ratio", 0.0, 0.8, 0.15, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("felt_wrap_thickness_mm", "Outer Yarn / Felt Cushion Thickness", 0.5, 10.0, 3.0, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("roll_cadence_damping", "Mallet Tremolo Roll Resonance Damping", 0.0, 1.0, 0.25, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("impact_bite_velocity", "Nonlinear Contact Deformation Force", 0.5, 3.0, 1.2, "force", (34, 197, 94)))
        ),
        "EpModelType" => Box::new(
            GenericDspNodeUi::new("EpModelType", "Electromechanical Vintage Stage Piano Voice Architecture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("vintage_model_selection", "Electromechanical Piano Model Architecture", 0.0, 4.0, 0.0, "model", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pickup_tine_distance_mm", "Inductive Pickup to Tine Air Gap", 0.5, 5.0, 1.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tine_bark_saturation", "High-Velocity Neoprene Hammer Bark", 0.0, 2.0, 0.85, "drive", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tonebar_sustain_seconds", "Cast Iron Tonebar Sympathetic Ring Time", 1.0, 12.0, 4.5, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_damper_felt_buzz", "Model Damper Felt Partial Buzz on Release", true, (34, 197, 94)))
        ),
        "PluckArticulation" => Box::new(
            GenericDspNodeUi::new("PluckArticulation", "Acoustic Plectrum Plucking Physics & Scrape Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("plectrum_material_gauge", "Plectrum Material & Thickness Specification", 0.0, 4.0, 1.0, "gauge", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pluck_angle_degrees", "Plectrum Attack Angle Relative to String", 0.0, 60.0, 20.0, "deg", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("flesh_nail_ratio", "Fingerstyle Flesh vs Nail Contact Blend", 0.0, 1.0, 0.5, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pick_release_snap", "String Snap Release Transient Velocity", 0.1, 2.0, 1.0, "vel", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("wound_string_scrape", "Wound Bass String Longitudinal Scrape Amount", 0.0, 1.0, 0.15, "amount", (34, 197, 94)))
        ),
        "RotaryArticulation" => Box::new(
            GenericDspNodeUi::new("RotaryArticulation", "Dual-Rotor Horn & Drum Mechanical Leslie Dynamics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("motor_speed_command", "Mechanical Motor Speed Setting", 0.0, 3.0, 1.0, "speed", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("horn_accel_time_s", "High-Frequency Horn Acceleration Time", 0.5, 4.0, 1.6, "s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("drum_accel_time_s", "Low-Frequency Drum Rotor Inertia Time", 2.0, 10.0, 5.5, "s", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("doppler_pitch_depth_cents", "Acoustic Doppler Pitch Modulation Depth", 5.0, 60.0, 25.0, "cents", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mic_separation_angle_deg", "Stereo Microphone Pair Placement Angle", 60.0, 180.0, 120.0, "deg", (34, 197, 94)))
        ),
        "ShakuhachiArticulation" => Box::new(
            GenericDspNodeUi::new("ShakuhachiArticulation", "Traditional Japanese Shakuhachi Bamboo Articulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("head_tilt_posture", "Shakuhachi Head Angle Pitch Bending", 0.0, 3.0, 0.0, "angle", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("muraiki_breath_burst", "Muraiki Explosive Breath Noise Turbulence", 0.0, 1.0, 0.2, "amount", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("nayashi_glide_rate", "Nayashi Microtonal Pitch Glide Transition Rate", 10.0, 500.0, 80.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("utaguchi_jet_distance_mm", "Utaguchi Sharp Edge Lip Distance", 2.0, 12.0, 5.5, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bamboo_node_resonance", "Root-End Bamboo Node Internal Irregularity", 0.0, 1.0, 0.65, "ratio", (34, 197, 94)))
        ),
        "SitarArticulation" => Box::new(
            GenericDspNodeUi::new("SitarArticulation", "Classical Indian Sitar Meend Bending & Jawari Buzz Articulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("meend_bend_semitones", "Transverse String Pull Meend Range", 0.0, 7.0, 4.0, "semitones", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("jawari_bridge_curvature", "Camel Bone Jawari Bridge Slope Profile", 0.0, 3.0, 0.0, "curv", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("chikari_drone_level", "Chikari High Drone String Strike Energy", 0.0, 1.5, 0.8, "energy", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("sympathetic_tarab_resonance", "Tarab Resonant String Sympathetic Coupling", 0.0, 2.0, 1.2, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("mizrab_wire_strike", "Model Wire Mizrab Finger-Plectrum Metallic Attack", true, (34, 197, 94)))
        ),
        "SpringArticulation" => Box::new(
            GenericDspNodeUi::new("SpringArticulation", "Electromechanical Spring Reverb Tank Kick & Dispersion Articulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("spring_tank_geometry", "Physical Reverb Tank Mechanical Geometry", 0.0, 3.0, 1.0, "geom", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("spring_tank_kick_impulse", "Mechanical Chassis Impact / Kick Force", 0.0, 2.0, 0.0, "impulse", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispersion_chirp_coefficient", "High-Frequency Chirp Dispersion Constant", 10.0, 100.0, 45.0, "disp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("transducer_drive_saturation", "Input Electromagnetic Transducer Overdrive", 0.0, 2.0, 0.4, "drive", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("felt_damper_pad_damping", "Mechanical Felt Edge Damper Attenuation", 0.0, 1.0, 0.25, "ratio", (34, 197, 94)))
        ),
        "WoodwindArticulation" => Box::new(
            GenericDspNodeUi::new("WoodwindArticulation", "Woodwind Embouchure Bite Pressure & Acoustic Jet Articulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reed_damping_mode", "Tongue Articulation Damping Mode", 0.0, 3.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("embouchure_bite_pressure", "Lip Embouchure Pinch Pressure", 0.1, 2.0, 1.0, "pressure", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("flutter_tongue_rate_hz", "Fluttertongue Vibration Frequency", 10.0, 35.0, 22.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("overblow_register_hysteresis", "Register Transition Overblow Hysteresis", 0.1, 1.0, 0.4, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("breath_noise_ratio", "Unvoiced Breath Noise Air Leakage", 0.0, 0.5, 0.08, "ratio", (34, 197, 94)))
        ),
        "JiBridgeProfile" => Box::new(
            GenericDspNodeUi::new("JiBridgeProfile", "Movable Triangular Ji Bridge Acoustic Profile & Paulownia Coupling", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bridge_material_profile", "Movable Ji Bridge Material Density Profile", 0.0, 4.0, 0.0, "mat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bridge_position_fraction", "Movable Bridge Location Along String Length", 0.1, 0.9, 0.65, "pos", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("behind_bridge_sympathetic_bleed", "Behind-the-Bridge Resonant Energy Bleed", 0.0, 0.5, 0.12, "bleed", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("oshi_ite_tension_ratio", "Oshi-Ite Left Hand String Press Tension", 1.0, 1.5, 1.0, "ratio", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("soundboard_impedance_coupling", "Paulownia Soundboard Modal Impedance Matching", 0.1, 1.0, 0.75, "ratio", (34, 197, 94)))
        ),
        "BowedInstrumentModel" => Box::new(
            GenericDspNodeUi::new("BowedInstrumentModel", "Bowed String Instrument Body & Bridge Acoustic Model", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bowed_instrument_body", "Acoustic String Instrument Body Geometry", 0.0, 3.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("soundpost_coupling_factor", "Soundpost Top-to-Back Plate Coupling", 0.2, 1.0, 0.82, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("f_hole_air_resonance_hz", "F-Hole Helmholtz Cavity Resonant Frequency", 200.0, 350.0, 275.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bridge_rocking_impedance", "Acoustic Bridge Rocking Frequency Admittance", 0.5, 3.0, 1.4, "adm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_wolf_tone_suppressor", "Engage Mechanical Cello Wolf Tone Eliminator", true, (34, 197, 94)))
                .with_param(DspParamDescriptor::new_linear("varnish_damping_damping", "Varnish Layer High-Frequency Damping", 0.05, 0.8, 0.35, "loss", (14, 165, 233)))
        ),
        "ClavinetPickupSelector" => Box::new(
            GenericDspNodeUi::new("ClavinetPickupSelector", "Hohner Clavinet D6 Dual Magnetic Pickup Configuration", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pickup_combination_switches", "Magnetic Pickup Coil Selection & Phase", 0.0, 3.0, 3.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("pickup_height_airgap_mm", "Pickup Pole Piece to Steel String Distance", 0.5, 6.0, 2.0, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("clavinet_brilliance_filter", "Hohner Brilliance Slider High-Pass Filter", 100.0, 1500.0, 400.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("magnetic_flux_compression", "Strong Magnet Nonlinear String Pull & Damping", 0.0, 1.0, 0.3, "flux", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_bool("enable_pickup_hum_cancellation", "Simulate Reverse-Wound Humbucking Shield", true, (34, 197, 94)))
        ),
        "RosinFrictionProfile" => Box::new(
            GenericDspNodeUi::new("RosinFrictionProfile", "Bowed String Rosin Tribology & Thermal Stick-Slip Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("rosin_formulation", "Rosin Chemical Recipe & Hardness Grade", 0.0, 3.0, 0.0, "grade", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("static_friction_coeff", "Static Rosin Sticking Friction Coefficient", 0.4, 1.2, 0.85, "mu", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dynamic_slip_friction", "Kinetic Sliding Dynamic Friction Floor", 0.1, 0.5, 0.22, "mu", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("thermal_softening_rate", "Friction Heat Rosin Softening Gradient", 0.01, 0.5, 0.12, "soft", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rosin_powder_grain_size_um", "Rosin Micro-Grain Particle Roughness", 1.0, 50.0, 15.0, "um", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_hysteresis_memory", "Track Rosin Micro-Melt Thermal History", true, (14, 165, 233)))
        ),
        "GlottalVoicingMode" => Box::new(
            GenericDspNodeUi::new("GlottalVoicingMode", "Vocal Fold Glottal Flow Phonation & Voicing Mode", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("phonation_voicing_regime", "Vocal Fold Phonation & Adduction Regime", 0.0, 4.0, 0.0, "mode", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("open_quotient", "Glottal Cycle Open Phase Fraction (OQ)", 0.3, 0.9, 0.55, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("speed_quotient", "Glottal Opening-to-Closing Acceleration (SQ)", 1.0, 4.0, 2.2, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("aspiration_noise_gain", "Subglottic Turbulent Aspiration Air Shimmer", 0.0, 0.4, 0.06, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vocal_fry_period_jitter", "Creaky Phonation Subharmonic Pitch Jitter", 0.0, 0.3, 0.04, "jit", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_chink_leakage", "Posterior Glottal Chink Incomplete Closure", true, (14, 165, 233)))
        ),
        "GrandPianoAcousticProfile" => Box::new(
            GenericDspNodeUi::new("GrandPianoAcousticProfile", "Concert Grand Piano Soundboard Scaling & Acoustic Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("grand_piano_scale_profile", "Concert Grand Architectural Scale Profile", 0.0, 3.0, 0.0, "profile", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("duplex_scale_aliquot_resonance", "Sympathetic Tuned Duplex Scale Ringing", 0.0, 2.0, 0.95, "ring", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("soundboard_spruce_crown_curvature", "Solid Spruce Soundboard Crown Arching", 0.5, 3.0, 1.8, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rim_hardwood_density_kg_m3", "Laminated Hard Maple Rim Density", 600.0, 950.0, 780.0, "kg/m³", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("iron_plate_mass_damping", "Cast Iron Harp Modal Frequency Ringdown", 0.1, 1.0, 0.4, "damp", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bass_bridge_agraffe_coupling", "Model Bass Bridge Agraffe Impedance Step", true, (14, 165, 233)))
        ),
        "HammerExcitationType" => Box::new(
            GenericDspNodeUi::new("HammerExcitationType", "Acoustic Hammer Strike Excitation Material & Elasticity", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("striker_material_class", "Striker Contact Material & Density Class", 0.0, 4.0, 0.0, "mat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hertzian_contact_stiffness", "Nonlinear Hertzian Elastic Contact Stiffness", 1.0, 100.0, 20.0, "stiff", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("felt_compression_hysteresis", "Dynamic Felt Compression Memory & Recovery", 0.1, 0.9, 0.45, "hyst", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hammer_mass_grams", "Effective Striker Inertial Mass Weight", 2.0, 50.0, 10.5, "g", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damping_loss_viscosity", "Striker Viscoelastic Internal Loss Factor", 0.01, 0.5, 0.18, "loss", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_multiple_micro_rebounds", "Synthesize Weak String Re-Strike Micro-Bounces", true, (14, 165, 233)))
        ),
        "HornFlareContour" => Box::new(
            GenericDspNodeUi::new("HornFlareContour", "Acoustic Brass Horn Flare Waveguide Expansion Contour", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bell_expansion_flare_type", "Acoustic Bell Flare Mathematical Contour", 0.0, 3.0, 0.0, "flare", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("flare_cutoff_frequency_hz", "Bell Radiation Cutoff High-Pass Frequency", 500.0, 2500.0, 1200.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bell_mouth_radius_cm", "Terminal Bell Flare Mouth Radius", 4.0, 25.0, 12.5, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("horn_axial_length_cm", "Acoustic Bell Expansion Axial Length", 20.0, 150.0, 65.0, "cm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("radiation_resistance_gain", "High-Frequency Radiation Efficiency Gain", 0.5, 2.0, 1.1, "gain", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_bell_rim_bead_vibration", "Model Brass Bell Outer Rim Wire Ringing", true, (14, 165, 233)))
        ),
        "HornAcousticMute" => Box::new(
            GenericDspNodeUi::new("HornAcousticMute", "Acoustic Brass Instrument Physical Mute Insertion", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("brass_mute_type", "Acoustic Brass Mute Insertion Type", 0.0, 4.0, 2.0, "mute", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mute_cork_acoustic_seal", "Cork Seal Air Boundary Impedance Leakage", 0.7, 1.0, 0.95, "seal", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("harmon_stem_extension_cm", "Harmon Mute Telescoping Stem Extension", 0.0, 8.0, 3.5, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("plunger_hand_cover_ratio", "Plunger Hand Cup Acoustic Enclosure", 0.0, 1.0, 0.5, "cover", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("mute_internal_cavity_volume_cc", "Mute Acoustic Resonant Chamber Volume", 50.0, 800.0, 220.0, "cc", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_mute_sympathetic_buzz", "Simulate Thin Spun-Aluminum Wall Buzz", true, (14, 165, 233)))
        ),
        "JawariCurvatureProfile" => Box::new(
            GenericDspNodeUi::new("JawariCurvatureProfile", "Sitar Curved Grazing Jawari Bridge Slope Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("jawari_curvature_shape", "Curved Jawari Bridge Parabolic Profile", 0.0, 3.0, 0.0, "curve", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("cotton_thread_position_mm", "Jiva Fine Cotton Thread Distance from Edge", 1.0, 20.0, 7.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("obstacle_contact_stiffness", "Nonlinear Grazing Contact Force Exponent", 1.0, 3.5, 2.2, "exp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("buzzing_harmonic_decay_time_s", "Jawari Buzzing Overtones Ringdown Time", 0.5, 8.0, 3.2, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("baj_tar_string_height_mm", "Main Baj Tar String Action Clearance", 1.5, 8.0, 3.8, "mm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dynamic_thread_vibration", "Simulate Dynamic Micro-Shifting Cotton Thread", true, (14, 165, 233)))
        ),
        "ModalExcitationEngine" => Box::new(
            GenericDspNodeUi::new("ModalExcitationEngine", "Multi-Modal Physical Resonator Excitation Engine", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("modal_excitation_type", "Resonator Excitation Physical Driver Mode", 0.0, 4.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("exciter_contact_velocity", "Excitation Contact Velocity & Force", 0.1, 10.0, 2.5, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("strike_duration_ms", "Impulse Excitation Contact Time Duration", 0.5, 30.0, 4.0, "ms", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("surface_roughness_friction", "Boundary Interaction Micro-Friction Jitter", 0.0, 1.0, 0.15, "jit", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damping_post_strike_ratio", "Transient Damping Applied During Contact", 0.0, 1.0, 0.35, "damp", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bilateral_resonator_feedback", "Compute Bilateral Reaction Force on Exciter", true, (14, 165, 233)))
        ),
        "BrassInstrumentProfile" => Box::new(
            GenericDspNodeUi::new("BrassInstrumentProfile", "Acoustic Brass Instrument Bore & Mouthpiece Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("brass_bore_profile_type", "Brass Instrument Bore & Valve Architecture", 0.0, 4.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mouthpiece_cup_depth_mm", "Brass Mouthpiece Cup Cavity Depth", 8.0, 35.0, 14.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bore_cylindrical_diameter_mm", "Main Tuning Slide Bore Diameter", 10.0, 22.0, 11.68, "mm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("lip_reed_mechanical_stiffness", "Player Lip Tension Restoring Stiffness", 500.0, 5000.0, 1800.0, "N/m", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("leadpipe_venturi_constriction", "Leadpipe Venturi Air Velocity Constriction", 0.5, 2.0, 1.0, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_valve_casing_leakage", "Model Acoustic Piston Valve Boundary Loss", true, (14, 165, 233)))
        ),
        "WaveguideMeshBoundary" => Box::new(
            GenericDspNodeUi::new("WaveguideMeshBoundary", "2D Waveguide Mesh Drum Membrane Boundary Termination", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mesh_edge_boundary_condition", "2D Waveguide Rim Boundary Termination", 0.0, 3.0, 0.0, "rim", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("boundary_reflection_phase_flip", "Edge Boundary Reflection Phase Factor", -1.0, 1.0, -0.98, "phase", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("membrane_tension_n_m", "Membrane Surface Radial Elastic Tension", 500.0, 10000.0, 3200.0, "N/m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("hoop_tuning_lug_asymmetry", "Counterhoop Multi-Lug Tuning Asymmetry", 0.0, 0.25, 0.04, "asym", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("edge_damper_ring_width_mm", "Internal Mylar O-Ring Rim Damper Width", 0.0, 50.0, 12.0, "mm", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_nonlinear_large_deflection", "Model Tension Modulation on High-Velocity Hits", true, (14, 165, 233)))
        ),
        "BellowsArticulation" => Box::new(
            GenericDspNodeUi::new("BellowsArticulation", "Free-Reed Bellows Dynamic Pressure & Articulation Mechanics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bellows_stroke_direction", "Bellows Physical Stroke State", 0.0, 3.0, 0.0, "stroke", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bellows_dynamic_pressure_pa", "Target Reservoir Pressure Difference", -1200.0, 1200.0, 520.0, "Pa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bellows_compliance_inertia", "Pneumatic Reservoir Elastic Compliance", 0.001, 0.05, 0.008, "comp", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bellows_shake_frequency_hz", "Bellows Shake Tremolo Rate", 3.0, 12.0, 6.8, "Hz", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("valve_pallet_transient_speed_ms", "Pallet Valve Attack Opening Time", 2.0, 40.0, 6.5, "ms", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_reedblock_air_leakage", "Simulate Acoustic Reedblock Wood Porosity Leak", true, (14, 165, 233)))
        ),
        "BowingTechnique" => Box::new(
            GenericDspNodeUi::new("BowingTechnique", "Orchestral Bowed String Articulation & Bowing Technique", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bowing_technique_style", "Violin Family Bowing Articulation", 0.0, 5.0, 0.0, "tech", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bow_normal_force_newtons", "Bow Hair Normal Downward Force", 0.05, 3.5, 0.85, "N", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bow_contact_position_ratio", "Distance from Bridge (Beta Parameter)", 0.03, 0.25, 0.08, "beta", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bow_hair_width_mm", "Ribbon Horsehair Contact Width", 4.0, 18.0, 11.0, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("rosin_stick_slip_hysteresis", "Rosin Friction Thermal Memory", 0.1, 0.95, 0.55, "hyst", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_col_legno_wood_tap", "Synthesize Pernambuco Wood Stick Taps", false, (14, 165, 233)))
        ),
        "BrassInstrumentType" => Box::new(
            GenericDspNodeUi::new("BrassInstrumentType", "Acoustic Brass Waveguide Instrument Archetype & Bore Geometry", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("brass_instrument_archetype", "Brass Instrument Architecture", 0.0, 3.0, 0.0, "arch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("fundamental_bore_tuning_hz", "Acoustic Bore Fundamental Pitch", 40.0, 500.0, 233.08, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lip_reed_restoring_mass_g", "Player Lip Mechanical Effective Mass", 0.5, 12.0, 2.2, "g", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("leadpipe_acoustic_resistance", "Leadpipe Viscous Acoustic Resistance", 0.1, 2.0, 0.85, "res", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("bell_radiation_cutoff_hz", "Bell Radiation Cutoff High-Pass Frequency", 400.0, 3000.0, 1200.0, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_brass_thermal_detune", "Simulate Player Warm-Up Thermal Pitch Drift", true, (14, 165, 233)))
        ),
        "ClavinetArticulation" => Box::new(
            GenericDspNodeUi::new("ClavinetArticulation", "Electromechanical Clavinet Articulation & Tangent Strike Mechanics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("clavinet_touch_technique", "Clavinet Playing Touch & Articulation", 0.0, 3.0, 0.0, "touch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tangent_rubber_hardness", "Neoprene Tangent Tip Hardness", 0.1, 1.0, 0.70, "hard", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("wool_yarn_damping_bleed", "Wool Yarn Rest-End Damping Absorption", 0.5, 1.0, 0.95, "absorb", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("mute_felt_slider_pressure", "Internal Sliding Felt Mute Damping", 0.0, 1.0, 0.0, "mute", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("key_release_snap_volume", "Key-Off Upward Tangent Snap Transient", 0.0, 1.0, 0.35, "gain", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_string_groove_bite", "Model Worn String Groove Rubber Bite", true, (14, 165, 233)))
        ),
        "ClavinetPickupMode" => Box::new(
            GenericDspNodeUi::new("ClavinetPickupMode", "Hohner Clavinet D6 Dual Magnetic Pickup Pairing & Phase", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pickup_selector_mode", "Clavinet D6 Pickup Combination Switch", 0.0, 3.0, 3.0, "pickup", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("neck_pickup_tilt_angle", "Neck Pickup Treble / Bass Tilt Angle", -1.0, 1.0, 0.15, "tilt", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("bridge_pickup_distance_cm", "Bridge Pickup Distance from Tangent", 1.0, 8.0, 2.8, "cm", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pickup_air_gap_height_mm", "Magnetic Pole Piece String Clearance", 1.0, 6.0, 2.5, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hum_cancelling_rejection_db", "Reverse-Wound Hum Rejection Ratio", 12.0, 60.0, 36.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_brilliant_treble_filter", "Engage Brilliant Rocker Tone Filter", true, (14, 165, 233)))
        ),
        "EpArticulation" => Box::new(
            GenericDspNodeUi::new("EpArticulation", "Electric Piano Tine & Reed Physical Articulation Mechanics", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("ep_articulation_mode", "Electric Piano Performance Articulation", 0.0, 3.0, 0.0, "touch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("hammer_strike_velocity", "Key Strike Impact Velocity", 0.01, 1.0, 0.75, "vel", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tine_cantilever_stiffness", "Tine Cantilever Beam Elastic Stiffness", 0.1, 1.0, 0.45, "stiff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("tonebar_resonant_sustain_s", "Tonebar Resonant Acoustic Sustain Time", 1.0, 12.0, 6.5, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("damper_felt_release_damping", "Damper Felt Clunk & Choke Resistance", 0.5, 1.0, 0.92, "damp", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_asymmetric_bark", "Synthesize Asymmetric Pickup Bark Saturation", true, (14, 165, 233)))
        ),
        "GlassArticulation" => Box::new(
            GenericDspNodeUi::new("GlassArticulation", "Quartz Crystal & Glass Chalice Wet Friction Articulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("glass_excitation_method", "Glass Friction & Impact Excitation", 0.0, 3.0, 0.0, "excite", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("finger_rubbing_speed_rad_s", "Peripheral Rubbing Angular Velocity", 0.5, 20.0, 7.85, "rad/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("rim_contact_force_n", "Normal Contact Downward Force", 0.05, 2.5, 0.45, "N", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("water_filling_level_pct", "Chalice Water Filling Mass Loading", 0.0, 1.0, 0.15, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("resonant_q_factor_multiplier", "Crystal Modal Q-Factor Decay Multiplier", 0.5, 5.0, 1.25, "mult", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("simulate_doublet_beating_shimmer", "Model Circumferential Mode Doublet Beating", true, (14, 165, 233)))
        ),
        "HurdyGurdyArticulation" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyArticulation", "Hurdy-Gurdy Rosin Crank & Chien Buzz Articulation", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("hurdy_gurdy_stroke_style", "Crank Wheel & Trompette Style", 0.0, 3.0, 0.0, "crank", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("wheel_rotation_speed_rpm", "Rosin Wooden Wheel Rotation Speed", 20.0, 160.0, 72.0, "RPM", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("coup_de_poignet_burst_accel", "Wrist Acceleration Sudden Snarl Burst", 0.0, 5.0, 1.2, "burst", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("chien_gap_clearance_mm", "Trompette Buzzing Dog Clearance Gap", 0.05, 1.2, 0.35, "mm", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tangent_key_wood_clack", "Tangent Box Wooden Key Mechanical Click", 0.0, 1.0, 0.25, "clack", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("model_cotton_rosin_wear", "Simulate Cotton Buffer & Rosin Depletion", true, (14, 165, 233)))
        ),
        "HurdyGurdyProfile" => Box::new(
            GenericDspNodeUi::new("HurdyGurdyProfile", "Hurdy-Gurdy Historical Instrument Archetype Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("vielle_instrument_profile", "Hurdy-Gurdy Historical Archetype", 0.0, 5.0, 0.0, "arch", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("chanterelle_root_frequency_hz", "Melody Chanterelle Root Pitch", 200.0, 500.0, 392.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("drone_bourdon_mix_ratio", "Drone Bourdon Acoustic Volume Ratio", 0.0, 1.0, 0.50, "ratio", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("trompette_buzz_harmonic_gain", "Trompette Buzzing String Output Level", 0.0, 2.0, 0.85, "gain", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("soundbox_body_decay_time_s", "Spruce/Maple Lute Body Resonant Decay", 1.0, 8.0, 3.5, "s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("engage_four_sympathetic_strings", "Engage Internal Sympathetic Resonators", true, (14, 165, 233)))
        ),
        "KotoArticulation" => Box::new(
            GenericDspNodeUi::new("KotoArticulation", "Traditional Japanese Koto Articulation & Playing Gesture", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("koto_performance_gesture", "Koto Playing Gesture & Articulation", 0.0, 4.0, 0.0, "gesture", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("oshide_pitch_bend_semitones", "Oshide Left-Hand String Push Pitch Bend", 0.0, 3.0, 1.0, "st", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tsume_plectrum_contact_hardness", "Ivory Tsume Pick Edge Sharpness", 0.1, 1.0, 0.80, "edge", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("paulownia_body_sustain_s", "Paulownia Wood Chamber Ringdown Time", 1.0, 10.0, 4.2, "s", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hikiren_sweep_speed_notes_s", "Hikiren Arpeggio Strum Notes Per Second", 4.0, 40.0, 18.0, "n/s", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_ji_bridge_micro_rattle", "Simulate Bone Ji Bridge Micro-Vibrations", true, (14, 165, 233)))
        ),
        "PercussionHarmonic" => Box::new(
            GenericDspNodeUi::new("PercussionHarmonic", "Tonewheel Organ Electromechanical Percussion Circuit", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("percussion_harmonic_interval", "Percussion Harmonic Register Interval", 0.0, 1.0, 1.0, "interval", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("percussion_decay_time_ms", "Percussion Envelope Decay Duration", 50.0, 800.0, 180.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("percussion_signal_boost_db", "Percussion Volume Level", 0.0, 18.0, 8.0, "dB", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("drawbar_attenuation_when_percussion_on", "Drawbar Organ Level Stealing Reduction", 0.0, 6.0, 3.0, "dB", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("key_click_spark_transient", "Electrical Key Contact Mechanical Click", 0.0, 1.0, 0.45, "click", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enforce_non_legato_retrigger", "Enforce Vintage Non-Legato Retriggering", true, (14, 165, 233)))
        ),
        "VowelPreset" => Box::new(
            GenericDspNodeUi::new("VowelPreset", "Kelly-Lochbaum 44-Cylinder Vocal Tract Phonetic Vowel Shape", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("phonetic_vowel_preset", "IPA Standard Phonetic Vowel Shape", 0.0, 8.0, 0.0, "vowel", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("vocal_tract_length_cm", "Acoustic Vocal Tract Length Scale", 12.0, 22.0, 17.5, "cm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("lip_aperture_area_cm2", "Terminal Lip Opening Cross-Sectional Area", 0.2, 10.0, 1.5, "cm²", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("velum_nasal_coupling_port", "Velopharyngeal Port Opening (Nasalization)", 0.0, 1.0, 0.0, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tract_wall_tissue_damping", "Pharyngeal Soft Tissue Thermal-Viscous Loss", 0.01, 0.20, 0.05, "loss", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_formant_tracking_resonance", "Engage Dynamic Formant Peak Boosting", true, (14, 165, 233)))
        ),

        "ClavinetPickupSelection" => Box::new(
            GenericDspNodeUi::new("ClavinetPickupSelection", "Hohner D6 Clavinet Dual-Coil Electromagnetic Pickup Selector", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("pickup_selection_setting", "Electromagnetic Pickup Combination", 0.0, 3.0, 2.0, "coils", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("magnetic_pickup_distance_mm", "String-to-Polepiece Proximity Distance", 1.0, 15.0, 3.5, "mm", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hum_cancellation_ratio", "Common-Mode 60Hz Hum Rejection", 0.0, 1.0, 0.95, "%", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pickup_tilt_angle_deg", "Pickup Bass/Treble Incline Angle", -15.0, 15.0, 0.0, "deg", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("treble_boost_slider_db", "Brilliant Sliders Treble Resonant Boost", 0.0, 18.0, 6.0, "dB", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_magnetic_flux_distortion", "Model Magnetic Pole Saturation Non-Linearity", true, (14, 165, 233)))
        ),
        "IdiophoneInstrumentProfile" => Box::new(
            GenericDspNodeUi::new("IdiophoneInstrumentProfile", "Tuned Bar Idiophone Resonator Archetype & Pipe Coupling", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("idiophone_bar_archetype", "Tuned Mallet Bar Instrument Profile", 0.0, 4.0, 0.0, "bar", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bar_fundamental_tuning_hz", "Tuned Bar Fundamental Pitch", 30.0, 3000.0, 440.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("undercut_arch_depth_ratio", "Bar Arch Undercut Depth Ratio", 0.0, 0.8, 0.45, "arch", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("resonator_pipe_q_resonance", "Tuned Resonator Pipe Cavity Q Sharpness", 5.0, 80.0, 35.0, "Q", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tremolo_fan_speed_hz", "Motorized Rotating Disc Tremolo Frequency", 0.0, 12.0, 4.2, "Hz", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bar_viscoelastic_decay_damping", "Model Internal Viscoelastic Grain Boundary Damping", true, (14, 165, 233)))
        ),
        "IpaVowel" => Box::new(
            GenericDspNodeUi::new("IpaVowel", "International Phonetic Alphabet (IPA) 12-Vowel Formant Filter Bank", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("ipa_phonetic_vowel", "IPA International Phonetic Vowel Target", 0.0, 11.0, 0.0, "ipa", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("formant_blend_glide_ms", "Phonetic Glide Interpolation Slew", 5.0, 500.0, 45.0, "ms", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("vocal_tract_scale_factor", "Vocal Tract Physical Length Scale", 0.6, 1.4, 1.0, "scale", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("throat_cavity_nasalization_ratio", "Velum Nasal Cavity Coupling Ratio", 0.0, 1.0, 0.10, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("vocal_cord_jitter_shimmer", "Glottal Excitation Micro-Jitter & Shimmer", 0.0, 0.2, 0.03, "amt", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_vocal_tract_wall_losses", "Simulate Vocal Tract Soft Tissue Boundary Losses", true, (14, 165, 233)))
        ),
        "KotoProfile" => Box::new(
            GenericDspNodeUi::new("KotoProfile", "13-String Paulownia Japanese Koto Scale & Bridge Resonance", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("traditional_koto_profile", "Koto Tuning Scale & Instrument Archetype", 0.0, 4.0, 0.0, "scale", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("paulownia_wood_body_damping", "Paulownia Wood Acoustic Internal Damping", 0.01, 0.5, 0.08, "damp", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("ji_bridge_mass_grams", "Movable Ji Bridge Effective Inertial Mass", 2.0, 25.0, 8.5, "g", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("oshi_ite_bend_depth_semitones", "Left-Hand Oshi-ite Pitch Bend Range", 0.0, 5.0, 2.0, "semi", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("silk_string_inharmonicity", "Silk String Bending Stiffness Inharmonicity", 0.0001, 0.01, 0.0018, "inh", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_bridge_sympathetic_resonance", "Inter-Bridge Sympathetic String Coupling", true, (14, 165, 233)))
        ),
        "MalletMaterial" => Box::new(
            GenericDspNodeUi::new("MalletMaterial", "Tuned Bar Striker Striking Mallet Hardness & Viscoelastic Elasticity", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("mallet_hardness_material", "Mallet Core Hardness & Wrapping", 0.0, 4.0, 0.0, "mat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("mallet_core_mass_grams", "Striker Core Effective Dynamic Mass", 5.0, 80.0, 28.0, "g", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("striker_hertzian_stiffness_n_m", "Hertzian Contact Restoring Stiffness", 1000.0, 500000.0, 45000.0, "N/m", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("viscoelastic_contact_damping", "Mallet Viscoelastic Contact Hysteresis", 0.01, 0.9, 0.25, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("striking_angle_inclination_deg", "Mallet Shaft Downward Strike Angle", 0.0, 45.0, 15.0, "deg", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_felt_fluff_fiber_wear", "Model Yarn Fiber Loosening & Age Wear", true, (14, 165, 233)))
        ),
        "ModalMaterialPreset" => Box::new(
            GenericDspNodeUi::new("ModalMaterialPreset", "Modal Resonator Material Resonance & Frequency Ratio Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("material_preset", "Modal Resonator Material Archetype", 0.0, 4.0, 0.0, "mat", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("modal_bank_size", "Active Modal Resonator Filter Count", 1.0, 16.0, 8.0, "modes", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("fundamental_frequency_hz", "Resonator Fundamental Resonance Pitch", 20.0, 2000.0, 440.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("material_damping_loss", "Internal Material Decay Viscoelastic Loss", 0.001, 1.0, 0.10, "loss", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("inharmonic_dispersion_ratio", "Inharmonic Dispersion Frequency Ratio Warp", 0.5, 2.5, 1.0, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_geometric_non_linear_coupling", "Simulate Non-Linear Inter-Mode Energy Coupling", true, (14, 165, 233)))
        ),
        "ShakuhachiFluteLength" => Box::new(
            GenericDspNodeUi::new("ShakuhachiFluteLength", "Traditional Japanese Shakuhachi Bamboo Bore Length Profile", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("shakuhachi_length_archetype", "Traditional Bamboo Flute Length Archetype", 0.0, 4.0, 0.0, "len", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bore_taper_ratio", "Internal Bamboo Bore Inward Taper Ratio", 0.6, 1.4, 0.95, "taper", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("utaguchi_blowing_edge_angle", "Utaguchi Horn Inlay Knife-Edge Angle", 15.0, 45.0, 30.0, "deg", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bamboo_internode_ridge_damping", "Natural Internode Bamboo Ridge Damping", 0.01, 0.5, 0.12, "damp", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("finger_hole_undercut_ratio", "Tonehole Chimney Undercutting Ratio", 0.5, 1.5, 1.0, "ratio", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_meri_kari_pitch_bend_modeling", "Model Head Tilt Meri/Kari Lip Frequency Pulling", true, (14, 165, 233)))
        ),
        "FreeReedExciter" => Box::new(
            GenericDspNodeUi::new("FreeReedExciter", "Aeroelastic Free-Reed Dynamic Flow Exciter & Pressure Valve", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("reed_material_profile", "Free-Reed Tongue Metal Alloy Composition", 0.0, 3.0, 0.0, "alloy", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("bellows_blowing_pressure_pa", "Dynamic Bellows Wind Reservoir Pressure", 50.0, 1200.0, 450.0, "Pa", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("reed_slot_clearance_microns", "Peripheral Reed Tongue Slot Clearance Gap", 10.0, 150.0, 35.0, "um", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("aeroelastic_stiffness_scaling", "Reed Nonlinear Elastic Stiffness Coefficient", 0.1, 5.0, 1.0, "coeff", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("flow_detachment_vortex_factor", "Turbulent Jet Flow Vortex Shedding Factor", 0.0, 1.0, 0.35, "vortex", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_push_pull_asymmetry", "Model Push/Pull Reed Asymmetry Flow Dynamics", true, (14, 165, 233)))
        ),
        "GlottalFlowModel" => Box::new(
            GenericDspNodeUi::new("GlottalFlowModel", "Rosenberg C1-Continuous Glottal Flow Volume Velocity Oscillator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("glottal_voicing_register", "Human Phonation Glottal Voicing Register", 0.0, 4.0, 0.0, "reg", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("open_quotient_fraction", "Glottal Cycle Open Pulse Duration Fraction", 0.2, 0.95, 0.60, "Oq", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("speed_quotient_asymmetry", "Opening to Closing Phase Duration Ratio", 0.5, 4.0, 2.0, "Sq", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("pitch_jitter_percentage", "Cycle-Synchronous Pitch Period Jitter Perturbation", 0.0, 5.0, 0.8, "%", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("amplitude_shimmer_percentage", "Pulse Peak Amplitude Shimmer Perturbation", 0.0, 5.0, 1.2, "%", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_transglottal_aspiration", "Inject Transglottal Turbulent Aspiration Chiff", true, (14, 165, 233)))
        ),
        "HammerStrikeExciter" => Box::new(
            GenericDspNodeUi::new("HammerStrikeExciter", "Non-Linear Felt Hammer & Plectrum Contact Dynamics Generator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("contact_excitation_type", "String Excitation Contact Mechanism Archetype", 0.0, 3.0, 0.0, "type", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("strike_impact_velocity_m_s", "Initial Key Strike / Pluck Impact Velocity", 0.1, 10.0, 2.5, "m/s", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("hammer_effective_mass_grams", "Equivalent Hammer Impactor Effective Mass", 0.5, 15.0, 3.2, "g", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("felt_compression_exponent_p", "Non-Linear Felt Compression Exponent", 1.5, 3.5, 2.4, "p", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("hysteresis_damping_loss", "Internal Felt Hysteresis Viscoelastic Loss", 0.05, 0.9, 0.35, "loss", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_multiple_string_unison_strikes", "Simulate Multi-String Trichord Stagger Strikes", true, (14, 165, 233)))
        ),
        "JiBridgeCoupling" => Box::new(
            GenericDspNodeUi::new("JiBridgeCoupling", "Asian Zither Movable Triangular Ji Bridge Acoustic Junction", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("bridge_material_profile", "Ji Bridge Carved Material & Structural Profile", 0.0, 3.0, 0.0, "prof", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("relative_bridge_position", "Playing to Sympathetic String Length Ratio", 0.15, 0.90, 0.65, "ratio", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("behind_bridge_sympathetic_bleed", "Behind-The-Bridge Sympathetic Transmission", 0.0, 0.5, 0.18, "bleed", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("rocking_contact_friction", "Bridge Foot Wood Rocking Friction Damping", 0.001, 0.20, 0.035, "fric", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("string_groove_pinch_hardness", "Upper String Saddle Groove Boundary Rigidity", 0.5, 2.0, 1.0, "hard", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dual_segment_recirculation", "Simulate Behind-Bridge Recirculating Waves", true, (14, 165, 233)))
        ),
        "KotoSoundboard" => Box::new(
            GenericDspNodeUi::new("KotoSoundboard", "Paulownia Wood Koto & Guzheng Resonant Soundbox Cavity", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("soundboard_aging_treatment", "Paulownia Wood Curing & Aging Treatment", 0.0, 3.0, 0.0, "cure", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("soundboard_body_resonance_gain", "Soundboard Acoustic Cavity Resonance Gain", 0.0, 2.0, 1.0, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("in_ko_soundhole_helmholtz_hz", "In-Ko Soundhole Helmholtz Cavity Resonance", 80.0, 250.0, 145.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("wood_orthotropic_damping_loss", "Orthotropic Grain Longitudinal Damping Loss", 0.001, 0.10, 0.022, "loss", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("inter_string_bridge_sympathy", "Inter-String Soundboard Bridge Cross-Talk", 0.0, 1.0, 0.45, "cross", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_binaural_soundhole_radiation", "Render Spatial Dual-Soundhole Stereo Radiation", true, (14, 165, 233)))
        ),
        "PluckedStringWaveguide" => Box::new(
            GenericDspNodeUi::new("PluckedStringWaveguide", "Commuted Digital Waveguide Dual-Polarization Plucked String", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("string_gauge_core_type", "String Gauge Core Wire & Winding Profile", 0.0, 3.0, 0.0, "core", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("string_open_fundamental_hz", "Nominal Open String Fundamental Pitch", 20.0, 2000.0, 196.0, "Hz", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("dispersion_allpass_stiffness", "String Inharmonic Stiffness Dispersion Factor", 0.0, 1.0, 0.28, "stiff", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("bridge_reflection_loss_filter", "Bridge Boundary Acoustic Reflection Damping", 0.001, 0.30, 0.015, "loss", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("polarization_elliptical_rotation", "Dual-Plane Polarization Elliptical Coupling", 0.0, 1.0, 0.50, "rot", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_dynamic_palm_mute_damping", "Enable Real-Time Flesh Palm Mute Damping", false, (14, 165, 233)))
        ),
        "SitarSoundboard" => Box::new(
            GenericDspNodeUi::new("SitarSoundboard", "Sitar Tabli Wooden Plate & Kaddu Tumba Gourd Resonator", DspNodeCategory::AcousticPhysicalModel)
                .with_param(DspParamDescriptor::new_linear("gourd_body_dimensions", "Tumba Resonating Gourd Enclosure Geometry", 0.0, 3.0, 0.0, "gourd", (56, 189, 248)))
                .with_param(DspParamDescriptor::new_linear("tabli_plate_resonance_gain", "Tun Wood Tabli Soundboard Radiation Gain", 0.0, 2.0, 1.15, "gain", (245, 158, 11)))
                .with_param(DspParamDescriptor::new_linear("tumba_helmholtz_air_mode_hz", "Kaddu Gourd Internal Air Mode Helmholtz Freq", 70.0, 250.0, 128.0, "Hz", (168, 85, 247)))
                .with_param(DspParamDescriptor::new_linear("jawari_bridge_foot_impedance", "Jawari Bridge Foot Mechanical Impedance Match", 0.2, 3.0, 1.0, "Z", (239, 68, 68)))
                .with_param(DspParamDescriptor::new_linear("tarab_sympathetic_bridge_bleed", "Tarab Sympathetic String Rail Cross-Bleed", 0.0, 1.0, 0.60, "bleed", (34, 197, 94)))
                .with_param(DspParamDescriptor::new_bool("enable_upper_tumba_headstock_bleed", "Couple Upper Neck Auxiliary Gourd Cavity", true, (14, 165, 233)))
        ),
        _ => return None,
    };
    Some(node)
}
