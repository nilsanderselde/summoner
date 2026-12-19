#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
#[allow(clippy::too_many_arguments)]
pub(super) fn show_device_box_header(
    ui: &mut egui::Ui,
    state: &mut ModernDeviceRackState,
    registry: &crate::dsp_node_ui::DspNodeRegistry,
    cur_selection: &str,
    opt_desc: Option<&crate::dsp_node_ui::DspNodeDescriptor>,
    cat_accent: Color32,
    param_bus: Option<&summoner_core::param_bus::ParamBus>,
    track_id: u64,
) {
    let [r, g, b, _] = cat_accent.to_array();
    // 1. Device Box Header (Rule 2 from GUI_RULES.md)
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(RichText::new("Device Rack").font(FontId::proportional(11.5)).strong().color(ui.visuals().strong_text_color()));
        let pwr_col = if state.is_enabled { crate::theme::primary_text(ui) } else { ui.visuals().weak_text_color() };
        if ui.button(RichText::new("PWR").font(FontId::proportional(9.5)).strong().color(pwr_col)).on_hover_text("Bypass / Enable Active Device").clicked() {
            state.toggle_device_bypass(state.selected_chain_idx);
        }

        // DSP Module Selection Dropdown (width-capped so long names never overlap right-aligned controls)
        let cur_display = opt_desc.map(|d| d.display_name.clone()).unwrap_or_else(|| state.device_name.clone());
        let cat_accent_text = crate::theme::readable_accent(ui, cat_accent);

        egui::ComboBox::from_id_source("device_rack_module_selector")
            .width(185.0)
            .selected_text(RichText::new(cur_display).font(FontId::proportional(10.5)).color(cat_accent_text))
            .show_ui(ui, |ui| {
                for desc in registry.list_all() {
                    let is_sel = state.selected_node_kind.as_deref() == Some(&desc.kind_id);
                    let label = format!("{} {} ({})", desc.category.icon(), desc.display_name, desc.category.name());
                    if ui.selectable_label(is_sel, label).clicked() {
                        state.selected_node_kind = Some(desc.kind_id.clone());
                        state.device_name = desc.display_name.clone();
                        if let Some(dev) = state.chain_devices.get_mut(state.selected_chain_idx) {
                            dev.kind = desc.kind_id.clone();
                            dev.display_name = desc.display_name.clone();
                        }
                        state.node_param_values.clear();
                        for (p_i, schema) in desc.params.iter().enumerate() {
                            let def = match &schema.widget {
                                crate::dsp_node_ui::DspWidgetKind::RotaryKnob {
                                    min,
                                    max,
                                    default,
                                    ..
                                }
                                | crate::dsp_node_ui::DspWidgetKind::VerticalFader {
                                    min,
                                    max,
                                    default,
                                    ..
                                } => ((*default - *min) / (*max - *min).max(1e-5)).clamp(0.0, 1.0),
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

        if let Some(desc) = opt_desc {
            let short_cat = match desc.category.name() {
                "Composite Instrument" | "Composite Synthesizers" | "Composite Synth" => {
                    "Composite"
                }
                "Distortion / Saturation" => "Distortion",
                "Dynamics / Master" => "Dynamics",
                "Spatial / Surround" => "Spatial",
                "Spectral / Resynthesis" => "Spectral",
                "Physical Model" => "Physical",
                other => other,
            };
            egui::Frame::none()
                .fill(Color32::from_rgba_unmultiplied(r, g, b, 25))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(r, g, b, 80)))
                .rounding(Rounding::same(3.0))
                .inner_margin(egui::Margin::symmetric(4.0, 2.0))
                .show(ui, |ui| {
                    ui.label(RichText::new(short_cat).font(FontId::proportional(9.0)).color(cat_accent_text));
                });
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(RichText::new("COLLAPSE").font(FontId::proportional(10.0)).color(ui.visuals().weak_text_color())).clicked() {
                state.is_minimized = true;
            }
            let pro_text = if state.is_expanded_params { "OVERVIEW" } else { "PRO PARAMS" };
            let pro_col = if state.is_expanded_params { crate::theme::primary_text(ui) } else { ui.visuals().text_color() };
            if ui.button(RichText::new(pro_text).font(FontId::proportional(10.0)).strong().color(pro_col)).clicked() {
                state.is_expanded_params = !state.is_expanded_params;
            }
            if ui.button(RichText::new("Auto").font(FontId::proportional(10.0)).color(crate::theme::accent_text(ui))).on_hover_text("Open Live Bézier Automation Lane for primary parameter").clicked() {
                let primary = opt_desc.and_then(|d| d.params.first()).map(|p| p.id.clone()).unwrap_or_else(|| "cutoff".to_string());
                state.requested_automation_param = Some(primary);
            }
            let is_crystal = cur_selection == "CrystalResonator" || cur_selection.contains("Crystal") || cur_selection.contains("Bowl");
            let is_armonica = cur_selection == "GlassArmonica" || cur_selection == "FranklinGlassArmonica" || cur_selection == "ArmonicaChassisResonator" || cur_selection.contains("Armonica");
            let is_hurdy = cur_selection == "FrenchHurdyGurdy" || cur_selection.contains("HurdyGurdy") || cur_selection.contains("Vielle");
            let is_trompette = cur_selection == "TrompetteChienBridge" || cur_selection == "TrompetteBridge" || cur_selection.contains("Trompette") || cur_selection.contains("Chien");
            let is_hoa = cur_selection == "AmbisonicRadarSpatializer" || cur_selection == "HoaSpatializer" || cur_selection == "Hoa5BinauralSpatializer" || cur_selection == "Hoa5RadarView" || cur_selection.contains("Ambisonic") || cur_selection.contains("Hoa");
            let is_neural = cur_selection.contains("Neural") || cur_selection.contains("Timbre") || cur_selection.contains("Latent") || cur_selection.contains("Resynthesizer") || cur_selection == "NeuralMorphOrbView" || cur_selection == "NeuralTimbreMorph" || cur_selection == "NeuralWavetable";
            let is_export = cur_selection.contains("Export") || cur_selection.contains("Stem") || cur_selection.contains("Batch") || cur_selection == "ExportPreset" || cur_selection == "StemExportFormat";
            let is_bowed = cur_selection.contains("Bowed") || cur_selection.contains("Violin") || cur_selection.contains("Cello") || cur_selection == "BowedStringNode" || cur_selection == "BowedString";
            let is_shakuhachi = cur_selection.contains("Shakuhachi") || cur_selection.contains("BambooFlute") || cur_selection == "ShakuhachiNode" || cur_selection == "Shakuhachi";
            let is_sitar = cur_selection.contains("Sitar") || cur_selection == "SitarNode" || cur_selection == "SitarModel" || cur_selection.contains("Jawari");
            let is_turkish_ney = cur_selection.contains("TurkishNey") || cur_selection.contains("Ney") || cur_selection == "TurkishNeyNode";
            let is_steelpan = cur_selection.contains("Steelpan") || cur_selection.contains("SteelDrum") || cur_selection == "SteelpanNode" || cur_selection == "SteelpanModel";
            let is_mbira = cur_selection.contains("Mbira") || cur_selection.contains("Kalimba") || cur_selection == "MbiraNode" || cur_selection == "KalimbaNode" || cur_selection == "MbiraKalimbaModel" || cur_selection == "MbiraModel";
            let is_koto = cur_selection.contains("Koto") || cur_selection.contains("Guzheng") || cur_selection == "KotoNode" || cur_selection == "KotoSynthesizer" || cur_selection == "KotoStringVoice" || cur_selection == "KotoSoundboard";
            let is_gamelan = cur_selection.contains("Gamelan") || cur_selection.contains("Gender") || cur_selection.contains("Jegogan") || cur_selection.contains("Metallophone") || cur_selection == "GamelanGender" || cur_selection == "AcousticBalineseGamelanJegoganBronzeBar";
            let is_dulcimer = cur_selection.contains("Dulcimer") || cur_selection.contains("Cimbalom") || cur_selection.contains("Santur") || cur_selection.contains("Yangqin") || cur_selection.contains("Psaltery") || cur_selection == "DulcimerCimbalomModel";
            let is_clavinet = cur_selection.contains("Clavinet") || cur_selection.contains("Clav") || cur_selection == "ClavinetNode" || cur_selection == "ClavinetD6";
            let is_electric_piano = cur_selection.contains("ElectricPiano") || cur_selection == "ElectricPianoModel" || cur_selection == "ElectricPianoProfile" || cur_selection.contains("Rhodes") || cur_selection.contains("Wurlitzer");
            let is_tonewheel_organ = cur_selection.contains("Tonewheel") || cur_selection == "TonewheelOrgan" || cur_selection == "TonewheelOrganModel" || cur_selection == "TonewheelOrganNode" || cur_selection == "TonewheelOrganProfile" || cur_selection.contains("Hammond") || cur_selection.contains("Drawbar");
            let is_piano = !is_electric_piano && (cur_selection.contains("Piano") || cur_selection.contains("GrandPiano") || cur_selection == "GrandPianoModel" || cur_selection == "ConcertGrandPianoNode");
            let is_pipe_organ = !is_tonewheel_organ && (cur_selection.contains("PipeOrgan") || cur_selection.contains("Organ") || cur_selection.contains("Windchest") || cur_selection == "PipeOrganModel");
            let is_waveguide_brass = cur_selection.contains("WaveguideBrass") || cur_selection.contains("BrassInstrument") || cur_selection.contains("AcousticBrass") || cur_selection == "WaveguideBrassModel" || cur_selection == "WaveguideBrassNode" || cur_selection == "BrassInstrumentProfile";
            let is_vocal_tract = cur_selection.contains("VocalTract") || cur_selection.contains("VocalTractModel") || cur_selection.contains("VowelSpace") || cur_selection.contains("VocalFormant") || cur_selection == "VocalTractNode" || cur_selection == "VocalTractProfile";
            let is_rotary_speaker = cur_selection.contains("Rotary") || cur_selection.contains("Leslie") || cur_selection.contains("DopplerSpeaker") || cur_selection == "RotarySpeakerNode" || cur_selection == "DualRotorLeslieDopplerSpeaker" || cur_selection == "RotaryCabinetModel";
            let is_free_reed = cur_selection.contains("FreeReed") || cur_selection.contains("Harmonium") || cur_selection.contains("Accordion") || cur_selection.contains("Bandoneon") || cur_selection.contains("Bayan") || cur_selection.contains("Cassotto") || cur_selection == "FreeReedNode" || cur_selection == "FreeReedVoice" || cur_selection == "FreeReedOscillator";
            let is_granular = cur_selection.contains("Granular") || cur_selection.contains("Grain") || cur_selection == "GranularSynthNode" || cur_selection == "GranularFreezeNode" || cur_selection == "GranularPitchShifter" || cur_selection == "GranularFreezeView" || cur_selection.contains("Freeze") || cur_selection.contains("CloudFreeze");
            let is_spring_lattice = cur_selection.contains("Spring") || cur_selection.contains("Lattice") || cur_selection == "SpringLatticeNode" || cur_selection == "SpringReverb" || cur_selection == "SpringTankModel" || cur_selection == "SpringMassLattice";
            let is_waveguide_mesh = cur_selection.contains("WaveguideMesh") || cur_selection.contains("MeshPlate") || cur_selection.contains("MeshMembrane") || cur_selection == "WaveguideMeshNode" || cur_selection == "WaveguideMesh2D" || cur_selection == "RectilinearWaveguideMesh" || cur_selection == "WaveguideMeshBoundary" || cur_selection == "WaveguideMesh";
            let is_plucked_string = cur_selection.contains("PluckedString") || cur_selection.contains("CommutedPlucked") || cur_selection == "PluckedStringNode" || cur_selection == "CommutedPluckedStringNode" || cur_selection == "CommutedPluckedString" || cur_selection == "PluckedStringWaveguide" || cur_selection == "KarplusStrong";
            let is_bellows = cur_selection.contains("Bellows") || cur_selection.contains("Cassotto") || cur_selection == "PneumaticBellows" || cur_selection == "CassottoChamber" || cur_selection == "AccordionBellows" || cur_selection == "BellowsDynamics";
            let is_jawari_bridge = cur_selection.contains("Jawari") || cur_selection.contains("Tarab") || cur_selection == "JawariBridge" || cur_selection == "TarabResonatorBank" || cur_selection == "TarabStringResonator" || cur_selection == "SitarGourdBody" || cur_selection == "SitarBridge";
            let is_soundboard = cur_selection.contains("Soundboard") || cur_selection.contains("SoundboardBridge") || cur_selection == "SoundboardBridgeModel" || cur_selection == "PianoSoundboard" || cur_selection == "SpruceSoundboard";
            let is_sympathetic = cur_selection.contains("Sympathetic") || cur_selection.contains("SympatheticCoupling") || cur_selection == "SympatheticCouplingModel" || cur_selection == "SympatheticStringMatrix" || cur_selection == "DroneStrings";
            let is_woodwind_jet = cur_selection.contains("WoodwindJet") || cur_selection.contains("FluteJet") || cur_selection.contains("AirJet") || cur_selection.contains("WoodwindModel") || cur_selection == "WoodwindJetView" || cur_selection == "AeroacousticFluteJetExciter" || cur_selection == "AcousticConcertFluteAirJetModel" || cur_selection == "WoodwindJetNode";
            let is_tonehole_matrix = cur_selection.contains("Tonehole") || cur_selection.contains("BoreModel") || cur_selection == "ToneholeMatrixView" || cur_selection == "ToneholeMatrix" || cur_selection == "ToneholeGrid" || cur_selection == "WoodwindToneholeGrid" || cur_selection == "ToneholeLattice";
            let is_plate_dispersion = cur_selection.contains("PlateTank") || cur_selection.contains("PlateReverb") || cur_selection.contains("PlateDispersion") || cur_selection == "PlateTankNode" || cur_selection == "PlateDispersionView" || cur_selection == "PlateReverbNode" || cur_selection.contains("EMT140");
            let is_membrane_resonator = cur_selection.contains("MembraneResonator") || cur_selection == "MembraneResonatorView" || cur_selection == "MembraneResonatorNode";
            let is_membrane_plate = cur_selection.contains("MembranePlate") || cur_selection == "MembranePlateView" || cur_selection == "MembranePlateModel";
            let is_membrane_cavity = (cur_selection.contains("PercussionMembrane") || cur_selection.contains("MembranePercussion") || cur_selection.contains("MembraneCavity") || cur_selection == "PercussionMembrane" || cur_selection == "MembraneCavityView" || cur_selection == "MembranePercussionModel") && !is_membrane_resonator && !is_membrane_plate;
            let is_embouchure_angle = cur_selection.contains("EmbouchureAngle") || cur_selection.contains("ShakuhachiEmbouchure") || cur_selection.contains("FluteEmbouchure") || cur_selection == "EmbouchureAngleView" || cur_selection == "EmbouchureAngle" || cur_selection.contains("MeriKari") || cur_selection.contains("Utaguchi");
            let is_friction_orbit = cur_selection.contains("FrictionOrbit") || cur_selection.contains("StickSlip") || cur_selection.contains("BowedFriction") || cur_selection == "FrictionOrbitView" || cur_selection == "FrictionOrbit" || cur_selection.contains("RosinHysteresis") || cur_selection.contains("HelmholtzOrbit");
            let is_rank_voicing = cur_selection.contains("RankVoicing") || cur_selection.contains("PipeOrganFlute") || cur_selection.contains("OrganRank") || cur_selection == "RankVoicingView" || cur_selection == "RankVoicing" || cur_selection.contains("FlueCutup") || cur_selection.contains("PneumaticPipeOrganFluteRank");
            let is_tine_resonator = cur_selection.contains("TineResonator") || cur_selection.contains("TinePickup") || cur_selection.contains("TineResonatorPickup") || cur_selection == "TineResonatorView" || cur_selection == "TineResonator" || cur_selection.contains("EpArticulation") || cur_selection.contains("ElectricPiano");
            let is_spring_reverb = cur_selection.contains("SpringReverb") || cur_selection.contains("SpringTank") || cur_selection.contains("AnalogSpring") || cur_selection.contains("SpringMass") || cur_selection == "SpringReverbView" || cur_selection == "AnalogSpringReverbTank" || cur_selection == "NonlinearSpringReverbTank";
            let is_comb_resonator = cur_selection.contains("CombResonator") || cur_selection.contains("CombFilter") || cur_selection.contains("ResonantComb") || cur_selection == "CombResonatorView" || cur_selection == "CombResonatorNode" || cur_selection == "ResonantPhasedCombArray";
            let is_wavefront_reflection = cur_selection.contains("WavefrontReflection") || cur_selection.contains("Wavefront") || cur_selection.contains("RaytracedEarlyReflection") || cur_selection == "WavefrontReflectionView" || cur_selection == "WavefrontReflectionNode";
            let is_diffractive_propagation = cur_selection.contains("DiffractivePropagation") || cur_selection.contains("Diffraction") || cur_selection == "DiffractivePropagationView" || cur_selection == "DiffractivePropagationNode";
            let is_idiophone = cur_selection.contains("Idiophone") || cur_selection.contains("Marimba") || cur_selection.contains("Xylophone") || cur_selection.contains("Vibraphone") || cur_selection == "IdiophoneSpectrum" || cur_selection == "StruckIdiophoneResonatorNode" || cur_selection == "IdiophoneResonator" || cur_selection == "ModalIdiophoneResonator" || cur_selection == "ModalIdiophoneChimeBank";
            let is_sonar_hydrophone = cur_selection.contains("Sonar") || cur_selection.contains("Hydrophone") || cur_selection == "SonarHydrophoneNode" || cur_selection == "SonarHydrophoneView";
            let is_hoa5_binaural = cur_selection.contains("Hoa5") || cur_selection.contains("Ambisonic5") || cur_selection.contains("HOA5") || cur_selection == "Hoa5BinauralView" || cur_selection == "Hoa5BinauralNode" || cur_selection == "Ambisonics5thOrderDecoder" || cur_selection.contains("HigherOrderAmbisonics") || cur_selection.contains("Hoa5thOrder");
            let is_mpegh_3d = cur_selection.contains("Mpegh") || cur_selection.contains("MPEG-H") || cur_selection.contains("MpegH") || cur_selection == "Mpegh3DSpatializerView" || cur_selection == "Mpegh3DSpatializerNode" || cur_selection == "Mpegh3DObjectSpatializer" || cur_selection.contains("MpeghSpatializer");
            let is_atmos_916 = cur_selection.contains("Atmos916") || cur_selection.contains("DolbyAtmos") || cur_selection == "Atmos916Spatializer" || cur_selection == "Atmos916SpatializerView" || cur_selection.contains("AtmosBed") || cur_selection.contains("AtmosSpatializer");
            let is_auro3d = cur_selection.contains("Auro3d") || cur_selection.contains("Auro-3D") || cur_selection.contains("Auro131") || cur_selection == "Auro3dSpatializer" || cur_selection == "Auro3dSpatializerView" || cur_selection.contains("AuroSpatializer");
            let is_nhk222 = cur_selection.contains("Nhk222") || cur_selection.contains("NHK222") || cur_selection == "Nhk222Spatializer" || cur_selection == "Nhk222SpatializerView" || cur_selection.contains("NhkSpatializer");
            let is_wfs_array = cur_selection.contains("WfsArray") || cur_selection.contains("WfsAcoustic") || cur_selection.contains("WfsPlanar") || cur_selection == "WfsArraySpatializerNode" || cur_selection == "WfsArraySpatializerView" || cur_selection.contains("WaveFieldSynthesis");
            let is_binaural_panner = cur_selection.contains("BinauralSpatialPanner") || cur_selection.contains("BinauralPanner") || cur_selection == "BinauralPannerView" || cur_selection == "BinauralSpatialPannerNode" || cur_selection.contains("BinauralHrtf") || cur_selection.contains("HrtfPanner");
            let is_binaural_brir = cur_selection.contains("BinauralBrir") || cur_selection.contains("PartitionedBinauralHrtfConvolver") || cur_selection == "BinauralBrirView" || cur_selection.contains("BrirSpatializer") || cur_selection.contains("RoomImpulseResponse") || cur_selection.contains("BinauralRoom");
            let is_continuous_doppler = cur_selection.contains("ContinuousSpatialPanner") || cur_selection.contains("DistanceDoppler") || cur_selection.contains("DopplerSpatializer") || cur_selection == "ContinuousSpatialPannerDoppler3D" || cur_selection == "ContinuousDopplerView" || cur_selection.contains("BinauralDoppler") || cur_selection.contains("AmbisonicBFormatDoppler");
            let is_spatial_room = cur_selection.contains("SpatialRoom") || cur_selection.contains("ImageSourceRoom") || cur_selection == "SpatialRoomNode" || cur_selection == "SpatialRoomView" || cur_selection.contains("RoomAcousticModel") || cur_selection.contains("ShoeboxRoom");
            let is_rotary_doppler = cur_selection.contains("RotaryDualHorn") || cur_selection.contains("RotaryDualDrum") || cur_selection.contains("RotarySpeakerAcousticDeflector") || cur_selection.contains("RotaryDoppler") || cur_selection.contains("RotaryCabinet") || cur_selection.contains("DualRotorLeslie") || cur_selection == "RotaryDopplerView";
            let is_raytraced_reverb = cur_selection.contains("VolumetricRaytracedRoomAcoustics") || cur_selection.contains("BinauralRaytracedEarlyReflection") || cur_selection.contains("RaytracedReverb") || cur_selection == "RaytracedReverbView" || cur_selection.contains("RaytracedEarlyReflection") || cur_selection.contains("RaytracedRoom");
            let is_atmos_surround = cur_selection.contains("AtmosSurround") || cur_selection.contains("SurroundStemSplitterBedObject") || cur_selection.contains("SurroundDownmixer") || cur_selection == "AtmosSurroundNode" || cur_selection == "AtmosSurroundView";
            let is_atmos_proximity = cur_selection.contains("AtmosProximity") || cur_selection == "AtmosProximityNode" || cur_selection == "AtmosProximityView";
            let is_mpegh_trajectory = cur_selection.contains("MpeghTrajectory") || cur_selection.contains("MpegHTrajectory") || cur_selection == "MpeghTrajectorySpatializer" || cur_selection == "MpeghTrajectoryView" || cur_selection == "MpeghTrajectoryNode";
            let is_nhk222_immersion = cur_selection.contains("Nhk222Immersion") || cur_selection.contains("NHK222Immersion") || cur_selection == "Nhk222ImmersionView" || cur_selection == "Nhk222ImmersionNode";
            let is_hoa4_spatializer = cur_selection.contains("Hoa4") || cur_selection.contains("HOA4") || cur_selection == "Hoa4SpatializerView" || cur_selection == "Hoa4Spatializer" || cur_selection.contains("Ambisonics4thOrder") || cur_selection.contains("Hoa4Sphere");
            let is_mpegh_spatializer = cur_selection.contains("MpeghSpatializer") || cur_selection.contains("MPEGHSpatializer") || cur_selection == "MpeghSpatializerView" || cur_selection == "MpeghSpatializerNode" || cur_selection.contains("MpeghHrtf") || cur_selection == "MpeghSpatialAudio";
            let is_spatial_trajectory = cur_selection.contains("SpatialTrajectory") || cur_selection == "SpatialTrajectoryView" || cur_selection.contains("TrajectorySpline") || cur_selection == "SpatialTrajectoryNode";
            let is_ambisonic_radar = cur_selection.contains("AmbisonicRadar") || cur_selection == "AmbisonicRadarView" || cur_selection.contains("AmbisonicPanner") || cur_selection == "AmbisonicRadarNode" || cur_selection.contains("SurroundPanner");
            let is_hoa_spatializer = cur_selection.contains("HoaSpatializer") || cur_selection == "HoaSpatializerView" || cur_selection == "HoaSpatializerNode" || cur_selection.contains("DolbyAtmos714");
            let is_neural_timbre_morph = cur_selection.contains("NeuralTimbreMorph") || cur_selection.contains("TimbreMorph") || cur_selection == "NeuralTimbreMorphView" || cur_selection == "NeuralTimbreMorphNode" || cur_selection == "NeuralTimbreMorphSynthesizer" || cur_selection.contains("DiffusionVocoder");
            let is_neural_radiance = cur_selection.contains("NeuralRadiance") || cur_selection.contains("NeRFAcoustic") || cur_selection == "NeuralRadianceView" || cur_selection == "NeuralRadianceNode" || cur_selection.contains("ContinuousRadiance");
            let is_neural_vocal_stylizer = cur_selection.contains("NeuralVocalStylizer") || cur_selection.contains("VocalStylizer") || cur_selection == "NeuralVocalStylizerView" || cur_selection == "NeuralVocalStylizerNode" || cur_selection.contains("VocalExpression") || cur_selection.contains("MelismaResynthesizer");
            let is_neural_speech_to_singing = cur_selection.contains("NeuralSpeechToSinging") || cur_selection.contains("SpeechToSinging") || cur_selection == "NeuralSpeechToSingingView" || cur_selection == "NeuralSpeechToSingingNode" || cur_selection.contains("SingingVoice") || cur_selection.contains("ProsodyIntonation");
            let is_neural_choir_formant = cur_selection.contains("NeuralChoirFormant") || cur_selection.contains("ChoirFormant") || cur_selection == "NeuralChoirFormantView" || cur_selection == "NeuralChoirFormantNode" || cur_selection.contains("ChoirEnsemble") || cur_selection.contains("VowelTrajectory");
            let is_neural_vocoder_morph = cur_selection.contains("NeuralVocoderMorph") || cur_selection.contains("VocoderMorph") || cur_selection == "NeuralVocoderMorphView" || cur_selection == "NeuralVocoderMorphNode";
            let is_neural_wavetable = cur_selection.contains("NeuralWavetable") || cur_selection.contains("DifferentialWavetable") || cur_selection == "NeuralWavetableView" || cur_selection == "NeuralDifferentialWavetableLatentOscillator" || cur_selection.contains("LatentWavetable") || cur_selection == "NeuralDifferentiableLatentWavetableSynthesizer";
            let is_neural_phoneme = cur_selection.contains("NeuralPhoneme") || cur_selection.contains("PhonemeMorph") || cur_selection == "NeuralPhonemeView" || cur_selection == "NeuralPhonemeNode" || cur_selection.contains("Phoneme");
            let is_neural_dereverb = cur_selection.contains("NeuralDereverb") || cur_selection.contains("Dereverb") || cur_selection == "NeuralDereverbView" || cur_selection == "NeuralDereverbNode" || cur_selection.contains("Deconvolution");
            let is_neural_super_res = cur_selection.contains("NeuralSuperResolution") || cur_selection.contains("SuperResolution") || cur_selection == "NeuralSuperResolutionView" || cur_selection == "NeuralSuperResolutionNode" || cur_selection.contains("SuperRes");
            let is_nam_amp = cur_selection.contains("NamAmp") || cur_selection.contains("NamModel") || cur_selection == "NamAmpView" || cur_selection == "NamAmpNode" || cur_selection.contains("NeuralAmp") || cur_selection.contains("WaveNet");
            let is_neural_inpaint = cur_selection.contains("NeuralInpaint") || cur_selection.contains("Inpaint") || cur_selection == "NeuralInpaintView" || cur_selection == "NeuralInpaintNode" || cur_selection.contains("SpectralRepair");
            let is_neural_timbre = cur_selection.contains("NeuralTimbre") || cur_selection.contains("TimbreTransfer") || cur_selection == "NeuralTimbreView" || cur_selection == "NeuralTimbreNode" || cur_selection.contains("LatentFlow");
            let is_bitcrusher = cur_selection.contains("Bitcrusher") || cur_selection.contains("BitCrush") || cur_selection == "BitcrusherMorphView" || cur_selection == "BitcrusherNode" || cur_selection.contains("SampleRateReduction");
            let is_bbd_chorus = cur_selection.contains("BbdChorus") || cur_selection.contains("Chorus") || cur_selection == "BbdChorusView" || cur_selection == "EffectChorus" || cur_selection.contains("BucketBrigade") || cur_selection.contains("LissajousChorus");
            let is_tube = cur_selection.contains("Tube") || cur_selection.contains("Vacuum") || cur_selection.contains("Triode") || cur_selection == "TubeBiasView" || cur_selection == "TubeSaturation" || cur_selection.contains("TubeAmp");
            let is_tape = cur_selection.contains("Tape") || cur_selection.contains("Hysteresis") || cur_selection == "TapeSaturationView" || cur_selection == "TapeSaturation" || cur_selection.contains("TapeWarmth") || cur_selection.contains("ReelToReel");
            let is_ladder = cur_selection.contains("Ladder") || cur_selection.contains("Moog") || cur_selection.contains("Tb303") || cur_selection == "LadderFilterView" || cur_selection == "LadderFilter" || cur_selection.contains("FilterLadder");
            let is_granular_freeze = cur_selection.contains("Freeze") || cur_selection == "GranularFreezeView" || cur_selection == "GranularFreeze" || cur_selection.contains("CloudFreeze") || cur_selection == "GranularFreezeNode";
            let is_auto_wah = cur_selection.contains("AutoWah") || cur_selection.contains("Wah") || cur_selection == "AutoWahView" || cur_selection == "AutoWahNode" || cur_selection.contains("WahFilter");
            let is_formant = cur_selection.contains("Formant") || cur_selection.contains("Vowel") || cur_selection == "FormantFilterView" || cur_selection == "FormantFilterNode" || cur_selection.contains("FormantFilter");
            let is_limiter = cur_selection.contains("Limiter") || cur_selection.contains("TruePeak") || cur_selection == "OversampledLimiterNode" || cur_selection == "TruePeakOversampledLimiter" || cur_selection.contains("PeakLimiter");
            let is_vari_mu = cur_selection.contains("VariMu") || cur_selection.contains("VariableMu") || cur_selection == "VariMuMasterNode" || cur_selection == "VariMuMasterLimiter" || cur_selection == "MasterStereoVariMuLimiter" || cur_selection.contains("ValveLimiter");
            let is_through_zero_flanger = cur_selection.contains("ThroughZero") || cur_selection.contains("Flanger") || cur_selection == "ThroughZeroFlangerNode" || cur_selection == "EffectFlanger" || cur_selection.contains("TapeFlanger");
            let is_multitap_delay = cur_selection.contains("Multitap") || cur_selection.contains("MultiTap") || cur_selection == "MultitapDelayNode" || cur_selection.contains("TapDelay") || cur_selection == "MultiTapModulatedDiffuser";
            let is_frequency_shifter = cur_selection.contains("FrequencyShift") || cur_selection.contains("FreqShift") || cur_selection == "FrequencyShifterNode" || cur_selection == "FrequencyShifter" || cur_selection == "FrequencyShifterRingModulator";
            let is_optical_compressor = cur_selection.contains("OpticalCompressor") || cur_selection.contains("OptoComp") || cur_selection == "OpticalCompressorNode" || cur_selection.contains("VactrolCompressor") || cur_selection == "OpticalTubeCompressorLimiter" || cur_selection == "OptoelectronicVactrolOptocoupler" || cur_selection == "OpticalVactrolPeakMasterCompressor";
            let is_harmonic_exciter = cur_selection.contains("HarmonicExciter") || cur_selection.contains("Exciter") || cur_selection == "HarmonicExciterNode" || cur_selection == "AuralExciter" || cur_selection.contains("TapeExciter");
            let is_dynamic_stereo_width = cur_selection.contains("DynamicStereoWidth") || cur_selection.contains("MasteringDynamicStereoWidthImager") || cur_selection.contains("EllipticalBassMono") || cur_selection == "DynamicStereoWidthNode" || cur_selection.contains("SidePhaseUnmasker");
            let is_stereo_widener = !is_dynamic_stereo_width && (cur_selection.contains("StereoWidener") || cur_selection.contains("StereoWidth") || cur_selection == "StereoWidenerNode" || cur_selection.contains("HaasWidener") || cur_selection.contains("TransientSplayStereoWidener"));
            let is_subharmonic_synth = cur_selection.contains("Subharmonic") || cur_selection.contains("SubBass") || cur_selection == "SubharmonicSynthNode" || cur_selection == "SubharmonicGenerator" || cur_selection.contains("SubSynth");
            let is_tape_flutter = cur_selection.contains("TapeFlutter") || cur_selection.contains("TapeWow") || cur_selection == "TapeFlutterNode" || cur_selection == "TapeWowFlutter" || cur_selection.contains("ReelFlutter");
            let is_transient_designer = cur_selection.contains("TransientDesigner") || cur_selection.contains("TransientShaper") || cur_selection == "TransientDesignerNode" || cur_selection == "TransientShaperNode" || cur_selection.contains("TransientPunch");
            let is_upward_compressor = cur_selection.contains("UpwardCompressor") || cur_selection.contains("MultibandUpward") || cur_selection.contains("OttCompressor") || cur_selection == "UpwardCompressorNode" || cur_selection.contains("MultibandOtt");
            let is_resonance_suppressor = cur_selection.contains("ResonanceSuppressor") || cur_selection.contains("ResonanceNotch") || cur_selection == "ResonanceSuppressorNode";
            let is_fm_matrix = cur_selection.contains("FmMatrix") || cur_selection.contains("FmSynthesizer") || cur_selection.contains("Dx7") || cur_selection == "FmMatrixNode" || cur_selection == "FmMatrixSynthesizer";
            let is_spectral_deesser = cur_selection.contains("SpectralDeEsser") || cur_selection.contains("DeEsser") || cur_selection.contains("Deesser") || cur_selection == "SpectralDeEsserNode" || cur_selection == "DynamicSpectralDeEsser" || cur_selection == "LinearPhaseDeEsser";
            let is_spectral_matching_eq = cur_selection.contains("SpectralMatchingEq") || cur_selection.contains("MatchingEq") || cur_selection == "SpectralMatchingEqNode" || cur_selection.contains("SpectrumMatching");
            let is_multiband_saturator = cur_selection.contains("MultibandSaturator") || cur_selection.contains("MultibandSaturation") || cur_selection == "MultibandSaturatorNode";
            let is_multiband_imager = cur_selection.contains("MultibandImager") || cur_selection.contains("MultibandStereoImager") || cur_selection.contains("StereoImager") || cur_selection == "MultibandImagerNode";
            let is_multiband_clipper = cur_selection.contains("MultibandClipper") || cur_selection.contains("MasteringClipper") || cur_selection == "MultibandClipperNode" || cur_selection == "TriBandMasteringClipper";
            let is_multiband_expander = cur_selection.contains("MultibandExpander") || cur_selection.contains("MasteringMidSideMultibandExpander") || cur_selection == "MultibandExpanderNode" || cur_selection.contains("MidSideMultibandExpander");
            let is_multiband_decompressor = cur_selection.contains("MultibandDecompressor") || cur_selection.contains("DynamicDecompressor") || cur_selection == "MultibandDecompressorNode" || cur_selection.contains("UpwardDecompressor") || cur_selection.contains("MasteringDecompressor");
            let is_dynamic_crest_shaper = cur_selection.contains("DynamicCrestShaper") || cur_selection.contains("CrestShaper") || cur_selection == "DynamicCrestShaperNode" || cur_selection.contains("PunchLeveler") || cur_selection.contains("MasteringCrestShaper");
            let is_linear_phase_crossover = cur_selection.contains("LinearPhaseCrossover") || cur_selection.contains("LinPhaseCrossover") || cur_selection == "LinearPhaseCrossoverNode" || cur_selection.contains("MultibandCrossover") || cur_selection.contains("LinearPhaseLimiter");
            let is_parallel_transient_saturator = cur_selection.contains("ParallelTransientSaturator") || cur_selection.contains("TransientSaturator") || cur_selection == "ParallelTransientSaturatorNode" || cur_selection.contains("ParallelSaturator");
            let is_midside_focuser = cur_selection.contains("MidSideFocuser") || cur_selection.contains("SideFocuser") || cur_selection == "MidSideFocuserNode" || cur_selection.contains("MonoBassFocuser") || cur_selection.contains("MidPunchFocuser");
            let is_transient_clipper = cur_selection.contains("TransientClipper") || cur_selection.contains("ClipperNode") || cur_selection == "TransientClipperNode" || cur_selection.contains("DynamicClipper") || cur_selection.contains("MasterClipper");
            let is_tape_flux_master = cur_selection.contains("TapeFlux") || cur_selection.contains("TapeFluxMaster") || cur_selection == "TapeFluxMasterNode" || cur_selection.contains("MasteringTape") || cur_selection.contains("MagneticTape");
            let is_transient_declicker = cur_selection.contains("Declick") || cur_selection.contains("DeClick") || cur_selection.contains("VinylRestoration") || cur_selection.contains("TransientDeclicker") || cur_selection == "TransientDeclickerNode" || cur_selection.contains("ClickRepair") || cur_selection.contains("AudioRestoration");
            let is_transient_gate = cur_selection.contains("TransientGate") || cur_selection.contains("SidechainGate") || cur_selection.contains("NoiseGate") || cur_selection == "TransientGateNode" || cur_selection.contains("HysteresisGate") || cur_selection.contains("DynamicGate") || cur_selection.contains("TransientExpanderGate");
            let is_dialog_gating = cur_selection.contains("DialogGating") || cur_selection.contains("DialogGate") || cur_selection.contains("LoudnessGating") || cur_selection == "DialogGatingNode" || cur_selection.contains("SpeechNormalization") || cur_selection.contains("BS1770") || cur_selection.contains("ItuLoudness");
            let is_transient_reconstructor = cur_selection.contains("TransientReconstructor") || cur_selection.contains("TransientReconstruct") || cur_selection == "TransientReconstructorNode" || cur_selection.contains("CrestFactor") || cur_selection.contains("AttackReconstructor") || cur_selection.contains("MultibandTransient");
            let is_transient_unwrapper = cur_selection.contains("TransientUnwrapper") || cur_selection.contains("Unwrapper") || cur_selection == "TransientUnwrapperNode" || cur_selection.contains("DynamicUnwrapper") || cur_selection.contains("DeCompression");
            let is_spectral_unmasker = cur_selection.contains("SpectralUnmasker") || cur_selection.contains("Unmasker") || cur_selection == "SpectralUnmaskerNode" || cur_selection.contains("IntelligentSpectral") || cur_selection.contains("SidechainUnmask");
            let is_spectral_debleed = cur_selection.contains("SpectralDebleed") || cur_selection.contains("Debleed") || cur_selection == "SpectralDebleedNode" || cur_selection.contains("AcousticBleed") || cur_selection.contains("LeakageSeparator");
            let is_spectral_reshaper = cur_selection.contains("SpectralReshaper") || cur_selection.contains("Reshaper") || cur_selection == "SpectralReshaperNode" || cur_selection.contains("SpectralEnvelope") || cur_selection.contains("FormantReshaper");
            let is_cassotto = cur_selection.contains("Cassotto") || cur_selection.contains("ToneChamber") || cur_selection.contains("Soundbox") || cur_selection == "CassottoChamber" || cur_selection == "CassottoToneChamberResonator";
            let is_zero_gravity = cur_selection.contains("ZeroGravity") || cur_selection.contains("NavierStokes") || cur_selection.contains("FluidAcoustic") || cur_selection.contains("MolecularVibration") || cur_selection == "NavierStokesFluidNode" || cur_selection == "ZeroGravityFluidAcousticModel";
            let is_horn_reflection = cur_selection.contains("HornReflection") || cur_selection.contains("HornFlare") || cur_selection.contains("WebsterHorn") || cur_selection.contains("BrassBell") || cur_selection == "HornReflectionNode" || cur_selection == "AcousticHornReflection";
            let is_glottal_pulse = cur_selection.contains("GlottalPulse") || cur_selection.contains("GlottalFlow") || cur_selection.contains("VocalFold") || cur_selection.contains("RosenbergGlottal") || cur_selection == "GlottalPulseNode" || cur_selection == "GlottalFlowModel";
            let is_hammer_strike = cur_selection.contains("HammerStrike") || cur_selection.contains("FeltHammer") || cur_selection.contains("Plectrum") || cur_selection.contains("HammerExciter") || cur_selection == "HammerStrikeModel" || cur_selection == "NonlinearHammerStrike";
            let is_console_emulation = cur_selection.contains("ConsoleEmulation") || cur_selection.contains("ConsoleDesk") || cur_selection.contains("NeveConsole") || cur_selection.contains("SslDesk") || cur_selection == "ConsoleEmulationNode" || cur_selection == "ConsoleDeskModel";
            let is_biwa_sawari = cur_selection.contains("Biwa") || cur_selection.contains("Sawari") || cur_selection == "AcousticJapaneseBiwaSilkStringPlectrum" || cur_selection == "BiwaSawariBridge";
            let is_schottky_wavefolder = cur_selection.contains("Schottky") || cur_selection.contains("Wavefolder") || cur_selection == "DiscreteSchottkyDiodeWavefolderOverdrive" || cur_selection == "SchottkyWavefolder";
            let is_windchest_reservoir = cur_selection.contains("Windchest") || cur_selection.contains("Bellows") || cur_selection.contains("OrganReservoir") || cur_selection == "WindchestModel" || cur_selection == "WindchestAerodynamicsNode";
            let is_tape_stop_glitch = cur_selection.contains("TapeStop") || cur_selection.contains("Glitch") || cur_selection.contains("TurntableBrake") || cur_selection.contains("Stutter") || cur_selection == "TapeStopEffect" || cur_selection == "GlitchStutterNode";
            let is_quantum_bloch_sphere = cur_selection.contains("Quantum") || cur_selection.contains("Bloch") || cur_selection.contains("Qubit") || cur_selection == "QuantumStateVectorOscillator" || cur_selection == "QuantumTomographyData";
            let is_chaotic_attractor = cur_selection.contains("Chaotic") || cur_selection.contains("Attractor") || cur_selection.contains("Lorenz") || cur_selection.contains("Rossler") || cur_selection == "ChaoticFractalAttractorModulator";
            let is_spectrogram_art = cur_selection.contains("SpectrogramArt") || cur_selection.contains("Spectrogram") || cur_selection.contains("ImageSound") || cur_selection == "SpectrogramArtNode" || cur_selection == "SpectrogramArtEngine" || cur_selection == "SpectrogramArtMorphNode" || cur_selection == "SpectrogramArtConfig";
            let is_bci_eeg_decoder = cur_selection.contains("Bci") || cur_selection.contains("EEG") || cur_selection.contains("Eeg") || cur_selection.contains("Brainwave") || cur_selection == "BciEegDecoderNode" || cur_selection == "EegBands" || cur_selection == "MentalImageryClassifier";
            let is_ring_mod = cur_selection.contains("RingMod") || cur_selection.contains("RingModulator") || cur_selection.contains("RingModulation") || cur_selection == "RingModulatorNode" || cur_selection == "DiodeRingModulator";
            let is_dither_quantizer = cur_selection.contains("Dither") || cur_selection.contains("Quantizer") || cur_selection.contains("BitDepth") || cur_selection == "DitherNode" || cur_selection == "PsychoacousticDither";
            let is_air_reed = cur_selection.contains("AirReed") || cur_selection.contains("Utaguchi") || cur_selection.contains("MuraiIki") || cur_selection == "AirReedNode" || cur_selection == "AirReedConfig";
            let is_stem_separator = cur_selection.contains("StemSeparator") || cur_selection.contains("StemRouter") || cur_selection.contains("OnnxStem") || cur_selection == "StemSeparatorNode" || cur_selection == "MultiTrackAudioRouter";
            let is_chromatic_tuner = cur_selection.contains("ChromaticTuner") || cur_selection.contains("StrobeTuner") || cur_selection == "TunerNode" || cur_selection == "ChromaticTunerNode";
            let is_drum_machine = cur_selection.contains("DrumMachine") || cur_selection.contains("DrumPad") || cur_selection == "DrumMachineDevice" || cur_selection == "DrumKitNode";
            let is_live_session_recorder = cur_selection.contains("LiveSessionRecorder") || cur_selection.contains("SessionRecorder") || cur_selection == "LiveRecorderNode" || cur_selection == "LiveSessionRecorderNode";
            let is_plugin_host = cur_selection.contains("PluginHost") || cur_selection.contains("PluginAudioNode") || cur_selection.contains("ClapHost") || cur_selection.contains("Vst3Host") || cur_selection.contains("WasmDsp") || cur_selection == "PluginHostNode";
            let is_ai_autonomous_mastering = cur_selection.contains("AiAutonomousMastering") || cur_selection.contains("AutonomousMastering") || cur_selection.contains("DrumReplacer") || cur_selection.contains("RoomAcousticMatcher") || cur_selection == "AiAutonomousMasteringEngine";
            let is_hardware_control_surface = cur_selection.contains("HardwareControl") || cur_selection.contains("CvGate") || cur_selection.contains("DinSync") || cur_selection.contains("PushController") || cur_selection.contains("McuController") || cur_selection.contains("NksIntegration");
            let is_parametric_eq = cur_selection.contains("ParametricEq") || cur_selection.contains("FilterBiquad") || cur_selection == "ParametricEqNode" || cur_selection == "Eq8Band";
            let is_sfz_sampler = cur_selection.contains("MultiSampler") || cur_selection.contains("SfzSampler") || cur_selection == "SamplerNode" || cur_selection == "MultiSamplerNode";
            let is_aether_synth = cur_selection.contains("AetherSynth") || cur_selection.contains("GlitchAether") || cur_selection.contains("CyberpunkSub") || cur_selection.contains("AtmosphericPad") || cur_selection.contains("GlitchPercussion");
            let is_polyphase_oversampler = cur_selection.contains("Oversampler") || cur_selection.contains("PolyphaseFir") || cur_selection.contains("HalfBandFir") || cur_selection == "OversamplerNode";
            let is_simd_poly_wavetable = cur_selection.contains("SimdPolyWavetable") || cur_selection.contains("PolyWavetable") || cur_selection.contains("OscWavetable") || cur_selection == "SimdPolyWavetableOscillator" || cur_selection == "WavetableOsc";
            let is_multiband_compressor = cur_selection.contains("MultibandComp") || cur_selection.contains("MultibandCompressor") || cur_selection == "MultibandCompressorNode";
            let _is_true_peak_limiter = cur_selection == "TruePeakLimiter" || cur_selection == "TruePeakDetector" || cur_selection == "OversampledClipper" || cur_selection == "TruePeakIspLimiter";
            let _is_modal_synthesis = cur_selection.contains("ModalSynthesis") || cur_selection == "ModalSynthesisEngine" || cur_selection == "ModalResonatorBank";
            if is_crystal {
                if ui.button(RichText::new("🔮 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open Physical Modeling Crystal Resonator HUD").clicked() {
                    state.requested_open_crystal_hud = true;
                }
            } else if is_armonica {
                if ui.button(RichText::new("🍷 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open Physical Modeling Glass Armonica HUD").clicked() {
                    state.requested_open_armonica_hud = true;
                }
            } else if is_hurdy {
                if ui.button(RichText::new("🎻 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(16, 185, 129)))).on_hover_text("Open Physical Modeling Hurdy-Gurdy HUD").clicked() {
                    state.requested_open_hurdy_gurdy_hud = true;
                }
            } else if is_trompette {
                if ui.button(RichText::new("🐕 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(239, 68, 68)))).on_hover_text("Open Trompette Chien Buzzing Bridge HUD").clicked() {
                    state.requested_open_trompette_hud = true;
                }
            } else if is_hoa {
                if ui.button(RichText::new("🌐 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open 5th-Order Ambisonics (HOA5) 3D Radar HUD").clicked() {
                    state.requested_open_hoa5_radar_hud = true;
                }
            } else if is_neural {
                if ui.button(RichText::new("🧬 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(244, 63, 94)))).on_hover_text("Open 2D Neural Timbre Morphing Orb HUD").clicked() {
                    state.requested_open_neural_morph_hud = true;
                }
            } else if is_export {
                if ui.button(RichText::new("📦 Stems").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(14, 165, 233)))).on_hover_text("Open Multi-Track Stems Batch Exporter").clicked() {
                    state.requested_open_stems_export_modal = true;
                }
            } else if is_bowed {
                if ui.button(RichText::new("🎻 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open Bowed String Acoustic Friction HUD").clicked() {
                    state.requested_open_bowed_string_hud = true;
                }
            } else if is_shakuhachi {
                if ui.button(RichText::new("🎍 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(52, 211, 153)))).on_hover_text("Open Shakuhachi Bamboo Flute HUD").clicked() {
                    state.requested_open_shakuhachi_hud = true;
                }
            } else if is_sitar {
                if ui.button(RichText::new("🪕 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open Sitar Curved Jawari Bridge HUD").clicked() {
                    state.requested_open_sitar_hud = true;
                }
            } else if is_turkish_ney {
                if ui.button(RichText::new("🪈 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(45, 212, 191)))).on_hover_text("Open Turkish Ney Flute Embouchure HUD").clicked() {
                    state.requested_open_turkish_ney_hud = true;
                }
            } else if is_steelpan {
                if ui.button(RichText::new("🛢 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Caribbean Steelpan Annular Resonance HUD").clicked() {
                    state.requested_open_steelpan_hud = true;
                }
            } else if is_mbira {
                if ui.button(RichText::new("🎵 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 43)))).on_hover_text("Open Lamellophone Mbira & Kalimba Tine HUD").clicked() {
                    state.requested_open_mbira_hud = true;
                }
            } else if is_koto {
                if ui.button(RichText::new("箏 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open Japanese 13-String Koto Zither HUD").clicked() {
                    state.requested_open_koto_hud = true;
                }
            } else if is_gamelan {
                if ui.button(RichText::new("🔔 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(52, 211, 153)))).on_hover_text("Open Balinese Gamelan Gender Metallophone HUD").clicked() {
                    state.requested_open_gamelan_hud = true;
                }
            } else if is_dulcimer {
                if ui.button(RichText::new("🎼 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 43)))).on_hover_text("Open Hammered Dulcimer & Cimbalom HUD").clicked() {
                    state.requested_open_dulcimer_hud = true;
                }
            } else if is_clavinet {
                if ui.button(RichText::new("⚡ HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(249, 115, 22)))).on_hover_text("Open Electromechanical Clavinet D6 HUD").clicked() {
                    state.requested_open_clavinet_hud = true;
                }
            } else if is_electric_piano {
                if ui.button(RichText::new("⚡ HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(251, 191, 36)))).on_hover_text("Open Electromechanical Tine & Reed Electric Piano HUD").clicked() {
                    state.requested_open_electric_piano_hud = true;
                }
            } else if is_tonewheel_organ {
                if ui.button(RichText::new("🎹 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open 9-Drawbar Tonewheel Organ HUD").clicked() {
                    state.requested_open_tonewheel_organ_hud = true;
                }
            } else if is_piano {
                if ui.button(RichText::new("🎹 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(229, 169, 60)))).on_hover_text("Open Concert Grand Piano HUD").clicked() {
                    state.requested_open_grand_piano_hud = true;
                }
            } else if is_pipe_organ {
                if ui.button(RichText::new("⛪ HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 180, 50)))).on_hover_text("Open Pipe Organ Windchest HUD").clicked() {
                    state.requested_open_pipe_organ_hud = true;
                }
            } else if is_waveguide_brass {
                if ui.button(RichText::new("🎺 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open Waveguide Brass Acoustic Lip-Reed HUD").clicked() {
                    state.requested_open_waveguide_brass_hud = true;
                }
            } else if is_vocal_tract {
                if ui.button(RichText::new("🗣 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(52, 211, 153)))).on_hover_text("Open Vocal Tract 44-Cylinder Area Function HUD").clicked() {
                    state.requested_open_vocal_tract_hud = true;
                }
            } else if is_rotary_speaker {
                if ui.button(RichText::new("🌪 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Vintage Rotary Speaker Cabinet & Doppler HUD").clicked() {
                    state.requested_open_rotary_speaker_hud = true;
                }
            } else if is_free_reed {
                if ui.button(RichText::new("🪗 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(16, 185, 129)))).on_hover_text("Open Free-Reed Aeroelastic Phase Portrait HUD").clicked() {
                    state.requested_open_free_reed_hud = true;
                }
            } else if is_granular {
                if ui.button(RichText::new("☁ HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Granular Cloud Synthesis HUD").clicked() {
                    state.requested_open_granular_cloud_hud = true;
                }
            } else if is_spring_lattice {
                if ui.button(RichText::new("🌀 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 170, 0)))).on_hover_text("Open Spring-Mass Lattice Deformation HUD").clicked() {
                    state.requested_open_spring_lattice_hud = true;
                }
            } else if is_waveguide_mesh {
                if ui.button(RichText::new("🌐 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open 2D Physical Waveguide Resonator Mesh HUD").clicked() {
                    state.requested_open_waveguide_mesh_hud = true;
                }
            } else if is_plucked_string {
                if ui.button(RichText::new("🎸 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open Plucked & Struck Waveguide String HUD").clicked() {
                    state.requested_open_plucked_string_hud = true;
                }
            } else if is_bellows {
                if ui.button(RichText::new("🪗 Bellows HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(217, 119, 6)))).on_hover_text("Open Pneumatic Bellows Dynamics HUD").clicked() {
                    state.requested_open_bellows_hud = true;
                }
            } else if is_jawari_bridge {
                if ui.button(RichText::new("🪕 Jawari HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open Sitar Curved Jawari Bridge HUD").clicked() {
                    state.requested_open_jawari_bridge_hud = true;
                }
            } else if is_soundboard {
                if ui.button(RichText::new("🪵 Soundboard HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(16, 185, 129)))).on_hover_text("Open Spruce Soundboard & Bridge HUD").clicked() {
                    state.requested_open_soundboard_hud = true;
                }
            } else if is_sympathetic {
                if ui.button(RichText::new("✨ Sympathetic HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Sympathetic Resonance Coupling HUD").clicked() {
                    state.requested_open_sympathetic_hud = true;
                }
            } else if is_woodwind_jet {
                if ui.button(RichText::new("🌬 Woodwind Jet HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Woodwind Air-Jet Embouchure HUD").clicked() {
                    state.requested_open_woodwind_jet_hud = true;
                }
            } else if is_tonehole_matrix {
                if ui.button(RichText::new("🕳 Tonehole HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 43)))).on_hover_text("Open Woodwind 6-Tonehole Radiation HUD").clicked() {
                    state.requested_open_tonehole_matrix_hud = true;
                }
            } else if is_plate_dispersion {
                if ui.button(RichText::new("🛸 Plate HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Plate Dispersion & APDN Reverb HUD").clicked() {
                    state.requested_open_plate_dispersion_hud = true;
                }
            } else if is_membrane_cavity {
                if ui.button(RichText::new("🥁 Membrane HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 170, 0)))).on_hover_text("Open Membrane Cavity & Drum Displacement HUD").clicked() {
                    state.requested_open_membrane_cavity_hud = true;
                }
            } else if is_embouchure_angle {
                if ui.button(RichText::new("🎋 Embouchure HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Shakuhachi Embouchure & Meri/Kari HUD").clicked() {
                    state.requested_open_embouchure_angle_hud = true;
                }
            } else if is_friction_orbit {
                if ui.button(RichText::new("🎻 Friction HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 43)))).on_hover_text("Open Bowed String Stick-Slip Friction & Orbit HUD").clicked() {
                    state.requested_open_friction_orbit_hud = true;
                }
            } else if is_rank_voicing {
                if ui.button(RichText::new("⛪ Voicing HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 180, 50)))).on_hover_text("Open Pipe Organ Rank Voicing HUD").clicked() {
                    state.requested_open_rank_voicing_hud = true;
                }
            } else if is_tine_resonator
                && ui.button(RichText::new("🎹 Tine HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 183, 3)))).on_hover_text("Open Electric Piano Tine Resonator HUD").clicked()
            {
                state.requested_open_tine_resonator_hud = true;
            } else if is_spring_reverb
                && ui.button(RichText::new("🌀 Spring HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Spring Reverb Tank Simulator & Dispersion HUD").clicked()
            {
                state.requested_open_spring_reverb_hud = true;
            } else if is_comb_resonator
                && ui.button(RichText::new("🪮 Comb HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open Spectral Comb Resonator & Matrix HUD").clicked()
            {
                state.requested_open_comb_resonator_hud = true;
            } else if is_wavefront_reflection
                && ui.button(RichText::new("🌊 Wavefront HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Wavefront Reflection Raytracing HUD").clicked()
            {
                state.requested_open_wavefront_reflection_hud = true;
            } else if is_diffractive_propagation
                && ui.button(RichText::new("📐 Diffract HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 180, 0)))).on_hover_text("Open Diffractive Wave Propagation HUD").clicked()
            {
                state.requested_open_diffractive_propagation_hud = true;
            } else if is_membrane_resonator
                && ui.button(RichText::new("🥁 Drum HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 170, 0)))).on_hover_text("Open Elastic Drumhead Membrane Resonator HUD").clicked()
            {
                state.requested_open_membrane_resonator_hud = true;
            } else if is_membrane_plate
                && ui.button(RichText::new("🍽 Plate HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Coupled 2D Membrane & Plate Resonator HUD").clicked()
            {
                state.requested_open_membrane_plate_hud = true;
            } else if is_idiophone
                && ui.button(RichText::new("🎵 Idiophone HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 190, 40)))).on_hover_text("Open Struck Idiophone Modal Resonator HUD").clicked()
            {
                state.requested_open_idiophone_spectrum_hud = true;
            } else if is_sonar_hydrophone
                && ui.button(RichText::new("🌊 Sonar HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 210, 255)))).on_hover_text("Open Underwater Sonar & Hydrophone Cavitation HUD").clicked()
            {
                state.requested_open_sonar_hydrophone_hud = true;
            } else if is_hoa5_binaural
                && ui.button(RichText::new("🌐 HOA5 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(157, 78, 221)))).on_hover_text("Open 5th-Order Ambisonics HOA5 Binaural HUD").clicked()
            {
                state.requested_open_hoa5_binaural_hud = true;
            } else if is_mpegh_3d
                && ui.button(RichText::new("🎧 MPEG-H HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open MPEG-H 3D Immersive Spatializer HUD").clicked()
            {
                state.requested_open_mpegh_3d_hud = true;
            } else if is_atmos_916
                && ui.button(RichText::new("🎬 Atmos HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Dolby Atmos 9.1.6 3D Room Raytracer HUD").clicked()
            {
                state.requested_open_atmos_916_hud = true;
            } else if is_auro3d
                && ui.button(RichText::new("🏔 Auro-3D HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 171, 0)))).on_hover_text("Open Auro-3D 13.1 Tri-Level Spatializer HUD").clicked()
            {
                state.requested_open_auro3d_hud = true;
            } else if is_nhk222
                && ui.button(RichText::new("🛰 NHK 22.2 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open NHK 22.2 Super Hi-Vision Hemispherical Spatializer HUD").clicked()
            {
                state.requested_open_nhk222_hud = true;
            } else if is_wfs_array
                && ui.button(RichText::new("🌊 WFS HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Wave Field Synthesis (WFS) Holographic Linear Array HUD").clicked()
            {
                state.requested_open_wfs_array_hud = true;
            } else if is_binaural_panner
                && ui.button(RichText::new("🎧 Binaural HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Spatial Binaural HRTF 3D Orbit Spatializer HUD").clicked()
            {
                state.requested_open_binaural_panner_hud = true;
            } else if is_binaural_brir
                && ui.button(RichText::new("🏛 BRIR HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Multi-Source Binaural BRIR Room Impulse Response HUD").clicked()
            {
                state.requested_open_binaural_brir_hud = true;
            } else if is_continuous_doppler
                && ui.button(RichText::new("🚀 Doppler HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open Continuous 3D Kinematic Spatializer & Doppler Shift Engine HUD").clicked()
            {
                state.requested_open_continuous_doppler_hud = true;
            } else if is_spatial_room
                && ui.button(RichText::new("🏛️ Room HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open 3D Shoebox Room Acoustics & 6-Wall Early Reflection / Diffuse FDN Reverb HUD").clicked()
            {
                state.requested_open_spatial_room_hud = true;
            } else if is_rotary_doppler
                && ui.button(RichText::new("🌪️ Rotary HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Stereo Rotary Speaker Doppler & Acoustic Cabinet HUD").clicked()
            {
                state.requested_open_rotary_doppler_hud = true;
            } else if is_raytraced_reverb
                && ui.button(RichText::new("⚡ Raytrace HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open Acoustic Early Reflections Raytracer HUD").clicked()
            {
                state.requested_open_raytraced_reverb_hud = true;
            } else if is_atmos_surround
                && ui.button(RichText::new("🌌 Atmos Bed HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open 7.1.4 Dolby Atmos 3D Immersive Bed & Object Radar HUD").clicked()
            {
                state.requested_open_atmos_surround_hud = true;
            } else if is_atmos_proximity
                && ui.button(RichText::new("📡 Atmos Prox HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 180, 0)))).on_hover_text("Open 7.1.4 Dolby Atmos Spherical Proximity & Distance HUD").clicked()
            {
                state.requested_open_atmos_proximity_hud = true;
            } else if is_mpegh_trajectory
                && ui.button(RichText::new("💫 Traj HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Broadcast Mastering Immersive MPEG-H 3D Dynamic Object Trajectory HUD").clicked()
            {
                state.requested_open_mpegh_trajectory_hud = true;
            } else if is_nhk222_immersion
                && ui.button(RichText::new("🌐 22.2 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Broadcast Mastering Immersive 22.2 Multichannel Audio (NHK 22.2) 3-Layer Spherical Immersion HUD").clicked()
            {
                state.requested_open_nhk222_immersion_hud = true;
            } else if is_hoa4_spatializer
                && ui.button(RichText::new("🌐 HOA4 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Broadcast Mastering Higher-Order Ambisonics 4th-Order 25-ch HUD").clicked()
            {
                state.requested_open_hoa4_spatializer_hud = true;
            } else if is_mpegh_spatializer
                && ui.button(RichText::new("📡 MPEG-H HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Broadcast Mastering MPEG-H 3D Spatial Audio & Personalized HRTF Profile HUD").clicked()
            {
                state.requested_open_mpegh_spatializer_hud = true;
            } else if is_spatial_trajectory
                && ui.button(RichText::new("🚀 Traj HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open 3D Spatial Trajectory Polar Canvas & Granular Grain Cloud Density HUD").clicked()
            {
                state.requested_open_spatial_trajectory_hud = true;
            } else if is_ambisonic_radar
                && ui.button(RichText::new("📡 Ambisonic HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open 3D Ambisonic Trajectory Radar & Multi-Channel Surround Sound Panner HUD").clicked()
            {
                state.requested_open_ambisonic_radar_hud = true;
            } else if is_hoa_spatializer
                && ui.button(RichText::new("🌐 HOA 7.1.4").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Dolby Atmos HOA 7.1.4 3D Spatializer & Binaural Head-Tracking HUD").clicked()
            {
                state.requested_open_hoa_spatializer_hud = true;
            } else if is_neural_timbre_morph
                && ui.button(RichText::new("🧬 Timbre HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(180, 90, 255)))).on_hover_text("Open Neural Timbre Morphing Diffusion Vocoder & Resynthesizer HUD").clicked()
            {
                state.requested_open_neural_timbre_morph_hud = true;
            } else if is_neural_radiance
                && ui.button(RichText::new("🌐 Radiance HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(157, 78, 221)))).on_hover_text("Open Neural Acoustic HRTF/BRIR Continuous Radiance Field HUD").clicked()
            {
                state.requested_open_neural_radiance_hud = true;
            } else if is_neural_vocal_stylizer
                && ui.button(RichText::new("🎤 Stylizer HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 93, 143)))).on_hover_text("Open Neural Polyphonic Vocal Stylizer & Microtonal Ornament Resynthesizer HUD").clicked()
            {
                state.requested_open_neural_vocal_stylizer_hud = true;
            } else if is_neural_speech_to_singing
                && ui.button(RichText::new("🎙 Speech2Sing HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Neural Speech-to-Singing Synthesis HUD").clicked()
            {
                state.requested_open_neural_speech_to_singing_hud = true;
            } else if is_neural_choir_formant
                && ui.button(RichText::new("👥 Choir HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open Neural Choir Formant Morpher HUD").clicked()
            {
                state.requested_open_neural_choir_formant_hud = true;
            } else if is_neural_vocoder_morph
                && ui.button(RichText::new("🎙 Vocoder HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Multi-Stage Neural Vocoder Formant Morpher HUD").clicked()
            {
                state.requested_open_neural_vocoder_morph_hud = true;
            } else if is_neural_wavetable
                && ui.button(RichText::new("🌊 Wavetable HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(180, 90, 255)))).on_hover_text("Open Neural Wavetable Morphing Synthesizer HUD").clicked()
            {
                state.requested_open_neural_wavetable_hud = true;
            } else if is_neural_phoneme
                && ui.button(RichText::new("🗣 Phoneme HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(180, 90, 255)))).on_hover_text("Open Neural Audio Latent Style Transfer & Phoneme Morphing Vocoder HUD").clicked()
            {
                state.requested_open_neural_phoneme_hud = true;
            } else if is_neural_dereverb
                && ui.button(RichText::new("🏛 Dereverb HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 245, 212)))).on_hover_text("Open Neural Acoustic Blind Dereverberation & Deconvolution HUD").clicked()
            {
                state.requested_open_neural_dereverb_hud = true;
            } else if is_neural_super_res
                && ui.button(RichText::new("✨ Super-Res HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open Neural Audio Super-Resolution & Bandwidth Extension HUD").clicked()
            {
                state.requested_open_neural_super_resolution_hud = true;
            } else if is_nam_amp
                && ui.button(RichText::new("🎸 NAM Amp HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open Neural Amp Modeler (NAM) WaveNet Guitar & Bass Amplifier HUD").clicked()
            {
                state.requested_open_nam_amp_hud = true;
            } else if is_neural_inpaint
                && ui.button(RichText::new("🩹 Inpaint HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Neural Diffusion Audio Inpainter & Generative Spectral Repair HUD").clicked()
            {
                state.requested_open_neural_inpaint_hud = true;
            } else if is_neural_timbre
                && ui.button(RichText::new("🧬 Timbre HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(244, 63, 94)))).on_hover_text("Open Neural Timbre Transfer Morphing Resynthesizer HUD").clicked()
            {
                state.requested_open_neural_timbre_hud = true;
            } else if is_bitcrusher
                && ui.button(RichText::new("🎛 Bitcrush HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 43)))).on_hover_text("Open Tactile Bitcrusher & Quantization Morphology HUD").clicked()
            {
                state.requested_open_bitcrusher_morph_hud = true;
            } else if is_bbd_chorus
                && ui.button(RichText::new("📻 BBD Chorus HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Multi-Voice Analog Bucket-Brigade (BBD) Chorus Matrix HUD").clicked()
            {
                state.requested_open_bbd_chorus_hud = true;
            } else if is_tube
                && ui.button(RichText::new("⚡ Tube HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open Physical Vacuum Tube Triode Bias & Harmonic Distortion HUD").clicked()
            {
                state.requested_open_tube_bias_hud = true;
            } else if is_tape
                && ui.button(RichText::new("📼 Tape HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 179, 0)))).on_hover_text("Open Analog Reel-to-Reel Tape Saturation & Magnetic Hysteresis HUD").clicked()
            {
                state.requested_open_tape_saturation_hud = true;
            } else if is_ladder
                && ui.button(RichText::new("🎛 Ladder HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Analog Ladder 24dB/oct Filter & Self-Oscillation HUD").clicked()
            {
                state.requested_open_ladder_filter_hud = true;
            } else if is_granular_freeze
                && ui.button(RichText::new("❄ Freeze HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Granular Spectral Cloud Freeze & Trajectory HUD").clicked()
            {
                state.requested_open_granular_freeze_hud = true;
            } else if is_auto_wah
                && ui.button(RichText::new("🎛 Auto-Wah HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(6, 214, 160)))).on_hover_text("Open Dynamic Resonant Auto-Wah Filter HUD").clicked()
            {
                state.requested_open_auto_wah_hud = true;
            } else if is_formant
                && ui.button(RichText::new("🗣 Formant HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open 5-Vowel Phonetic Formant Filter Resonator HUD").clicked()
            {
                state.requested_open_formant_filter_hud = true;
            } else if is_limiter
                && ui.button(RichText::new("🛡️ Limiter HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Mastering True-Peak 8x Oversampled Limiter HUD").clicked()
            {
                state.requested_open_oversampled_limiter_hud = true;
            } else if is_vari_mu
                && ui.button(RichText::new("📻 Vari-Mu HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 170, 50)))).on_hover_text("Open Mastering Dual-Mono Variable-Mu Tube Optical Compressor HUD").clicked()
            {
                state.requested_open_vari_mu_master_hud = true;
            } else if is_through_zero_flanger
                && ui.button(RichText::new("🌀 Flanger HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Analog Tape Flanger & Through-Zero HUD").clicked()
            {
                state.requested_open_through_zero_flanger_hud = true;
            } else if is_multitap_delay
                && ui.button(RichText::new("🎛 Multitap HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open Multi-Tap Delay Matrix & Spatial Bounce HUD").clicked()
            {
                state.requested_open_multitap_delay_hud = true;
            } else if is_frequency_shifter
                && ui.button(RichText::new("🎛 FreqShift HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Frequency Shifter & SSB Modulator HUD").clicked()
            {
                state.requested_open_frequency_shifter_hud = true;
            } else if is_optical_compressor
                && ui.button(RichText::new("💡 OptoComp HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open Vintage Optical & VCA Compressor HUD").clicked()
            {
                state.requested_open_optical_compressor_hud = true;
            } else if is_harmonic_exciter
                && ui.button(RichText::new("✨ Exciter HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Dynamic Harmonic Exciter & Brilliance HUD").clicked()
            {
                state.requested_open_harmonic_exciter_hud = true;
            } else if is_stereo_widener
                && ui.button(RichText::new("↔ Widener HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Psychoacoustic Stereo Widener & Vector Scope HUD").clicked()
            {
                state.requested_open_stereo_widener_hud = true;
            } else if is_subharmonic_synth
                && ui.button(RichText::new("🔊 Sub HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(180, 90, 255)))).on_hover_text("Open Psychoacoustic Subharmonic Synth HUD").clicked()
            {
                state.requested_open_subharmonic_synth_hud = true;
            } else if is_tape_flutter
                && ui.button(RichText::new("📼 Tape HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 43)))).on_hover_text("Open Analog Tape Wow/Flutter & Hysteresis HUD").clicked()
            {
                state.requested_open_tape_flutter_hud = true;
            } else if is_transient_designer
                && ui.button(RichText::new("💥 Transient HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Tactile Transient Designer & Harmonic Punch HUD").clicked()
            {
                state.requested_open_transient_designer_hud = true;
            } else if is_upward_compressor
                && ui.button(RichText::new("⬆ Upward HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Mastering Multiband Upward Compressor (OTT) HUD").clicked()
            {
                state.requested_open_upward_compressor_hud = true;
            } else if is_resonance_suppressor
                && ui.button(RichText::new("🎯 Resonance HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Multi-Band Dynamic Resonance Suppressor & Notch HUD").clicked()
            {
                state.requested_open_resonance_suppressor_hud = true;
            } else if is_fm_matrix
                && ui.button(RichText::new("🎛 FM Matrix HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open 6-Operator FM Matrix Synthesizer HUD").clicked()
            {
                state.requested_open_fm_matrix_hud = true;
            } else if is_spectral_deesser
                && ui.button(RichText::new("🎙 De-Esser HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Dynamic Spectral De-Esser HUD").clicked()
            {
                state.requested_open_spectral_deesser_hud = true;
            } else if is_spectral_matching_eq
                && ui.button(RichText::new("📊 Match EQ HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open 64-Band Dynamic Linear-Phase Spectral Matching EQ HUD").clicked()
            {
                state.requested_open_spectral_matching_eq_hud = true;
            } else if is_multiband_saturator
                && ui.button(RichText::new("🔥 Saturator HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 43)))).on_hover_text("Open Dynamic Multiband Saturator HUD").clicked()
            {
                state.requested_open_multiband_saturator_hud = true;
            } else if is_multiband_imager
                && ui.button(RichText::new("🌐 Imager HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Multiband Stereo Imager HUD").clicked()
            {
                state.requested_open_multiband_imager_hud = true;
            } else if is_multiband_clipper
                && ui.button(RichText::new("✂ Clipper HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Mastering Linear-Phase Multiband Clipper HUD").clicked()
            {
                state.requested_open_multiband_clipper_hud = true;
            } else if is_multiband_expander
                && ui.button(RichText::new("📈 Expander HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open 4-Band Dynamic Expander HUD").clicked()
            {
                state.requested_open_multiband_expander_hud = true;
            } else if is_multiband_decompressor
                && ui.button(RichText::new("📈 De-Compressor HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Mastering Linear-Phase Multiband Upward De-Compressor HUD").clicked()
            {
                state.requested_open_multiband_decompressor_hud = true;
            } else if is_dynamic_stereo_width
                && ui.button(RichText::new("🌐 Stereo Width HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open Mastering Dynamic Stereo Width & Bass Mono HUD").clicked()
            {
                state.requested_open_dynamic_stereo_width_hud = true;
            } else if is_dynamic_crest_shaper
                && ui.button(RichText::new("💥 Crest HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(217, 70, 239)))).on_hover_text("Open Mastering Dynamic Crest Shaper & Punch Leveler HUD").clicked()
            {
                state.requested_open_dynamic_crest_shaper_hud = true;
            } else if is_linear_phase_crossover
                && ui.button(RichText::new("🎚 Crossover HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Mastering Dynamic Linear-Phase Crossover HUD").clicked()
            {
                state.requested_open_linear_phase_crossover_hud = true;
            } else if is_parallel_transient_saturator
                && ui.button(RichText::new("🔥 Saturator HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 43)))).on_hover_text("Open Mastering Multi-Bus Parallel Dynamic Transient/Body Saturator HUD").clicked()
            {
                state.requested_open_parallel_transient_saturator_hud = true;
            } else if is_midside_focuser
                && ui.button(RichText::new("🎯 Focuser HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Mastering Linear-Phase Stereo Mid/Side Dynamic Punch & Multiband Mono-Bass Focuser HUD").clicked()
            {
                state.requested_open_midside_focuser_hud = true;
            } else if is_transient_clipper
                && ui.button(RichText::new("💥 Clipper HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 107)))).on_hover_text("Open Mastering Multi-Band Dynamic Transient Clipper HUD").clicked()
            {
                state.requested_open_transient_clipper_hud = true;
            } else if is_tape_flux_master
                && ui.button(RichText::new("📼 Tape Flux HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(235, 94, 40)))).on_hover_text("Open Mastering Multi-Stage Magnetic Tape Flux Saturation HUD").clicked()
            {
                state.requested_open_tape_flux_master_hud = true;
            } else if is_transient_declicker
                && ui.button(RichText::new("🧹 De-Clicker HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Linear-Phase Dynamic Transient De-Clicker & Vinyl Restoration HUD").clicked()
            {
                state.requested_open_transient_declicker_hud = true;
            } else if is_transient_gate
                && ui.button(RichText::new("⚡ Gate HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Dynamic Transient Sidechain Expander/Gate & Hysteresis HUD").clicked()
            {
                state.requested_open_transient_gate_hud = true;
            } else if is_dialog_gating
                && ui.button(RichText::new("🎙 Dialog Gate HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Broadcast Mastering ITU-R BS.1770-4 Dialog Gating HUD").clicked()
            {
                state.requested_open_dialog_gating_hud = true;
            } else if is_transient_reconstructor
                && ui.button(RichText::new("💥 Reconstruct HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 180, 0)))).on_hover_text("Open Multiband Linear-Phase Transient Reconstructor & Crest Expander HUD").clicked()
            {
                state.requested_open_transient_reconstructor_hud = true;
            } else if is_transient_unwrapper
                && ui.button(RichText::new("🌐 Unwrap HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Psychoacoustic Stereo Transient Unwrapper & Spatial Depth HUD").clicked()
            {
                state.requested_open_transient_unwrapper_hud = true;
            } else if is_spectral_unmasker
                && ui.button(RichText::new("🌊 Unmask HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 255, 180)))).on_hover_text("Open Master Bus Multi-Point Spectral Dynamics Unmasker HUD").clicked()
            {
                state.requested_open_spectral_unmasker_hud = true;
            } else if is_spectral_debleed
                && ui.button(RichText::new("🧹 De-Bleed HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Psychoacoustic Multi-Band Spectral Transient De-Bleed HUD").clicked()
            {
                state.requested_open_spectral_debleed_hud = true;
            } else if is_spectral_reshaper
                && ui.button(RichText::new("🎛 Reshaper HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 107, 43)))).on_hover_text("Open Multi-Band Transient Spectral Reshaper & Formant Envelope HUD").clicked()
            {
                state.requested_open_spectral_reshaper_hud = true;
            } else if is_cassotto
                && ui.button(RichText::new("🪗 Cassotto HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open Physical Modeling Wooden Cassotto Tone Chamber HUD").clicked()
            {
                state.requested_open_cassotto_chamber_hud = true;
            } else if is_zero_gravity
                && ui.button(RichText::new("🌊 Fluid HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255)))).on_hover_text("Open Zero-Gravity Navier-Stokes Acoustic Fluid Dynamics HUD").clicked()
            {
                state.requested_open_zero_gravity_fluid_hud = true;
            } else if is_horn_reflection
                && ui.button(RichText::new("🎺 Horn HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(255, 215, 0)))).on_hover_text("Open Acoustic Waveguide Brass Horn Flare Reflection & Webster Horn Impedance HUD").clicked()
            {
                state.requested_open_horn_reflection_hud = true;
            } else if is_glottal_pulse
                && ui.button(RichText::new("🗣 Glottal HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(52, 211, 153)))).on_hover_text("Open Acoustic Glottal Pulse Flow & Vocal Fold Vibration Phonation HUD").clicked()
            {
                state.requested_open_glottal_pulse_hud = true;
            } else if is_hammer_strike
                && ui.button(RichText::new("🎹 Hammer HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(251, 191, 36)))).on_hover_text("Open Physical Modeling Felt Hammer & Sympathetic Resonance Matrix HUD").clicked()
            {
                state.requested_open_hammer_strike_hud = true;
            } else if is_console_emulation
                && ui.button(RichText::new("🎚 Console HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(249, 115, 22)))).on_hover_text("Open Analog Mixing Console Desk Emulation & Transformer Character HUD").clicked()
            {
                state.requested_open_console_emulation_hud = true;
            } else if is_biwa_sawari
                && ui.button(RichText::new("🪕 Biwa HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open Japanese Satsuma Biwa Silk String & Sawari Buzzing Bridge HUD").clicked()
            {
                state.requested_open_biwa_sawari_hud = true;
            } else if is_schottky_wavefolder
                && ui.button(RichText::new("⚡ Wavefold HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(239, 68, 68)))).on_hover_text("Open Discrete Schottky Diode Multi-Stage Wavefolder & Overdrive HUD").clicked()
            {
                state.requested_open_schottky_wavefolder_hud = true;
            } else if is_windchest_reservoir
                && ui.button(RichText::new("💨 Windchest HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(6, 182, 212)))).on_hover_text("Open Pipe Organ Windchest Aerodynamics & Dynamic Reservoir HUD").clicked()
            {
                state.requested_open_windchest_reservoir_hud = true;
            } else if is_tape_stop_glitch
                && ui.button(RichText::new("🎛 Tape Stop HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open Vinyl Turntable Inertial Motor Brake Tape Stop & Stutter HUD").clicked()
            {
                state.requested_open_tape_stop_glitch_hud = true;
            } else if is_quantum_bloch_sphere
                && ui.button(RichText::new("⚛ Bloch HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(168, 85, 247)))).on_hover_text("Open Quantum Bloch Sphere & State Tomography HUD").clicked()
            {
                state.requested_open_quantum_bloch_sphere_hud = true;
            } else if is_chaotic_attractor
                && ui.button(RichText::new("🦋 Chaos HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(234, 179, 8)))).on_hover_text("Open Chaotic Fractal Attractor & Dynamic Systems Modulation HUD").clicked()
            {
                state.requested_open_chaotic_attractor_hud = true;
            } else if is_spectrogram_art
                && ui.button(RichText::new("🎨 Spectro HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(45, 212, 191)))).on_hover_text("Open Visual Spectrogram Art & Sonification Engine HUD").clicked()
            {
                state.requested_open_spectrogram_art_hud = true;
            } else if is_bci_eeg_decoder
                && ui.button(RichText::new("🧠 BCI HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(34, 197, 94)))).on_hover_text("Open 10-20 BCI EEG Brainwave Decoder & Neuro-Feedback HUD").clicked()
            {
                state.requested_open_bci_eeg_decoder_hud = true;
            } else if is_ring_mod
                && ui.button(RichText::new("🔔 RingMod HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(251, 146, 60)))).on_hover_text("Open Analog Diode-Ring Modulator & Quadrature Frequency Doubler HUD").clicked()
            {
                state.requested_open_ring_mod_hud = true;
            } else if is_dither_quantizer
                && ui.button(RichText::new("🎚 Dither HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open Psychoacoustic Shaped Noise Dither & Bit-Depth Truncation Radar HUD").clicked()
            {
                state.requested_open_dither_quantizer_hud = true;
            } else if is_air_reed
                && ui.button(RichText::new("🎋 AirReed HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(52, 211, 153)))).on_hover_text("Open Air-Jet Reed & Utaguchi Flue Vortex Aerodynamics HUD").clicked()
            {
                state.requested_open_air_reed_hud = true;
            } else if is_stem_separator
                && ui.button(RichText::new("🧬 Stems HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(192, 132, 252)))).on_hover_text("Open Neural ONNX 4-Stem Spectral Separator & Multi-Track Router HUD").clicked()
            {
                state.requested_open_stem_separator_hud = true;
            } else if is_chromatic_tuner
                && ui.button(RichText::new("🎯 Tuner HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open Chromatic Autocorrelation Pitch Tuner & Strobe Phase Calibration HUD").clicked()
            {
                state.requested_open_chromatic_tuner_hud = true;
            } else if is_drum_machine
                && ui.button(RichText::new("🥁 DrumKit HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(249, 115, 22)))).on_hover_text("Open GM Multi-Pad Drum Machine & Per-Pad ADSR/VCA Synthesis HUD").clicked()
            {
                state.requested_open_drum_machine_hud = true;
            } else if is_live_session_recorder
                && ui.button(RichText::new("⏺ Recorder HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(244, 63, 94)))).on_hover_text("Open Real-Time Master Bus Live Session Recorder & Disk Capture HUD").clicked()
            {
                state.requested_open_live_session_recorder_hud = true;
            } else if is_plugin_host
                && ui.button(RichText::new("🔌 PluginHost HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open VST3 / CLAP / WebAssembly Plugin Host & Parameter Automapper HUD").clicked()
            {
                state.requested_open_plugin_host_hud = true;
            } else if is_ai_autonomous_mastering
                && ui.button(RichText::new("👑 AI Master HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open AI Autonomous Mastering, Drum Replacer & Room Acoustic Matcher HUD").clicked()
            {
                state.requested_open_ai_autonomous_mastering_hud = true;
            } else if is_hardware_control_surface
                && ui.button(RichText::new("🎛 CV/Sync HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open Hardware Control Surface, 1V/Oct CV/Gate & DIN Sync24 Bridge HUD").clicked()
            {
                state.requested_open_hardware_control_surface_hud = true;
            } else if is_parametric_eq
                && ui.button(RichText::new("🎚 EQ8 HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(52, 211, 153)))).on_hover_text("Open 8-Band Parametric Equalizer & Biquad Magnitude Response HUD").clicked()
            {
                state.requested_open_parametric_eq_hud = true;
            } else if is_sfz_sampler
                && ui.button(RichText::new("🎹 SFZ HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(192, 132, 252)))).on_hover_text("Open Multi-Sample SFZ Keyzone & Velocity Layer Mapper HUD").clicked()
            {
                state.requested_open_sfz_sampler_hud = true;
            } else if is_aether_synth
                && ui.button(RichText::new("Aether HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open Aether Subtractive & Glitch Composite Synthesizer HUD").clicked()
            {
                state.requested_open_aether_synth_hud = true;
            } else if is_polyphase_oversampler
                && ui.button(RichText::new("📈 FIR HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open Polyphase 12-Tap Half-Band FIR Anti-Aliasing Oversampler HUD").clicked()
            {
                state.requested_open_polyphase_oversampler_hud = true;
            } else if is_simd_poly_wavetable
                && ui.button(RichText::new("🌊 PolyWT HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248)))).on_hover_text("Open 16-Voice SIMD 4-Wide Polyphonic Hermite Wavetable Oscillator HUD").clicked()
            {
                state.requested_open_simd_poly_wavetable_hud = true;
            } else if is_multiband_compressor
                && ui.button(RichText::new("🎚 MBComp HUD").font(FontId::proportional(10.0)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(245, 158, 11)))).on_hover_text("Open 3-Band SVF Multiband Compressor HUD").clicked()
            {
                state.requested_open_multiband_compressor_hud = true;
            }
            let _ = ui.small_button("×");
        });
    });
}
