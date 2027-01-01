// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Single command enum for every project mutation triggered by the UI.

use std::path::PathBuf;
use summoner_project::schema::{ProjectConfig, VoiceMode};

/// Generative clip mutation algorithm matching `summon generate-pattern` / `generate-melody`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerativeAlgo {
    Markov2,
    OnnxMelody,
    CellularAutomata { rule: u8, generations: usize },
}

/// Built-in LFO and rhythmic automation generators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomationShape {
    Sine1Bar,
    Sine4Bar,
    Triangle1Bar,
    SawRise,
    SawDrop,
    SquareGate,
    Random16th,
}

/// Destination device chain for rack edits (a track or the master bus).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceTarget {
    Track(u64),
    Master,
}

impl DeviceTarget {
    fn key(self) -> String {
        match self {
            DeviceTarget::Track(id) => format!("t{id}"),
            DeviceTarget::Master => "master".to_string(),
        }
    }
}

/// Every semantic state change routes through `Command` into `Session::apply`.
#[derive(Debug, Clone)]
pub enum Command {
    // Transport
    RenameProject(String),
    SetProjectMetadata {
        genre: Option<String>,
        key: Option<String>,
        tags: Vec<String>,
        notes: Option<String>,
    },
    SetBpm(f64),
    SetSampleRate(u32),
    SetTimeSignature(String),
    SetLoopEnabled(bool),
    SetLoopRange {
        start: f64,
        end: f64,
    },
    SetMasterTrimDb(f32),
    SetMasterTuneCents(f32),
    SetReferenceTrack(Option<u64>),
    ToggleReferenceAb,

