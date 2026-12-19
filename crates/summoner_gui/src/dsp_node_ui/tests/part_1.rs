// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use super::super::*;


#[test]
fn test_dsp_node_registry_inventory_completeness() {
    let registry = DspNodeRegistry::new();
    let inventory = DspNodeRegistry::inventory();
    let mut missing = Vec::new();
    for (name, _, _) in &inventory {
        if registry.get(name).is_none() {
            missing.push(*name);
        }
    }
    if !missing.is_empty() {
        panic!("Missing {} descriptors: {:?}", missing.len(), missing);
    }
    assert!(registry.list_all().len() >= 670, "Registry should contain >= 670 descriptors, found {}", registry.list_all().len());
    assert!(inventory.len() >= 670, "Inventory should contain >= 670 entries, found {}", inventory.len());

    // Verify newly registered unmapped nodes exist
    assert!(registry.get("TruePeakLimiter").is_some());
    assert!(registry.get("NamAmpNode").is_some());
    assert!(registry.get("RnnoiseNode").is_some());
    assert!(registry.get("GranularCloudNode").is_some());
    assert!(registry.get("FreeReedNode").is_some());
    assert!(registry.get("Koto").is_some());
    assert!(registry.get("SpatialRoomNode").is_some());
    assert!(registry.get("ContinuousSpatialPannerDoppler3D").is_some());
    assert!(registry.get("SpectrogramArtNode").is_some());
    assert!(registry.get("AudiogramLoudnessModel").is_some());
    assert!(registry.get("PluginAudioNode").is_some());
    assert!(registry.get("AudioChannelRoutingMatrix").is_some());
    assert!(registry.get("GrandPianoFeltHammer").is_some());
    assert!(registry.get("SpruceSoundboardMode").is_some());
    assert!(registry.get("ToneholeJunction").is_some());
    assert!(registry.get("AmbisonicsDecoder3D").is_some());
    assert!(registry.get("AmbisonicsEncoder3D").is_some());
    assert!(registry.get("AutoWah").is_some());
    assert!(registry.get("ClavinetVoice").is_some());
    assert!(registry.get("GlitchShuffle").is_some());
    assert!(registry.get("MalletStrikeGenerator").is_some());
    assert!(registry.get("OversampledClipper").is_some());
    assert!(registry.get("PartitionedBinauralHrtfConvolver").is_some());
    assert!(registry.get("TruePeakDetector").is_some());
    assert!(registry.get("TarabStringResonator").is_some());
    assert!(registry.get("SitarGourdBody").is_some());
    assert!(registry.get("NeuralIrSynthesizer").is_some());
    assert!(registry.get("NeuralMidiTranscriber").is_some());
    assert!(registry.get("DrumTranscriptor").is_some());
    assert!(registry.get("AiChordGenerator").is_some());
    assert!(registry.get("AiMixAssistant").is_some());
    assert!(registry.get("GrandPianoStringDuplexCoupler").is_some());
    assert!(registry.get("BellowsDynamicsCoupler").is_some());
    assert!(registry.get("FormantVowelMatrix").is_some());
    assert!(registry.get("PreampToneControl").is_some());
    assert!(registry.get("ClavinetAnvilModel").is_some());
    assert!(registry.get("YarnDamper").is_some());
    assert!(registry.get("BesselMembraneMode").is_some());
    assert!(registry.get("KotoStringVoice").is_some());
    assert!(registry.get("HurdyGurdyStringVoice").is_some());
    assert!(registry.get("GlassArmonicaBowl").is_some());
    assert!(registry.get("EurorackCvGateInterface").is_some());
    assert!(registry.get("PushControllerDriver").is_some());
    assert!(registry.get("LaunchpadProDriver").is_some());
    assert!(registry.get("NksIntegrationDriver").is_some());
    assert!(registry.get("McuControllerDriver").is_some());
    assert!(registry.get("MidiClockCalibrator").is_some());
    assert!(registry.get("CvGateGenerator").is_some());
    assert!(registry.get("DinSyncGenerator").is_some());
    assert!(registry.get("BleMidiController").is_some());
    assert!(registry.get("FreeReedOscillator").is_some());
    assert!(registry.get("PipeOrganStops").is_some());
    assert!(registry.get("CassottoChamber").is_some());
    assert!(registry.get("BodyResonatorMode").is_some());
    assert!(registry.get("SitarStringWaveguide").is_some());
    assert!(registry.get("GrandPianoVoice").is_some());
    assert!(registry.get("OledDisplayDriver").is_some());
    assert!(registry.get("GpioDriver").is_some());
    assert!(registry.get("BatteryMonitor").is_some());
    assert!(registry.get("BrainstemPitchTracker").is_some());
    assert!(registry.get("NeuroFeedbackOscillator").is_some());
    assert!(registry.get("AcousticHologramFilter").is_some());
    assert!(registry.get("HapticTransducerNode").is_some());
    assert!(registry.get("SubHarmonicQuantumTunnelingFilter").is_some());
    assert!(registry.get("HyperbolicReverbNode").is_some());
    assert!(registry.get("QuantumEntanglementRouter").is_some());
    assert!(registry.get("NeuralQuantumAnnealer").is_some());
    assert!(registry.get("QuantumTeleportationBufferBus").is_some());
    assert!(registry.get("QuantumErrorCorrectionCodec").is_some());
    assert!(registry.get("HyperDimensionalHrtfLoader").is_some());
    assert!(registry.get("MhdPlasmaWaveModulatorNode").is_some());
    assert!(registry.get("AcousticCloakingSpatializerNode").is_some());
    assert!(registry.get("CrystalModalFilter").is_some());
    assert!(registry.get("HurdyGurdyDispersionFilter").is_some());
    assert!(registry.get("SpectrogramArtEngine").is_some());
    assert!(registry.get("SpectrogramArtMorpher").is_some());
    assert!(registry.get("AudioReverse").is_some());
    assert!(registry.get("GlitchGate").is_some());
    assert!(registry.get("PeakHeadroomAnalyzer").is_some());
    assert!(registry.get("EbuR128LoudnessMeter").is_some());
    assert!(registry.get("StemMetadataParser").is_some());
    assert!(registry.get("DrumReplacementTrigger").is_some());
    assert!(registry.get("SurroundStemSplitterBedObject").is_some());
    assert!(registry.get("HardwareControlEditorState").is_some());
    assert!(registry.get("HeadTrackerReceiver").is_some());
    assert!(registry.get("ProceduralSpatialIrGenerator").is_some());
    assert!(registry.get("IsolatedPluginScanner").is_some());
    assert!(registry.get("MidiFilterEngine").is_some());
    assert!(registry.get("PolymetricSequencer").is_some());
    assert!(registry.get("LinkwitzRiley4WaySplitter").is_some());
    assert!(registry.get("AdaptiveBufferScaler").is_some());
    assert!(registry.get("NativeAudioDriverTuner").is_some());
    assert!(registry.get("HardwareWatchdogService").is_some());
    assert!(registry.get("ThermalThrottlingListener").is_some());
    assert!(registry.get("BypassRelayTrigger").is_some());
    assert!(registry.get("RotaryEncoderDebouncer").is_some());
    assert!(registry.get("MultiTenantRenderQueue").is_some());
    assert!(registry.get("LockFreeTuningRemapper").is_some());
    assert!(registry.get("SidechainMatrix").is_some());
    assert!(registry.get("BellowsGestureEngine").is_some());
    assert!(registry.get("BowingGestureEngine").is_some());
    assert!(registry.get("ClavinetGestureEngine").is_some());
    assert!(registry.get("EpGestureEngine").is_some());
    assert!(registry.get("GlassGestureEngine").is_some());
    assert!(registry.get("GrandPianoGestureEngine").is_some());
    assert!(registry.get("HurdyGurdyGestureEngine").is_some());
    assert!(registry.get("KotoGestureEngine").is_some());
    assert!(registry.get("MalletGestureEngine").is_some());
    assert!(registry.get("MarkovSequenceMutator").is_some());
    assert!(registry.get("PipeOrganGestureEngine").is_some());
    assert!(registry.get("PluckGestureEngine").is_some());
    assert!(registry.get("RotaryGestureEngine").is_some());
    assert!(registry.get("ShakuhachiGestureEngine").is_some());
    assert!(registry.get("SitarGestureEngine").is_some());
    assert!(registry.get("SpatialAutomationEngine").is_some());
    assert!(registry.get("SpringGestureEngine").is_some());
    assert!(registry.get("WoodwindFingeringEngine").is_some());
    assert!(registry.get("BellowsBus").is_some());
    assert!(registry.get("SpatialBus").is_some());
    assert!(registry.get("ArticulationBus").is_some());
    assert!(registry.get("BreathBus").is_some());
    assert!(registry.get("CadenceBus").is_some());
    assert!(registry.get("ClavinetBus").is_some());
    assert!(registry.get("EpBus").is_some());
    assert!(registry.get("FormantBus").is_some());
    assert!(registry.get("GlassBus").is_some());
    assert!(registry.get("GrandPianoBus").is_some());
    assert!(registry.get("HurdyGurdyBus").is_some());
    assert!(registry.get("KotoBus").is_some());
    assert!(registry.get("MalletBus").is_some());
    assert!(registry.get("PipeOrganBus").is_some());
    assert!(registry.get("PlectrumBus").is_some());
    assert!(registry.get("RotaryBus").is_some());
    assert!(registry.get("ShakuhachiBus").is_some());
    assert!(registry.get("SitarBus").is_some());
    assert!(registry.get("SpringBus").is_some());
    assert!(registry.get("BootToSynthEngine").is_some());
    assert!(registry.get("MidiUsbGadgetMode").is_some());
    assert!(registry.get("MultiBusEventRouter").is_some());
    assert!(registry.get("SampleEditor").is_some());
    assert!(registry.get("SpatialObjectAutomation").is_some());
    assert!(registry.get("Vst3WindowEmbedder").is_some());
    assert!(registry.get("ParameterAutomapper").is_some());
    assert!(registry.get("TruePeakMeter").is_some());
    assert!(registry.get("AudioTagger").is_some());
    assert!(registry.get("NeuralWavetableInterpolator").is_some());
    assert!(registry.get("KarplusStrongString").is_some());
    assert!(registry.get("TonebarCoupling").is_some());
    assert!(registry.get("InductivePickup").is_some());
    assert!(registry.get("HammerModel").is_some());
    assert!(registry.get("ImageReflection").is_some());
    assert!(registry.get("TapeChannelState").is_some());
    assert!(registry.get("TubeChannelState").is_some());
    assert!(registry.get("MpeRouter").is_some());
    assert!(registry.get("MidiUartSerialDriver").is_some());
    assert!(registry.get("EepromPresetStore").is_some());
    assert!(registry.get("WebConfigDashboard").is_some());
    assert!(registry.get("WasapiDriver").is_some());
    assert!(registry.get("StereoPanner").is_some());
    assert!(registry.get("MultitrackSessionLooper").is_some());
    assert!(registry.get("AlsaDriver").is_some());
    assert!(registry.get("AudioUnitDriver").is_some());
    assert!(registry.get("AAudioDriver").is_some());
    assert!(registry.get("AsapiDriver").is_some());
    assert!(registry.get("BleMidiPeripheral").is_some());
    assert!(registry.get("HardwareEmulationHarness").is_some());
    assert!(registry.get("MidiClockGenerator").is_some());
    assert!(registry.get("MidiClockReceiver").is_some());
    assert!(registry.get("MidiInputFilter").is_some());
    assert!(registry.get("KeyboardSplit").is_some());
    assert!(registry.get("KeyboardLayering").is_some());
    assert!(registry.get("NamWaveNetEngine").is_some());
    assert!(registry.get("FreeReedVoice").is_some());
    assert!(registry.get("ArmonicaChassisMode").is_some());
    assert!(registry.get("PaulowniaBodyMode").is_some());
    assert!(registry.get("DispersionAllpassChain").is_some());
    assert!(registry.get("TineDispersionAllpass").is_some());
    assert!(registry.get("SitarDispersionAllpass").is_some());
    assert!(registry.get("BandDynamics").is_some());
    assert!(registry.get("GlottalPulseNode").is_some());
    assert!(registry.get("AirReed").is_some());
    assert!(registry.get("StruckIdiophoneResonatorNode").is_some());
    assert!(registry.get("FrictionModel").is_some());
    assert!(registry.get("JawariBridge").is_some());
    assert!(registry.get("JiBridgeJunction").is_some());
    assert!(registry.get("TrompetteChienJunction").is_some());
    assert!(registry.get("BridgeWaveCoupler").is_some());
    assert!(registry.get("SnareRattleModel").is_some());
    assert!(registry.get("Windchest").is_some());
    assert!(registry.get("NeuralHarmonicExciterNode").is_some());
    assert!(registry.get("NeuralTransientShaperNode").is_some());
    assert!(registry.get("NeuralBassGeneratorNode").is_some());
    assert!(registry.get("HeadBumpFilter").is_some());
    assert!(registry.get("LiveSessionRecorder").is_some());
    assert!(registry.get("VisualizerIntegrationEngine").is_some());
    assert!(registry.get("TrackStereoCorrelationMeter").is_some());
    assert!(registry.get("SpectrumMatchingAnalyzer").is_some());
    assert!(registry.get("MasterBusTrim").is_some());
    assert!(registry.get("BowedStringNode").is_some());
    assert!(registry.get("PercussionMembraneNode").is_some());
    assert!(registry.get("PipeOrganNode").is_some());
    assert!(registry.get("CommutedPluckedString").is_some());
    assert!(registry.get("RotarySpeakerNode").is_some());
    assert!(registry.get("SamplerNode").is_some());
    assert!(registry.get("ShakuhachiVoice").is_some());
    assert!(registry.get("SitarVoice").is_some());
    assert!(registry.get("TonewheelOrganNode").is_some());
    assert!(registry.get("WaveguideBrassNode").is_some());
    assert!(registry.get("WaveguideMeshNode").is_some());
    assert!(registry.get("WoodwindJetNode").is_some());
    assert!(registry.get("MolecularVibrationResonatorNode").is_some());
    assert!(registry.get("PlasmaArcSynthesizerNode").is_some());
    assert!(registry.get("MetamaterialRefractionFilterNode").is_some());
    assert!(registry.get("IsmShockwaveReverbNode").is_some());
    assert!(registry.get("FusionResonanceSynthNode").is_some());
    assert!(registry.get("MasterLimiter").is_some());
    assert!(registry.get("ClavinetToneSwitches").is_some());
    assert!(registry.get("OrganVoice").is_some());
    assert!(registry.get("BowedString").is_some());
    assert!(registry.get("Clavinet").is_some());
    assert!(registry.get("ElectricPiano").is_some());
    assert!(registry.get("FreeReed").is_some());
    assert!(registry.get("GlottalPulse").is_some());
    assert!(registry.get("ConcertGrandPiano").is_some());
    assert!(registry.get("PlateTank").is_some());
    assert!(registry.get("Shakuhachi").is_some());
    assert!(registry.get("SitarNode").is_some());
    assert!(registry.get("SpringLattice").is_some());
    assert!(registry.get("VocalTract").is_some());
    assert!(registry.get("StereoWidth").is_some());
    assert!(registry.get("MemoryEstimator").is_some());
    assert!(registry.get("LFO").is_some());
    assert!(registry.get("MacroKnob").is_some());
    assert!(registry.get("Butterworth2ndOrder").is_some());
    assert!(registry.get("ModalFilterSection").is_some());
    assert!(registry.get("DispersionAllpass").is_some());
    assert!(registry.get("SoundboardMode").is_some());
    assert!(registry.get("ConsoleChannelState").is_some());
    assert!(registry.get("ConsoleBiquad").is_some());
    assert!(registry.get("CadenceGraph").is_some());
    assert!(registry.get("CadenceEngine").is_some());
    assert!(registry.get("HarmonicTensionAnalyzer").is_some());
    assert!(registry.get("VoiceLeadingOptimizer").is_some());
    assert!(registry.get("IsomorphicRouter").is_some());
    assert!(registry.get("VowelGraph").is_some());
    assert!(registry.get("EdoTuning").is_some());
    assert!(registry.get("SclTuning").is_some());
    assert!(registry.get("KbmMapping").is_some());
    assert!(registry.get("HarmonicBusBridge").is_some());
    assert!(registry.get("ClipMatrix").is_some());
    assert!(registry.get("AutomationTimeline").is_some());
    assert!(registry.get("CompTrack").is_some());
    assert!(registry.get("GenerativeEngine").is_some());
    assert!(registry.get("TimelineArranger").is_some());
    assert!(registry.get("Arpeggiator").is_some());
    assert!(registry.get("ChordMemory").is_some());
    assert!(registry.get("Strummer").is_some());
    assert!(registry.get("SidechainRoute").is_some());
    assert!(registry.get("SpatialTrajectoryTrack").is_some());
    assert!(registry.get("TrackerStep").is_some());
    assert!(registry.get("CadenceFlow").is_some());
    assert!(registry.get("ConcordanceLattice").is_some());
    assert!(registry.get("EmbouchureAngle").is_some());
    assert!(registry.get("FrictionOrbit").is_some());
    assert!(registry.get("HarmonicTensionMap").is_some());
    assert!(registry.get("Hoa4Spatializer").is_some());
    assert!(registry.get("IdiophoneSpectrum").is_some());
    assert!(registry.get("IsomorphicLattice").is_some());
    assert!(registry.get("IsomorphicTuningKeyboard").is_some());
    assert!(registry.get("LadderFilterBode").is_some());
    assert!(registry.get("MembraneCavity").is_some());
    assert!(registry.get("MpeghSpatializer").is_some());
    assert!(registry.get("PhaseAlign").is_some());
    assert!(registry.get("RotaryDoppler").is_some());
    assert!(registry.get("ToneholeMatrix").is_some());
    assert!(registry.get("TrompetteBridge").is_some());
    assert!(registry.get("VowelSpace").is_some());
    assert!(registry.get("BellowsChamber").is_some());
    assert!(registry.get("ConvolutionImpulse").is_some());
    assert!(registry.get("ConvolutionMorph").is_some());
    assert!(registry.get("BezierAutomation").is_some());
    assert!(registry.get("NamModelConfig").is_some());
    assert!(registry.get("Vst3HostConfig").is_some());
    assert!(registry.get("ClapAutomationHost").is_some());
    assert!(registry.get("SpatialIrConfig").is_some());
    assert!(registry.get("SpectralMorphEngine").is_some());
    assert!(registry.get("SpectrogramSoundGenerator").is_some());
    assert!(registry.get("MultiSampleBank").is_some());
    assert!(registry.get("SamplerMacroStrip").is_some());
    assert!(registry.get("AirReedConfig").is_some());
    assert!(registry.get("WindchestReservoir").is_some());
    assert!(registry.get("QuantumTomographyVisualizer").is_some());
    assert!(registry.get("NeuroAffectiveEngine").is_some());
    assert!(registry.get("OscMappingRouter").is_some());
    assert!(registry.get("MaskingCollisionAnalyzer").is_some());
    assert!(registry.get("AiMixRecommendationEngine").is_some());
    assert!(registry.get("AetherMacroStrip").is_some());
    assert!(registry.get("DrumMacroStrip").is_some());
    assert!(registry.get("SimdVoiceAllocator").is_some());
    assert!(registry.get("AudioWarpMarker").is_some());
    assert!(registry.get("StickSlipPhysicsModel").is_some());
    assert!(registry.get("PianoHammerMechanics").is_some());
    assert!(registry.get("GlassArmonicaBus").is_some());
    assert!(registry.get("SfzPresetPatch").is_some());
    assert!(registry.get("LuaScriptEngine").is_some());
    assert!(registry.get("PluginSandbox").is_some());
    assert!(registry.get("PluginLatencyCompensation").is_some());
    assert!(registry.get("PluginCrashGuard").is_some());
    assert!(registry.get("AudioGraphBenchmarkSuite").is_some());
    assert!(registry.get("ProjectAutoSaveManager").is_some());
    assert!(registry.get("SessionMarkerNavigationManager").is_some());
    assert!(registry.get("ScratchAudioCache").is_some());
    assert!(registry.get("WorkspaceDependencyAuditor").is_some());
    assert!(registry.get("CrashDumpAnalyzer").is_some());
    assert!(registry.get("ExportPresetManager").is_some());
    assert!(registry.get("DistributedRenderFarm").is_some());
    assert!(registry.get("LivePerformanceSync").is_some());
    assert!(registry.get("CloudPresetHub").is_some());
    assert!(registry.get("FederatedMarketplace").is_some());
    assert!(registry.get("PeerMeshNetwork").is_some());
    assert!(registry.get("ZkPatchVerifier").is_some());
    assert!(registry.get("ContinuousBackupEngine").is_some());
    assert!(registry.get("MidiFileParser").is_some());
    assert!(registry.get("FederatedMixLearner").is_some());
    assert!(registry.get("PresenceSyncServer").is_some());
    assert!(registry.get("IpfsAssetStore").is_some());
    assert!(registry.get("TomlMergeDriver").is_some());
    assert!(registry.get("SessionChatCrypto").is_some());
    assert!(registry.get("WasmPluginRunner").is_some());
    assert!(registry.get("DidAuthenticator").is_some());
    assert!(registry.get("PtpSyncClock").is_some());
    assert!(registry.get("AdaptiveBandwidthManager").is_some());
    assert!(registry.get("MultiTakeCompManager").is_some());
    assert!(registry.get("GrooveQuantizeEngine").is_some());
    assert!(registry.get("CadencePathResolver").is_some());
    assert!(registry.get("PolyphonicVoicePool").is_some());
    assert!(registry.get("MidiMonitorLog").is_some());
    assert!(registry.get("LooperTrackManager").is_some());
    assert!(registry.get("DynamicParameterSmoother").is_some());
    assert!(registry.get("NodeGraphScheduler").is_some());
    assert!(registry.get("VowelCylinderAreaSynthesizer").is_some());
    assert!(registry.get("Rank2TemperamentGenerator").is_some());
    assert!(registry.get("PhaseFlipPolarityInverter").is_some());
    assert!(registry.get("InputOutputGainTrim").is_some());
    assert!(registry.get("Vst3PluginScanner").is_some());
    assert!(registry.get("AudioWorkletExporter").is_some());
    assert!(registry.get("TransientShaperMatrix").is_some());
    assert!(registry.get("DitherNoiseShaper").is_some());
    assert!(registry.get("EqualPowerCrossfader").is_some());
    assert!(registry.get("BesselFilterBank").is_some());
    assert!(registry.get("StateVariableOversampler").is_some());
    assert!(registry.get("ParametricDynamicEq").is_some());
    assert!(registry.get("BinauralHrtfInterpolator").is_some());
    assert!(registry.get("HarmonicTensionFlow").is_some());
    assert!(registry.get("EuclideanPolyrhythmGenerator").is_some());
    assert!(registry.get("MidiPatternHumanizer").is_some());
    assert!(registry.get("SidechainSpectralDucker").is_some());
    assert!(registry.get("LinearPhaseDeEsser").is_some());
    assert!(registry.get("ResonantBodyFormant").is_some());
    assert!(registry.get("ConvolutionCabinetSimulator").is_some());
    assert!(registry.get("StereoGoniometerVisualizer").is_some());
    assert!(registry.get("SurroundDownmixer").is_some());
    assert!(registry.get("PitchDriftModulator").is_some());
    assert!(registry.get("ZeroLatencyBufferBridge").is_some());
    assert!(registry.get("MasterSafetyClipper").is_some());
    assert!(registry.get("CrdtEngine").is_some());
    assert!(registry.get("CloudProjectManager").is_some());
    assert!(registry.get("AutomationRegistry").is_some());
    assert!(registry.get("LooperTrack").is_some());
    assert!(registry.get("GraphSchedule").is_some());
    assert!(registry.get("LuaDspGraphBuilder").is_some());
    assert!(registry.get("LuaLspServer").is_some());
    assert!(registry.get("LuaHotReloader").is_some());
    assert!(registry.get("LuaOscServer").is_some());
    assert!(registry.get("FollowAction").is_some());
    assert!(registry.get("HarmonicContext").is_some());
    assert!(registry.get("IsomorphicVoiceState").is_some());
    assert!(registry.get("FormantTrajectoryPoint").is_some());
    assert!(registry.get("AudioMeshPacket").is_some());
    assert!(registry.get("BellowsWaypoint").is_some());
    assert!(registry.get("BowingWaypoint").is_some());
    assert!(registry.get("KotoWaypoint").is_some());
    assert!(registry.get("GrandPianoWaypoint").is_some());
    assert!(registry.get("ClavinetWaypoint").is_some());
    assert!(registry.get("AtmosphericDensity").is_some());
    assert!(registry.get("AcousticLevitationTrap").is_some());
    assert!(registry.get("NodeGraph").is_some());
    assert!(registry.get("Track").is_some());
    assert!(registry.get("Transport").is_some());
    assert!(registry.get("VoicePool").is_some());
    assert!(registry.get("WavWriter").is_some());
    assert!(registry.get("ParamBus").is_some());
    assert!(registry.get("FixedAudioBuffer").is_some());
    assert!(registry.get("MultichannelAudioBuffer").is_some());
    assert!(registry.get("SequenceTrack").is_some());
    assert!(registry.get("SequenceEvent").is_some());
    assert!(registry.get("StemMetadata").is_some());
    assert!(registry.get("SpectrogramArtConfig").is_some());
    assert!(registry.get("SpectrogramImage").is_some());
    assert!(registry.get("ImageNoteTrigger").is_some());
    assert!(registry.get("SpectralMorphConfig").is_some());
    assert!(registry.get("LatticePointMass").is_some());
    assert!(registry.get("NamModel").is_some());
    assert!(registry.get("OnnxCpuSimdExecutionProvider").is_some());
    assert!(registry.get("DrumStepEvent").is_some());
    assert!(registry.get("MixSuggestions").is_some());
    assert!(registry.get("TranscribedNote").is_some());
    assert!(registry.get("ClipSlot").is_some());
    assert!(registry.get("Scene").is_some());
    assert!(registry.get("CompLane").is_some());
    assert!(registry.get("CompRegion").is_some());
    assert!(registry.get("AudioTake").is_some());
    assert!(registry.get("LooperLayer").is_some());
    assert!(registry.get("SpatialWaypoint").is_some());
    assert!(registry.get("MarkovMutatorConfig").is_some());
    assert!(registry.get("MarkovTransitionMatrix").is_some());
    assert!(registry.get("MarkovStepEvent").is_some());
    assert!(registry.get("AutomationLane").is_some());
    assert!(registry.get("AutomationCurve").is_some());
    assert!(registry.get("AutomationPoint").is_some());
    assert!(registry.get("SessionMarker").is_some());
    assert!(registry.get("ExportPreset").is_some());
    assert!(registry.get("StemExportReport").is_some());
    assert!(registry.get("BatchConvertReport").is_some());
    assert!(registry.get("SfzRegionConfig").is_some());
    assert!(registry.get("MicroCommit").is_some());
    assert!(registry.get("MidiControllerMapping").is_some());
    assert!(registry.get("PluginResourceBudget").is_some());
    assert!(registry.get("GrandPianoBusSnapshot").is_some());
    assert!(registry.get("PipeOrganBusSnapshot").is_some());
    assert!(registry.get("HurdyGurdyBusSnapshot").is_some());
    assert!(registry.get("KotoBusSnapshot").is_some());
    assert!(registry.get("ShakuhachiBusSnapshot").is_some());
    assert!(registry.get("SitarBusSnapshot").is_some());
    assert!(registry.get("GlassArmonicaBusSnapshot").is_some());
    assert!(registry.get("ClavinetBusSnapshot").is_some());
    assert!(registry.get("BellowsBusSnapshot").is_some());
    assert!(registry.get("BreathBusSnapshot").is_some());
    assert!(registry.get("CadenceBusSnapshot").is_some());
    assert!(registry.get("MalletBusSnapshot").is_some());
    assert!(registry.get("PlectrumBusSnapshot").is_some());
    assert!(registry.get("FormantBusSnapshot").is_some());
    assert!(registry.get("EpBusSnapshot").is_some());
    assert!(registry.get("SpringBusSnapshot").is_some());
    assert!(registry.get("RotaryBusSnapshot").is_some());
    assert!(registry.get("AcousticProfile").is_some());
    assert!(registry.get("HarmonicProfile").is_some());
    assert!(registry.get("HammerParameters").is_some());
    assert!(registry.get("FrictionParameters").is_some());
    assert!(registry.get("HurdyGurdyWaypoint").is_some());
    assert!(registry.get("GlassWaypoint").is_some());
    assert!(registry.get("PipeOrganWaypoint").is_some());
    assert!(registry.get("PluckWaypoint").is_some());
    assert!(registry.get("EpWaypoint").is_some());
    assert!(registry.get("MalletWaypoint").is_some());
    assert!(registry.get("RotaryWaypoint").is_some());
    assert!(registry.get("ShakuhachiWaypoint").is_some());
    assert!(registry.get("SitarWaypoint").is_some());
    assert!(registry.get("SpringWaypoint").is_some());
    assert!(registry.get("WoodwindWaypoint").is_some());
    assert!(registry.get("ArticulationBusSnapshot").is_some());
    assert!(registry.get("EmbeddedHardwareConfig").is_some());
    assert!(registry.get("MpeVoiceState").is_some());
    assert!(registry.get("SidechainConfig").is_some());
    assert!(registry.get("HarmonicTension").is_some());
    assert!(registry.get("CadenceEdge").is_some());
    assert!(registry.get("HarmonicPathStep").is_some());
    assert!(registry.get("HexCoordinate").is_some());
    assert!(registry.get("VowelNode").is_some());
    assert!(registry.get("ToneholeParams").is_some());
    assert!(registry.get("RecordingStats").is_some());
    assert!(registry.get("FastPrng").is_some());
    assert!(registry.get("MaskingReport").is_some());
    assert!(registry.get("StrikeContactResult").is_some());
    assert!(registry.get("ToneholeScatteringResult").is_some());
    assert!(registry.get("SampleBuffer").is_some());
    assert!(registry.get("SampleRegion").is_some());
    assert!(registry.get("CloudGrain").is_some());
    assert!(registry.get("AlignmentResult").is_some());
    assert!(registry.get("ExtractedChordEvent").is_some());
    assert!(registry.get("FrictionResult").is_some());
    assert!(registry.get("HarmonicPartial").is_some());
    assert!(registry.get("QuantumTomographyData").is_some());
    assert!(registry.get("WindchestConfig").is_some());
    assert!(registry.get("TunerResult").is_some());
    assert!(registry.get("VisualizerFrameData").is_some());
    assert!(registry.get("VisualizerPreset").is_some());
    assert!(registry.get("SampleMarker").is_some());
    assert!(registry.get("AllocGuard").is_some());
    assert!(registry.get("EegBands").is_some());
    assert!(registry.get("PluginStateConfig").is_some());
    assert!(registry.get("AtomicSpatialSlot").is_some());
    assert!(registry.get("EqBand").is_some());
    assert!(registry.get("Grain").is_some());
    assert!(registry.get("ClapMpeEvent").is_some());
    assert!(registry.get("ClapProcessBuffer").is_some());
    assert!(registry.get("ClapSampleAccurateAutomation").is_some());
    assert!(registry.get("DrumPad").is_some());
    assert!(registry.get("HarmonicNode").is_some());
    assert!(registry.get("MarkovChain2").is_some());
    assert!(registry.get("MidiStepEvent").is_some());
    assert!(registry.get("ModulationAssignment").is_some());
    assert!(registry.get("ModulationTarget").is_some());
    assert!(registry.get("PadTriggerEvent").is_some());
    assert!(registry.get("PatternClip").is_some());
    assert!(registry.get("PluginDescriptor").is_some());
    assert!(registry.get("PluginParamInfo").is_some());
    assert!(registry.get("Position3D").is_some());
    assert!(registry.get("ProcessContext").is_some());
    assert!(registry.get("RenderJob").is_some());
    assert!(registry.get("SampleSlice").is_some());
    assert!(registry.get("SmoothParam").is_some());
    assert!(registry.get("AetherMacroView").is_some());
    assert!(registry.get("Complex32").is_some());
    assert!(registry.get("DrumMacroView").is_some());
    assert!(registry.get("ModulationTargetId").is_some());
    assert!(registry.get("NeuroAffectiveState").is_some());
    assert!(registry.get("OscMappingRule").is_some());
    assert!(registry.get("SamplerMacroView").is_some());
    assert!(registry.get("SimdPolyVoice").is_some());
    assert!(registry.get("SliceMarker").is_some());
    assert!(registry.get("SongSection").is_some());
    assert!(registry.get("SpatialImpulseResponse").is_some());
    assert!(registry.get("WarpMarker").is_some());
    assert!(registry.get("AtomicParam").is_some());
    assert!(registry.get("ControlEvent").is_some());
    assert!(registry.get("SidechainBusId").is_some());
    assert!(registry.get("SpatialVector3D").is_some());
    assert!(registry.get("TimeSignature").is_some());
    assert!(registry.get("AutomationEvent").is_some());
    assert!(registry.get("AutomationEventBuffer").is_some());
    assert!(registry.get("Chord").is_some());
    assert!(registry.get("Scale").is_some());
    assert!(registry.get("Clip").is_some());
    assert!(registry.get("NoteEvent").is_some());
    assert!(registry.get("PatternStep").is_some());
    assert!(registry.get("PatternNote").is_some());
    assert!(registry.get("TimelineEvaluation").is_some());
    assert!(registry.get("MidiLogEntry").is_some());
    assert!(registry.get("ParamId").is_some());
    assert!(registry.get("SampleHash").is_some());
    assert!(registry.get("RenderResult").is_some());
    assert!(registry.get("Edge").is_some());
    assert!(registry.get("Frame").is_some());
    assert!(registry.get("EpGesturePattern").is_some());
    assert!(registry.get("BowingGesturePattern").is_some());
    assert!(registry.get("KotoGesturePattern").is_some());
    assert!(registry.get("MalletGesturePattern").is_some());
    assert!(registry.get("PipeOrganGesturePattern").is_some());
    assert!(registry.get("RotaryGesturePattern").is_some());
    assert!(registry.get("ShakuhachiGesturePattern").is_some());
    assert!(registry.get("SitarGesturePattern").is_some());
    assert!(registry.get("SpringGesturePattern").is_some());
    assert!(registry.get("WoodwindGesturePattern").is_some());
assert!(registry.get("BellowsGesturePattern").is_some());
    assert!(registry.get("ClavinetGesturePattern").is_some());
    assert!(registry.get("GlassGesturePattern").is_some());
    assert!(registry.get("GrandPianoGesturePattern").is_some());
    assert!(registry.get("HurdyGurdyGesturePattern").is_some());
    assert!(registry.get("PluckGesturePattern").is_some());
    assert!(registry.get("ArmonicaProfile").is_some());
    assert!(registry.get("CassottoProfile").is_some());
    assert!(registry.get("ChienMaterialProfile").is_some());
    assert!(registry.get("ClavinetProfile").is_some());
    assert!(registry.get("ElectricPianoProfile").is_some());
    assert!(registry.get("FreeReedProfile").is_some());
    assert!(registry.get("CrystalMaterialProfile").is_some());
    assert!(registry.get("CrystallineLattice").is_some());
    assert!(registry.get("AcousticMaterial").is_some());
    assert!(registry.get("AudioGraphBenchmarkConfig").is_some());
    assert!(registry.get("AudioGraphBenchmarkReport").is_some());
    assert!(registry.get("ExportSettings").is_some());
    assert!(registry.get("DevicePreset").is_some());
    assert!(registry.get("CrashAnalysisResult").is_some());
    assert!(registry.get("CollaborationSession").is_some());
    assert!(registry.get("PipeOrganProfile").is_some());
    assert!(registry.get("PlateReverbProfile").is_some());
    assert!(registry.get("PluckedInstrumentProfile").is_some());
    assert!(registry.get("MembraneInstrumentProfile").is_some());
    assert!(registry.get("MeshMaterialProfile").is_some());
    assert!(registry.get("RotaryCabinetModel").is_some());
    assert!(registry.get("ShakuhachiProfile").is_some());
    assert!(registry.get("SitarProfile").is_some());
    assert!(registry.get("SoundboardProfile").is_some());
    assert!(registry.get("SpringLatticeProfile").is_some());
    assert!(registry.get("TonewheelOrganProfile").is_some());
    assert!(registry.get("WoodwindInstrumentProfile").is_some());
    assert!(registry.get("BellowsInterpolationCurve").is_some());
    assert!(registry.get("BowingInterpolationCurve").is_some());
    assert!(registry.get("ClavinetInterpolationCurve").is_some());
    assert!(registry.get("EpInterpolationCurve").is_some());
    assert!(registry.get("GlassInterpolationCurve").is_some());
    assert!(registry.get("GrandPianoInterpolationCurve").is_some());
    assert!(registry.get("HurdyGurdyInterpolationCurve").is_some());
    assert!(registry.get("KotoInterpolationCurve").is_some());
    assert!(registry.get("MalletInterpolationCurve").is_some());
    assert!(registry.get("MacroRackLuaDevice").is_some());
    assert!(registry.get("LuaDspContext").is_some());
    assert!(registry.get("LuaRandomEngine").is_some());
    assert!(registry.get("LuaMidiMessage").is_some());
    assert!(registry.get("LuaDspObjectMetatable").is_some());
    assert!(registry.get("LuaEventSystem").is_some());
    assert!(registry.get("LuaTimer").is_some());
    assert!(registry.get("LuaUiWidget").is_some());
    assert!(registry.get("LuaUiLayout").is_some());
    assert!(registry.get("LuaPainterBuffer").is_some());
    assert!(registry.get("LuaMidiInputSubscriber").is_some());
    assert!(registry.get("LuaCoroutinePattern").is_some());
    assert!(registry.get("BlockSizePerformance").is_some());
    assert!(registry.get("PeerNode").is_some());
    assert!(registry.get("ZkPatchProof").is_some());
    assert!(registry.get("UserPresence").is_some());
    assert!(registry.get("RenderTaskBlock").is_some());
    assert!(registry.get("MarketplacePreset").is_some());
    assert!(registry.get("PermissionToken").is_some());
    assert!(registry.get("PendingMutation").is_some());
    assert!(registry.get("OfflineCrdtQueue").is_some());
    assert!(registry.get("ToneholeGrid").is_some());
    assert!(registry.get("IdiophoneResonator").is_some());
    assert!(registry.get("AutoUpdateChecker").is_some());
    assert!(registry.get("UpdateInstaller").is_some());
    assert!(registry.get("RollbackManager").is_some());
    assert!(registry.get("CrashReporter").is_some());
    assert!(registry.get("UsageTelemetry").is_some());
    assert!(registry.get("PrivacyPolicyProvider").is_some());
    assert!(registry.get("GdprComplianceExporter").is_some());
    assert!(registry.get("FactoryResetManager").is_some());
    assert!(registry.get("SystemSettingsBackup").is_some());
    assert!(registry.get("PersistentLogin").is_some());
    assert!(registry.get("CloudRenderJobSubmission").is_some());
    assert!(registry.get("CloudCollaborationWorkspace").is_some());
    assert!(registry.get("OfflineModeIndicator").is_some());
    assert!(registry.get("CloudStorageQuota").is_some());
    assert!(registry.get("PluginRatingReview").is_some());
    assert!(registry.get("PluginBlacklist").is_some());
    assert!(registry.get("PluginConflictDetector").is_some());
    assert!(registry.get("PluginStateBackup").is_some());
    assert!(registry.get("OfflineLocalProjectManager").is_some());
    assert!(registry.get("GrandPianoArticulation").is_some());
    assert!(registry.get("PipeOrganArticulation").is_some());
    assert!(registry.get("MalletArticulation").is_some());
    assert!(registry.get("EpModelType").is_some());
    assert!(registry.get("PluckArticulation").is_some());
    assert!(registry.get("RotaryArticulation").is_some());
    assert!(registry.get("ShakuhachiArticulation").is_some());
    assert!(registry.get("SitarArticulation").is_some());
    assert!(registry.get("SpringArticulation").is_some());
    assert!(registry.get("WoodwindArticulation").is_some());
    assert!(registry.get("JiBridgeProfile").is_some());
    assert!(registry.get("AutoWahFilterMode").is_some());
    assert!(registry.get("DrumClassClassification").is_some());
    assert!(registry.get("PluginMarketplace").is_some());
    assert!(registry.get("PluginLatencyCompensationEngine").is_some());
    assert!(registry.get("LuaScriptMarketplace").is_some());
    assert!(registry.get("LuaScriptSafeMode").is_some());
    assert!(registry.get("RemoteUserCursorSync").is_some());
    assert!(registry.get("VoiceMemoAnnotation").is_some());
    assert!(registry.get("SynchronizedPatternTrigger").is_some());
    assert!(registry.get("WebRtcMidiPacket").is_some());
    assert!(registry.get("BowedInstrumentModel").is_some());
    assert!(registry.get("ClavinetPickupSelector").is_some());
    assert!(registry.get("RosinFrictionProfile").is_some());
    assert!(registry.get("GlottalVoicingMode").is_some());
    assert!(registry.get("GrandPianoAcousticProfile").is_some());
    assert!(registry.get("GrainWindowProfile").is_some());
    assert!(registry.get("HammerExcitationType").is_some());
    assert!(registry.get("HornFlareContour").is_some());
    assert!(registry.get("HornAcousticMute").is_some());
    assert!(registry.get("RagaScaleTuning").is_some());
    assert!(registry.get("JawariCurvatureProfile").is_some());
    assert!(registry.get("KotoTuningSchema").is_some());
    assert!(registry.get("ModalExcitationEngine").is_some());
    assert!(registry.get("RoomAcousticModel").is_some());
    assert!(registry.get("WallAcousticMaterial").is_some());
    assert!(registry.get("SpectrogramFrequencyMapping").is_some());
    assert!(registry.get("SpectrogramColorMapping").is_some());
    assert!(registry.get("SpectralMorphMode").is_some());
    assert!(registry.get("VacuumTubeTopology").is_some());
    assert!(registry.get("BrassInstrumentProfile").is_some());
    assert!(registry.get("WaveguideMeshBoundary").is_some());
    assert!(registry.get("AudioStylePreset").is_some());
    assert!(registry.get("AutoWahDirection").is_some());
    assert!(registry.get("BellowsArticulation").is_some());
    assert!(registry.get("BowingTechnique").is_some());
    assert!(registry.get("BrassInstrumentType").is_some());
    assert!(registry.get("CadenceResolutionType").is_some());
    assert!(registry.get("ChordQuality").is_some());
    assert!(registry.get("ClavinetArticulation").is_some());
    assert!(registry.get("ClavinetPickupMode").is_some());
    assert!(registry.get("ConsoleMode").is_some());
    assert!(registry.get("DynamicsBandIndex").is_some());
    assert!(registry.get("EpArticulation").is_some());
    assert!(registry.get("GlassArticulation").is_some());
    assert!(registry.get("HurdyGurdyArticulation").is_some());
    assert!(registry.get("HurdyGurdyProfile").is_some());
    assert!(registry.get("KotoArticulation").is_some());
    assert!(registry.get("PercussionHarmonic").is_some());
    assert!(registry.get("RecordingFormat").is_some());
    assert!(registry.get("TapeSpeed").is_some());
    assert!(registry.get("VibratoChorusMode").is_some());
    assert!(registry.get("VowelPreset").is_some());
}

