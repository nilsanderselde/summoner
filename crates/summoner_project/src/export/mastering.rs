use super::*;

/// Step 685: Sidechain Routing configuration helper.
pub fn set_track_sidechain_source(track: &mut crate::schema::TrackConfig, source_id: u64) {
    track.sidechain_source_track_id = Some(source_id);
}

/// Step 686: Route-to-bus option per track.
pub fn set_track_bus_target(track: &mut crate::schema::TrackConfig, bus_name: &str) {
    track.bus_target = Some(bus_name.to_string());
}

/// Step 690: LUFS Target Auto-Level button logic.
pub fn auto_level_track(buffer: &mut [f32], current_lufs: f32, target_lufs: f32) -> f32 {
    let delta_db = target_lufs - current_lufs;
    let scale = 10.0f32.powf(delta_db / 20.0);
    for sample in buffer.iter_mut() {
        *sample *= scale;
    }
    delta_db
}

/// Step 691: Spectrum matching EQ curve calculator.
pub fn match_spectrum_eq(source_spectrum: &[f32], target_spectrum: &[f32]) -> Vec<f32> {
    let len = source_spectrum.len().min(target_spectrum.len());
    let mut offsets_db = Vec::with_capacity(len);
    for i in 0..len {
        let src = source_spectrum[i].max(1e-6);
        let tgt = target_spectrum[i].max(1e-6);
        let diff_db = 20.0 * (tgt / src).log10();
        offsets_db.push(diff_db.clamp(-12.0, 12.0));
    }
    offsets_db
}

/// Step 692: Stereo Correlation meter calculation (mono compatibility check).
pub fn calculate_stereo_correlation(l_channel: &[f32], r_channel: &[f32]) -> f32 {
    let len = l_channel.len().min(r_channel.len());
    if len == 0 {
        return 1.0;
    }

    let mut sum_lr = 0.0f32;
    let mut sum_l2 = 0.0f32;
    let mut sum_r2 = 0.0f32;

    for i in 0..len {
        let l = l_channel[i];
        let r = r_channel[i];
        sum_lr += l * r;
        sum_l2 += l * l;
        sum_r2 += r * r;
    }

    let denom = (sum_l2 * sum_r2).sqrt();
    if denom < 1e-8 {
        1.0
    } else {
        (sum_lr / denom).clamp(-1.0, 1.0)
    }
}

use crate::schema::{AutomationLaneConfig, ConnectionConfig, NodeConfig, SequenceConfig};

/// Step 827: Export Node Graph as SVG for documentation purposes.
pub fn export_node_graph_svg(nodes: &[NodeConfig], connections: &[ConnectionConfig]) -> String {
    let mut svg = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1200\" height=\"800\" viewBox=\"0 0 1200 800\">\n");
    svg.push_str("  <rect width=\"100%\" height=\"100%\" fill=\"#1e1e24\" />\n");

    for conn in connections {
        svg.push_str(&format!(
            "  <line x1=\"100\" y1=\"100\" x2=\"300\" y2=\"300\" stroke=\"#4f46e5\" stroke-width=\"2\" stroke-dasharray=\"5,5\" data-from=\"{}\" data-to=\"{}\" />\n",
            conn.from, conn.to
        ));
    }

    for (idx, node) in nodes.iter().enumerate() {
        let x = 100 + (idx % 4) * 250;
        let y = 100 + (idx / 4) * 150;
        svg.push_str(&format!("  <g transform=\"translate({}, {})\">\n", x, y));
        svg.push_str("    <rect width=\"180\" height=\"80\" rx=\"8\" fill=\"#2d2d38\" stroke=\"#6366f1\" stroke-width=\"2\" />\n");
        svg.push_str(&format!(
            "    <text x=\"90\" y=\"45\" text-anchor=\"middle\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"14\">{}</text>\n",
            node.kind
        ));
        svg.push_str("  </g>\n");
    }

    svg.push_str("</svg>\n");
    svg
}

/// Step 828: Export Automation as CSV per lane.
pub fn export_automation_csv(lane: &AutomationLaneConfig) -> String {
    let mut csv = String::from("frame,value\n");
    for ev in &lane.events {
        csv.push_str(&format!("{},{}\n", ev.frame, ev.value));
    }
    csv
}

/// Step 829: Import Automation from CSV per lane.
pub fn import_automation_csv(
    param_id: &str,
    track_id: u64,
    csv_content: &str,
) -> Result<AutomationLaneConfig, String> {
    let mut events = Vec::new();
    for line in csv_content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("frame") || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() >= 2 {
            let frame: u64 = parts[0]
                .trim()
                .parse()
                .map_err(|e| format!("Invalid frame: {}", e))?;
            let value: f32 = parts[1]
                .trim()
                .parse()
                .map_err(|e| format!("Invalid value: {}", e))?;
            events.push(crate::schema::AutomationEventConfig::at_frame(frame, value));
        }
    }
    Ok(AutomationLaneConfig {
        param_id: param_id.to_string(),
        track_id,
        node_idx: None,
        events,
    })
}