    // Tracks
    AddTrack {
        name: String,
        instrument: String,
    },
    AddReturnTrack {
        name: String,
        effect_kind: String,
    },
    AddBusTrack {
        name: String,
    },
    AddFolderTrack {
        name: String,
    },
    SetTrackParentFolder {
        track_id: u64,
        parent_folder_id: Option<u64>,
    },
    AddVcaTrack {
        name: String,
        group: u32,
    },
    SetTrackVcaGroup {
        track_id: u64,
        group: Option<u32>,
    },
    SetTrackSoloMode {
        track_id: u64,
        mode: summoner_project::schema::SoloMode,
    },
    SetTrackBusTarget {
        track_id: u64,
        bus_target: Option<String>,
    },
    ToggleTrackFreeze {
        track_id: u64,
    },
    ImportAudioClip {
        track_id: u64,
        file_path: String,
        name: String,
        start_beat: f64,
        duration_beats: f64,
    },
    RemoveAudioClip {
        track_id: u64,
        clip_idx: usize,
    },
    SetAudioClipProps {
        track_id: u64,
        clip_idx: usize,
        gain: f32,
        pitch_shift_semitones: f64,
        harmonize_to_project_scale: bool,
    },
    SetAudioClipTiming {
        track_id: u64,
        clip_idx: usize,
        start_beat: f64,
        duration_beats: f64,
    },
    SetAudioClipWarp {
        track_id: u64,
        clip_idx: usize,
        warp_enabled: bool,
        warp_mode: summoner_project::audio_clip::ClipWarpMode,
        formant_shift_semitones: f32,
        warp_grain_ms: f32,
        warp_flux: f32,
    },
    SetAudioClipPlayback {
        track_id: u64,
        clip_idx: usize,
        pan: f32,
        fade_in_beats: f64,
        fade_out_beats: f64,
        is_reversed: bool,
        muted: bool,
    },
    SetAudioClipLoopAndCurves {
        track_id: u64,
        clip_idx: usize,
        loop_enabled: bool,
        loop_length_beats: f64,
        fade_in_curve: summoner_project::audio_clip::FadeCurve,
        fade_out_curve: summoner_project::audio_clip::FadeCurve,
    },
    SetAudioClipStretchAndOffset {
        track_id: u64,
        clip_idx: usize,
        time_stretch_ratio: f64,
        offset_beats: f64,
    },
    AutoSliceAudioClip {
        track_id: u64,
        clip_idx: usize,
        threshold: f32,
        mode: summoner_engine::AudioSliceMode,
    },
    StemSplitAudioClip {
        track_id: u64,
        clip_idx: usize,
        output_dir: Option<PathBuf>,
    },
    SetAudioClipWarpMarkers {
        track_id: u64,
        clip_idx: usize,
        warp_markers: Vec<summoner_project::audio_clip::ClipWarpMarker>,
    },
    QuantizeAudioClipWarpMarkers {
        track_id: u64,
        clip_idx: usize,
        grid_beats: f64,
        strength: f32,
    },
    SliceAudioClipAtWarpMarkers {
        track_id: u64,
        clip_idx: usize,
    },
    SetAudioClipGainEnvelope {
        track_id: u64,
        clip_idx: usize,
        points: Vec<summoner_project::audio_clip::GainEnvelopePoint>,
    },
    CrossfadeAudioClips {
        track_id: u64,
        clip_a_idx: usize,
        clip_b_idx: usize,
        crossfade_beats: f64,
    },
    SetAudioClipLane {
        track_id: u64,
        clip_idx: usize,
        lane_index: usize,
    },
    UpsertTrackArrangerLane {
        track_id: u64,
        lane_index: usize,
        name: String,
        muted: bool,
        soloed: bool,
    },
    RemoveTrackArrangerLane {
        track_id: u64,
        lane_index: usize,
    },
    ActivateOnlyArrangerLane {
        track_id: u64,
        lane_index: usize,
    },
    CreateRecordTakePass {
        track_id: u64,
        name: Option<String>,
        start_beat: f64,
        duration_beats: f64,
        file_path: Option<String>,
    },
    SetTrackSend {
        source_track_id: u64,
        target_return_id: u64,
        amount: f32,
    },
    ToggleTrackSendPreFader {
        source_track_id: u64,
        target_return_id: u64,
    },
    ToggleTrackSendMute {
        source_track_id: u64,
        target_return_id: u64,
    },
    SetTrackMuteGroup {
        track_id: u64,
        group: Option<u32>,
    },
    ToggleTrackDcBlock {
        track_id: u64,
    },
    ToggleTrackSoloSafe {
        track_id: u64,
    },
    ToggleTrackInputMonitoring {
        track_id: u64,
    },
    ToggleTrackInputEcho {
        track_id: u64,
    },
    SetTrackHardwareIo {
        track_id: u64,
        input_channels: Option<(usize, usize)>,
        output_channels: Option<(usize, usize)>,
    },
    ToggleTrackAutomationEnabled {
        track_id: u64,
    },
    SetTrackSidechain {
        dest_track_id: u64,
        source_track_id: Option<u64>,
        threshold_db: f32,
        ratio: f32,
        release_ms: f32,
        route_to_aux_input: bool,
    },
    DuplicateTrack {
        track_id: u64,
    },
    MoveTrack {
        from_idx: usize,
        to_idx: usize,
    },
    RemoveTrack {
        track_id: u64,
    },
    RenameTrack {
        track_id: u64,
        name: String,
    },