#[test]
fn test_dsp_node_descriptor_parameters_and_macro_bindings() {
    let registry = DspNodeRegistry::new();
    let aether = registry.get("AetherSynth").expect("AetherSynth must exist");
    assert_eq!(aether.category, DspNodeCategory::CompositeSynth);
    assert!(aether.params.len() >= 3);

    let shakuhachi = registry.get("ShakuhachiModel").expect("ShakuhachiModel must exist");
    assert_eq!(shakuhachi.category, DspNodeCategory::AcousticPhysicalModel);
    assert!(shakuhachi.params.len() >= 3);
}

#[test]
fn test_dsp_category_colors_and_icons() {
    let cat = DspNodeCategory::Oscillator;
    assert_eq!(cat.icon(), "OSC");
    assert_eq!(cat.color_rgb(), (56, 189, 248));

    let cat_phys = DspNodeCategory::AcousticPhysicalModel;
    assert_eq!(cat_phys.icon(), "PHY");
    assert_eq!(cat_phys.color_rgb(), (245, 158, 11));
}

#[test]
fn test_tier117_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1072, "Inventory must contain at least 1072 DSP modules");
    assert!(registry.list_all().len() >= 1072, "Registry list_all must be >= 1072");

    let tier117_nodes = [
        ("ToneholeGrid", DspNodeCategory::AcousticPhysicalModel),
        ("IdiophoneResonator", DspNodeCategory::AcousticPhysicalModel),
        ("AutoUpdateChecker", DspNodeCategory::Utility),
        ("UpdateInstaller", DspNodeCategory::Utility),
        ("RollbackManager", DspNodeCategory::Utility),
        ("CrashReporter", DspNodeCategory::Utility),
        ("UsageTelemetry", DspNodeCategory::Utility),
        ("PrivacyPolicyProvider", DspNodeCategory::Utility),
        ("GdprComplianceExporter", DspNodeCategory::Utility),
        ("FactoryResetManager", DspNodeCategory::Utility),
        ("SystemSettingsBackup", DspNodeCategory::Utility),
        ("PersistentLogin", DspNodeCategory::Utility),
        ("CloudRenderJobSubmission", DspNodeCategory::Utility),
        ("CloudCollaborationWorkspace", DspNodeCategory::Utility),
        ("OfflineModeIndicator", DspNodeCategory::Utility),
        ("CloudStorageQuota", DspNodeCategory::Utility),
        ("PluginRatingReview", DspNodeCategory::Utility),
        ("PluginBlacklist", DspNodeCategory::Utility),
        ("PluginConflictDetector", DspNodeCategory::Utility),
        ("PluginStateBackup", DspNodeCategory::Utility),
        ("OfflineLocalProjectManager", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier117_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("toneholegrid"), Some("ToneholeGrid"));
    assert_eq!(DspNodeRegistry::normalize_type_name("woodwindtoneholes"), Some("ToneholeGrid"));
    assert_eq!(DspNodeRegistry::normalize_type_name("idiophoneresonator"), Some("IdiophoneResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("marimbawood"), Some("IdiophoneResonator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("autoupdatechecker"), Some("AutoUpdateChecker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("updatechecker"), Some("AutoUpdateChecker"));
    assert_eq!(DspNodeRegistry::normalize_type_name("updateinstaller"), Some("UpdateInstaller"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rollbackmanager"), Some("RollbackManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crashreporter"), Some("CrashReporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("usagetelemetry"), Some("UsageTelemetry"));
    assert_eq!(DspNodeRegistry::normalize_type_name("privacypolicyprovider"), Some("PrivacyPolicyProvider"));
    assert_eq!(DspNodeRegistry::normalize_type_name("gdprcomplianceexporter"), Some("GdprComplianceExporter"));
    assert_eq!(DspNodeRegistry::normalize_type_name("factoryresetmanager"), Some("FactoryResetManager"));
    assert_eq!(DspNodeRegistry::normalize_type_name("systemsettingsbackup"), Some("SystemSettingsBackup"));
    assert_eq!(DspNodeRegistry::normalize_type_name("persistentlogin"), Some("PersistentLogin"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cloudrenderjobsubmission"), Some("CloudRenderJobSubmission"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cloudcollaborationworkspace"), Some("CloudCollaborationWorkspace"));
    assert_eq!(DspNodeRegistry::normalize_type_name("offlinemodeindicator"), Some("OfflineModeIndicator"));
    assert_eq!(DspNodeRegistry::normalize_type_name("cloudstoragequota"), Some("CloudStorageQuota"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluginratingreview"), Some("PluginRatingReview"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluginblacklist"), Some("PluginBlacklist"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluginconflictdetector"), Some("PluginConflictDetector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluginstatebackup"), Some("PluginStateBackup"));
    assert_eq!(DspNodeRegistry::normalize_type_name("offlinelocalprojectmanager"), Some("OfflineLocalProjectManager"));
}

#[test]
fn test_tier118_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1093, "Inventory must contain at least 1093 DSP modules");
    assert!(registry.list_all().len() >= 1093, "Registry list_all must be >= 1093");

    let tier118_nodes = [
        ("GrandPianoArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("PipeOrganArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("MalletArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("EpModelType", DspNodeCategory::AcousticPhysicalModel),
        ("PluckArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("RotaryArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("ShakuhachiArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("SitarArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("SpringArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("WoodwindArticulation", DspNodeCategory::AcousticPhysicalModel),
        ("JiBridgeProfile", DspNodeCategory::AcousticPhysicalModel),
        ("AutoWahFilterMode", DspNodeCategory::FilterEq),
        ("DrumClassClassification", DspNodeCategory::NeuralAi),
        ("PluginMarketplace", DspNodeCategory::Utility),
        ("PluginLatencyCompensationEngine", DspNodeCategory::Utility),
        ("LuaScriptMarketplace", DspNodeCategory::Utility),
        ("LuaScriptSafeMode", DspNodeCategory::Utility),
        ("RemoteUserCursorSync", DspNodeCategory::Utility),
        ("VoiceMemoAnnotation", DspNodeCategory::Utility),
        ("SynchronizedPatternTrigger", DspNodeCategory::Utility),
        ("WebRtcMidiPacket", DspNodeCategory::Utility),
    ];

    for (name, expected_cat) in tier118_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("grandpianoarticulation"), Some("GrandPianoArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grandpianoaction"), Some("GrandPianoArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pianotouch"), Some("GrandPianoArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pianohammeraction"), Some("GrandPianoArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pipeorganarticulation"), Some("PipeOrganArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("organtracker"), Some("PipeOrganArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pipeorganaction"), Some("PipeOrganArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("organchif"), Some("PipeOrganArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("malletarticulation"), Some("MalletArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("malletdynamics"), Some("MalletArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("malletphysics"), Some("MalletArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("idiophonestrike"), Some("MalletArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("epmodeltype"), Some("EpModelType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vintageepiano"), Some("EpModelType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rhodesmodel"), Some("EpModelType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("epianovoice"), Some("EpModelType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluckarticulation"), Some("PluckArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("plectrumdynamics"), Some("PluckArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("guitarpluck"), Some("PluckArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pickscrape"), Some("PluckArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotaryarticulation"), Some("RotaryArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("lesliedynamics"), Some("RotaryArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotorspeed"), Some("RotaryArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rotaryrotoraccel"), Some("RotaryArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("shakuhachiarticulation"), Some("ShakuhachiArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("shakuhachimerikari"), Some("ShakuhachiArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("muraiki"), Some("ShakuhachiArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("nayashi"), Some("ShakuhachiArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sitararticulation"), Some("SitarArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sitarmeend"), Some("SitarArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sitarchikari"), Some("SitarArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tarabresonance"), Some("SitarArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springarticulation"), Some("SpringArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springtankkick"), Some("SpringArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springboing"), Some("SpringArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("springdispersion"), Some("SpringArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("woodwindarticulation"), Some("WoodwindArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("woodwindembouchure"), Some("WoodwindArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("fluttertongue"), Some("WoodwindArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("overblowregister"), Some("WoodwindArticulation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jibridgeprofile"), Some("JiBridgeProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jibridgematerial"), Some("JiBridgeProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("zitherbridge"), Some("JiBridgeProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("guzhengbridge"), Some("JiBridgeProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("autowahfiltermode"), Some("AutoWahFilterMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("autowahmode"), Some("AutoWahFilterMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("envelopesweepfilter"), Some("AutoWahFilterMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocalwahfilter"), Some("AutoWahFilterMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("drumclassclassification"), Some("DrumClassClassification"));
    assert_eq!(DspNodeRegistry::normalize_type_name("drumclassifier"), Some("DrumClassClassification"));
    assert_eq!(DspNodeRegistry::normalize_type_name("aidrumtagger"), Some("DrumClassClassification"));
    assert_eq!(DspNodeRegistry::normalize_type_name("neuraldrumclass"), Some("DrumClassClassification"));
    assert_eq!(DspNodeRegistry::normalize_type_name("communitypluginmarket"), Some("PluginMarketplace"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluginmarket"), Some("PluginMarketplace"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluginstore"), Some("PluginMarketplace"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clapmarketplace"), Some("PluginMarketplace"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluginlatencycompensationengine"), Some("PluginLatencyCompensationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pdcengine"), Some("PluginLatencyCompensationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("latencycompensation"), Some("PluginLatencyCompensationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pluginlookaheadalign"), Some("PluginLatencyCompensationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptmarketplace"), Some("LuaScriptMarketplace"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luamarket"), Some("LuaScriptMarketplace"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascripts"), Some("LuaScriptMarketplace"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luahub"), Some("LuaScriptMarketplace"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luascriptsafemode"), Some("LuaScriptSafeMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luasandbox"), Some("LuaScriptSafeMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luasafemode"), Some("LuaScriptSafeMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("luagovernor"), Some("LuaScriptSafeMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("remoteusercursorsync"), Some("RemoteUserCursorSync"));
    assert_eq!(DspNodeRegistry::normalize_type_name("remotecursors"), Some("RemoteUserCursorSync"));
    assert_eq!(DspNodeRegistry::normalize_type_name("collabcursors"), Some("RemoteUserCursorSync"));
    assert_eq!(DspNodeRegistry::normalize_type_name("multiuserpointers"), Some("RemoteUserCursorSync"));
    assert_eq!(DspNodeRegistry::normalize_type_name("voicememoannotation"), Some("VoiceMemoAnnotation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("voicememo"), Some("VoiceMemoAnnotation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("timelinevoicenote"), Some("VoiceMemoAnnotation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("audiomemo"), Some("VoiceMemoAnnotation"));
    assert_eq!(DspNodeRegistry::normalize_type_name("synchronizedpatterntrigger"), Some("SynchronizedPatternTrigger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("patterntrigger"), Some("SynchronizedPatternTrigger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("quantizedcliplaunch"), Some("SynchronizedPatternTrigger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("networkphaselock"), Some("SynchronizedPatternTrigger"));
    assert_eq!(DspNodeRegistry::normalize_type_name("webrtcmidipacket"), Some("WebRtcMidiPacket"));
    assert_eq!(DspNodeRegistry::normalize_type_name("webrtcmidi"), Some("WebRtcMidiPacket"));
    assert_eq!(DspNodeRegistry::normalize_type_name("networkmidi"), Some("WebRtcMidiPacket"));
    assert_eq!(DspNodeRegistry::normalize_type_name("mpedatachannel"), Some("WebRtcMidiPacket"));
}

#[test]
fn test_tier119_inventory_count_and_parameter_completeness() {
    let registry = DspNodeRegistry::new();
    let inv = DspNodeRegistry::inventory();
    assert!(inv.len() >= 1114, "Inventory must contain at least 1114 DSP modules");
    assert!(registry.list_all().len() >= 1114, "Registry list_all must be >= 1114");

    let tier119_nodes = [
        ("BowedInstrumentModel", DspNodeCategory::AcousticPhysicalModel),
        ("ClavinetPickupSelector", DspNodeCategory::AcousticPhysicalModel),
        ("RosinFrictionProfile", DspNodeCategory::AcousticPhysicalModel),
        ("GlottalVoicingMode", DspNodeCategory::AcousticPhysicalModel),
        ("GrandPianoAcousticProfile", DspNodeCategory::AcousticPhysicalModel),
        ("GrainWindowProfile", DspNodeCategory::CompositeSynth),
        ("HammerExcitationType", DspNodeCategory::AcousticPhysicalModel),
        ("HornFlareContour", DspNodeCategory::AcousticPhysicalModel),
        ("HornAcousticMute", DspNodeCategory::AcousticPhysicalModel),
        ("RagaScaleTuning", DspNodeCategory::Modulation),
        ("JawariCurvatureProfile", DspNodeCategory::AcousticPhysicalModel),
        ("KotoTuningSchema", DspNodeCategory::Modulation),
        ("ModalExcitationEngine", DspNodeCategory::AcousticPhysicalModel),
        ("RoomAcousticModel", DspNodeCategory::SpatialSurround),
        ("WallAcousticMaterial", DspNodeCategory::SpatialSurround),
        ("SpectrogramFrequencyMapping", DspNodeCategory::SpectralResynthesis),
        ("SpectrogramColorMapping", DspNodeCategory::SpectralResynthesis),
        ("SpectralMorphMode", DspNodeCategory::FilterEq),
        ("VacuumTubeTopology", DspNodeCategory::DistortionSaturation),
        ("BrassInstrumentProfile", DspNodeCategory::AcousticPhysicalModel),
        ("WaveguideMeshBoundary", DspNodeCategory::AcousticPhysicalModel),
    ];

    for (name, expected_cat) in tier119_nodes {
        let desc = registry.get(name).unwrap_or_else(|| panic!("Module {} missing", name));
        assert_eq!(desc.category, expected_cat, "Category mismatch for {}", name);
        assert!(desc.params.len() >= 5, "Module {} must have >= 5 params, found {}", name, desc.params.len());
        assert!(DspNodeRegistry::create_node_ui(name).is_some(), "create_node_ui failed for {}", name);
    }

    // Test normalizations
    assert_eq!(DspNodeRegistry::normalize_type_name("bowedinstrumentmodel"), Some("BowedInstrumentModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bowedinstrument"), Some("BowedInstrumentModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("violincello"), Some("BowedInstrumentModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("orchestralstringbody"), Some("BowedInstrumentModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinetpickupselector"), Some("ClavinetPickupSelector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinetpickups"), Some("ClavinetPickupSelector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinetd6pickups"), Some("ClavinetPickupSelector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("clavinetswitches"), Some("ClavinetPickupSelector"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rosinfrictionprofile"), Some("RosinFrictionProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("rosintype"), Some("RosinFrictionProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("bowrosin"), Some("RosinFrictionProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sticksliprosin"), Some("RosinFrictionProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("glottalvoicingmode"), Some("GlottalVoicingMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vocalvoicingmode"), Some("GlottalVoicingMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("phonationmode"), Some("GlottalVoicingMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("glottalflowregime"), Some("GlottalVoicingMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grandpianoacousticprofile"), Some("GrandPianoAcousticProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grandpianoprofile"), Some("GrandPianoAcousticProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("pianosoundboardprofile"), Some("GrandPianoAcousticProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("concertgrandscale"), Some("GrandPianoAcousticProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grainwindowprofile"), Some("GrainWindowProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grainwindowtype"), Some("GrainWindowProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grainenvelope"), Some("GrainWindowProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("granularwindowing"), Some("GrainWindowProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hammerexcitationtype"), Some("HammerExcitationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("excitationtype"), Some("HammerExcitationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("strikermaterial"), Some("HammerExcitationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("strikermechanics"), Some("HammerExcitationType"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hornflarecontour"), Some("HornFlareContour"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hornflarepreset"), Some("HornFlareContour"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brassbellcontour"), Some("HornFlareContour"));
    assert_eq!(DspNodeRegistry::normalize_type_name("websterhornflare"), Some("HornFlareContour"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hornacousticmute"), Some("HornAcousticMute"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hornmutetype"), Some("HornAcousticMute"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brassmute"), Some("HornAcousticMute"));
    assert_eq!(DspNodeRegistry::normalize_type_name("harmonmute"), Some("HornAcousticMute"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ragascaletuning"), Some("RagaScaleTuning"));
    assert_eq!(DspNodeRegistry::normalize_type_name("ragascale"), Some("RagaScaleTuning"));
    assert_eq!(DspNodeRegistry::normalize_type_name("shrutituning"), Some("RagaScaleTuning"));
    assert_eq!(DspNodeRegistry::normalize_type_name("indianmicrotonalscale"), Some("RagaScaleTuning"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jawaricurvatureprofile"), Some("JawariCurvatureProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("jawariprofile"), Some("JawariCurvatureProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("sitarjawarislope"), Some("JawariCurvatureProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("grazingobstacleprofile"), Some("JawariCurvatureProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("kototuningschema"), Some("KotoTuningSchema"));
    assert_eq!(DspNodeRegistry::normalize_type_name("hirajoshituning"), Some("KotoTuningSchema"));
    assert_eq!(DspNodeRegistry::normalize_type_name("kotomodalscale"), Some("KotoTuningSchema"));
    assert_eq!(DspNodeRegistry::normalize_type_name("japanesekototuning"), Some("KotoTuningSchema"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modalexcitationengine"), Some("ModalExcitationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modalexcitationtype"), Some("ModalExcitationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("modalexciter"), Some("ModalExcitationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("resonatorexciter"), Some("ModalExcitationEngine"));
    assert_eq!(DspNodeRegistry::normalize_type_name("roomacousticmodel"), Some("RoomAcousticModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spatialroomacoustics"), Some("RoomAcousticModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("imagesourcemodel"), Some("RoomAcousticModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("shoeboxacousticmodel"), Some("RoomAcousticModel"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wallacousticmaterial"), Some("WallAcousticMaterial"));
    assert_eq!(DspNodeRegistry::normalize_type_name("wallmaterial"), Some("WallAcousticMaterial"));
    assert_eq!(DspNodeRegistry::normalize_type_name("surfaceabsorption"), Some("WallAcousticMaterial"));
    assert_eq!(DspNodeRegistry::normalize_type_name("acousticmaterialpreset"), Some("WallAcousticMaterial"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogramfrequencymapping"), Some("SpectrogramFrequencyMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("frequencymapping"), Some("SpectrogramFrequencyMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogramscale"), Some("SpectrogramFrequencyMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("imagespectrogrambins"), Some("SpectrogramFrequencyMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogramcolormapping"), Some("SpectrogramColorMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("colormappingmode"), Some("SpectrogramColorMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectrogrampixeldecoder"), Some("SpectrogramColorMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("imageamplitudedecoder"), Some("SpectrogramColorMapping"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralmorphmode"), Some("SpectralMorphMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralmorphalgo"), Some("SpectralMorphMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("crosssynthesismorph"), Some("SpectralMorphMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("spectralinterpolator"), Some("SpectralMorphMode"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vacuumtubetopology"), Some("VacuumTubeTopology"));
    assert_eq!(DspNodeRegistry::normalize_type_name("tubetopology"), Some("VacuumTubeTopology"));
    assert_eq!(DspNodeRegistry::normalize_type_name("valvetopology"), Some("VacuumTubeTopology"));
    assert_eq!(DspNodeRegistry::normalize_type_name("vacuumtubesaturation"), Some("VacuumTubeTopology"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brassinstrumentprofile"), Some("BrassInstrumentProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brassinstrumenttype"), Some("BrassInstrumentProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brassboreprofile"), Some("BrassInstrumentProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("brasswaveguide"), Some("BrassInstrumentProfile"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveguidemeshboundary"), Some("WaveguideMeshBoundary"));
    assert_eq!(DspNodeRegistry::normalize_type_name("meshboundarytype"), Some("WaveguideMeshBoundary"));
    assert_eq!(DspNodeRegistry::normalize_type_name("drummembraneboundary"), Some("WaveguideMeshBoundary"));
    assert_eq!(DspNodeRegistry::normalize_type_name("waveguidemeshreflection"), Some("WaveguideMeshBoundary"));
}

