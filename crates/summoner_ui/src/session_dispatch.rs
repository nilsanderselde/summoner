// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Command dispatch routing `Command` variants to domain mutation helpers.

use crate::command::Command;
use summoner_project::schema::ProjectConfig;

pub(crate) fn apply_command(project: &mut ProjectConfig, cmd: Command) -> bool {
    match cmd {
        Command::LoadProject { .. } => false,
        Command::RenameProject(name) => crate::session_auto::rename_project(project, name),
        Command::SetTimeSignature(sig) => crate::session_auto::set_time_signature(project, sig),
        Command::SetBpm(bpm) => crate::session_tracks::set_bpm(project, bpm),
        Command::SetSampleRate(sr) => crate::session_tracks::set_sample_rate(project, sr),
        Command::SetLoopEnabled(en) => crate::session_tracks::set_loop_enabled(project, en),
        Command::SetLoopRange { start, end } => {
            crate::session_tracks::set_loop_range(project, start, end)
        }
        Command::SetMasterTrimDb(db) => crate::session_tracks::set_master_trim_db(project, db),
        Command::SetMasterTuneCents(cents) => {
            crate::session_tracks::set_master_tune_cents(project, cents)
        }
        Command::SetReferenceTrack(track_id) => {
            crate::session_routing::set_reference_track(project, track_id)
        }
        Command::ToggleReferenceAb => crate::session_routing::toggle_reference_ab(project),
        Command::AddTrack { name, instrument } => {
            crate::session_tracks::add_track(project, name, instrument)
        }
        Command::AddReturnTrack { name, effect_kind } => {
            crate::session_auto::add_return_track(project, name, effect_kind)
        }
        Command::AddBusTrack { name } => crate::session_routing::add_bus_track(project, name),
        Command::AddVcaTrack { name, group } => {
            crate::session_routing::add_vca_track(project, name, group)
        }
        Command::AddFolderTrack { name } => crate::session_routing::add_folder_track(project, name),
        Command::SetTrackParentFolder {
            track_id,
            parent_folder_id,
        } => crate::session_routing::set_track_parent_folder(project, track_id, parent_folder_id),
        Command::SetTrackVcaGroup { track_id, group } => {
            crate::session_routing::set_track_vca_group(project, track_id, group)
        }
        Command::SetTrackSoloMode { track_id, mode } => {
            crate::session_routing::set_track_solo_mode(project, track_id, mode)
        }
        Command::SetTrackBusTarget {
            track_id,
            bus_target,
        } => crate::session_routing::set_track_bus_target(project, track_id, bus_target),
        Command::ToggleTrackFreeze { track_id } => {
            crate::session_routing::toggle_track_freeze(project, track_id)
        }
        Command::ImportAudioClip {
            track_id,
            file_path,
            name,
            start_beat,
            duration_beats,
        } => crate::session_routing::import_audio_clip(
            project,
            track_id,
            file_path,
            name,
            start_beat,
            duration_beats,
        ),
        Command::RemoveAudioClip { track_id, clip_idx } => {
            crate::session_routing::remove_audio_clip(project, track_id, clip_idx)
        }
        Command::SetAudioClipProps {
            track_id,
            clip_idx,
            gain,
            pitch_shift_semitones,
            harmonize_to_project_scale,
        } => crate::session_routing::set_audio_clip_props(
            project,
            track_id,
            clip_idx,
            gain,
            pitch_shift_semitones,
            harmonize_to_project_scale,
        ),
        Command::SetAudioClipTiming {
            track_id,
            clip_idx,
            start_beat,
            duration_beats,
        } => crate::session_routing::set_audio_clip_timing(
            project,
            track_id,
            clip_idx,
            start_beat,
            duration_beats,
        ),
        Command::SetAudioClipWarp {
            track_id,
            clip_idx,
            warp_enabled,
            warp_mode,
            formant_shift_semitones,
            warp_grain_ms,
            warp_flux,
        } => crate::session_routing::set_audio_clip_warp(
            project,
            track_id,
            clip_idx,
            warp_enabled,
            warp_mode,
            formant_shift_semitones,
            warp_grain_ms,
            warp_flux,
        ),
        Command::SetAudioClipPlayback {
            track_id,
            clip_idx,
            pan,
            fade_in_beats,
            fade_out_beats,
            is_reversed,
            muted,
        } => crate::session_routing::set_audio_clip_playback(
            project,
            track_id,
            clip_idx,
            pan,
            fade_in_beats,
            fade_out_beats,
            is_reversed,
            muted,
        ),
        Command::SetAudioClipLoopAndCurves {
            track_id,
            clip_idx,
            loop_enabled,
            loop_length_beats,
            fade_in_curve,
            fade_out_curve,
        } => crate::session_routing::set_audio_clip_loop_and_curves(
            project,
            track_id,
            clip_idx,
            loop_enabled,
            loop_length_beats,
            fade_in_curve,
            fade_out_curve,
        ),
        Command::SetAudioClipStretchAndOffset {
            track_id,
            clip_idx,
            time_stretch_ratio,
            offset_beats,
        } => crate::session_routing::set_audio_clip_stretch_and_offset(
            project,
            track_id,
            clip_idx,
            time_stretch_ratio,
            offset_beats,
        ),
        Command::AutoSliceAudioClip {
            track_id,
            clip_idx,
            threshold,
            mode,
        } => {
            crate::session_audio_ops::auto_slice_clip(project, track_id, clip_idx, threshold, mode)
        }
        Command::StemSplitAudioClip {
            track_id,
            clip_idx,
            output_dir,
        } => crate::session_audio_ops::stem_split_clip(
            project,
            track_id,
            clip_idx,
            output_dir.as_deref(),
        ),
        Command::SetAudioClipWarpMarkers {
            track_id,
            clip_idx,
            warp_markers,
        } => crate::session_audio_ops::set_audio_clip_warp_markers(
            project,
            track_id,
            clip_idx,
            warp_markers,
        ),
        Command::QuantizeAudioClipWarpMarkers {
            track_id,
            clip_idx,
            grid_beats,
            strength,
        } => crate::session_audio_ops::quantize_audio_clip_warp_markers(
            project, track_id, clip_idx, grid_beats, strength,
        ),
        Command::SliceAudioClipAtWarpMarkers { track_id, clip_idx } => {
            crate::session_audio_ops::slice_audio_clip_at_warp_markers(project, track_id, clip_idx)
        }
        Command::SetAudioClipGainEnvelope {
            track_id,
            clip_idx,
            points,
        } => crate::session_audio_ops::set_audio_clip_gain_envelope(
            project, track_id, clip_idx, points,
        ),
        Command::CrossfadeAudioClips {
            track_id,
            clip_a_idx,
            clip_b_idx,
            crossfade_beats,
        } => crate::session_audio_ops::crossfade_audio_clips(
            project,
            track_id,
            clip_a_idx,
            clip_b_idx,
            crossfade_beats,
        ),
        Command::SetAudioClipLane {
            track_id,
            clip_idx,
            lane_index,
        } => crate::session_audio_ops::set_audio_clip_lane(project, track_id, clip_idx, lane_index),
        Command::UpsertTrackArrangerLane {
            track_id,
            lane_index,
            name,
            muted,
            soloed,
        } => crate::session_audio_ops::upsert_track_arranger_lane(
            project, track_id, lane_index, name, muted, soloed,
        ),
        Command::RemoveTrackArrangerLane {
            track_id,
            lane_index,
        } => crate::session_audio_ops::remove_track_arranger_lane(project, track_id, lane_index),
        Command::ActivateOnlyArrangerLane {
            track_id,
            lane_index,
        } => crate::session_audio_ops::activate_only_arranger_lane(project, track_id, lane_index),
        Command::CreateRecordTakePass {
            track_id,
            name,
            start_beat,
            duration_beats,
            file_path,
        } => crate::session_audio_ops::create_record_take_pass(
            project,
            track_id,
            name,
            start_beat,
            duration_beats,
            file_path,
        ),
        Command::SetTrackSend {
            source_track_id,
            target_return_id,
            amount,
        } => {
            crate::session_auto::set_track_send(project, source_track_id, target_return_id, amount)
        }
        Command::ToggleTrackSendPreFader {
            source_track_id,
            target_return_id,
        } => crate::session_auto::toggle_track_send_pre_fader(
            project,
            source_track_id,
            target_return_id,
        ),
        Command::ToggleTrackSendMute {
            source_track_id,
            target_return_id,
        } => {
            crate::session_auto::toggle_track_send_mute(project, source_track_id, target_return_id)
        }
        Command::SetTrackMuteGroup { track_id, group } => {
            crate::session_auto::set_track_mute_group(project, track_id, group)
        }
        Command::ToggleTrackDcBlock { track_id } => {
            crate::session_auto::toggle_track_dc_block(project, track_id)
        }
        Command::ToggleTrackSoloSafe { track_id } => {
            crate::session_auto::toggle_track_solo_safe(project, track_id)
        }
        Command::ToggleTrackInputMonitoring { track_id } => {
            crate::session_tracks::toggle_track_input_monitoring(project, track_id)
        }
        Command::ToggleTrackInputEcho { track_id } => {
            crate::session_tracks::toggle_track_input_echo(project, track_id)
        }
        Command::SetTrackHardwareIo {
            track_id,
            input_channels,
            output_channels,
        } => crate::session_tracks::set_track_hardware_io(
            project,
            track_id,
            input_channels,
            output_channels,
        ),
        Command::ToggleTrackAutomationEnabled { track_id } => {
            crate::session_tracks::toggle_track_automation_enabled(project, track_id)
        }
        Command::SetTrackSidechain {
            dest_track_id,
            source_track_id,
            threshold_db,
            ratio,
            release_ms,
            route_to_aux_input,
        } => crate::session_auto::set_track_sidechain(
            project,
            dest_track_id,
            source_track_id,
            threshold_db,
            ratio,
            release_ms,
            route_to_aux_input,
        ),
        Command::DuplicateTrack { track_id } => {
            crate::session_auto::duplicate_track(project, track_id)
        }
        Command::MoveTrack { from_idx, to_idx } => {
            crate::session_auto::move_track(project, from_idx, to_idx)
        }
        Command::RemoveTrack { track_id } => crate::session_tracks::remove_track(project, track_id),
        Command::RenameTrack { track_id, name } => {
            crate::session_tracks::rename_track(project, track_id, name)
        }
        Command::SetTrackGain { track_id, gain } => {
            crate::session_tracks::set_track_gain(project, track_id, gain)
        }
        Command::SetTrackPan { track_id, pan } => {
            crate::session_tracks::set_track_pan(project, track_id, pan)
        }
        Command::ToggleTrackMute { track_id } => {
            crate::session_tracks::toggle_track_mute(project, track_id)
        }
        Command::ToggleTrackSolo { track_id } => {
            crate::session_tracks::toggle_track_solo(project, track_id)
        }
        Command::ClearAllMutes => crate::session_auto::clear_all_mutes(project),
        Command::ClearAllSolos => crate::session_auto::clear_all_solos(project),
        Command::ApplyMixerSnapshot(snapshot) => {
            crate::session_routing::apply_mixer_snapshot(project, &snapshot)
        }
        Command::MorphMixerSnapshots { a, b, t } => {
            crate::session_routing::morph_mixer_snapshots(project, &a, &b, t)
        }
        Command::SetTrackStereoWidth { track_id, width } => {
            crate::session_auto::set_track_stereo_width(project, track_id, width)
        }
        Command::ToggleTrackPhaseFlip { track_id } => {
            crate::session_auto::toggle_track_phase_flip(project, track_id)
        }
        Command::SetTrackFilters {
            track_id,
            low_cut_hz,
            high_cut_hz,
        } => crate::session_auto::set_track_filters(project, track_id, low_cut_hz, high_cut_hz),
        Command::SetTrackTrimDb {
            track_id,
            input_gain_db,
            output_gain_db,
        } => crate::session_routing::set_track_trim_db(
            project,
            track_id,
            input_gain_db,
            output_gain_db,
        ),
        Command::SetTrackPanLaw { track_id, pan_law } => {
            crate::session_routing::set_track_pan_law(project, track_id, pan_law)
        }
        Command::SetTrackComments { track_id, comments } => {
            crate::session_routing::set_track_comments(project, track_id, comments)
        }
        Command::SetTrackMidiChannel { track_id, channel } => {
            crate::session_routing::set_track_midi_channel(project, track_id, channel)
        }
        Command::CycleTrackColor { track_id } => {
            crate::session_auto::cycle_track_color(project, track_id)
        }
        Command::AddChordEvent {
            beat,
            duration_beats,
            root_note,
            quality,
        } => crate::session_timeline::add_chord_event(
            project,
            beat,
            duration_beats,
            root_note,
            quality,
        ),
        Command::RemoveChordEvent { index } => {
            crate::session_timeline::remove_chord_event(project, index)
        }
        Command::ApplyChordProgression {
            root_note,
            chords,
            bar_beats,
        } => {
            crate::session_timeline::apply_chord_progression(project, root_note, chords, bar_beats)
        }
        Command::ClearChordTrack => crate::session_timeline::clear_chord_track(project),
        Command::SetTrackHarmony {
            track_id,
            root_note,
            scale_type,
            scale_lock,
        } => crate::session_tracks::set_track_harmony(
            project, track_id, root_note, scale_type, scale_lock,
        ),
        Command::ApplyHarmonyToAllTracks {
            root_note,
            scale_type,
            scale_lock,
        } => crate::session_tracks::apply_harmony_to_all_tracks(
            project, root_note, scale_type, scale_lock,
        ),
        Command::SetTrackFollowChords { track_id, follow } => {
            crate::session_auto::set_track_follow_chords(project, track_id, follow)
        }
        Command::SetTrackTranspose {
            track_id,
            semitones,
        } => crate::session_auto::set_track_transpose(project, track_id, semitones),
        Command::AddMarker { name, beat } => {
            crate::session_timeline::add_marker(project, name, beat)
        }
        Command::RemoveMarker { index } => crate::session_timeline::remove_marker(project, index),
        Command::MoveMarker { index, beat } => {
            crate::session_timeline::move_marker(project, index, beat)
        }
        Command::RenameMarker { index, name } => {
            crate::session_timeline::rename_marker(project, index, name)
        }
        Command::ClearMarkers => crate::session_timeline::clear_markers(project),
        Command::UpsertKeyPoint {
            beat,
            root_note,
            scale_type,
        } => crate::session_timeline::upsert_key_point(project, beat, root_note, scale_type),
        Command::RemoveKeyPoint { index } => {
            crate::session_timeline::remove_key_point(project, index)
        }
        Command::ClearKeyPoints => crate::session_timeline::clear_key_points(project),
        Command::UpsertTempoPoint {
            beat,
            bpm,
            ramp_length_beats,
        } => crate::session_timeline::upsert_tempo_point(project, beat, bpm, ramp_length_beats),
        Command::RemoveTempoPoint { index } => {
            crate::session_timeline::remove_tempo_point(project, index)
        }
        Command::ClearTempoPoints => crate::session_timeline::clear_tempo_points(project),
        Command::UpsertMeterPoint {
            beat,
            numerator,
            denominator,
        } => crate::session_timeline::upsert_meter_point(project, beat, numerator, denominator),
        Command::RemoveMeterPoint { index } => {
            crate::session_timeline::remove_meter_point(project, index)
        }
        Command::ClearMeterPoints => crate::session_timeline::clear_meter_points(project),
        Command::SetProjectMetadata {
            genre,
            key,
            tags,
            notes,
        } => crate::session_auto::set_project_metadata(project, genre, key, tags, notes),
        Command::SetTrackTuning {
            track_id,
            edo,
            root_hz,
        } => crate::session_tracks::set_track_tuning(project, track_id, edo, root_hz),
        Command::SetTrackTuningPreset {
            track_id,
            edo,
            scl_path,
            root_hz,
        } => {
            crate::session_auto::set_track_tuning_preset(project, track_id, edo, scl_path, root_hz)
        }
        Command::SetTrackVoiceMode { track_id, mode } => {
            crate::session_tracks::set_track_voice_mode(project, track_id, mode)
        }
        Command::AddClip {
            track_id,
            start_beat,
            steps,
            step_division,
        } => crate::session_clips::add_clip(project, track_id, start_beat, steps, step_division),
        Command::DuplicateClip { track_id, clip_idx } => {
            crate::session_clips::duplicate_clip(project, track_id, clip_idx)
        }
        Command::RemoveClip { track_id, clip_idx } => {
            crate::session_clips::remove_clip(project, track_id, clip_idx)
        }
        Command::SetClipTiming {
            track_id,
            clip_idx,
            start_beat,
            step_division,
        } => crate::session_clips::set_clip_timing(
            project,
            track_id,
            clip_idx,
            start_beat,
            step_division,
        ),
        Command::ResizeClipSteps {
            track_id,
            clip_idx,
            num_steps,
        } => crate::session_clips::resize_clip_steps(project, track_id, clip_idx, num_steps),
        Command::ToggleStep {
            track_id,
            clip_idx,
            step_idx,
        } => crate::session_clips::toggle_step(project, track_id, clip_idx, step_idx),
        Command::ToggleStepMute {
            track_id,
            clip_idx,
            step_idx,
        } => crate::session_clips::toggle_step_mute(project, track_id, clip_idx, step_idx),
        Command::SetStepNote {
            track_id,
            clip_idx,
            step_idx,
            note,
        } => crate::session_clips::set_step_note(project, track_id, clip_idx, step_idx, note),
        Command::SetStepVelocity {
            track_id,
            clip_idx,
            step_idx,
            velocity,
        } => {
            crate::session_clips::set_step_velocity(project, track_id, clip_idx, step_idx, velocity)
        }
        Command::SetStepGate {
            track_id,
            clip_idx,
            step_idx,
            gate,
        } => crate::session_clips::set_step_gate(project, track_id, clip_idx, step_idx, gate),
        Command::SetStepProbability {
            track_id,
            clip_idx,
            step_idx,
            probability,
        } => crate::session_auto::set_step_probability(
            project,
            track_id,
            clip_idx,
            step_idx,
            probability,
        ),
        Command::SetStepRatchet {
            track_id,
            clip_idx,
            step_idx,
            ratchet,
        } => crate::session_auto::set_step_ratchet(project, track_id, clip_idx, step_idx, ratchet),
        Command::UpsertAutomationPoint {
            track_id,
            node_idx,
            param_id,
            beat,
            value,
            curve,
        } => crate::session_auto::upsert_point(
            project, track_id, node_idx, &param_id, beat, value, curve,
        ),
        Command::RemoveAutomationPoint {
            track_id,
            node_idx,
            param_id,
            event_idx,
        } => crate::session_auto::remove_point(project, track_id, node_idx, &param_id, event_idx),
        Command::SetAutomationPointTension {
            track_id,
            node_idx,
            param_id,
            event_idx,
            tension,
        } => crate::session_auto::set_point_tension(
            project, track_id, node_idx, &param_id, event_idx, tension,
        ),
        Command::TransformAutomationPoints {
            track_id,
            node_idx,
            param_id,
            indices,
            beat_delta,
            value_delta,
            value_scale,
            min,
            max,
            delete,
        } => crate::session_auto::transform_points(
            project,
            track_id,
            node_idx,
            &param_id,
            &indices,
            beat_delta,
            value_delta,
            value_scale,
            min,
            max,
            delete,
        ),
        Command::ClearAutomationLane {
            track_id,
            node_idx,
            param_id,
        } => crate::session_auto::clear_lane(project, track_id, node_idx, &param_id),
        Command::InvertAutomationLane {
            track_id,
            node_idx,
            param_id,
            min,
            max,
        } => crate::session_auto::invert_lane(project, track_id, node_idx, &param_id, min, max),
        Command::ApplyAutomationFade {
            track_id,
            node_idx,
            param_id,
            start_beat,
            end_beat,
            from_value,
            to_value,
            curve,
        } => crate::session_auto::apply_fade(
            project, track_id, node_idx, &param_id, start_beat, end_beat, from_value, to_value,
            curve,
        ),
        Command::ApplyAutomationShape {
            track_id,
            node_idx,
            param_id,
            start_beat,
            end_beat,
            min,
            max,
            shape,
            seed,
        } => crate::session_auto::apply_shape(
            project, track_id, node_idx, &param_id, start_beat, end_beat, min, max, shape, seed,
        ),
        Command::AddDevice { target, kind } => {
            crate::session_devices::add_device(project, target, kind)
        }
        Command::InsertDeviceNode { target, node } => {
            crate::session_devices::insert_device_node(project, target, node)
        }
        Command::RemoveDevice { target, node_idx } => {
            crate::session_devices::remove_device(project, target, node_idx)
        }
        Command::MoveDevice {
            target,
            from_idx,
            to_idx,
        } => crate::session_devices::move_device(project, target, from_idx, to_idx),
        Command::DuplicateDevice { target, node_idx } => {
            crate::session_devices::duplicate_device(project, target, node_idx)
        }
        Command::ResetDeviceParams { target, node_idx } => {
            crate::session_devices::reset_device_params(project, target, node_idx)
        }
        Command::SetDeviceSamplePath {
            target,
            node_idx,
            path,
        } => crate::session_devices::set_device_sample_path(project, target, node_idx, path),
        Command::SetDevicePluginState {
            target,
            node_idx,
            plugin_state,
        } => {
            crate::session_devices::set_device_plugin_state(project, target, node_idx, plugin_state)
        }
        Command::AddTrackConnection {
            track_id,
            from_node,
            from_port,
            to_node,
            to_port,
        } => crate::session_graph::add_track_connection(
            project, track_id, from_node, from_port, to_node, to_port,
        ),
        Command::RemoveTrackConnection { track_id, conn_idx } => {
            crate::session_graph::remove_track_connection(project, track_id, conn_idx)
        }
        Command::SetTrackConnections {
            track_id,
            connections,
        } => crate::session_graph::set_track_connections(project, track_id, connections),
        Command::ApplyTrackGraphPreset { track_id, parallel } => {
            crate::session_graph::apply_track_graph_preset(project, track_id, parallel)
        }
        Command::ImportDevicePackage {
            target,
            nodes,
            connections,
        } => crate::session_graph::import_device_package_into_target(
            project,
            target,
            nodes,
            connections,
        ),
        Command::RandomizeDeviceParams {
            target,
            node_idx,
            amount,
            seed,
        } => {
            crate::session_devices::randomize_device_params(project, target, node_idx, amount, seed)
        }
        Command::SetDeviceParam {
            target,
            node_idx,
            param,
            value,
        } => crate::session_devices::set_device_param(project, target, node_idx, param, value),
        Command::RemoveDeviceParam {
            target,
            node_idx,
            param,
        } => crate::session_devices::remove_device_param(project, target, node_idx, param),
        Command::SetParamModulation {
            dest_track_id,
            dest_node_idx,
            param_id,
            source_track_id,
            min,
            max,
            depth,
            inverted,
            mode,
        } => crate::session_routing::set_param_modulation(
            project,
            dest_track_id,
            dest_node_idx,
            param_id,
            source_track_id,
            min,
            max,
            depth,
            inverted,
            mode,
        ),
        Command::AddMacro { name } => crate::session_routing::add_macro(project, name),
        Command::RenameMacro { macro_idx, name } => {
            crate::session_routing::rename_macro(project, macro_idx, name)
        }
        Command::RemoveMacro { macro_idx } => {
            crate::session_routing::remove_macro(project, macro_idx)
        }
        Command::SetMacroValue { macro_idx, value } => {
            crate::session_routing::set_macro_value(project, macro_idx, value)
        }
        Command::BindMacroTarget {
            macro_idx,
            track_id,
            node_idx,
            param_id,
            min,
            max,
            inverted,
        } => crate::session_routing::bind_macro_target(
            project, macro_idx, track_id, node_idx, param_id, min, max, inverted,
        ),
        Command::UnbindMacroTarget {
            macro_idx,
            track_id,
            node_idx,
            param_id,
        } => crate::session_routing::unbind_macro_target(
            project, macro_idx, track_id, node_idx, param_id,
        ),
        Command::UpsertMidiMapping {
            channel,
            cc,
            track_id,
            param_id,
            min_val,
            max_val,
        } => crate::session_routing::upsert_midi_mapping(
            project, channel, cc, track_id, param_id, min_val, max_val,
        ),
        Command::RemoveMidiMapping { index } => {
            crate::session_routing::remove_midi_mapping(project, index)
        }
        Command::SetStepActive {
            track_id,
            clip_idx,
            step_idx,
            active,
        } => crate::session_clips::set_step_active(project, track_id, clip_idx, step_idx, active),
        Command::ClearClipSteps { track_id, clip_idx } => {
            crate::session_clips::clear_clip_steps(project, track_id, clip_idx)
        }
        Command::UnmuteAllClipSteps { track_id, clip_idx } => {
            crate::session_clips::unmute_all_clip_steps(project, track_id, clip_idx)
        }
        Command::TransposeClip {
            track_id,
            clip_idx,
            semitones,
        } => crate::session_clips::transpose_clip(project, track_id, clip_idx, semitones),
        Command::TransposeClipDiatonic {
            track_id,
            clip_idx,
            degrees,
        } => crate::session_clips::transpose_clip_diatonic(project, track_id, clip_idx, degrees),
        Command::RotateClipSteps {
            track_id,
            clip_idx,
            delta,
        } => crate::session_clips::rotate_clip_steps(project, track_id, clip_idx, delta),
        Command::GeneratePattern {
            track_id,
            clip_idx,
            preset,
        } => crate::session_clips::generate_pattern(project, track_id, clip_idx, preset),
        Command::ApplyVelocityShape {
            track_id,
            clip_idx,
            shape,
        } => crate::session_clips::apply_velocity_shape(project, track_id, clip_idx, shape),
        Command::GenerateEuclidean {
            track_id,
            clip_idx,
            pulses,
            rotation,
        } => {
            crate::session_clips::generate_euclidean(project, track_id, clip_idx, pulses, rotation)
        }
        Command::RandomizeClip {
            track_id,
            clip_idx,
            seed,
        } => crate::session_auto::randomize_clip(project, track_id, clip_idx, seed),
        Command::DoubleClip { track_id, clip_idx } => {
            crate::session_auto::double_clip(project, track_id, clip_idx)
        }
        Command::SplitClip { track_id, clip_idx } => {
            crate::session_clips::split_clip(project, track_id, clip_idx)
        }
        Command::DuplicateClipToNextBar { track_id, clip_idx } => {
            crate::session_clips::duplicate_clip_to_next_bar(project, track_id, clip_idx)
        }
        Command::ReverseClip { track_id, clip_idx } => {
            crate::session_auto::reverse_clip(project, track_id, clip_idx)
        }
        Command::InvertClipPitch { track_id, clip_idx } => {
            crate::session_clips::invert_clip_pitch(project, track_id, clip_idx)
        }
        Command::HumanizeClip {
            track_id,
            clip_idx,
            seed,
        } => crate::session_auto::humanize_clip(project, track_id, clip_idx, seed),
        Command::SetStepMicroShift {
            track_id,
            clip_idx,
            step_idx,
            micro_shift,
        } => crate::session_auto::set_step_micro_shift(
            project,
            track_id,
            clip_idx,
            step_idx,
            micro_shift,
        ),
        Command::SetStepPitchOffset {
            track_id,
            clip_idx,
            step_idx,
            pitch_offset,
        } => crate::session_auto::set_step_pitch_offset(
            project,
            track_id,
            clip_idx,
            step_idx,
            pitch_offset,
        ),
        Command::SetStepParamLock {
            track_id,
            clip_idx,
            step_idx,
            param,
            value,
        } => crate::session_auto::set_step_param_lock(
            project, track_id, clip_idx, step_idx, param, value,
        ),
        Command::ClearClipParamLocks {
            track_id,
            clip_idx,
            param,
        } => crate::session_clips::clear_clip_param_locks(
            project,
            track_id,
            clip_idx,
            param.as_deref(),
        ),
        Command::SetStepMpeCurve {
            track_id,
            clip_idx,
            step_idx,
            points,
        } => {
            crate::session_clips::set_step_mpe_curve(project, track_id, clip_idx, step_idx, points)
        }
        Command::PasteClipSteps {
            track_id,
            clip_idx,
            steps,
        } => crate::session_auto::paste_clip_steps(project, track_id, clip_idx, steps),
        Command::RenameClip {
            track_id,
            clip_idx,
            name,
        } => crate::session_clips::rename_clip(project, track_id, clip_idx, name),
        Command::SetClipFx {
            track_id,
            clip_idx,
            fade_in,
            fade_out,
            is_reversed,
        } => crate::session_auto::set_clip_fx(
            project,
            track_id,
            clip_idx,
            fade_in,
            fade_out,
            is_reversed,
        ),
        Command::SetClipSwing {
            track_id,
            clip_idx,
            swing,
        } => crate::session_auto::set_clip_swing(project, track_id, clip_idx, swing),
        Command::SetClipTimeStretch {
            track_id,
            clip_idx,
            time_stretch,
        } => crate::session_clips::set_clip_time_stretch(project, track_id, clip_idx, time_stretch),
        Command::SetClipGainAndPitch {
            track_id,
            clip_idx,
            gain,
            pitch_offset,
        } => crate::session_clips::set_clip_gain_and_pitch(
            project,
            track_id,
            clip_idx,
            gain,
            pitch_offset,
        ),
        Command::SetClipTrim {
            track_id,
            clip_idx,
            trim_start,
            trim_end,
        } => crate::session_clips::set_clip_trim(project, track_id, clip_idx, trim_start, trim_end),
        Command::GenerateClipPattern {
            track_id,
            clip_idx,
            algo,
            seed,
        } => crate::session_clips::generate_clip_pattern(project, track_id, clip_idx, algo, seed),
        Command::HarmonizeTimeline {
            style,
            tonic,
            bars,
            seed,
        } => crate::session_timeline::harmonize_timeline(project, &style, tonic, bars, seed),
        Command::SuggestNextChord {
            fallback_root,
            duration_beats,
        } => {
            crate::session_timeline::append_suggested_chord(project, fallback_root, duration_beats)
        }
        Command::ThinAutomationLane {
            track_id,
            node_idx,
            param_id,
            tolerance,
        } => crate::session_auto::thin_automation_lane(
            project, track_id, node_idx, &param_id, tolerance,
        ),
        Command::ApplyDeviceChain { target, kinds } => {
            crate::session_devices::apply_device_chain(project, target, kinds)
        }
        Command::SetTrackFineTuneCents { track_id, cents } => {
            crate::session_tracks::set_track_fine_tune_cents(project, track_id, cents)
        }
        Command::SetTrackSplitAndLayers {
            track_id,
            split_key,
            layer_target_ids,
        } => crate::session_tracks::set_track_split_and_layers(
            project,
            track_id,
            split_key,
            layer_target_ids,
        ),
        Command::ToggleTrackSidechainAudition { track_id } => {
            crate::session_tracks::toggle_track_sidechain_audition(project, track_id)
        }
        Command::SetProjectTuningFile(path) => {
            crate::session_tracks::set_project_tuning_file(project, path)
        }
        Command::SetKSystemScale(scale) => {
            crate::session_tracks::set_k_system_scale(project, scale)
        }
        Command::SetLocators {
            locator_a,
            locator_b,
        } => crate::session_timeline::set_locators(project, locator_a, locator_b),
        Command::SetPunchRange {
            punch_in,
            punch_out,
        } => crate::session_timeline::set_punch_range(project, punch_in, punch_out),
        Command::SetLoopRecordComp(comp) => {
            crate::session_timeline::set_loop_record_comp(project, comp)
        }
        Command::AddLuaScript { name, script } => {
            crate::session_scripts::add_lua_script(project, name, script)
        }
        Command::UpdateLuaScript {
            index,
            name,
            script,
            bound_cc,
            bound_lane,
            sandbox_fs,
        } => crate::session_scripts::update_lua_script(
            project, index, name, script, bound_cc, bound_lane, sandbox_fs,
        ),
        Command::RemoveLuaScript { index } => {
            crate::session_scripts::remove_lua_script(project, index)
        }
        Command::SetProjectLuaState(state) => {
            crate::session_scripts::set_project_lua_state(project, state)
        }
        Command::AddProjectAsset {
            path,
            auto_slice,
            slice_threshold,
        } => crate::session_assets::add_project_asset(project, path, auto_slice, slice_threshold),
        Command::RelinkProjectAsset { index, new_path } => {
            crate::session_assets::relink_project_asset(project, index, new_path)
        }
        Command::RemoveProjectAsset { index } => {
            crate::session_assets::remove_project_asset(project, index)
        }
        Command::AddLibraryMount {
            name,
            path,
            read_only,
        } => crate::session_assets::add_library_mount(project, name, path, read_only),
        Command::RemoveLibraryMount { index } => {
            crate::session_assets::remove_library_mount(project, index)
        }
        Command::SetTrackInstrumentPreset {
            track_id,
            preset_uri,
        } => crate::session_assets::set_track_instrument_preset(project, track_id, preset_uri),
        Command::ReplaceDeviceNodes { target, nodes } => {
            crate::session_devices::replace_device_nodes(project, target, nodes)
        }
        Command::ApplyArticulationGesture {
            track_id,
            clip_idx,
            preset,
        } => crate::session_articulation::apply_articulation_gesture(
            project, track_id, clip_idx, preset,
        ),
        Command::ClearClipArticulationLocks { track_id, clip_idx } => {
            crate::session_articulation::clear_articulation_locks(project, track_id, clip_idx)
        }
        Command::SetTrackKeyswitches {
            track_id,
            keyswitches,
        } => crate::session_articulation::set_track_keyswitches(project, track_id, keyswitches),
        Command::ToggleStepChordNote {
            track_id,
            clip_idx,
            step_idx,
            note,
        } => crate::session_chords::toggle_step_chord_note(
            project, track_id, clip_idx, step_idx, note,
        ),
        Command::ApplyClipChordVoicing {
            track_id,
            clip_idx,
            preset,
        } => crate::session_chords::apply_clip_chord_voicing(project, track_id, clip_idx, preset),
        Command::ApplyClipVoiceLeading {
            track_id,
            clip_idx,
            op,
        } => crate::session_chords::apply_clip_voice_leading(project, track_id, clip_idx, op),
        Command::ApplyLaneCurve {
            track_id,
            clip_idx,
            target,
            start_step,
            end_step,
            start_val,
            end_val,
            shape,
        } => crate::session_chords::apply_lane_curve(
            project, track_id, clip_idx, &target, start_step, end_step, start_val, end_val, shape,
        ),
        Command::TransformSelectedSteps {
            track_id,
            clip_idx,
            step_indices,
            semitone_delta,
            step_shift,
            copy,
            gate_scale,
            micro_delta,
            velocity_ramp,
            delete,
        } => crate::session_chords::transform_selected_steps(
            project,
            track_id,
            clip_idx,
            &step_indices,
            semitone_delta,
            step_shift,
            copy,
            gate_scale,
            micro_delta,
            velocity_ramp,
            delete,
        ),
        Command::MigrateProjectSchema => crate::session_doctor::migrate_project_in_place(project),
        Command::NormalizeProjectOrder => {
            crate::session_doctor::normalize_project_in_place(project)
        }
        Command::RestoreProjectSnapshot(snapshot) => {
            crate::session_doctor::restore_project_snapshot(project, *snapshot)
        }
    }
}