    // Mixer
    SetTrackGain {
        track_id: u64,
        gain: f32,
    },
    SetTrackPan {
        track_id: u64,
        pan: f32,
    },
    ToggleTrackMute {
        track_id: u64,
    },
    ToggleTrackSolo {
        track_id: u64,
    },
    ClearAllMutes,
    ClearAllSolos,
    ApplyMixerSnapshot(Box<summoner_project::mixer_snapshots::MixerSnapshot>),
    MorphMixerSnapshots {
        a: Box<summoner_project::mixer_snapshots::MixerSnapshot>,
        b: Box<summoner_project::mixer_snapshots::MixerSnapshot>,
        t: f32,
    },
    SetTrackStereoWidth {
        track_id: u64,
        width: f32,
    },
    ToggleTrackPhaseFlip {
        track_id: u64,
    },
    SetTrackFilters {
        track_id: u64,
        low_cut_hz: Option<f32>,
        high_cut_hz: Option<f32>,
    },
    SetTrackTrimDb {
        track_id: u64,
        input_gain_db: f32,
        output_gain_db: f32,
    },
    SetTrackPanLaw {
        track_id: u64,
        pan_law: summoner_core::panner::PanLaw,
    },
    SetTrackComments {
        track_id: u64,
        comments: String,
    },
    SetTrackMidiChannel {
        track_id: u64,
        channel: Option<u8>,
    },
    SetTrackFineTuneCents {
        track_id: u64,
        cents: f32,
    },
    SetTrackSplitAndLayers {
        track_id: u64,
        split_key: Option<u8>,
        layer_target_ids: Vec<u64>,
    },
    ToggleTrackSidechainAudition {
        track_id: u64,
    },
    SetProjectTuningFile(Option<String>),
    SetKSystemScale(Option<String>),
    SetLocators {
        locator_a: Option<f64>,
        locator_b: Option<f64>,
    },
    SetPunchRange {
        punch_in: Option<f64>,
        punch_out: Option<f64>,
    },
    SetLoopRecordComp(bool),
    AddLuaScript {
        name: String,
        script: String,
    },
    UpdateLuaScript {
        index: usize,
        name: String,
        script: String,
        bound_cc: Option<u8>,
        bound_lane: Option<String>,
        sandbox_fs: bool,
    },
    RemoveLuaScript {
        index: usize,
    },
    SetProjectLuaState(Option<String>),
    AddProjectAsset {
        path: String,
        auto_slice: bool,
        slice_threshold: f32,
    },
    RelinkProjectAsset {
        index: usize,
        new_path: String,
    },
    RemoveProjectAsset {
        index: usize,
    },
    AddLibraryMount {
        name: String,
        path: String,
        read_only: bool,
    },
    RemoveLibraryMount {
        index: usize,
    },
    SetTrackInstrumentPreset {
        track_id: u64,
        preset_uri: Option<String>,
    },
    CycleTrackColor {
        track_id: u64,
    },

    // Harmony & tuning
    AddChordEvent {
        beat: f64,
        duration_beats: f64,
        root_note: u8,
        quality: String,
    },
    SuggestNextChord {
        fallback_root: u8,
        duration_beats: f64,
    },
    RemoveChordEvent {
        index: usize,
    },
    ApplyChordProgression {
        root_note: u8,
        chords: Vec<(u8, String)>,
        bar_beats: f64,
    },
    ClearChordTrack,
    SetTrackHarmony {
        track_id: u64,
        root_note: u8,
        scale_type: String,
        scale_lock: bool,
    },
    ApplyHarmonyToAllTracks {
        root_note: u8,
        scale_type: String,
        scale_lock: bool,
    },
    SetTrackFollowChords {
        track_id: u64,
        follow: bool,
    },
    SetTrackTranspose {
        track_id: u64,
        semitones: i8,
    },
    AddMarker {
        name: String,
        beat: f64,
    },
    RemoveMarker {
        index: usize,
    },
    MoveMarker {
        index: usize,
        beat: f64,
    },
    RenameMarker {
        index: usize,
        name: String,
    },
    ClearMarkers,
    UpsertKeyPoint {
        beat: f64,
        root_note: u8,
        scale_type: String,
    },
    RemoveKeyPoint {
        index: usize,
    },
    ClearKeyPoints,
    UpsertTempoPoint {
        beat: f64,
        bpm: f64,
        ramp_length_beats: f64,
    },
    RemoveTempoPoint {
        index: usize,
    },
    ClearTempoPoints,
    UpsertMeterPoint {
        beat: f64,
        numerator: u8,
        denominator: u8,
    },
    RemoveMeterPoint {
        index: usize,
    },
    ClearMeterPoints,
    SetTrackTuning {
        track_id: u64,
        edo: Option<u32>,
        root_hz: Option<f32>,
    },
    SetTrackTuningPreset {
        track_id: u64,
        edo: Option<u32>,
        scl_path: Option<String>,
        root_hz: Option<f32>,
    },
    SetTrackVoiceMode {
        track_id: u64,
        mode: VoiceMode,
    },