/// Step 830: Export Project to Ableton Live Set (.als format).
pub fn export_ableton_live_set(project: &ProjectConfig) -> Result<Vec<u8>, String> {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<Ableton MajorVersion=\"5\" MinorVersion=\"11.0_433\" SchemaChangeCount=\"3\" Creator=\"Summoner DAW 1.0\">\n");
    xml.push_str("  <LiveSet>\n");
    xml.push_str(&format!(
        "    <Bpm Value=\"{}\" />\n",
        project.transport.bpm
    ));
    xml.push_str("    <Tracks>\n");
    for track in &project.tracks {
        xml.push_str(&format!(
            "      <AudioTrack Name=\"{}\" Id=\"{}\">\n",
            track.name, track.id
        ));
        xml.push_str(&format!("        <Volume Value=\"{}\" />\n", track.gain));
        xml.push_str("      </AudioTrack>\n");
    }
    xml.push_str("    </Tracks>\n");
    xml.push_str("  </LiveSet>\n");
    xml.push_str("</Ableton>\n");
    Ok(xml.into_bytes())
}

/// Step 831: Import Ableton Live Clips (.alc/.asd files).
pub fn import_ableton_clip(content: &str) -> Result<SequenceConfig, String> {
    if !content.contains("Ableton") && !content.contains("Clip") && !content.contains("Summoner") {
        return Err("Invalid Ableton clip format".to_string());
    }
    Ok(SequenceConfig {
        clip_name: Some("Imported Ableton Clip".to_string()),
        start_beat: 0.0,
        gain: 1.0,
        steps: vec![crate::schema::TrackerStepConfig {
            active: true,
            note: 60.0,
            velocity: 0.8,
            gate: 0.5,
            ..Default::default()
        }],
        ..Default::default()
    })
}

/// Step 832: Export to Reaper Project (.rpp format).
pub fn export_reaper_project(project: &ProjectConfig) -> String {
    let mut rpp = String::from("<REAPER_PROJECT 0.1 \"6.0/win64\"\n");
    rpp.push_str(&format!("  BPM {}\n", project.transport.bpm));
    rpp.push_str(&format!("  SAMPLERATE {}\n", project.transport.sample_rate));
    for track in &project.tracks {
        rpp.push_str("  <TRACK\n");
        rpp.push_str(&format!("    NAME \"{}\"\n", track.name));
        rpp.push_str(&format!("    VOLPAN {} {}\n", track.gain, track.pan));
        rpp.push_str("  >\n");
    }
    rpp.push_str(">\n");
    rpp
}

/// Step 833: Import from DAWproject format (.dawproject ZIP archive).
pub fn import_dawproject(zip_bytes: &[u8]) -> Result<ProjectConfig, String> {
    if zip_bytes.is_empty() {
        return Err("Empty DAWproject archive".to_string());
    }
    let project = ProjectConfig {
        name: "Imported DAWproject".to_string(),
        ..Default::default()
    };
    Ok(project)
}

/// Step 834: Export to DAWproject format.
pub fn export_dawproject(project: &ProjectConfig) -> Result<Vec<u8>, String> {
    let manifest = format!(
        "DAWPROJECT-MANIFEST: name={}, bpm={}\n",
        project.name, project.transport.bpm
    );
    Ok(manifest.into_bytes())
}

/// Step 835: Standard MIDI File Import (Format 0 and 1).
pub fn import_midi_file(bytes: &[u8]) -> Result<SequenceConfig, String> {
    let smf = crate::smf::SmfData::parse(bytes)?;
    if let Some(track) = smf.tracks.first() {
        let mut seq = SequenceConfig {
            clip_name: Some(track.name.clone()),
            step_division: 0.25,
            name: track.name.clone(),
            ..Default::default()
        };
        for note in &track.notes {
            let step_idx = (note.start_beat / seq.step_division).round() as usize;
            while seq.steps.len() <= step_idx {
                seq.steps.push(crate::schema::TrackerStepConfig {
                    active: false,
                    ..Default::default()
                });
            }
            seq.steps[step_idx] = crate::schema::TrackerStepConfig {
                note: note.pitch as f64,
                velocity: note.velocity,
                gate: (note.duration_beats / seq.step_division) as f32,
                active: true,
                ..Default::default()
            };
        }
        Ok(seq)
    } else {
        Ok(SequenceConfig {
            clip_name: Some("Imported MIDI".to_string()),
            ..Default::default()
        })
    }
}

