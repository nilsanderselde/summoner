pub(super) struct DrawerFlags {
    pub(super) is_crystal: bool,
    pub(super) is_armonica: bool,
    pub(super) is_hurdy: bool,
    pub(super) is_trompette: bool,
    pub(super) is_hoa: bool,
    pub(super) is_neural: bool,
    pub(super) is_bowed: bool,
    pub(super) is_shakuhachi: bool,
    pub(super) is_sitar: bool,
    pub(super) is_turkish_ney: bool,
    pub(super) is_steelpan: bool,
    pub(super) is_mbira: bool,
    pub(super) is_koto: bool,
    pub(super) is_gamelan: bool,
    pub(super) is_dulcimer: bool,
    pub(super) is_clavinet: bool,
    pub(super) is_electric_piano: bool,
    pub(super) is_tonewheel_organ: bool,
    pub(super) is_piano: bool,
    pub(super) is_pipe_organ: bool,
    pub(super) is_waveguide_brass: bool,
    pub(super) is_vocal_tract: bool,
    pub(super) is_rotary_speaker: bool,
    pub(super) is_free_reed: bool,
    pub(super) is_granular: bool,
    pub(super) is_spring_lattice: bool,
    pub(super) is_waveguide_mesh: bool,
    pub(super) is_plucked_string: bool,
    pub(super) is_bellows: bool,
    pub(super) is_jawari_bridge: bool,
    pub(super) is_soundboard: bool,
    pub(super) is_sympathetic: bool,
    pub(super) is_woodwind_jet: bool,
    pub(super) is_tonehole_matrix: bool,
    pub(super) is_plate_dispersion: bool,
    pub(super) is_membrane_resonator: bool,
    pub(super) is_membrane_plate: bool,
    pub(super) is_membrane_cavity: bool,
    pub(super) is_embouchure_angle: bool,
    pub(super) is_friction_orbit: bool,
    pub(super) is_rank_voicing: bool,
    pub(super) is_tine_resonator: bool,
    pub(super) is_spring_reverb: bool,
    pub(super) is_comb_resonator: bool,
    pub(super) is_wavefront_reflection: bool,
    pub(super) is_diffractive_propagation: bool,
    pub(super) is_idiophone: bool,
    pub(super) is_sonar_hydrophone: bool,
    pub(super) is_hoa5_binaural: bool,
    pub(super) is_mpegh_3d: bool,
    pub(super) is_atmos_916: bool,
    pub(super) is_auro3d: bool,
    pub(super) is_nhk222: bool,
    pub(super) is_wfs_array: bool,
    pub(super) is_binaural_panner: bool,
    pub(super) is_binaural_brir: bool,
    pub(super) is_continuous_doppler: bool,
    pub(super) is_spatial_room: bool,
    pub(super) is_rotary_doppler: bool,
    pub(super) is_raytraced_reverb: bool,
    pub(super) is_atmos_surround: bool,
    pub(super) is_atmos_proximity: bool,
    pub(super) is_mpegh_trajectory: bool,
    pub(super) is_nhk222_immersion: bool,
    pub(super) is_hoa4_spatializer: bool,
    pub(super) is_mpegh_spatializer: bool,
    pub(super) is_spatial_trajectory: bool,
    pub(super) is_ambisonic_radar: bool,
    pub(super) is_hoa_spatializer: bool,
    pub(super) is_neural_timbre_morph: bool,
    pub(super) is_neural_radiance: bool,
    pub(super) is_neural_vocal_stylizer: bool,
    pub(super) is_neural_speech_to_singing: bool,
    pub(super) is_neural_choir_formant: bool,
    pub(super) is_neural_vocoder_morph: bool,
    pub(super) is_neural_wavetable: bool,
    pub(super) is_neural_phoneme: bool,
    pub(super) is_neural_dereverb: bool,
    pub(super) is_neural_super_res: bool,
    pub(super) is_nam_amp: bool,
    pub(super) is_neural_inpaint: bool,
    pub(super) is_neural_timbre: bool,
    pub(super) is_bitcrusher: bool,
    pub(super) is_bbd_chorus: bool,
    pub(super) is_tube: bool,
    pub(super) is_tape: bool,
    pub(super) is_ladder: bool,
    pub(super) is_granular_freeze: bool,
    pub(super) is_auto_wah: bool,
    pub(super) is_formant: bool,
    pub(super) is_limiter: bool,
    pub(super) is_vari_mu: bool,
    pub(super) is_through_zero_flanger: bool,
    pub(super) is_multitap_delay: bool,
    pub(super) is_frequency_shifter: bool,
    pub(super) is_optical_compressor: bool,
    pub(super) is_harmonic_exciter: bool,
    pub(super) is_dynamic_stereo_width: bool,
    pub(super) is_stereo_widener: bool,
    pub(super) is_subharmonic_synth: bool,
    pub(super) is_tape_flutter: bool,
    pub(super) is_transient_designer: bool,
    pub(super) is_upward_compressor: bool,
    pub(super) is_resonance_suppressor: bool,
    pub(super) is_fm_matrix: bool,
    pub(super) is_spectral_deesser: bool,
    pub(super) is_spectral_matching_eq: bool,
    pub(super) is_multiband_saturator: bool,
    pub(super) is_multiband_imager: bool,
    pub(super) is_multiband_clipper: bool,
    pub(super) is_multiband_expander: bool,
    pub(super) is_multiband_decompressor: bool,
    pub(super) is_dynamic_crest_shaper: bool,
    pub(super) is_linear_phase_crossover: bool,
    pub(super) is_parallel_transient_saturator: bool,
    pub(super) is_midside_focuser: bool,
    pub(super) is_transient_clipper: bool,
    pub(super) is_tape_flux_master: bool,
    pub(super) is_transient_declicker: bool,
    pub(super) is_transient_gate: bool,
    pub(super) is_dialog_gating: bool,
    pub(super) is_transient_reconstructor: bool,
    pub(super) is_transient_unwrapper: bool,
    pub(super) is_spectral_unmasker: bool,
    pub(super) is_spectral_debleed: bool,
    pub(super) is_spectral_reshaper: bool,
    pub(super) is_cassotto: bool,
    pub(super) is_zero_gravity: bool,
    pub(super) is_horn_reflection: bool,
    pub(super) is_glottal_pulse: bool,
    pub(super) is_hammer_strike: bool,
    pub(super) is_console_emulation: bool,
    pub(super) is_biwa_sawari: bool,
    pub(super) is_schottky_wavefolder: bool,
    pub(super) is_windchest_reservoir: bool,
    pub(super) is_tape_stop_glitch: bool,
    pub(super) is_quantum_bloch_sphere: bool,
    pub(super) is_chaotic_attractor: bool,
    pub(super) is_spectrogram_art: bool,
    pub(super) is_bci_eeg_decoder: bool,
    pub(super) is_ring_mod: bool,
    pub(super) is_dither_quantizer: bool,
    pub(super) is_air_reed: bool,
    pub(super) is_stem_separator: bool,
    pub(super) is_chromatic_tuner: bool,
    pub(super) is_drum_machine: bool,
    pub(super) is_live_session_recorder: bool,
    pub(super) is_plugin_host: bool,
    pub(super) is_ai_autonomous_mastering: bool,
    pub(super) is_hardware_control_surface: bool,
    pub(super) is_parametric_eq: bool,
    pub(super) is_sfz_sampler: bool,
    pub(super) is_aether_synth: bool,
    pub(super) is_polyphase_oversampler: bool,
    pub(super) is_simd_poly_wavetable: bool,
    pub(super) is_multiband_compressor: bool,
}