    // Sequencer
    AddClip {
        track_id: u64,
        start_beat: f64,
        steps: usize,
        step_division: f64,
    },
    DuplicateClip {
        track_id: u64,
        clip_idx: usize,
    },
    RemoveClip {
        track_id: u64,
        clip_idx: usize,
    },
    SetClipTiming {
        track_id: u64,
        clip_idx: usize,
        start_beat: f64,
        step_division: f64,
    },
    ResizeClipSteps {
        track_id: u64,
        clip_idx: usize,
        num_steps: usize,
    },
    ToggleStep {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
    },
    ToggleStepMute {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
    },
    SetStepNote {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        note: f64,
    },
    SetStepVelocity {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        velocity: f32,
    },
    SetStepGate {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        gate: f32,
    },
    SetStepProbability {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        probability: f32,
    },
    SetStepRatchet {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        ratchet: u32,
    },
    SetStepActive {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        active: bool,
    },
    ClearClipSteps {
        track_id: u64,
        clip_idx: usize,
    },
    UnmuteAllClipSteps {
        track_id: u64,
        clip_idx: usize,
    },
    TransposeClip {
        track_id: u64,
        clip_idx: usize,
        semitones: i32,
    },
    TransposeClipDiatonic {
        track_id: u64,
        clip_idx: usize,
        degrees: i32,
    },
    RotateClipSteps {
        track_id: u64,
        clip_idx: usize,
        delta: isize,
    },
    GeneratePattern {
        track_id: u64,
        clip_idx: usize,
        preset: crate::patterns::PatternPreset,
    },
    GenerateEuclidean {
        track_id: u64,
        clip_idx: usize,
        pulses: usize,
        rotation: isize,
    },
    GenerateClipPattern {
        track_id: u64,
        clip_idx: usize,
        algo: GenerativeAlgo,
        seed: u64,
    },
    HarmonizeTimeline {
        style: String,
        tonic: u8,
        bars: usize,
        seed: u64,
    },
    ThinAutomationLane {
        track_id: u64,
        node_idx: Option<usize>,
        param_id: String,
        tolerance: f32,
    },
    ApplyVelocityShape {
        track_id: u64,
        clip_idx: usize,
        shape: crate::patterns::VelocityShape,
    },
    RandomizeClip {
        track_id: u64,
        clip_idx: usize,
        seed: u64,
    },
    DoubleClip {
        track_id: u64,
        clip_idx: usize,
    },
    SplitClip {
        track_id: u64,
        clip_idx: usize,
    },
    DuplicateClipToNextBar {
        track_id: u64,
        clip_idx: usize,
    },
    ReverseClip {
        track_id: u64,
        clip_idx: usize,
    },
    InvertClipPitch {
        track_id: u64,
        clip_idx: usize,
    },
    HumanizeClip {
        track_id: u64,
        clip_idx: usize,
        seed: u64,
    },
    SetStepMicroShift {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        micro_shift: i32,
    },
    SetStepPitchOffset {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        pitch_offset: f32,
    },
    SetStepParamLock {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        param: String,
        value: Option<f32>,
    },
    ClearClipParamLocks {
        track_id: u64,
        clip_idx: usize,
        param: Option<String>,
    },
    SetStepMpeCurve {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        points: Vec<summoner_project::harmony_lane::MpePitchPoint>,
    },
    PasteClipSteps {
        track_id: u64,
        clip_idx: usize,
        steps: Vec<summoner_project::schema::TrackerStepConfig>,
    },
    RenameClip {
        track_id: u64,
        clip_idx: usize,
        name: String,
    },
    SetClipFx {
        track_id: u64,
        clip_idx: usize,
        fade_in: f64,
        fade_out: f64,
        is_reversed: bool,
    },
    SetClipSwing {
        track_id: u64,
        clip_idx: usize,
        swing: f32,
    },
    SetClipTimeStretch {
        track_id: u64,
        clip_idx: usize,
        time_stretch: f64,
    },
    SetClipGainAndPitch {
        track_id: u64,
        clip_idx: usize,
        gain: f64,
        pitch_offset: f64,
    },
    SetClipTrim {
        track_id: u64,
        clip_idx: usize,
        trim_start: f64,
        trim_end: f64,
    },