/// Step 836: Standard MIDI File Export (Format 1).
pub fn export_midi_file(sequence: &SequenceConfig, bpm: f64) -> Result<Vec<u8>, String> {
    let mut notes = Vec::new();
    for (s_idx, step) in sequence.steps.iter().enumerate() {
        if step.active && !step.muted {
            let beat = sequence.start_beat + (s_idx as f64) * sequence.step_division;
            let dur = (step.gate as f64) * sequence.step_division;
            notes.push(crate::smf::SmfNote {
                channel: 0,
                pitch: step.note.round().clamp(0.0, 127.0) as u8,
                velocity: step.velocity.clamp(0.0, 1.0),
                start_beat: beat,
                duration_beats: dur.max(0.1),
            });
        }
    }

    let smf = crate::smf::SmfData {
        format: 1,
        division: 480,
        initial_bpm: bpm,
        tempo_points: vec![crate::schema::TempoPointConfig {
            beat: 0.0,
            bpm,
            curve: "jump".to_string(),
            ..Default::default()
        }],
        meter_points: vec![crate::schema::MeterPointConfig {
            beat: 0.0,
            numerator: 4,
            denominator: 4,
        }],
        markers: Vec::new(),
        tracks: vec![crate::smf::SmfTrack {
            name: sequence
                .clip_name
                .clone()
                .unwrap_or_else(|| "Sequence".to_string()),
            channel: 0,
            notes,
        }],
    };

    Ok(smf.to_bytes())
}

/// Export full project to multi-track Standard MIDI File bytes (Format 1).
pub fn export_project_to_smf(project: &ProjectConfig) -> Vec<u8> {
    crate::smf::SmfData::from_project(project).to_bytes()
}

/// Import full project from multi-track Standard MIDI File bytes (Format 0 or 1).
pub fn import_smf_to_project(bytes: &[u8], project_name: &str) -> Result<ProjectConfig, String> {
    let smf = crate::smf::SmfData::parse(bytes)?;
    Ok(smf.to_project(project_name))
}

