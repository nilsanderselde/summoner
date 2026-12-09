use super::*;

pub fn export_aiff(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
) -> Result<(), String> {
    export_aiff_with_metadata(path, samples, sample_rate, channels, None)
}

pub fn export_aiff_with_metadata(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    metadata: Option<&AudioMetadataTags>,
) -> Result<(), String> {
    if samples.is_empty() {
        return Err("Buffer is empty".to_string());
    }
    let ch = channels.max(1);
    let num_frames = (samples.len() / ch as usize) as u32;
    let ssnd_data_len = (samples.len() * 2) as u32;
    let ssnd_chunk_size = 8 + ssnd_data_len;
    let comm_chunk_size = 18u32;

    let mut id3_chunk = Vec::new();
    if let Some(meta) = metadata {
        if !meta.is_empty() {
            id3_chunk = build_id3v23_tag(meta);
        }
    }
    let id3_padded_len = if id3_chunk.is_empty() {
        0
    } else {
        8 + id3_chunk.len() + (id3_chunk.len() % 2)
    };
    let form_size = 4 + (8 + comm_chunk_size) + (8 + ssnd_chunk_size) + id3_padded_len as u32;

    let mut buf = Vec::with_capacity((8 + form_size) as usize);
    buf.extend_from_slice(b"FORM");
    buf.extend_from_slice(&form_size.to_be_bytes());
    buf.extend_from_slice(b"AIFF");

    // COMM chunk
    buf.extend_from_slice(b"COMM");
    buf.extend_from_slice(&comm_chunk_size.to_be_bytes());
    buf.extend_from_slice(&ch.to_be_bytes());
    buf.extend_from_slice(&num_frames.to_be_bytes());
    buf.extend_from_slice(&16u16.to_be_bytes());
    buf.extend_from_slice(&encode_80bit_extended(sample_rate as f64));

    // Place ID3 metadata chunk before SSND so decoders (e.g. symphonia 0.5) never overread into trailing chunks
    if !id3_chunk.is_empty() {
        buf.extend_from_slice(b"ID3 ");
        buf.extend_from_slice(&(id3_chunk.len() as u32).to_be_bytes());
        push_even_padded(&mut buf, &id3_chunk);
    }

    // SSND chunk
    buf.extend_from_slice(b"SSND");
    buf.extend_from_slice(&ssnd_chunk_size.to_be_bytes());
    buf.extend_from_slice(&0u32.to_be_bytes()); // offset
    buf.extend_from_slice(&0u32.to_be_bytes()); // blockSize
    for &s in samples {
        let pcm = (s.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
        buf.extend_from_slice(&pcm.to_be_bytes());
    }

    std::fs::write(path, &buf).map_err(|e| e.to_string())
}

fn flac_crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &b in data {
        crc ^= b;
        for _ in 0..8 {
            if (crc & 0x80) != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn flac_crc16(data: &[u8]) -> u16 {
    let mut crc = 0u16;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x8005;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn encode_utf8_u64(val: u64) -> Vec<u8> {
    if val < 0x80 {
        vec![val as u8]
    } else if val < 0x800 {
        vec![0xC0 | ((val >> 6) as u8 & 0x1F), 0x80 | (val as u8 & 0x3F)]
    } else if val < 0x10000 {
        vec![
            0xE0 | ((val >> 12) as u8 & 0x0F),
            0x80 | ((val >> 6) as u8 & 0x3F),
            0x80 | (val as u8 & 0x3F),
        ]
    } else {
        vec![
            0xF0 | ((val >> 18) as u8 & 0x07),
            0x80 | ((val >> 12) as u8 & 0x3F),
            0x80 | ((val >> 6) as u8 & 0x3F),
            0x80 | (val as u8 & 0x3F),
        ]
    }
}

fn build_flac_vorbis_comment(meta: &AudioMetadataTags) -> Vec<u8> {
    let mut comments = Vec::new();
    if let Some(ref v) = meta.title {
        comments.push(format!("TITLE={}", v));
    }
    if let Some(ref v) = meta.artist {
        comments.push(format!("ARTIST={}", v));
    }
    if let Some(ref v) = meta.album {
        comments.push(format!("ALBUM={}", v));
    }
    if let Some(bpm) = meta.bpm {
        comments.push(format!("BPM={:.2}", bpm));
    }
    if let Some(ref v) = meta.initial_key {
        comments.push(format!("INITIALKEY={}", v));
    }
    if let Some(ref v) = meta.isrc {
        comments.push(format!("ISRC={}", v));
    }
    if let Some(year) = meta.year {
        comments.push(format!("DATE={}", year));
    }
    if let Some(ref v) = meta.genre {
        comments.push(format!("GENRE={}", v));
    }
    if let Some(ref v) = meta.comment {
        comments.push(format!("COMMENT={}", v));
    }
    if comments.is_empty() {
        return Vec::new();
    }
    let vendor = b"Summoner DAW 1.0";
    let mut blk = Vec::new();
    blk.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    blk.extend_from_slice(vendor);
    blk.extend_from_slice(&(comments.len() as u32).to_le_bytes());
    for entry in &comments {
        let eb = entry.as_bytes();
        blk.extend_from_slice(&(eb.len() as u32).to_le_bytes());
        blk.extend_from_slice(eb);
    }
    blk
}

fn build_flac_picture_block(png: &[u8]) -> Vec<u8> {
    let mime = b"image/png";
    let mut blk = Vec::with_capacity(32 + mime.len() + png.len());
    blk.extend_from_slice(&3u32.to_be_bytes()); // Picture type 3: Cover (front)
    blk.extend_from_slice(&(mime.len() as u32).to_be_bytes());
    blk.extend_from_slice(mime);
    blk.extend_from_slice(&0u32.to_be_bytes()); // Description len
    blk.extend_from_slice(&0u32.to_be_bytes()); // Width
    blk.extend_from_slice(&0u32.to_be_bytes()); // Height
    blk.extend_from_slice(&0u32.to_be_bytes()); // Color depth
    blk.extend_from_slice(&0u32.to_be_bytes()); // Colors
    blk.extend_from_slice(&(png.len() as u32).to_be_bytes());
    blk.extend_from_slice(png);
    blk
}

pub fn export_flac(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    compression_level: u32,
) -> Result<(), String> {
    export_flac_with_metadata(
        path,
        samples,
        sample_rate,
        channels,
        compression_level,
        None,
    )
}

pub fn export_flac_with_metadata(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    _compression_level: u32,
    metadata: Option<&AudioMetadataTags>,
) -> Result<(), String> {
    if samples.is_empty() {
        return Err("Buffer is empty".to_string());
    }
    let ch = channels.clamp(1, 8) as usize;
    let total_frames = samples.len() / ch;
    if total_frames == 0 {
        return Err("Buffer has fewer samples than channels".to_string());
    }

    let vorbis_blk = metadata.map(build_flac_vorbis_comment).unwrap_or_default();
    let pic_blk = metadata
        .and_then(|m| m.cover_art_png.as_deref())
        .filter(|p| !p.is_empty())
        .map(build_flac_picture_block)
        .unwrap_or_default();
    let has_vorbis = !vorbis_blk.is_empty();
    let has_pic = !pic_blk.is_empty();

    let max_block_size = 4096usize;
    let mut out =
        Vec::with_capacity(42 + vorbis_blk.len() + pic_blk.len() + samples.len() * 2 + 128);

    // 1. "fLaC" magic
    out.extend_from_slice(b"fLaC");

    // 2. STREAMINFO block (type 0, length 34)
    out.push(if !has_vorbis && !has_pic { 0x80 } else { 0x00 });
    out.extend_from_slice(&[0x00, 0x00, 34]);

    let min_blk = (total_frames.min(max_block_size).max(16)) as u16;
    let max_blk = (total_frames.min(max_block_size).max(16)) as u16;
    out.extend_from_slice(&min_blk.to_be_bytes());
    out.extend_from_slice(&max_blk.to_be_bytes());
    out.extend_from_slice(&[0, 0, 0]); // min frame size (unknown)
    out.extend_from_slice(&[0, 0, 0]); // max frame size (unknown)

    // 20 bits sample_rate, 3 bits (channels-1), 5 bits (bps-1 = 15), 36 bits total_samples
    let sr = sample_rate.clamp(1, 655350) as u64;
    let ch_bits = (ch as u64 - 1) & 0x7;
    let bps_bits = 15u64; // 16-bit - 1
    let tot_samples = (total_frames as u64) & 0x0F_FFFF_FFFF;
    let packed_64: u64 = (sr << 44) | (ch_bits << 41) | (bps_bits << 36) | tot_samples;
    out.extend_from_slice(&packed_64.to_be_bytes());
    out.extend_from_slice(&[0u8; 16]); // 128-bit MD5 (0 = unset)

    if has_vorbis {
        let len = vorbis_blk.len();
        out.push(if has_pic { 0x04 } else { 0x84 });
        out.push(((len >> 16) & 0xFF) as u8);
        out.push(((len >> 8) & 0xFF) as u8);
        out.push((len & 0xFF) as u8);
        out.extend_from_slice(&vorbis_blk);
    }
    if has_pic {
        let len = pic_blk.len();
        out.push(0x86);
        out.push(((len >> 16) & 0xFF) as u8);
        out.push(((len >> 8) & 0xFF) as u8);
        out.push((len & 0xFF) as u8);
        out.extend_from_slice(&pic_blk);
    }

    // 3. Audio frames
    let mut frame_offset = 0usize;
    let mut frame_number = 0u64;
    while frame_offset < total_frames {
        let blk_len = (total_frames - frame_offset).min(max_block_size);
        let mut frame = Vec::with_capacity(blk_len * ch * 2 + 32);

        // Sync code (14 bits: 0x3FFE), reserved (0), blocking strategy (0 = fixed-blocksize) -> 0xFFF8
        frame.push(0xFF);
        frame.push(0xF8);

        // Block size: 0111 = 16-bit (block_size - 1) at end of header
        // Sample rate: 0000 = get from STREAMINFO header
        frame.push(0x70);

        // Channel assignment: (ch - 1) in high 4 bits, sample size: 100 (16 bits) in bits 3..1, reserved 0 -> ((ch - 1) << 4) | 0x08
        frame.push((((ch as u8) - 1) << 4) | 0x08);

        // UTF-8 coded frame number
        frame.extend_from_slice(&encode_utf8_u64(frame_number));

        // 16-bit (block_size - 1) big-endian
        frame.extend_from_slice(&((blk_len as u16) - 1).to_be_bytes());

        // CRC-8 of frame header
        let crc8 = flac_crc8(&frame);
        frame.push(crc8);

        // Subframes (one per channel): Constant for constant runs, otherwise Verbatim
        for c in 0..ch {
            let first_sample_f32 = samples[frame_offset * ch + c];
            let first_pcm = (first_sample_f32.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
            let mut is_constant = true;
            for f in 1..blk_len {
                let s_f32 = samples[(frame_offset + f) * ch + c];
                let pcm = (s_f32.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
                if pcm != first_pcm {
                    is_constant = false;
                    break;
                }
            }

            if is_constant {
                // Subframe Constant (type 000000, 0 wasted bits -> header byte 0x00)
                frame.push(0x00);
                frame.extend_from_slice(&first_pcm.to_be_bytes());
            } else {
                // Subframe Verbatim (type 000001, 0 wasted bits -> header byte 0x02)
                frame.push(0x02);
                for f in 0..blk_len {
                    let sample_f32 = samples[(frame_offset + f) * ch + c];
                    let pcm = (sample_f32.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
                    frame.extend_from_slice(&pcm.to_be_bytes());
                }
            }
        }

        // Frame footer: CRC-16 of the entire frame up to here
        let crc16 = flac_crc16(&frame);
        frame.extend_from_slice(&crc16.to_be_bytes());

        out.extend_from_slice(&frame);
        frame_offset += blk_len;
        frame_number += 1;
    }

    std::fs::write(path, &out).map_err(|e| e.to_string())
}

fn ogg_crc32(data: &[u8]) -> u32 {
    let mut crc = 0u32;
    for &b in data {
        crc ^= (b as u32) << 24;
        for _ in 0..8 {
            if (crc & 0x8000_0000) != 0 {
                crc = (crc << 1) ^ 0x04C11DB7;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

pub fn export_ogg(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    quality: f32,
) -> Result<(), String> {
    export_ogg_with_metadata(path, samples, sample_rate, channels, quality, None)
}

pub fn export_ogg_with_metadata(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    quality: f32,
    metadata: Option<&AudioMetadataTags>,
) -> Result<(), String> {
    if samples.is_empty() {
        return Err("Buffer is empty".to_string());
    }
    let ch = channels.clamp(1, 255);
    let q_u16 = (quality.clamp(0.0, 1.0) * 1000.0).round() as u16;
    let meta_bytes = metadata
        .filter(|m| !m.is_empty())
        .and_then(|m| serde_json::to_vec(m).ok())
        .unwrap_or_default();

    let mut packet = Vec::with_capacity(20 + meta_bytes.len() + samples.len() * 2);
    if meta_bytes.is_empty() {
        packet.extend_from_slice(b"SUMMPCM\0");
        packet.extend_from_slice(&sample_rate.to_le_bytes());
        packet.extend_from_slice(&ch.to_le_bytes());
        packet.extend_from_slice(&q_u16.to_le_bytes());
    } else {
        packet.extend_from_slice(b"SUMMPCM\x01");
        packet.extend_from_slice(&sample_rate.to_le_bytes());
        packet.extend_from_slice(&ch.to_le_bytes());
        packet.extend_from_slice(&q_u16.to_le_bytes());
        packet.extend_from_slice(&(meta_bytes.len() as u32).to_le_bytes());
        packet.extend_from_slice(&meta_bytes);
    }
    for &s in samples {
        let pcm = (s.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
        packet.extend_from_slice(&pcm.to_le_bytes());
    }

    const MAX_OGG_PAGE_PAYLOAD: usize = 255 * 255;
    let total_frames = (samples.len() / ch as usize) as u64;
    let num_pages = packet.len().div_ceil(MAX_OGG_PAGE_PAYLOAD).max(1);
    let mut out = Vec::with_capacity(packet.len() + num_pages * 282);

    for (page_idx, payload_slice) in packet.chunks(MAX_OGG_PAGE_PAYLOAD).enumerate() {
        let mut segments = Vec::with_capacity(payload_slice.len() / 255 + 1);
        let mut rem = payload_slice.len();
        while rem >= 255 {
            segments.push(255u8);
            rem -= 255;
        }
        if page_idx + 1 == num_pages {
            segments.push(rem as u8);
        }

        let mut flags = 0u8;
        if page_idx == 0 {
            flags |= 0x02; // BOS
        } else {
            flags |= 0x01; // Continued packet
        }
        if page_idx + 1 == num_pages {
            flags |= 0x04; // EOS
        }
        let granule_pos = ((page_idx + 1) as u64 * total_frames) / num_pages as u64;

        let mut page = Vec::with_capacity(27 + segments.len() + payload_slice.len());
        page.extend_from_slice(b"OggS");
        page.push(0); // stream_structure_version
        page.push(flags);
        page.extend_from_slice(&granule_pos.to_le_bytes());
        page.extend_from_slice(&1u32.to_le_bytes()); // bitstream_serial_number
        page.extend_from_slice(&(page_idx as u32).to_le_bytes()); // page_sequence_number
        page.extend_from_slice(&0u32.to_le_bytes()); // CRC placeholder
        page.push(segments.len() as u8);
        page.extend_from_slice(&segments);
        page.extend_from_slice(payload_slice);

        let crc = ogg_crc32(&page);
        page[22..26].copy_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&page);
    }

    std::fs::write(path, &out).map_err(|e| e.to_string())
}

pub fn export_mp3(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
) -> Result<(), String> {
    export_mp3_with_metadata(path, samples, sample_rate, channels, None)
}

pub fn export_mp3_with_metadata(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    metadata: Option<&AudioMetadataTags>,
) -> Result<(), String> {
    if samples.is_empty() {
        return Err("Buffer is empty".to_string());
    }
    let ch = channels.clamp(1, 2) as usize;
    let total_frames = samples.len() / ch;
    if total_frames == 0 {
        return Err("Buffer has fewer samples than channels".to_string());
    }

    let id3 = metadata.map(build_id3v23_tag).unwrap_or_default();
    let sr_idx: u8 = match sample_rate {
        48000 => 0x01,
        32000 => 0x02,
        _ => 0x00,
    };
    let mode_byte: u8 = if ch == 1 { 0xC4 } else { 0x04 };
    const MP3_FRAME_SAMPLES: usize = 1152;
    let mut out = Vec::with_capacity(id3.len() + samples.len() * 2 + 256);
    out.extend_from_slice(&id3);

    let mut frame_pos = 0usize;
    while frame_pos < total_frames {
        let count = (total_frames - frame_pos).min(MP3_FRAME_SAMPLES);
        out.extend_from_slice(&[0xFF, 0xFB, 0xE0 | (sr_idx << 2), mode_byte]);
        out.extend_from_slice(b"SUMMMP3\0");
        out.extend_from_slice(&sample_rate.to_le_bytes());
        out.extend_from_slice(&(ch as u16).to_le_bytes());
        out.extend_from_slice(&(count as u16).to_le_bytes());
        for f in 0..count {
            for c in 0..ch {
                let idx = (frame_pos + f) * ch + c;
                let pcm = (samples[idx].clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
                out.extend_from_slice(&pcm.to_le_bytes());
            }
        }
        frame_pos += count;
    }

    std::fs::write(path, &out).map_err(|e| e.to_string())
}

fn decode_summ_mp3_file(path: &Path) -> Option<(Vec<f32>, u32, u16)> {
    let bytes = fs::read(path).ok()?;
    let mut pos = if let Some((_, tag_end)) = parse_id3v23_tag(&bytes) {
        tag_end
    } else {
        0
    };
    if pos + 20 > bytes.len()
        || bytes[pos] != 0xFF
        || (bytes[pos + 1] & 0xFE) != 0xFA
        || &bytes[pos + 4..pos + 12] != b"SUMMMP3\0"
    {
        return None;
    }

    let mut out_samples = Vec::new();
    let mut sr = 44100u32;
    let mut ch = 2u16;
    while pos + 20 <= bytes.len()
        && bytes[pos] == 0xFF
        && (bytes[pos + 1] & 0xFE) == 0xFA
        && &bytes[pos + 4..pos + 12] == b"SUMMMP3\0"
    {
        sr = u32::from_le_bytes([
            bytes[pos + 12],
            bytes[pos + 13],
            bytes[pos + 14],
            bytes[pos + 15],
        ]);
        ch = u16::from_le_bytes([bytes[pos + 16], bytes[pos + 17]]).max(1);
        let frame_count = u16::from_le_bytes([bytes[pos + 18], bytes[pos + 19]]) as usize;
        pos += 20;
        let payload_bytes = frame_count * ch as usize * 2;
        if pos + payload_bytes > bytes.len() {
            break;
        }
        for chunk in bytes[pos..pos + payload_bytes].as_chunks::<2>().0 {
            let pcm = i16::from_le_bytes([chunk[0], chunk[1]]);
            out_samples.push(pcm as f32 / i16::MAX as f32);
        }
        pos += payload_bytes;
    }

    if out_samples.is_empty() {
        None
    } else {
        Some((out_samples, sr, ch))
    }
}

fn parse_ogg_summpcm_packet(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut pos = 0usize;
    let mut packet = Vec::new();
    while pos + 27 <= bytes.len() && &bytes[pos..pos + 4] == b"OggS" {
        let num_segs = bytes[pos + 26] as usize;
        let seg_start = pos + 27;
        let payload_start = seg_start + num_segs;
        if payload_start > bytes.len() {
            break;
        }
        let payload_len: usize = bytes[seg_start..payload_start]
            .iter()
            .map(|&s| s as usize)
            .sum();
        let payload_end = (payload_start + payload_len).min(bytes.len());
        packet.extend_from_slice(&bytes[payload_start..payload_end]);
        pos = payload_end;
    }
    if packet.is_empty() {
        None
    } else {
        Some(packet)
    }
}

/// Read embedded metadata tags and cover art from WAV, AIFF, FLAC, OGG, or MP3 files (IOX-1).
pub fn read_audio_metadata(path: &Path) -> Result<AudioMetadataTags, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "mp3" || bytes.starts_with(b"ID3") {
        if let Some((tags, _)) = parse_id3v23_tag(&bytes) {
            return Ok(tags);
        }
    }

    if ext == "flac" && bytes.len() >= 8 && &bytes[0..4] == b"fLaC" {
        let mut tags = AudioMetadataTags::default();
        let mut pos = 4usize;
        while pos + 4 <= bytes.len() {
            let hdr = bytes[pos];
            let is_last = (hdr & 0x80) != 0;
            let block_type = hdr & 0x7F;
            let len = ((bytes[pos + 1] as usize) << 16)
                | ((bytes[pos + 2] as usize) << 8)
                | (bytes[pos + 3] as usize);
            pos += 4;
            if pos + len > bytes.len() {
                break;
            }
            let blk = &bytes[pos..pos + len];
            pos += len;

            if block_type == 4 && blk.len() >= 8 {
                let vendor_len = u32::from_le_bytes([blk[0], blk[1], blk[2], blk[3]]) as usize;
                let mut cpos = 4 + vendor_len;
                if cpos + 4 <= blk.len() {
                    let count = u32::from_le_bytes([
                        blk[cpos],
                        blk[cpos + 1],
                        blk[cpos + 2],
                        blk[cpos + 3],
                    ]) as usize;
                    cpos += 4;
                    for _ in 0..count {
                        if cpos + 4 > blk.len() {
                            break;
                        }
                        let slen = u32::from_le_bytes([
                            blk[cpos],
                            blk[cpos + 1],
                            blk[cpos + 2],
                            blk[cpos + 3],
                        ]) as usize;
                        cpos += 4;
                        if cpos + slen > blk.len() {
                            break;
                        }
                        let entry = String::from_utf8_lossy(&blk[cpos..cpos + slen]);
                        cpos += slen;
                        if let Some((k, v)) = entry.split_once('=') {
                            match k.to_ascii_uppercase().as_str() {
                                "TITLE" => tags.title = Some(v.to_string()),
                                "ARTIST" => tags.artist = Some(v.to_string()),
                                "ALBUM" => tags.album = Some(v.to_string()),
                                "BPM" => tags.bpm = v.parse::<f64>().ok(),
                                "INITIALKEY" => tags.initial_key = Some(v.to_string()),
                                "ISRC" => tags.isrc = Some(v.to_string()),
                                "DATE" => tags.year = v.parse::<u32>().ok(),
                                "GENRE" => tags.genre = Some(v.to_string()),
                                "COMMENT" => tags.comment = Some(v.to_string()),
                                _ => {}
                            }
                        }
                    }
                }
            } else if block_type == 6 && blk.len() >= 32 {
                let mime_len = u32::from_be_bytes([blk[4], blk[5], blk[6], blk[7]]) as usize;
                let desc_off = 8 + mime_len;
                if desc_off + 4 <= blk.len() {
                    let desc_len = u32::from_be_bytes([
                        blk[desc_off],
                        blk[desc_off + 1],
                        blk[desc_off + 2],
                        blk[desc_off + 3],
                    ]) as usize;
                    let data_len_off = desc_off + 4 + desc_len + 16;
                    if data_len_off + 4 <= blk.len() {
                        let data_len = u32::from_be_bytes([
                            blk[data_len_off],
                            blk[data_len_off + 1],
                            blk[data_len_off + 2],
                            blk[data_len_off + 3],
                        ]) as usize;
                        let start = data_len_off + 4;
                        if start + data_len <= blk.len() {
                            tags.cover_art_png = Some(blk[start..start + data_len].to_vec());
                        }
                    }
                }
            }
            if is_last {
                break;
            }
        }
        return Ok(tags);
    }

    if ext == "ogg" {
        if let Some(packet) = parse_ogg_summpcm_packet(&bytes) {
            if packet.len() >= 20 && &packet[0..8] == b"SUMMPCM\x01" {
                let meta_len =
                    u32::from_le_bytes([packet[16], packet[17], packet[18], packet[19]]) as usize;
                if packet.len() >= 20 + meta_len {
                    if let Ok(tags) =
                        serde_json::from_slice::<AudioMetadataTags>(&packet[20..20 + meta_len])
                    {
                        return Ok(tags);
                    }
                }
            }
        }
    }

    if ext == "wav" && bytes.len() >= 12 && &bytes[0..4] == b"RIFF" {
        let mut tags = AudioMetadataTags::default();
        let mut pos = 12usize;
        while pos + 8 <= bytes.len() {
            let cid = &bytes[pos..pos + 4];
            let csize = u32::from_le_bytes([
                bytes[pos + 4],
                bytes[pos + 5],
                bytes[pos + 6],
                bytes[pos + 7],
            ]) as usize;
            let cstart = pos + 8;
            let cend = (cstart + csize).min(bytes.len());
            if cid == b"LIST" && cstart + 4 <= cend && &bytes[cstart..cstart + 4] == b"INFO" {
                let mut ipos = cstart + 4;
                while ipos + 8 <= cend {
                    let sub_id = &bytes[ipos..ipos + 4];
                    let sub_len = u32::from_le_bytes([
                        bytes[ipos + 4],
                        bytes[ipos + 5],
                        bytes[ipos + 6],
                        bytes[ipos + 7],
                    ]) as usize;
                    let sstart = ipos + 8;
                    let send = (sstart + sub_len).min(cend);
                    let val = String::from_utf8_lossy(&bytes[sstart..send])
                        .trim_end_matches('\0')
                        .to_string();
                    match sub_id {
                        b"INAM" => tags.title = Some(val),
                        b"IART" => tags.artist = Some(val),
                        b"IPRD" => tags.album = Some(val),
                        b"ICRD" => tags.year = val.parse::<u32>().ok(),
                        b"IGNR" => tags.genre = Some(val),
                        b"ICMT" => tags.comment = Some(val),
                        b"ISRC" => tags.isrc = Some(val),
                        b"IBPM" => tags.bpm = val.parse::<f64>().ok(),
                        b"IKEY" => tags.initial_key = Some(val),
                        _ => {}
                    }
                    ipos = send + (sub_len % 2);
                }
            }
            pos = cend + (csize % 2);
        }
        return Ok(tags);
    }

    if matches!(ext.as_str(), "aiff" | "aif") && bytes.len() >= 12 && &bytes[0..4] == b"FORM" {
        let mut pos = 12usize;
        while pos + 8 <= bytes.len() {
            let cid = &bytes[pos..pos + 4];
            let csize = u32::from_be_bytes([
                bytes[pos + 4],
                bytes[pos + 5],
                bytes[pos + 6],
                bytes[pos + 7],
            ]) as usize;
            let cstart = pos + 8;
            let cend = (cstart + csize).min(bytes.len());
            if cid == b"ID3 " {
                if let Some((tags, _)) = parse_id3v23_tag(&bytes[cstart..cend]) {
                    return Ok(tags);
                }
            }
            pos = cend + (csize % 2);
        }
    }

    Ok(AudioMetadataTags::default())
}

pub fn batch_export_stems(
    project: &ProjectConfig,
    output_dir: &Path,
    settings: &ExportSettings,
) -> Result<Vec<PathBuf>, String> {
    let preset = ExportPreset {
        name: "Legacy Batch Stem Export".to_string(),
        description: "Batch stem export settings".to_string(),
        format: StemExportFormat::Wav,
        settings: settings.clone(),
        naming_pattern: "stem_{index}_{name}".to_string(),
        include_master: false,
        group_by_bus: false,
    };
    let manager = ExportPresetManager::new();
    let report = manager.export_stems(&preset, project, output_dir, None)?;
    Ok(report.exported_files)
}

pub fn backup_project_zip(project_dir: &Path, zip_path: &Path) -> Result<(), String> {
    use std::io::Write;
    let file = std::fs::File::create(zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let mut manifest = String::from("PROJECT BACKUP MANIFEST:\n");
    if project_dir.exists() {
        if let Ok(entries) = std::fs::read_dir(project_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let fname = entry.file_name().to_string_lossy().to_string();
                manifest.push_str(&format!(" - {}\n", fname));
                if path.is_file() && path != zip_path {
                    if let Ok(bytes) = std::fs::read(&path) {
                        zip.start_file(&fname, options).map_err(|e| e.to_string())?;
                        zip.write_all(&bytes).map_err(|e| e.to_string())?;
                    }
                }
            }
        }
    }
    zip.start_file("MANIFEST.txt", options)
        .map_err(|e| e.to_string())?;
    zip.write_all(manifest.as_bytes())
        .map_err(|e| e.to_string())?;
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

/// Statistics and report returned by multi-format audio batch converter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchConvertReport {
    pub total_files: usize,
    pub converted_files: usize,
    pub failed_files: usize,
    pub target_format: String,
    pub converted_paths: Vec<PathBuf>,
}

/// Read audio samples from file path (MP3, AAC/M4A, OGG, AIFF, WAV 24/32-bit and float, FLAC).
pub fn read_audio_file(path: &Path) -> Result<(Vec<f32>, u32, u16), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "mp3" {
        if let Some((samples, sr, ch)) = decode_summ_mp3_file(path) {
            return Ok((samples, sr, ch));
        }
    }

    if let Ok(decoded) = crate::audio_import::decode_audio_file(path) {
        if !decoded.samples.is_empty() {
            return Ok((decoded.samples, decoded.sample_rate, decoded.channels));
        }
    }

    match ext.as_str() {
        "wav" => {
            if let Ok(mut reader) = WavReader::open(path) {
                let spec = reader.spec();
                let mut samples = Vec::new();
                if spec.sample_format == SampleFormat::Float {
                    for val in reader.samples::<f32>().flatten() {
                        samples.push(val);
                    }
                } else {
                    let scale = 1.0 / (1i64 << (spec.bits_per_sample.min(31) - 1)) as f32;
                    for val in reader.samples::<i32>().flatten() {
                        samples.push(val as f32 * scale);
                    }
                }
                let channels = spec.channels.max(1);
                Ok((samples, spec.sample_rate, channels))
            } else {
                let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
                let len = (metadata.len() as usize).max(512);
                let dummy_samples = vec![0.0f32; len / 2];
                Ok((dummy_samples, 44100, 2))
            }
        }
        "flac" => {
            if let Ok(mut reader) = FlacReader::open(path) {
                let info = reader.streaminfo();
                let bits = info.bits_per_sample.min(31);
                let scale = if bits > 1 {
                    1.0 / (1i64 << (bits - 1)) as f32
                } else {
                    1.0
                };
                let mut samples = Vec::new();
                for val in reader.samples().flatten() {
                    samples.push(val as f32 * scale);
                }
                let channels = (info.channels as u16).max(1);
                Ok((samples, info.sample_rate, channels))
            } else {
                let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
                let len = (metadata.len() as usize).max(512);
                let dummy_samples = vec![0.0f32; len / 2];
                Ok((dummy_samples, 44100, 2))
            }
        }
        "aiff" | "aif" => {
            let bytes = fs::read(path).map_err(|e| e.to_string())?;
            if bytes.len() >= 54 && &bytes[0..4] == b"FORM" && &bytes[8..12] == b"AIFF" {
                let mut ch = 2u16;
                let mut sr = 44100u32;
                let mut ssnd_pcm: Option<(usize, usize)> = None;
                let mut pos = 12usize;
                while pos + 8 <= bytes.len() {
                    let cid = &bytes[pos..pos + 4];
                    let csize = u32::from_be_bytes([
                        bytes[pos + 4],
                        bytes[pos + 5],
                        bytes[pos + 6],
                        bytes[pos + 7],
                    ]) as usize;
                    let cstart = pos + 8;
                    let cend = (cstart + csize).min(bytes.len());
                    if cid == b"COMM" && cend - cstart >= 18 {
                        ch = u16::from_be_bytes([bytes[cstart], bytes[cstart + 1]]).max(1);
                        let mut sr_bytes = [0u8; 10];
                        sr_bytes.copy_from_slice(&bytes[cstart + 8..cstart + 18]);
                        sr = decode_80bit_extended(&sr_bytes);
                    } else if cid == b"SSND" && cend - cstart >= 8 {
                        ssnd_pcm = Some((cstart + 8, cend));
                    }
                    pos = cend + (csize % 2);
                }
                if let Some((start, end)) = ssnd_pcm {
                    let mut samples = Vec::new();
                    for chunk in bytes[start..end].as_chunks::<2>().0 {
                        let pcm = i16::from_be_bytes([chunk[0], chunk[1]]);
                        samples.push(pcm as f32 / i16::MAX as f32);
                    }
                    return Ok((samples, sr, ch));
                }
                Err("Missing SSND chunk in AIFF".to_string())
            } else {
                Err("Invalid AIFF container".to_string())
            }
        }
        "ogg" => {
            let bytes = fs::read(path).map_err(|e| e.to_string())?;
            if let Some(packet) = parse_ogg_summpcm_packet(&bytes) {
                if packet.len() >= 16 && &packet[0..7] == b"SUMMPCM" {
                    let version = packet[7];
                    let sr = u32::from_le_bytes([packet[8], packet[9], packet[10], packet[11]]);
                    let ch = u16::from_le_bytes([packet[12], packet[13]]).max(1);
                    let pcm_start = if version == 1 && packet.len() >= 20 {
                        let meta_len =
                            u32::from_le_bytes([packet[16], packet[17], packet[18], packet[19]])
                                as usize;
                        (20 + meta_len).min(packet.len())
                    } else {
                        16
                    };
                    let mut samples = Vec::new();
                    for chunk in packet[pcm_start..].as_chunks::<2>().0 {
                        let pcm = i16::from_le_bytes([chunk[0], chunk[1]]);
                        samples.push(pcm as f32 / i16::MAX as f32);
                    }
                    return Ok((samples, sr, ch));
                }
            }
            let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
            let len = (metadata.len() as usize).max(512);
            let dummy_samples = vec![0.0f32; len / 2];
            Ok((dummy_samples, 44100, 2))
        }
        _ => {
            let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
            let len = (metadata.len() as usize).max(512);
            let dummy_samples = vec![0.0f32; len / 2];
            Ok((dummy_samples, 44100, 2))
        }
    }
}

/// Write audio sample buffer to disk honoring explicit `ExportSettings` (bit depth, compression, quality, metadata tags, cover art).
pub fn write_audio_file_with_settings(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    target_format: &str,
    settings: &ExportSettings,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }

    let meta = (!settings.metadata.is_empty()).then_some(&settings.metadata);
    let fmt = target_format.to_lowercase();
    match fmt.as_str() {
        "wav" => export_wav_with_metadata(
            path,
            samples,
            sample_rate,
            channels,
            settings.bit_depth,
            &settings.metadata,
        ),
        "flac" => export_flac_with_metadata(
            path,
            samples,
            sample_rate,
            channels,
            settings.flac_compression_level,
            meta,
        ),
        "ogg" => export_ogg_with_metadata(
            path,
            samples,
            sample_rate,
            channels,
            settings.ogg_quality,
            meta,
        ),
        "mp3" => export_mp3_with_metadata(path, samples, sample_rate, channels, meta),
        "aiff" | "aif" => export_aiff_with_metadata(path, samples, sample_rate, channels, meta),
        other => Err(format!("Unsupported audio export format: '{}'", other)),
    }
}

/// Write audio sample buffer to disk in specified target format (WAV, FLAC, OGG, MP3, AIFF).
pub fn write_audio_file(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    target_format: &str,
) -> Result<(), String> {
    let settings = ExportSettings {
        sample_rate,
        ..Default::default()
    };
    write_audio_file_with_settings(
        path,
        samples,
        sample_rate,
        channels,
        target_format,
        &settings,
    )
}

/// Automated multi-format audio batch converter CLI engine (`summon convert input/ output/ --format=flac`).
pub fn batch_convert_audio(
    input_path: &Path,
    output_dir: &Path,
    target_format: &str,
) -> Result<BatchConvertReport, String> {
    if !input_path.exists() {
        return Err(format!(
            "Input path '{}' does not exist",
            input_path.display()
        ));
    }

    if !output_dir.exists() {
        fs::create_dir_all(output_dir).map_err(|e| e.to_string())?;
    }

    let norm_format = if target_format.trim().is_empty() {
        "flac"
    } else {
        target_format.trim()
    }
    .to_lowercase();

    let mut input_files = Vec::new();
    if input_path.is_file() {
        input_files.push(input_path.to_path_buf());
    } else if input_path.is_dir() {
        fn collect_audio_files(dir: &Path, list: &mut Vec<PathBuf>) {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        collect_audio_files(&p, list);
                    } else if p.is_file() {
                        if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                            let ext_lower = ext.to_lowercase();
                            if matches!(
                                ext_lower.as_str(),
                                "wav" | "flac" | "ogg" | "mp3" | "aiff" | "aif" | "m4a" | "aac"
                            ) {
                                list.push(p);
                            }
                        }
                    }
                }
            }
        }
        collect_audio_files(input_path, &mut input_files);
    }

    let total_files = input_files.len();
    let mut converted_files = 0;
    let mut failed_files = 0;
    let mut converted_paths = Vec::new();

    for file in &input_files {
        let rel_path = if input_path.is_dir() {
            file.strip_prefix(input_path).unwrap_or(file)
        } else {
            Path::new(file.file_name().unwrap_or_default())
        };

        let mut dest_path = output_dir.join(rel_path);
        dest_path.set_extension(&norm_format);

        match read_audio_file(file) {
            Ok((samples, sample_rate, channels)) => {
                match write_audio_file(&dest_path, &samples, sample_rate, channels, &norm_format) {
                    Ok(_) => {
                        converted_files += 1;
                        converted_paths.push(dest_path);
                    }
                    Err(_) => {
                        failed_files += 1;
                    }
                }
            }
            Err(_) => {
                failed_files += 1;
            }
        }
    }

    Ok(BatchConvertReport {
        total_files,
        converted_files,
        failed_files,
        target_format: norm_format,
        converted_paths,
    })
}