    // Automation
    UpsertAutomationPoint {
        track_id: u64,
        node_idx: Option<usize>,
        param_id: String,
        beat: f64,
        value: f32,
        curve: summoner_project::schema::AutomationCurve,
    },
    RemoveAutomationPoint {
        track_id: u64,
        node_idx: Option<usize>,
        param_id: String,
        event_idx: usize,
    },
    SetAutomationPointTension {
        track_id: u64,
        node_idx: Option<usize>,
        param_id: String,
        event_idx: usize,
        tension: f32,
    },
    TransformAutomationPoints {
        track_id: u64,
        node_idx: Option<usize>,
        param_id: String,
        indices: Vec<usize>,
        beat_delta: f64,
        value_delta: f32,
        value_scale: f32,
        min: f32,
        max: f32,
        delete: bool,
    },
    ClearAutomationLane {
        track_id: u64,
        node_idx: Option<usize>,
        param_id: String,
    },
    InvertAutomationLane {
        track_id: u64,
        node_idx: Option<usize>,
        param_id: String,
        min: f32,
        max: f32,
    },
    ApplyAutomationFade {
        track_id: u64,
        node_idx: Option<usize>,
        param_id: String,
        start_beat: f64,
        end_beat: f64,
        from_value: f32,
        to_value: f32,
        curve: summoner_project::schema::AutomationCurve,
    },
    ApplyAutomationShape {
        track_id: u64,
        node_idx: Option<usize>,
        param_id: String,
        start_beat: f64,
        end_beat: f64,
        min: f32,
        max: f32,
        shape: AutomationShape,
        seed: u64,
    },

    // Devices
    ApplyDeviceChain {
        target: DeviceTarget,
        kinds: Vec<String>,
    },
    ReplaceDeviceNodes {
        target: DeviceTarget,
        nodes: Vec<summoner_project::schema::NodeConfig>,
    },
    AddDevice {
        target: DeviceTarget,
        kind: String,
    },
    InsertDeviceNode {
        target: DeviceTarget,
        node: summoner_project::schema::NodeConfig,
    },
    RemoveDevice {
        target: DeviceTarget,
        node_idx: usize,
    },
    MoveDevice {
        target: DeviceTarget,
        from_idx: usize,
        to_idx: usize,
    },
    DuplicateDevice {
        target: DeviceTarget,
        node_idx: usize,
    },
    ResetDeviceParams {
        target: DeviceTarget,
        node_idx: usize,
    },
    SetDeviceSamplePath {
        target: DeviceTarget,
        node_idx: usize,
        path: Option<String>,
    },
    SetDevicePluginState {
        target: DeviceTarget,
        node_idx: usize,
        plugin_state: Option<summoner_project::schema::PluginStateConfig>,
    },
    AddTrackConnection {
        track_id: u64,
        from_node: usize,
        from_port: usize,
        to_node: usize,
        to_port: usize,
    },
    RemoveTrackConnection {
        track_id: u64,
        conn_idx: usize,
    },
    SetTrackConnections {
        track_id: u64,
        connections: Vec<summoner_project::schema::ConnectionConfig>,
    },
    ApplyTrackGraphPreset {
        track_id: u64,
        parallel: bool,
    },
    ImportDevicePackage {
        target: DeviceTarget,
        nodes: Vec<summoner_project::schema::NodeConfig>,
        connections: Vec<summoner_project::schema::ConnectionConfig>,
    },
    RandomizeDeviceParams {
        target: DeviceTarget,
        node_idx: usize,
        amount: f32,
        seed: u64,
    },
    SetDeviceParam {
        target: DeviceTarget,
        node_idx: usize,
        param: String,
        value: f32,
    },
    RemoveDeviceParam {
        target: DeviceTarget,
        node_idx: usize,
        param: String,
    },
    SetParamModulation {
        dest_track_id: u64,
        dest_node_idx: usize,
        param_id: String,
        source_track_id: Option<u64>,
        min: f32,
        max: f32,
        depth: f32,
        inverted: bool,
        mode: summoner_project::schema::ModulationLinkMode,
    },
    AddMacro {
        name: String,
    },
    RenameMacro {
        macro_idx: usize,
        name: String,
    },
    RemoveMacro {
        macro_idx: usize,
    },
    SetMacroValue {
        macro_idx: usize,
        value: f32,
    },
    BindMacroTarget {
        macro_idx: usize,
        track_id: u64,
        node_idx: usize,
        param_id: String,
        min: f32,
        max: f32,
        inverted: bool,
    },
    UnbindMacroTarget {
        macro_idx: usize,
        track_id: u64,
        node_idx: usize,
        param_id: String,
    },
    UpsertMidiMapping {
        channel: u8,
        cc: u8,
        track_id: Option<u64>,
        param_id: String,
        min_val: f32,
        max_val: f32,
    },
    RemoveMidiMapping {
        index: usize,
    },