impl DrawerFlags {
    pub(super) fn from_kind(dev_kind: &str) -> Self {
        let is_crystal = dev_kind == "CrystalResonator"
            || dev_kind.contains("Crystal")
            || dev_kind.contains("Bowl");
        let is_armonica = dev_kind == "GlassArmonica"
            || dev_kind == "FranklinGlassArmonica"
            || dev_kind == "ArmonicaChassisResonator"
            || dev_kind.contains("Armonica");
        let is_hurdy = dev_kind == "FrenchHurdyGurdy"
            || dev_kind.contains("HurdyGurdy")
            || dev_kind.contains("Vielle");
        let is_trompette = dev_kind == "TrompetteChienBridge"
            || dev_kind == "TrompetteBridge"
            || dev_kind.contains("Trompette")
            || dev_kind.contains("Chien");
        let is_hoa = dev_kind == "AmbisonicRadarSpatializer"
            || dev_kind == "HoaSpatializer"
            || dev_kind == "Hoa5BinauralSpatializer"
            || dev_kind == "Hoa5RadarView"
            || dev_kind.contains("Ambisonic")
            || dev_kind.contains("Hoa");
        let is_neural = dev_kind.contains("Neural")
            || dev_kind.contains("Timbre")
            || dev_kind.contains("Latent")
            || dev_kind.contains("Resynthesizer")
            || dev_kind == "NeuralMorphOrbView"
            || dev_kind == "NeuralTimbreMorph"
            || dev_kind == "NeuralWavetable";
        let is_bowed = dev_kind.contains("Bowed")
            || dev_kind.contains("Violin")
            || dev_kind.contains("Cello")
            || dev_kind == "BowedStringNode"
            || dev_kind == "BowedString";
        let is_shakuhachi = dev_kind.contains("Shakuhachi")
            || dev_kind.contains("BambooFlute")
            || dev_kind == "ShakuhachiNode"
            || dev_kind == "Shakuhachi";
        let is_sitar = dev_kind.contains("Sitar")
            || dev_kind == "SitarNode"
            || dev_kind == "SitarModel"
            || dev_kind.contains("Jawari");
        let is_turkish_ney = dev_kind.contains("TurkishNey")
            || dev_kind.contains("Ney")
            || dev_kind == "TurkishNeyNode";
        let is_steelpan = dev_kind.contains("Steelpan")
            || dev_kind.contains("SteelDrum")
            || dev_kind == "SteelpanNode"
            || dev_kind == "SteelpanModel";
        let is_mbira = dev_kind.contains("Mbira")
            || dev_kind.contains("Kalimba")
            || dev_kind == "MbiraNode"
            || dev_kind == "KalimbaNode"
            || dev_kind == "MbiraKalimbaModel"
            || dev_kind == "MbiraModel";
        let is_koto = dev_kind.contains("Koto")
            || dev_kind.contains("Guzheng")
            || dev_kind == "KotoNode"
            || dev_kind == "KotoSynthesizer"
            || dev_kind == "KotoStringVoice"
            || dev_kind == "KotoSoundboard";
        let is_gamelan = dev_kind.contains("Gamelan")
            || dev_kind.contains("Gender")
            || dev_kind.contains("Jegogan")
            || dev_kind.contains("Metallophone")
            || dev_kind == "GamelanGender"
            || dev_kind == "AcousticBalineseGamelanJegoganBronzeBar";
        let is_dulcimer = dev_kind.contains("Dulcimer")
            || dev_kind.contains("Cimbalom")
            || dev_kind.contains("Santur")
            || dev_kind.contains("Yangqin")
            || dev_kind.contains("Psaltery")
            || dev_kind == "DulcimerCimbalomModel";
        let is_clavinet = dev_kind.contains("Clavinet")
            || dev_kind.contains("Clav")
            || dev_kind == "ClavinetNode"
            || dev_kind == "ClavinetD6";
        let is_electric_piano = dev_kind.contains("ElectricPiano")
            || dev_kind == "ElectricPianoModel"
            || dev_kind == "ElectricPianoProfile"
            || dev_kind.contains("Rhodes")
            || dev_kind.contains("Wurlitzer");
        let is_tonewheel_organ = dev_kind.contains("Tonewheel")
            || dev_kind == "TonewheelOrgan"
            || dev_kind == "TonewheelOrganModel"
            || dev_kind == "TonewheelOrganNode"
            || dev_kind == "TonewheelOrganProfile"
            || dev_kind.contains("Hammond")
            || dev_kind.contains("Drawbar");
        let is_piano = !is_electric_piano
            && (dev_kind.contains("Piano")
                || dev_kind.contains("GrandPiano")
                || dev_kind == "GrandPianoModel"
                || dev_kind == "ConcertGrandPianoNode");
        let is_pipe_organ = !is_tonewheel_organ
            && (dev_kind.contains("PipeOrgan")
                || dev_kind.contains("Organ")
                || dev_kind.contains("Windchest")
                || dev_kind == "PipeOrganModel");
        let is_waveguide_brass = dev_kind.contains("WaveguideBrass")
            || dev_kind.contains("BrassInstrument")
            || dev_kind.contains("AcousticBrass")
            || dev_kind == "WaveguideBrassModel"
            || dev_kind == "WaveguideBrassNode"
            || dev_kind == "BrassInstrumentProfile";
        let is_vocal_tract = dev_kind.contains("VocalTract")
            || dev_kind.contains("VocalTractModel")
            || dev_kind.contains("VowelSpace")
            || dev_kind.contains("VocalFormant")
            || dev_kind == "VocalTractNode"
            || dev_kind == "VocalTractProfile";
        let is_rotary_speaker = dev_kind.contains("Rotary")
            || dev_kind.contains("Leslie")
            || dev_kind.contains("DopplerSpeaker")
            || dev_kind == "RotarySpeakerNode"
            || dev_kind == "DualRotorLeslieDopplerSpeaker"
            || dev_kind == "RotaryCabinetModel";
        let is_free_reed = dev_kind.contains("FreeReed")
            || dev_kind.contains("Harmonium")
            || dev_kind.contains("Accordion")
            || dev_kind.contains("Bandoneon")
            || dev_kind.contains("Bayan")
            || dev_kind.contains("Cassotto")
            || dev_kind == "FreeReedNode"
            || dev_kind == "FreeReedVoice"
            || dev_kind == "FreeReedOscillator";
        let is_granular = dev_kind.contains("Granular")
            || dev_kind.contains("Grain")
            || dev_kind == "GranularSynthNode"
            || dev_kind == "GranularFreezeNode"
            || dev_kind == "GranularPitchShifter"
            || dev_kind == "GranularFreezeView"
            || dev_kind.contains("Freeze")
            || dev_kind.contains("CloudFreeze");
        let is_spring_lattice = dev_kind.contains("Spring")
            || dev_kind.contains("Lattice")
            || dev_kind == "SpringLatticeNode"
            || dev_kind == "SpringReverb"
            || dev_kind == "SpringTankModel"
            || dev_kind == "SpringMassLattice";
        let is_waveguide_mesh = dev_kind.contains("WaveguideMesh")
            || dev_kind.contains("MeshPlate")
            || dev_kind.contains("MeshMembrane")
            || dev_kind == "WaveguideMeshNode"
            || dev_kind == "WaveguideMesh2D"
            || dev_kind == "RectilinearWaveguideMesh"
            || dev_kind == "WaveguideMeshBoundary"
            || dev_kind == "WaveguideMesh";
        let is_plucked_string = dev_kind.contains("PluckedString")
            || dev_kind.contains("CommutedPlucked")
            || dev_kind == "PluckedStringNode"
            || dev_kind == "CommutedPluckedStringNode"
            || dev_kind == "CommutedPluckedString"
            || dev_kind == "PluckedStringWaveguide"
            || dev_kind == "KarplusStrong";
        let is_bellows = dev_kind.contains("Bellows")
            || dev_kind.contains("Cassotto")
            || dev_kind == "PneumaticBellows"
            || dev_kind == "CassottoChamber"
            || dev_kind == "AccordionBellows"
            || dev_kind == "BellowsDynamics";
        let is_jawari_bridge = dev_kind.contains("Jawari")
            || dev_kind.contains("Tarab")
            || dev_kind == "JawariBridge"
            || dev_kind == "TarabResonatorBank"
            || dev_kind == "TarabStringResonator"
            || dev_kind == "SitarGourdBody"
            || dev_kind == "SitarBridge";
        let is_soundboard = dev_kind.contains("Soundboard")
            || dev_kind.contains("SoundboardBridge")
            || dev_kind == "SoundboardBridgeModel"
            || dev_kind == "PianoSoundboard"
            || dev_kind == "SpruceSoundboard";
        let is_sympathetic = dev_kind.contains("Sympathetic")
            || dev_kind.contains("SympatheticCoupling")
            || dev_kind == "SympatheticCouplingModel"
            || dev_kind == "SympatheticStringMatrix"
            || dev_kind == "DroneStrings";
        let is_woodwind_jet = dev_kind.contains("WoodwindJet")
            || dev_kind.contains("FluteJet")
            || dev_kind.contains("AirJet")
            || dev_kind.contains("WoodwindModel")
            || dev_kind == "WoodwindJetView"
            || dev_kind == "AeroacousticFluteJetExciter"
            || dev_kind == "AcousticConcertFluteAirJetModel"
            || dev_kind == "WoodwindJetNode";
        let is_tonehole_matrix = dev_kind.contains("Tonehole")
            || dev_kind.contains("BoreModel")
            || dev_kind == "ToneholeMatrixView"
            || dev_kind == "ToneholeMatrix"
            || dev_kind == "ToneholeGrid"
            || dev_kind == "WoodwindToneholeGrid"
            || dev_kind == "ToneholeLattice";
        let is_plate_dispersion = dev_kind.contains("PlateTank")
            || dev_kind.contains("PlateReverb")
            || dev_kind.contains("PlateDispersion")
            || dev_kind == "PlateTankNode"
            || dev_kind == "PlateDispersionView"
            || dev_kind == "PlateReverbNode"
            || dev_kind.contains("EMT140");
        let is_membrane_resonator = dev_kind.contains("MembraneResonator")
            || dev_kind == "MembraneResonatorView"
            || dev_kind == "MembraneResonatorNode";
        let is_membrane_plate = dev_kind.contains("MembranePlate")
            || dev_kind == "MembranePlateView"
            || dev_kind == "MembranePlateModel";
        let is_membrane_cavity = (dev_kind.contains("PercussionMembrane")
            || dev_kind.contains("MembranePercussion")
            || dev_kind.contains("MembraneCavity")
            || dev_kind == "PercussionMembrane"
            || dev_kind == "MembraneCavityView"
            || dev_kind == "MembranePercussionModel")
            && !is_membrane_resonator
            && !is_membrane_plate;
        let is_embouchure_angle = dev_kind.contains("EmbouchureAngle")
            || dev_kind.contains("ShakuhachiEmbouchure")
            || dev_kind.contains("FluteEmbouchure")
            || dev_kind == "EmbouchureAngleView"
            || dev_kind == "EmbouchureAngle"
            || dev_kind.contains("MeriKari")
            || dev_kind.contains("Utaguchi");
        let is_friction_orbit = dev_kind.contains("FrictionOrbit")
            || dev_kind.contains("StickSlip")
            || dev_kind.contains("BowedFriction")
            || dev_kind == "FrictionOrbitView"
            || dev_kind == "FrictionOrbit"
            || dev_kind.contains("RosinHysteresis")
            || dev_kind.contains("HelmholtzOrbit");
        let is_rank_voicing = dev_kind.contains("RankVoicing")
            || dev_kind.contains("PipeOrganFlute")
            || dev_kind.contains("OrganRank")
            || dev_kind == "RankVoicingView"
            || dev_kind == "RankVoicing"
            || dev_kind.contains("FlueCutup")
            || dev_kind.contains("PneumaticPipeOrganFluteRank");
        let is_tine_resonator = dev_kind.contains("TineResonator")
            || dev_kind.contains("TinePickup")
            || dev_kind.contains("TineResonatorPickup")
            || dev_kind == "TineResonatorView"
            || dev_kind == "TineResonator"
            || dev_kind.contains("EpArticulation")
            || dev_kind.contains("ElectricPiano");
        let is_spring_reverb = dev_kind.contains("SpringReverb")
            || dev_kind.contains("SpringTank")
            || dev_kind.contains("AnalogSpring")
            || dev_kind.contains("SpringMass")
            || dev_kind == "SpringReverbView"
            || dev_kind == "AnalogSpringReverbTank"
            || dev_kind == "NonlinearSpringReverbTank";
        let is_comb_resonator = dev_kind.contains("CombResonator")
            || dev_kind.contains("CombFilter")
            || dev_kind.contains("ResonantComb")
            || dev_kind == "CombResonatorView"
            || dev_kind == "CombResonatorNode"
            || dev_kind == "ResonantPhasedCombArray";
        let is_wavefront_reflection = dev_kind.contains("WavefrontReflection")
            || dev_kind.contains("Wavefront")
            || dev_kind.contains("RaytracedEarlyReflection")
            || dev_kind == "WavefrontReflectionView"
            || dev_kind == "WavefrontReflectionNode";
        let is_diffractive_propagation = dev_kind.contains("DiffractivePropagation")
            || dev_kind.contains("Diffraction")
            || dev_kind == "DiffractivePropagationView"
            || dev_kind == "DiffractivePropagationNode";
        let is_idiophone = dev_kind.contains("Idiophone")
            || dev_kind.contains("Marimba")
            || dev_kind.contains("Xylophone")
            || dev_kind.contains("Vibraphone")
            || dev_kind == "IdiophoneSpectrum"
            || dev_kind == "StruckIdiophoneResonatorNode"
            || dev_kind == "IdiophoneResonator"
            || dev_kind == "ModalIdiophoneResonator"
            || dev_kind == "ModalIdiophoneChimeBank";
        let is_sonar_hydrophone = dev_kind.contains("Sonar")
            || dev_kind.contains("Hydrophone")
            || dev_kind == "SonarHydrophoneNode"
            || dev_kind == "SonarHydrophoneView";
        let is_hoa5_binaural = dev_kind.contains("Hoa5")
            || dev_kind.contains("Ambisonic5")
            || dev_kind.contains("HOA5")
            || dev_kind == "Hoa5BinauralView"
            || dev_kind == "Hoa5BinauralNode"
            || dev_kind == "Ambisonics5thOrderDecoder"
            || dev_kind.contains("HigherOrderAmbisonics")
            || dev_kind.contains("Hoa5thOrder");
        let is_mpegh_3d = dev_kind.contains("Mpegh")
            || dev_kind.contains("MPEG-H")
            || dev_kind.contains("MpegH")
            || dev_kind == "Mpegh3DSpatializerView"
            || dev_kind == "Mpegh3DSpatializerNode"
            || dev_kind == "Mpegh3DObjectSpatializer"
            || dev_kind.contains("MpeghSpatializer");
        let is_atmos_916 = dev_kind.contains("Atmos916")
            || dev_kind.contains("DolbyAtmos")
            || dev_kind == "Atmos916Spatializer"
            || dev_kind == "Atmos916SpatializerView"
            || dev_kind.contains("AtmosBed")
            || dev_kind.contains("AtmosSpatializer");
        let is_auro3d = dev_kind.contains("Auro3d")
            || dev_kind.contains("Auro-3D")
            || dev_kind.contains("Auro131")
            || dev_kind == "Auro3dSpatializer"
            || dev_kind == "Auro3dSpatializerView"
            || dev_kind.contains("AuroSpatializer");
        let is_nhk222 = dev_kind.contains("Nhk222")
            || dev_kind.contains("NHK222")
            || dev_kind == "Nhk222Spatializer"
            || dev_kind == "Nhk222SpatializerView"
            || dev_kind.contains("NhkSpatializer");
        let is_wfs_array = dev_kind.contains("WfsArray")
            || dev_kind.contains("WfsAcoustic")
            || dev_kind.contains("WfsPlanar")
            || dev_kind == "WfsArraySpatializerNode"
            || dev_kind == "WfsArraySpatializerView"
            || dev_kind.contains("WaveFieldSynthesis");
        let is_binaural_panner = dev_kind.contains("BinauralSpatialPanner")
            || dev_kind.contains("BinauralPanner")
            || dev_kind == "BinauralPannerView"
            || dev_kind == "BinauralSpatialPannerNode"
            || dev_kind.contains("BinauralHrtf")
            || dev_kind.contains("HrtfPanner");
        let is_binaural_brir = dev_kind.contains("BinauralBrir")
            || dev_kind.contains("PartitionedBinauralHrtfConvolver")
            || dev_kind == "BinauralBrirView"
            || dev_kind.contains("BrirSpatializer")
            || dev_kind.contains("RoomImpulseResponse")
            || dev_kind.contains("BinauralRoom");
        let is_continuous_doppler = dev_kind.contains("ContinuousSpatialPanner")
            || dev_kind.contains("DistanceDoppler")
            || dev_kind.contains("DopplerSpatializer")
            || dev_kind == "ContinuousSpatialPannerDoppler3D"
            || dev_kind == "ContinuousDopplerView"
            || dev_kind.contains("BinauralDoppler")
            || dev_kind.contains("AmbisonicBFormatDoppler");
        let is_spatial_room = dev_kind.contains("SpatialRoom")
            || dev_kind.contains("ImageSourceRoom")
            || dev_kind == "SpatialRoomNode"
            || dev_kind == "SpatialRoomView"
            || dev_kind.contains("RoomAcousticModel")
            || dev_kind.contains("ShoeboxRoom");
        let is_rotary_doppler = dev_kind.contains("RotaryDualHorn")
            || dev_kind.contains("RotaryDualDrum")
            || dev_kind.contains("RotarySpeakerAcousticDeflector")
            || dev_kind.contains("RotaryDoppler")
            || dev_kind.contains("RotaryCabinet")
            || dev_kind.contains("DualRotorLeslie")
            || dev_kind == "RotaryDopplerView";
        let is_raytraced_reverb = dev_kind.contains("VolumetricRaytracedRoomAcoustics")
            || dev_kind.contains("BinauralRaytracedEarlyReflection")
            || dev_kind.contains("RaytracedReverb")
            || dev_kind == "RaytracedReverbView"
            || dev_kind.contains("RaytracedEarlyReflection")
            || dev_kind.contains("RaytracedRoom");
        let is_atmos_surround = dev_kind.contains("AtmosSurround")
            || dev_kind.contains("SurroundStemSplitterBedObject")
            || dev_kind.contains("SurroundDownmixer")
            || dev_kind == "AtmosSurroundNode"
            || dev_kind == "AtmosSurroundView";
        let is_atmos_proximity = dev_kind.contains("AtmosProximity")
            || dev_kind == "AtmosProximityNode"
            || dev_kind == "AtmosProximityView";
        let is_mpegh_trajectory = dev_kind.contains("MpeghTrajectory")
            || dev_kind.contains("MpegHTrajectory")
            || dev_kind == "MpeghTrajectorySpatializer"
            || dev_kind == "MpeghTrajectoryView"
            || dev_kind == "MpeghTrajectoryNode";
        let is_nhk222_immersion = dev_kind.contains("Nhk222Immersion")
            || dev_kind.contains("NHK222Immersion")
            || dev_kind == "Nhk222ImmersionView"
            || dev_kind == "Nhk222ImmersionNode";
        let is_hoa4_spatializer = dev_kind.contains("Hoa4")
            || dev_kind.contains("HOA4")
            || dev_kind == "Hoa4SpatializerView"
            || dev_kind == "Hoa4Spatializer"
            || dev_kind.contains("Ambisonics4thOrder")
            || dev_kind.contains("Hoa4Sphere");
        let is_mpegh_spatializer = dev_kind.contains("MpeghSpatializer")
            || dev_kind.contains("MPEGHSpatializer")
            || dev_kind == "MpeghSpatializerView"
            || dev_kind == "MpeghSpatializerNode"
            || dev_kind.contains("MpeghHrtf")
            || dev_kind == "MpeghSpatialAudio";
        let is_spatial_trajectory = dev_kind.contains("SpatialTrajectory")
            || dev_kind == "SpatialTrajectoryView"
            || dev_kind.contains("TrajectorySpline")
            || dev_kind == "SpatialTrajectoryNode";
        let is_ambisonic_radar = dev_kind.contains("AmbisonicRadar")
            || dev_kind == "AmbisonicRadarView"
            || dev_kind.contains("AmbisonicPanner")
            || dev_kind == "AmbisonicRadarNode"
            || dev_kind.contains("SurroundPanner");
        let is_hoa_spatializer = dev_kind.contains("HoaSpatializer")
            || dev_kind == "HoaSpatializerView"
            || dev_kind == "HoaSpatializerNode"
            || dev_kind.contains("DolbyAtmos714");
        let is_neural_timbre_morph = dev_kind.contains("NeuralTimbreMorph")
            || dev_kind.contains("TimbreMorph")
            || dev_kind == "NeuralTimbreMorphView"
            || dev_kind == "NeuralTimbreMorphNode"
            || dev_kind == "NeuralTimbreMorphSynthesizer"
            || dev_kind.contains("DiffusionVocoder");
        let is_neural_radiance = dev_kind.contains("NeuralRadiance")
            || dev_kind.contains("NeRFAcoustic")
            || dev_kind == "NeuralRadianceView"
            || dev_kind == "NeuralRadianceNode"
            || dev_kind.contains("ContinuousRadiance");
        let is_neural_vocal_stylizer = dev_kind.contains("NeuralVocalStylizer")
            || dev_kind.contains("VocalStylizer")
            || dev_kind == "NeuralVocalStylizerView"
            || dev_kind == "NeuralVocalStylizerNode"
            || dev_kind.contains("VocalExpression")
            || dev_kind.contains("MelismaResynthesizer");
        let is_neural_speech_to_singing = dev_kind.contains("NeuralSpeechToSinging")
            || dev_kind.contains("SpeechToSinging")
            || dev_kind == "NeuralSpeechToSingingView"
            || dev_kind == "NeuralSpeechToSingingNode"
            || dev_kind.contains("SingingVoice")
            || dev_kind.contains("ProsodyIntonation");
        let is_neural_choir_formant = dev_kind.contains("NeuralChoirFormant")
            || dev_kind.contains("ChoirFormant")
            || dev_kind == "NeuralChoirFormantView"
            || dev_kind == "NeuralChoirFormantNode"
            || dev_kind.contains("ChoirEnsemble")
            || dev_kind.contains("VowelTrajectory");
        let is_neural_vocoder_morph = dev_kind.contains("NeuralVocoderMorph")
            || dev_kind.contains("VocoderMorph")
            || dev_kind == "NeuralVocoderMorphView"
            || dev_kind == "NeuralVocoderMorphNode";
        let is_neural_wavetable = dev_kind.contains("NeuralWavetable")
            || dev_kind.contains("DifferentialWavetable")
            || dev_kind == "NeuralWavetableView"
            || dev_kind == "NeuralDifferentialWavetableLatentOscillator"
            || dev_kind.contains("LatentWavetable")
            || dev_kind == "NeuralDifferentiableLatentWavetableSynthesizer";
        let is_neural_phoneme = dev_kind.contains("NeuralPhoneme")
            || dev_kind.contains("PhonemeMorph")
            || dev_kind == "NeuralPhonemeView"
            || dev_kind == "NeuralPhonemeNode"
            || dev_kind.contains("Phoneme");
        let is_neural_dereverb = dev_kind.contains("NeuralDereverb")
            || dev_kind.contains("Dereverb")
            || dev_kind == "NeuralDereverbView"
            || dev_kind == "NeuralDereverbNode"
            || dev_kind.contains("Deconvolution");
        let is_neural_super_res = dev_kind.contains("NeuralSuperResolution")
            || dev_kind.contains("SuperResolution")
            || dev_kind == "NeuralSuperResolutionView"
            || dev_kind == "NeuralSuperResolutionNode"
            || dev_kind.contains("SuperRes");
        let is_nam_amp = dev_kind.contains("NamAmp")
            || dev_kind.contains("NamModel")
            || dev_kind == "NamAmpView"
            || dev_kind == "NamAmpNode"
            || dev_kind.contains("NeuralAmp")
            || dev_kind.contains("WaveNet");
        let is_neural_inpaint = dev_kind.contains("NeuralInpaint")
            || dev_kind.contains("Inpaint")
            || dev_kind == "NeuralInpaintView"
            || dev_kind == "NeuralInpaintNode"
            || dev_kind.contains("SpectralRepair");
        let is_neural_timbre = dev_kind.contains("NeuralTimbre")
            || dev_kind.contains("TimbreTransfer")
            || dev_kind == "NeuralTimbreView"
            || dev_kind == "NeuralTimbreNode"
            || dev_kind.contains("LatentFlow");
        let is_bitcrusher = dev_kind.contains("Bitcrusher")
            || dev_kind.contains("BitCrush")
            || dev_kind == "BitcrusherMorphView"
            || dev_kind == "BitcrusherNode"
            || dev_kind.contains("SampleRateReduction");
        let is_bbd_chorus = dev_kind.contains("BbdChorus")
            || dev_kind.contains("Chorus")
            || dev_kind == "BbdChorusView"
            || dev_kind == "EffectChorus"
            || dev_kind.contains("BucketBrigade")
            || dev_kind.contains("LissajousChorus");
        let is_tube = dev_kind.contains("Tube")
            || dev_kind.contains("Vacuum")
            || dev_kind.contains("Triode")
            || dev_kind == "TubeBiasView"
            || dev_kind == "TubeSaturation"
            || dev_kind.contains("TubeAmp");
        let is_tape = dev_kind.contains("Tape")
            || dev_kind.contains("Hysteresis")
            || dev_kind == "TapeSaturationView"
            || dev_kind == "TapeSaturation"
            || dev_kind.contains("TapeWarmth")
            || dev_kind.contains("ReelToReel");
        let is_ladder = dev_kind.contains("Ladder")
            || dev_kind.contains("Moog")
            || dev_kind.contains("Tb303")
            || dev_kind == "LadderFilterView"
            || dev_kind == "LadderFilter"
            || dev_kind.contains("FilterLadder");
        let is_granular_freeze = dev_kind.contains("Freeze")
            || dev_kind == "GranularFreezeView"
            || dev_kind == "GranularFreeze"
            || dev_kind.contains("CloudFreeze")
            || dev_kind == "GranularFreezeNode";
        let is_auto_wah = dev_kind.contains("AutoWah")
            || dev_kind.contains("Wah")
            || dev_kind == "AutoWahView"
            || dev_kind == "AutoWahNode"
            || dev_kind.contains("WahFilter");
        let is_formant = dev_kind.contains("Formant")
            || dev_kind.contains("Vowel")
            || dev_kind == "FormantFilterView"
            || dev_kind == "FormantFilterNode"
            || dev_kind.contains("FormantFilter");
        let is_limiter = dev_kind.contains("Limiter")
            || dev_kind.contains("TruePeak")
            || dev_kind == "OversampledLimiterNode"
            || dev_kind == "TruePeakOversampledLimiter"
            || dev_kind.contains("PeakLimiter");
        let is_vari_mu = dev_kind.contains("VariMu")
            || dev_kind.contains("VariableMu")
            || dev_kind == "VariMuMasterNode"
            || dev_kind == "VariMuMasterLimiter"
            || dev_kind == "MasterStereoVariMuLimiter"
            || dev_kind.contains("ValveLimiter");
        let is_through_zero_flanger = dev_kind.contains("ThroughZero")
            || dev_kind.contains("Flanger")
            || dev_kind == "ThroughZeroFlangerNode"
            || dev_kind == "EffectFlanger"
            || dev_kind.contains("TapeFlanger");
        let is_multitap_delay = dev_kind.contains("Multitap")
            || dev_kind.contains("MultiTap")
            || dev_kind == "MultitapDelayNode"
            || dev_kind.contains("TapDelay")
            || dev_kind == "MultiTapModulatedDiffuser";
        let is_frequency_shifter = dev_kind.contains("FrequencyShift")
            || dev_kind.contains("FreqShift")
            || dev_kind == "FrequencyShifterNode"
            || dev_kind == "FrequencyShifter"
            || dev_kind == "FrequencyShifterRingModulator";
        let is_optical_compressor = dev_kind.contains("OpticalCompressor")
            || dev_kind.contains("OptoComp")
            || dev_kind == "OpticalCompressorNode"
            || dev_kind.contains("VactrolCompressor")
            || dev_kind == "OpticalTubeCompressorLimiter"
            || dev_kind == "OptoelectronicVactrolOptocoupler"
            || dev_kind == "OpticalVactrolPeakMasterCompressor";
        let is_harmonic_exciter = dev_kind.contains("HarmonicExciter")
            || dev_kind.contains("Exciter")
            || dev_kind == "HarmonicExciterNode"
            || dev_kind == "AuralExciter"
            || dev_kind.contains("TapeExciter");
        let is_dynamic_stereo_width = dev_kind.contains("DynamicStereoWidth")
            || dev_kind.contains("MasteringDynamicStereoWidthImager")
            || dev_kind.contains("EllipticalBassMono")
            || dev_kind == "DynamicStereoWidthNode"
            || dev_kind.contains("SidePhaseUnmasker");
        let is_stereo_widener = !is_dynamic_stereo_width
            && (dev_kind.contains("StereoWidener")
                || dev_kind.contains("StereoWidth")
                || dev_kind == "StereoWidenerNode"
                || dev_kind.contains("HaasWidener")
                || dev_kind.contains("TransientSplayStereoWidener"));
        let is_subharmonic_synth = dev_kind.contains("Subharmonic")
            || dev_kind.contains("SubBass")
            || dev_kind == "SubharmonicSynthNode"
            || dev_kind == "SubharmonicGenerator"
            || dev_kind.contains("SubSynth");
        let is_tape_flutter = dev_kind.contains("TapeFlutter")
            || dev_kind.contains("TapeWow")
            || dev_kind == "TapeFlutterNode"
            || dev_kind == "TapeWowFlutter"
            || dev_kind.contains("ReelFlutter");
        let is_transient_designer = dev_kind.contains("TransientDesigner")
            || dev_kind.contains("TransientShaper")
            || dev_kind == "TransientDesignerNode"
            || dev_kind == "TransientShaperNode"
            || dev_kind.contains("TransientPunch");
        let is_upward_compressor = dev_kind.contains("UpwardCompressor")
            || dev_kind.contains("MultibandUpward")
            || dev_kind.contains("OttCompressor")
            || dev_kind == "UpwardCompressorNode"
            || dev_kind.contains("MultibandOtt");
        let is_resonance_suppressor = dev_kind.contains("ResonanceSuppressor")
            || dev_kind.contains("ResonanceNotch")
            || dev_kind == "ResonanceSuppressorNode";
        let is_fm_matrix = dev_kind.contains("FmMatrix")
            || dev_kind.contains("FmSynthesizer")
            || dev_kind.contains("Dx7")
            || dev_kind == "FmMatrixNode"
            || dev_kind == "FmMatrixSynthesizer";
        let is_spectral_deesser = dev_kind.contains("SpectralDeEsser")
            || dev_kind.contains("DeEsser")
            || dev_kind.contains("Deesser")
            || dev_kind == "SpectralDeEsserNode"
            || dev_kind == "DynamicSpectralDeEsser"
            || dev_kind == "LinearPhaseDeEsser";
        let is_spectral_matching_eq = dev_kind.contains("SpectralMatchingEq")
            || dev_kind.contains("MatchingEq")
            || dev_kind == "SpectralMatchingEqNode"
            || dev_kind.contains("SpectrumMatching");
        let is_multiband_saturator = dev_kind.contains("MultibandSaturator")
            || dev_kind.contains("MultibandSaturation")
            || dev_kind == "MultibandSaturatorNode";
        let is_multiband_imager = dev_kind.contains("MultibandImager")
            || dev_kind.contains("MultibandStereoImager")
            || dev_kind.contains("StereoImager")
            || dev_kind == "MultibandImagerNode";
        let is_multiband_clipper = dev_kind.contains("MultibandClipper")
            || dev_kind.contains("MasteringClipper")
            || dev_kind == "MultibandClipperNode"
            || dev_kind == "TriBandMasteringClipper";
        let is_multiband_expander = dev_kind.contains("MultibandExpander")
            || dev_kind.contains("MasteringMidSideMultibandExpander")
            || dev_kind == "MultibandExpanderNode"
            || dev_kind.contains("MidSideMultibandExpander");
        let is_multiband_decompressor = dev_kind.contains("MultibandDecompressor")
            || dev_kind.contains("DynamicDecompressor")
            || dev_kind == "MultibandDecompressorNode"
            || dev_kind.contains("UpwardDecompressor")
            || dev_kind.contains("MasteringDecompressor");
        let is_dynamic_crest_shaper = dev_kind.contains("DynamicCrestShaper")
            || dev_kind.contains("CrestShaper")
            || dev_kind == "DynamicCrestShaperNode"
            || dev_kind.contains("PunchLeveler")
            || dev_kind.contains("MasteringCrestShaper");
        let is_linear_phase_crossover = dev_kind.contains("LinearPhaseCrossover")
            || dev_kind.contains("LinPhaseCrossover")
            || dev_kind == "LinearPhaseCrossoverNode"
            || dev_kind.contains("MultibandCrossover")
            || dev_kind.contains("LinearPhaseLimiter");
        let is_parallel_transient_saturator = dev_kind.contains("ParallelTransientSaturator")
            || dev_kind.contains("TransientSaturator")
            || dev_kind == "ParallelTransientSaturatorNode"
            || dev_kind.contains("ParallelSaturator");
        let is_midside_focuser = dev_kind.contains("MidSideFocuser")
            || dev_kind.contains("SideFocuser")
            || dev_kind == "MidSideFocuserNode"
            || dev_kind.contains("MonoBassFocuser")
            || dev_kind.contains("MidPunchFocuser");
        let is_transient_clipper = dev_kind.contains("TransientClipper")
            || dev_kind.contains("ClipperNode")
            || dev_kind == "TransientClipperNode"
            || dev_kind.contains("DynamicClipper")
            || dev_kind.contains("MasterClipper");
        let is_tape_flux_master = dev_kind.contains("TapeFlux")
            || dev_kind.contains("TapeFluxMaster")
            || dev_kind == "TapeFluxMasterNode"
            || dev_kind.contains("MasteringTape")
            || dev_kind.contains("MagneticTape");
        let is_transient_declicker = dev_kind.contains("Declick")
            || dev_kind.contains("DeClick")
            || dev_kind.contains("VinylRestoration")
            || dev_kind.contains("TransientDeclicker")
            || dev_kind == "TransientDeclickerNode"
            || dev_kind.contains("ClickRepair")
            || dev_kind.contains("AudioRestoration");
        let is_transient_gate = dev_kind.contains("TransientGate")
            || dev_kind.contains("SidechainGate")
            || dev_kind.contains("NoiseGate")
            || dev_kind == "TransientGateNode"
            || dev_kind.contains("HysteresisGate")
            || dev_kind.contains("DynamicGate")
            || dev_kind.contains("TransientExpanderGate");
        let is_dialog_gating = dev_kind.contains("DialogGating")
            || dev_kind.contains("DialogGate")
            || dev_kind.contains("LoudnessGating")
            || dev_kind == "DialogGatingNode"
            || dev_kind.contains("SpeechNormalization")
            || dev_kind.contains("BS1770")
            || dev_kind.contains("ItuLoudness");
        let is_transient_reconstructor = dev_kind.contains("TransientReconstructor")
            || dev_kind.contains("TransientReconstruct")
            || dev_kind == "TransientReconstructorNode"
            || dev_kind.contains("CrestFactor")
            || dev_kind.contains("AttackReconstructor")
            || dev_kind.contains("MultibandTransient");
        let is_transient_unwrapper = dev_kind.contains("TransientUnwrapper")
            || dev_kind.contains("Unwrapper")
            || dev_kind == "TransientUnwrapperNode"
            || dev_kind.contains("DynamicUnwrapper")
            || dev_kind.contains("DeCompression");
        let is_spectral_unmasker = dev_kind.contains("SpectralUnmasker")
            || dev_kind.contains("Unmasker")
            || dev_kind == "SpectralUnmaskerNode"
            || dev_kind.contains("IntelligentSpectral")
            || dev_kind.contains("SidechainUnmask");
        let is_spectral_debleed = dev_kind.contains("SpectralDebleed")
            || dev_kind.contains("Debleed")
            || dev_kind == "SpectralDebleedNode"
            || dev_kind.contains("AcousticBleed")
            || dev_kind.contains("LeakageSeparator");
        let is_spectral_reshaper = dev_kind.contains("SpectralReshaper")
            || dev_kind.contains("Reshaper")
            || dev_kind == "SpectralReshaperNode"
            || dev_kind.contains("SpectralEnvelope")
            || dev_kind.contains("FormantReshaper");
        let is_cassotto = dev_kind.contains("Cassotto")
            || dev_kind.contains("ToneChamber")
            || dev_kind.contains("Soundbox")
            || dev_kind == "CassottoChamber"
            || dev_kind == "CassottoToneChamberResonator";
        let is_zero_gravity = dev_kind.contains("ZeroGravity")
            || dev_kind.contains("NavierStokes")
            || dev_kind.contains("FluidAcoustic")
            || dev_kind.contains("MolecularVibration")
            || dev_kind == "NavierStokesFluidNode"
            || dev_kind == "ZeroGravityFluidAcousticModel";
        let is_horn_reflection = dev_kind.contains("HornReflection")
            || dev_kind.contains("HornFlare")
            || dev_kind.contains("WebsterHorn")
            || dev_kind.contains("BrassBell")
            || dev_kind == "HornReflectionNode"
            || dev_kind == "AcousticHornReflection";
        let is_glottal_pulse = dev_kind.contains("GlottalPulse")
            || dev_kind.contains("GlottalFlow")
            || dev_kind == "GlottalPulseNode"
            || dev_kind.contains("RosenbergGlottal")
            || dev_kind == "GlottalFlowModel";
        let is_hammer_strike = dev_kind.contains("HammerStrike")
            || dev_kind.contains("FeltHammer")
            || dev_kind.contains("Plectrum")
            || dev_kind.contains("HammerExciter")
            || dev_kind == "HammerStrikeModel"
            || dev_kind == "NonlinearHammerStrike";
        let is_console_emulation = dev_kind.contains("ConsoleEmulation")
            || dev_kind.contains("ConsoleDesk")
            || dev_kind.contains("NeveConsole")
            || dev_kind.contains("SslDesk")
            || dev_kind == "ConsoleEmulationNode"
            || dev_kind == "ConsoleDeskModel";
        let is_biwa_sawari = dev_kind.contains("Biwa")
            || dev_kind.contains("Sawari")
            || dev_kind == "AcousticJapaneseBiwaSilkStringPlectrum"
            || dev_kind == "BiwaSawariBridge";
        let is_schottky_wavefolder = dev_kind.contains("Schottky")
            || dev_kind.contains("Wavefolder")
            || dev_kind == "DiscreteSchottkyDiodeWavefolderOverdrive"
            || dev_kind == "SchottkyWavefolder";
        let is_windchest_reservoir = dev_kind.contains("Windchest")
            || dev_kind.contains("Bellows")
            || dev_kind.contains("OrganReservoir")
            || dev_kind == "WindchestModel"
            || dev_kind == "WindchestAerodynamicsNode";
        let is_tape_stop_glitch = dev_kind.contains("TapeStop")
            || dev_kind.contains("Glitch")
            || dev_kind.contains("TurntableBrake")
            || dev_kind.contains("Stutter")
            || dev_kind == "TapeStopEffect"
            || dev_kind == "GlitchStutterNode";
        let is_quantum_bloch_sphere = dev_kind.contains("Quantum")
            || dev_kind.contains("Bloch")
            || dev_kind.contains("Qubit")
            || dev_kind == "QuantumStateVectorOscillator"
            || dev_kind == "QuantumTomographyData";
        let is_chaotic_attractor = dev_kind.contains("Chaotic")
            || dev_kind.contains("Attractor")
            || dev_kind.contains("Lorenz")
            || dev_kind.contains("Rossler")
            || dev_kind == "ChaoticFractalAttractorModulator";
        let is_spectrogram_art = dev_kind.contains("SpectrogramArt")
            || dev_kind.contains("Spectrogram")
            || dev_kind.contains("ImageSound")
            || dev_kind == "SpectrogramArtNode"
            || dev_kind == "SpectrogramArtEngine"
            || dev_kind == "SpectrogramArtMorphNode"
            || dev_kind == "SpectrogramArtConfig";
        let is_bci_eeg_decoder = dev_kind.contains("Bci")
            || dev_kind.contains("EEG")
            || dev_kind.contains("Eeg")
            || dev_kind.contains("Brainwave")
            || dev_kind == "BciEegDecoderNode"
            || dev_kind == "EegBands"
            || dev_kind == "MentalImageryClassifier";
        let is_ring_mod = dev_kind.contains("RingMod")
            || dev_kind.contains("RingModulator")
            || dev_kind.contains("RingModulation")
            || dev_kind == "RingModulatorNode"
            || dev_kind == "DiodeRingModulator";
        let is_dither_quantizer = dev_kind.contains("Dither")
            || dev_kind.contains("Quantizer")
            || dev_kind.contains("BitDepth")
            || dev_kind == "DitherNode"
            || dev_kind == "PsychoacousticDither";
        let is_air_reed = dev_kind.contains("AirReed")
            || dev_kind.contains("Utaguchi")
            || dev_kind.contains("MuraiIki")
            || dev_kind == "AirReedNode"
            || dev_kind == "AirReedConfig";
        let is_stem_separator = dev_kind.contains("StemSeparator")
            || dev_kind.contains("StemRouter")
            || dev_kind.contains("OnnxStem")
            || dev_kind == "StemSeparatorNode"
            || dev_kind == "MultiTrackAudioRouter";
        let is_chromatic_tuner = dev_kind.contains("ChromaticTuner")
            || dev_kind.contains("StrobeTuner")
            || dev_kind == "TunerNode"
            || dev_kind == "ChromaticTunerNode";
        let is_drum_machine = dev_kind.contains("DrumMachine")
            || dev_kind.contains("DrumPad")
            || dev_kind == "DrumMachineDevice"
            || dev_kind == "DrumKitNode";
        let is_live_session_recorder = dev_kind.contains("LiveSessionRecorder")
            || dev_kind.contains("SessionRecorder")
            || dev_kind == "LiveRecorderNode"
            || dev_kind == "LiveSessionRecorderNode";
        let is_plugin_host = dev_kind.contains("PluginHost")
            || dev_kind.contains("PluginAudioNode")
            || dev_kind.contains("ClapHost")
            || dev_kind.contains("Vst3Host")
            || dev_kind.contains("WasmDsp")
            || dev_kind == "PluginHostNode";
        let is_ai_autonomous_mastering = dev_kind.contains("AiAutonomousMastering")
            || dev_kind.contains("AutonomousMastering")
            || dev_kind.contains("DrumReplacer")
            || dev_kind.contains("RoomAcousticMatcher")
            || dev_kind == "AiAutonomousMasteringEngine";
        let is_hardware_control_surface = dev_kind.contains("HardwareControl")
            || dev_kind.contains("CvGate")
            || dev_kind.contains("DinSync")
            || dev_kind.contains("PushController")
            || dev_kind.contains("McuController")
            || dev_kind.contains("NksIntegration");
        let is_parametric_eq = dev_kind.contains("ParametricEq")
            || dev_kind.contains("FilterBiquad")
            || dev_kind == "ParametricEqNode"
            || dev_kind == "Eq8Band";
        let is_sfz_sampler = dev_kind.contains("MultiSampler")
            || dev_kind.contains("SfzSampler")
            || dev_kind == "SamplerNode"
            || dev_kind == "MultiSamplerNode";
        let is_aether_synth = dev_kind.contains("AetherSynth")
            || dev_kind.contains("GlitchAether")
            || dev_kind.contains("CyberpunkSub")
            || dev_kind.contains("AtmosphericPad")
            || dev_kind.contains("GlitchPercussion");
        let is_polyphase_oversampler = dev_kind.contains("Oversampler")
            || dev_kind.contains("PolyphaseFir")
            || dev_kind.contains("HalfBandFir")
            || dev_kind == "OversamplerNode";
        let is_simd_poly_wavetable = dev_kind.contains("SimdPolyWavetable")
            || dev_kind.contains("PolyWavetable")
            || dev_kind.contains("OscWavetable")
            || dev_kind == "SimdPolyWavetableOscillator"
            || dev_kind == "WavetableOsc";
        let is_multiband_compressor = dev_kind.contains("MultibandComp")
            || dev_kind.contains("MultibandCompressor")
            || dev_kind == "MultibandCompressorNode";
        Self {
            is_crystal,
            is_armonica,
            is_hurdy,
            is_trompette,
            is_hoa,
            is_neural,
            is_bowed,
            is_shakuhachi,
            is_sitar,
            is_turkish_ney,
            is_steelpan,
            is_mbira,
            is_koto,
            is_gamelan,
            is_dulcimer,
            is_clavinet,
            is_electric_piano,
            is_tonewheel_organ,
            is_piano,
            is_pipe_organ,
            is_waveguide_brass,
            is_vocal_tract,
            is_rotary_speaker,
            is_free_reed,
            is_granular,
            is_spring_lattice,
            is_waveguide_mesh,
            is_plucked_string,
            is_bellows,
            is_jawari_bridge,
            is_soundboard,
            is_sympathetic,
            is_woodwind_jet,
            is_tonehole_matrix,
            is_plate_dispersion,
            is_membrane_resonator,
            is_membrane_plate,
            is_membrane_cavity,
            is_embouchure_angle,
            is_friction_orbit,
            is_rank_voicing,
            is_tine_resonator,
            is_spring_reverb,
            is_comb_resonator,
            is_wavefront_reflection,
            is_diffractive_propagation,
            is_idiophone,
            is_sonar_hydrophone,
            is_hoa5_binaural,
            is_mpegh_3d,
            is_atmos_916,
            is_auro3d,
            is_nhk222,
            is_wfs_array,
            is_binaural_panner,
            is_binaural_brir,
            is_continuous_doppler,
            is_spatial_room,
            is_rotary_doppler,
            is_raytraced_reverb,
            is_atmos_surround,
            is_atmos_proximity,
            is_mpegh_trajectory,
            is_nhk222_immersion,
            is_hoa4_spatializer,
            is_mpegh_spatializer,
            is_spatial_trajectory,
            is_ambisonic_radar,
            is_hoa_spatializer,
            is_neural_timbre_morph,
            is_neural_radiance,
            is_neural_vocal_stylizer,
            is_neural_speech_to_singing,
            is_neural_choir_formant,
            is_neural_vocoder_morph,
            is_neural_wavetable,
            is_neural_phoneme,
            is_neural_dereverb,
            is_neural_super_res,
            is_nam_amp,
            is_neural_inpaint,
            is_neural_timbre,
            is_bitcrusher,
            is_bbd_chorus,
            is_tube,
            is_tape,
            is_ladder,
            is_granular_freeze,
            is_auto_wah,
            is_formant,
            is_limiter,
            is_vari_mu,
            is_through_zero_flanger,
            is_multitap_delay,
            is_frequency_shifter,
            is_optical_compressor,
            is_harmonic_exciter,
            is_dynamic_stereo_width,
            is_stereo_widener,
            is_subharmonic_synth,
            is_tape_flutter,
            is_transient_designer,
            is_upward_compressor,
            is_resonance_suppressor,
            is_fm_matrix,
            is_spectral_deesser,
            is_spectral_matching_eq,
            is_multiband_saturator,
            is_multiband_imager,
            is_multiband_clipper,
            is_multiband_expander,
            is_multiband_decompressor,
            is_dynamic_crest_shaper,
            is_linear_phase_crossover,
            is_parallel_transient_saturator,
            is_midside_focuser,
            is_transient_clipper,
            is_tape_flux_master,
            is_transient_declicker,
            is_transient_gate,
            is_dialog_gating,
            is_transient_reconstructor,
            is_transient_unwrapper,
            is_spectral_unmasker,
            is_spectral_debleed,
            is_spectral_reshaper,
            is_cassotto,
            is_zero_gravity,
            is_horn_reflection,
            is_glottal_pulse,
            is_hammer_strike,
            is_console_emulation,
            is_biwa_sawari,
            is_schottky_wavefolder,
            is_windchest_reservoir,
            is_tape_stop_glitch,
            is_quantum_bloch_sphere,
            is_chaotic_attractor,
            is_spectrogram_art,
            is_bci_eeg_decoder,
            is_ring_mod,
            is_dither_quantizer,
            is_air_reed,
            is_stem_separator,
            is_chromatic_tuner,
            is_drum_machine,
            is_live_session_recorder,
            is_plugin_host,
            is_ai_autonomous_mastering,
            is_hardware_control_surface,
            is_parametric_eq,
            is_sfz_sampler,
            is_aether_synth,
            is_polyphase_oversampler,
            is_simd_poly_wavetable,
            is_multiband_compressor,
        }
    }
}