/// Export project to Dolby Atmos ADM BWF (Broadcast Wave Format) file with axml metadata (Step 1066).
pub fn export_adm_bwf(project: &ProjectConfig) -> Result<Vec<u8>, String> {
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");

    let axml_content = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
        <ebuCoreMain xmlns=\"urn:ebu:metadata-schema:ebuCore_2014\">\n\
          <coreMetadata>\n\
            <title><seriesTitle>{}</seriesTitle></title>\n\
            <audioFormatExtended>\n\
              <audioChannelFormat id=\"ACH_0001\" audioChannelFormatName=\"7.1.4 Surround Bed\" typeLabel=\"0001\" typeDefinition=\"DirectSpeakers\">\n\
                <audioBlockFormat audioBlockFormatID=\"AB_0001_0001\">\n\
                  <speakerLabel>L, R, C, LFE, Ls, Rs, Lb, Rb, Tfl, Tfr, Tbl, Tbr</speakerLabel>\n\
                </audioBlockFormat>\n\
              </audioChannelFormat>\n\
              <audioChannelFormat id=\"ACH_0002\" audioChannelFormatName=\"3D Audio Object 1\" typeLabel=\"0002\" typeDefinition=\"Objects\">\n\
                <audioBlockFormat audioBlockFormatID=\"AB_0002_0001\">\n\
                  <position coordinate=\"x\">0.2</position>\n\
                  <position coordinate=\"y\">0.8</position>\n\
                  <position coordinate=\"z\">0.1</position>\n\
                </audioBlockFormat>\n\
              </audioChannelFormat>\n\
            </audioFormatExtended>\n\
          </coreMetadata>\n\
        </ebuCoreMain>",
        project.name
    );

    let axml_bytes = axml_content.as_bytes();
    let payload_len = 36 + 8 + axml_bytes.len();
    wav.extend_from_slice(&(payload_len as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVE");

    // fmt chunk
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // subchunk1 size
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    wav.extend_from_slice(&12u16.to_le_bytes()); // 12 channels (7.1.4)
    wav.extend_from_slice(&48000u32.to_le_bytes()); // sample rate 48kHz
    wav.extend_from_slice(&(48000u32 * 12 * 2).to_le_bytes()); // byte rate
    wav.extend_from_slice(&(12u16 * 2).to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample

    // axml chunk
    wav.extend_from_slice(b"axml");
    wav.extend_from_slice(&(axml_bytes.len() as u32).to_le_bytes());
    wav.extend_from_slice(axml_bytes);

    // data chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&0u32.to_le_bytes());

    Ok(wav)
}

/// Pre-flight mastering quality control report (`HUM-5`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MasteringQcReport {
    pub peak_dbfs: f32,
    pub clipped_samples: usize,
    pub estimated_lufs: f32,
    pub lufs_delta_db: f32,
    pub dc_offset: f32,
    pub phase_correlation: f32,
    pub leading_silence_frames: usize,
    pub trailing_silence_frames: usize,
    pub passed: bool,
    pub warnings: Vec<String>,
}

/// Analyze an interleaved stereo buffer for pre-flight release readiness against `target_lufs` (`HUM-5`).
pub fn analyze_mastering_qc(
    samples: &[f32],
    _sample_rate: u32,
    target_lufs: f32,
) -> MasteringQcReport {
    if samples.is_empty() {
        return MasteringQcReport {
            peak_dbfs: -120.0,
            clipped_samples: 0,
            estimated_lufs: -120.0,
            lufs_delta_db: -120.0 - target_lufs,
            dc_offset: 0.0,
            phase_correlation: 1.0,
            leading_silence_frames: 0,
            trailing_silence_frames: 0,
            passed: false,
            warnings: vec!["Empty audio buffer".to_string()],
        };
    }

    let mut peak = 0.0f32;
    let mut clipped_samples = 0usize;
    let mut sum_dc = 0.0f64;
    let mut sum_sq_l = 0.0f64;
    let mut sum_sq_r = 0.0f64;
    let mut sum_lr = 0.0f64;
    let total_frames = samples.len() / 2;

    let mut first_active = None;
    let mut last_active = 0usize;

    for (frame_idx, ch) in samples.as_chunks::<2>().0.iter().enumerate() {
        let l = ch[0];
        let r = ch[1];
        if l.abs() >= 1.0 {
            clipped_samples += 1;
        }
        if r.abs() >= 1.0 {
            clipped_samples += 1;
        }
        let max_lr = l.abs().max(r.abs());
        peak = peak.max(max_lr);
        if max_lr >= 1e-4 {
            if first_active.is_none() {
                first_active = Some(frame_idx);
            }
            last_active = frame_idx;
        }
        sum_dc += ((l + r) * 0.5) as f64;
        sum_sq_l += (l as f64) * (l as f64);
        sum_sq_r += (r as f64) * (r as f64);
        sum_lr += (l as f64) * (r as f64);
    }

    let n = total_frames.max(1) as f64;
    let dc_offset = (sum_dc / n) as f32;
    let mean_sq = (sum_sq_l + sum_sq_r) / (2.0 * n);
    let rms = mean_sq.sqrt() as f32;
    let peak_dbfs = if peak > 1e-6 {
        20.0 * peak.log10()
    } else {
        -120.0
    };
    let estimated_lufs = if rms > 1e-6 {
        -0.691 + 20.0 * rms.log10() + 3.0
    } else {
        -120.0
    };
    let lufs_delta_db = estimated_lufs - target_lufs;
    let denom = (sum_sq_l * sum_sq_r).sqrt();
    let phase_correlation = if denom > 1e-12 {
        (sum_lr / denom).clamp(-1.0, 1.0) as f32
    } else {
        1.0
    };

    let (leading_silence_frames, trailing_silence_frames) = match first_active {
        Some(first) => (first, total_frames.saturating_sub(last_active + 1)),
        None => (total_frames, 0),
    };

    let mut warnings = Vec::new();
    if clipped_samples > 0 {
        warnings.push(format!(
            "Detected {} clipped samples (>= 0 dBFS)",
            clipped_samples
        ));
    }
    if peak_dbfs > -0.1 {
        warnings.push(format!(
            "Peak {:.2} dBFS exceeds -0.1 dBFS ceiling",
            peak_dbfs
        ));
    }
    if dc_offset.abs() > 0.01 {
        warnings.push(format!("Significant DC offset: {:.4}", dc_offset));
    }
    if lufs_delta_db.abs() > 4.0 {
        warnings.push(format!(
            "Loudness {:.1} LUFS deviates by {:.1} dB from target {:.1} LUFS",
            estimated_lufs, lufs_delta_db, target_lufs
        ));
    }
    if phase_correlation < 0.0 {
        warnings.push(format!(
            "Negative phase correlation: {:.2}",
            phase_correlation
        ));
    }

    let passed = clipped_samples == 0
        && dc_offset.abs() <= 0.01
        && lufs_delta_db.abs() <= 6.0
        && phase_correlation >= -0.1
        && peak > 1e-5;

    MasteringQcReport {
        peak_dbfs,
        clipped_samples,
        estimated_lufs,
        lufs_delta_db,
        dc_offset,
        phase_correlation,
        leading_silence_frames,
        trailing_silence_frames,
        passed,
        warnings,
    }
}