    // Session
    ApplyArticulationGesture {
        track_id: u64,
        clip_idx: usize,
        preset: crate::session_articulation::ArticulationGesturePreset,
    },
    ClearClipArticulationLocks {
        track_id: u64,
        clip_idx: usize,
    },
    SetTrackKeyswitches {
        track_id: u64,
        keyswitches: Vec<summoner_project::schema::KeyswitchConfig>,
    },
    ToggleStepChordNote {
        track_id: u64,
        clip_idx: usize,
        step_idx: usize,
        note: f64,
    },
    ApplyClipChordVoicing {
        track_id: u64,
        clip_idx: usize,
        preset: crate::session_chords::ChordVoicingPreset,
    },
    ApplyClipVoiceLeading {
        track_id: u64,
        clip_idx: usize,
        op: crate::session_chords::VoiceLeadingOp,
    },
    ApplyLaneCurve {
        track_id: u64,
        clip_idx: usize,
        target: crate::session_chords::LaneTarget,
        start_step: usize,
        end_step: usize,
        start_val: f32,
        end_val: f32,
        shape: crate::session_chords::LaneCurveShape,
    },
    TransformSelectedSteps {
        track_id: u64,
        clip_idx: usize,
        step_indices: Vec<usize>,
        semitone_delta: i32,
        step_shift: isize,
        copy: bool,
        gate_scale: f32,
        micro_delta: i32,
        velocity_ramp: Option<(f32, f32)>,
        delete: bool,
    },
    MigrateProjectSchema,
    NormalizeProjectOrder,
    RestoreProjectSnapshot(Box<ProjectConfig>),
    LoadProject {
        project: Box<ProjectConfig>,
        path: Option<PathBuf>,
    },
}

impl Command {
    /// Returns a coalescing key for continuous drag edits so dragging a slider
    /// creates a single undo snapshot instead of one per frame.
    pub fn coalesce_key(&self) -> Option<String> {
        match self {
            Command::SetBpm(_) => Some("transport.bpm".to_string()),
            Command::SetProjectMetadata { .. } => Some("project.meta".to_string()),
            Command::SetMasterTrimDb(_) => Some("transport.trim".to_string()),
            Command::SetMasterTuneCents(_) => Some("transport.tune".to_string()),
            Command::SetLoopRange { .. } => Some("transport.loop_range".to_string()),
            Command::SetTrackGain { track_id, .. } => Some(format!("track.{track_id}.gain")),
            Command::SetTrackPan { track_id, .. } => Some(format!("track.{track_id}.pan")),
            Command::SetTrackStereoWidth { track_id, .. } => {
                Some(format!("track.{track_id}.width"))
            }
            Command::SetTrackFilters { track_id, .. } => Some(format!("track.{track_id}.filters")),
            Command::SetTrackTrimDb { track_id, .. } => Some(format!("track.{track_id}.trim_db")),
            Command::SetTrackTranspose { track_id, .. } => {
                Some(format!("track.{track_id}.transpose"))
            }
            Command::SetTrackTuning { track_id, .. } => Some(format!("track.{track_id}.tuning")),
            Command::SetTrackComments { track_id, .. } => Some(format!("track.{track_id}.notes")),
            Command::SetTrackSend {
                source_track_id,
                target_return_id,
                ..
            } => Some(format!("send.{source_track_id}.{target_return_id}")),
            Command::MorphMixerSnapshots { .. } => Some("mixer.morph".to_string()),
            Command::SetTrackSidechain { dest_track_id, .. } => Some(format!("sc.{dest_track_id}")),
            Command::SetAudioClipProps {
                track_id, clip_idx, ..
            } => Some(format!("aclip.{track_id}.{clip_idx}")),
            Command::SetAudioClipTiming {
                track_id, clip_idx, ..
            } => Some(format!("aclip.{track_id}.{clip_idx}.timing")),
            Command::SetAudioClipWarp {
                track_id, clip_idx, ..
            } => Some(format!("aclip.{track_id}.{clip_idx}.warp")),
            Command::SetAudioClipPlayback {
                track_id, clip_idx, ..
            } => Some(format!("aclip.{track_id}.{clip_idx}.play")),
            Command::SetAudioClipLoopAndCurves {
                track_id, clip_idx, ..
            } => Some(format!("aclip.{track_id}.{clip_idx}.loop")),
            Command::SetAudioClipStretchAndOffset {
                track_id, clip_idx, ..
            } => Some(format!("aclip.{track_id}.{clip_idx}.str")),
            Command::SetAudioClipWarpMarkers {
                track_id, clip_idx, ..
            } => Some(format!("aclip.{track_id}.{clip_idx}.wmark")),
            Command::SetAudioClipGainEnvelope {
                track_id, clip_idx, ..
            } => Some(format!("aclip.{track_id}.{clip_idx}.genv")),
            Command::SetClipTiming {
                track_id, clip_idx, ..
            } => Some(format!("clip.{track_id}.{clip_idx}.timing")),
            Command::SetClipFx {
                track_id, clip_idx, ..
            } => Some(format!("clip.{track_id}.{clip_idx}.fx")),
            Command::SetClipSwing {
                track_id, clip_idx, ..
            } => Some(format!("clip.{track_id}.{clip_idx}.swing")),
            Command::SetClipTimeStretch {
                track_id, clip_idx, ..
            } => Some(format!("clip.{track_id}.{clip_idx}.stretch")),
            Command::SetClipGainAndPitch {
                track_id, clip_idx, ..
            } => Some(format!("clip.{track_id}.{clip_idx}.gp")),
            Command::SetClipTrim {
                track_id, clip_idx, ..
            } => Some(format!("clip.{track_id}.{clip_idx}.trim")),
            Command::SetStepNote {
                track_id,
                clip_idx,
                step_idx,
                ..
            } => Some(format!("step.{track_id}.{clip_idx}.{step_idx}.note")),
            Command::SetStepVelocity {
                track_id,
                clip_idx,
                step_idx,
                ..
            } => Some(format!("step.{track_id}.{clip_idx}.{step_idx}.vel")),
            Command::SetStepGate {
                track_id,
                clip_idx,
                step_idx,
                ..
            } => Some(format!("step.{track_id}.{clip_idx}.{step_idx}.gate")),
            Command::SetStepProbability {
                track_id,
                clip_idx,
                step_idx,
                ..
            } => Some(format!("step.{track_id}.{clip_idx}.{step_idx}.prob")),
            Command::SetStepMicroShift {
                track_id,
                clip_idx,
                step_idx,
                ..
            } => Some(format!("step.{track_id}.{clip_idx}.{step_idx}.micro")),
            Command::SetStepPitchOffset {
                track_id,
                clip_idx,
                step_idx,
                ..
            } => Some(format!("step.{track_id}.{clip_idx}.{step_idx}.bend")),
            Command::SetStepParamLock {
                track_id,
                clip_idx,
                step_idx,
                param,
                ..
            } => Some(format!(
                "step.{track_id}.{clip_idx}.{step_idx}.plock.{param}"
            )),
            Command::SetStepActive {
                track_id, clip_idx, ..
            } => Some(format!("paint.{track_id}.{clip_idx}")),
            Command::UpsertAutomationPoint {
                track_id,
                node_idx,
                param_id,
                ..
            } => Some(format!("auto.{track_id}.{node_idx:?}.{param_id}")),
            Command::SetAutomationPointTension {
                track_id,
                node_idx,
                param_id,
                event_idx,
                ..
            } => Some(format!(
                "auto.tension.{track_id}.{node_idx:?}.{param_id}.{event_idx}"
            )),
            Command::SetDeviceParam {
                target,
                node_idx,
                param,
                ..
            } => Some(format!("dev.{}.{node_idx}.{param}", target.key())),
            Command::SetParamModulation {
                dest_track_id,
                dest_node_idx,
                param_id,
                ..
            } => Some(format!("mod.{dest_track_id}.{dest_node_idx}.{param_id}")),
            Command::SetTrackFineTuneCents { track_id, .. } => {
                Some(format!("track.{track_id}.finetune"))
            }
            Command::MoveMarker { index, .. } => Some(format!("marker.move.{index}")),
            Command::UpdateLuaScript { index, .. } => Some(format!("lua.script.{index}")),
            Command::SetMacroValue { macro_idx, .. } => Some(format!("macro.{macro_idx}.val")),
            _ => None,
        }
    }
}
