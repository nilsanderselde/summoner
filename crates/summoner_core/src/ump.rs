// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Zero-allocation MIDI 2.0 Universal MIDI Packet (UMP) codec and M2-104-UM converter.
//!
//! All encoding, decoding, bit-scaling, and SysEx7 packetization primitives operate on fixed-size
//! stack values and borrowed slices so they are safe on the real-time audio and MIDI threads.

use crate::midi::MidiEvent;

/// Raw MIDI 2.0 Universal MIDI Packet (32, 64, or 128 bits stored in big-endian word order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UmpPacket {
    /// Up to 4 32-bit big-endian logical UMP words.
    pub words: [u32; 4],
    /// Number of active 32-bit words (`1`, `2`, or `4`).
    pub word_count: u8,
}

impl UmpPacket {
    /// Construct a 32-bit (1-word) UMP packet.
    #[inline]
    pub const fn new_32(w0: u32) -> Self {
        Self {
            words: [w0, 0, 0, 0],
            word_count: 1,
        }
    }

    /// Construct a 64-bit (2-word) UMP packet.
    #[inline]
    pub const fn new_64(w0: u32, w1: u32) -> Self {
        Self {
            words: [w0, w1, 0, 0],
            word_count: 2,
        }
    }

    /// Construct a 128-bit (4-word) UMP packet.
    #[inline]
    pub const fn new_128(w0: u32, w1: u32, w2: u32, w3: u32) -> Self {
        Self {
            words: [w0, w1, w2, w3],
            word_count: 4,
        }
    }

    /// Return the 4-bit UMP Message Type nibble (`0x0..=0xF`).
    #[inline]
    pub const fn message_type(&self) -> u8 {
        ((self.words[0] >> 28) & 0x0F) as u8
    }

    /// Return the 4-bit UMP Group nibble (`0..=15`) when applicable.
    #[inline]
    pub const fn group(&self) -> u8 {
        ((self.words[0] >> 24) & 0x0F) as u8
    }

    /// Return the standard UMP word count (`1`, `2`, or `4`) for a 4-bit Message Type.
    #[inline]
    pub const fn expected_word_count(message_type: u8) -> u8 {
        match message_type & 0x0F {
            0x0 | 0x1 | 0x2 | 0x6 | 0x7 => 1,
            0x3 | 0x4 | 0x8 | 0x9 | 0xA => 2,
            _ => 4,
        }
    }

    /// Return active words as a slice (`1..=4` elements).
    #[inline]
    pub fn active_words(&self) -> &[u32] {
        let count = (self.word_count as usize).min(4);
        &self.words[..count]
    }

    /// Write big-endian bytes of the active packet words into `out`, returning bytes written.
    ///
    /// Returns `0` if `out` is smaller than `word_count * 4`.
    #[inline]
    pub fn write_be_bytes(&self, out: &mut [u8]) -> usize {
        let words = (self.word_count as usize).min(4);
        let needed = words * 4;
        if needed == 0 || out.len() < needed {
            return 0;
        }
        for (i, word) in self.words[..words].iter().enumerate() {
            let be = word.to_be_bytes();
            let offset = i * 4;
            out[offset..offset + 4].copy_from_slice(&be);
        }
        needed
    }

    /// Read one UMP packet from big-endian wire bytes, returning `(packet, bytes_consumed)`.
    #[inline]
    pub fn read_be_packet(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 4 {
            return None;
        }
        let w0 = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let mt = ((w0 >> 28) & 0x0F) as u8;
        let wc = Self::expected_word_count(mt) as usize;
        let needed = wc * 4;
        if bytes.len() < needed {
            return None;
        }
        let mut words = [0u32; 4];
        words[0] = w0;
        for (i, slot) in words.iter_mut().enumerate().take(wc).skip(1) {
            let off = i * 4;
            *slot =
                u32::from_be_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]);
        }
        Some((
            Self {
                words,
                word_count: wc as u8,
            },
            needed,
        ))
    }
}

/// Upscale a 7-bit MIDI 1.0 value (`0..=127`) to 16-bit MIDI 2.0 using M2-104-UM bit repetition.
#[inline]
pub const fn scale_7_to_16(v: u8) -> u16 {
    let v = (v & 0x7F) as u16;
    if v <= 64 {
        v << 9
    } else {
        let repeat = v & 0x3F;
        (v << 9) | (repeat << 3) | (repeat >> 3)
    }
}

/// Downscale a 16-bit MIDI 2.0 value to 7-bit MIDI 1.0 (`0..=127`).
#[inline]
pub const fn scale_16_to_7(v: u16) -> u8 {
    (v >> 9) as u8
}

/// Upscale a 7-bit MIDI 1.0 value (`0..=127`) to 32-bit MIDI 2.0 using M2-104-UM bit repetition.
#[inline]
pub const fn scale_7_to_32(v: u8) -> u32 {
    let v = (v & 0x7F) as u32;
    if v <= 64 {
        v << 25
    } else {
        let repeat = v & 0x3F;
        (v << 25) | (repeat << 19) | (repeat << 13) | (repeat << 7) | (repeat << 1) | (repeat >> 5)
    }
}

/// Downscale a 32-bit MIDI 2.0 value to 7-bit MIDI 1.0 (`0..=127`).
#[inline]
pub const fn scale_32_to_7(v: u32) -> u8 {
    (v >> 25) as u8
}

/// Upscale a 14-bit MIDI 1.0 Pitch Bend (`0..=16383`) to 32-bit MIDI 2.0 using M2-104-UM.
#[inline]
pub const fn scale_14_to_32(v: u16) -> u32 {
    let v = (v & 0x3FFF) as u32;
    if v <= 0x2000 {
        v << 18
    } else {
        let repeat = v & 0x1FFF;
        (v << 18) | (repeat << 5) | (repeat >> 8)
    }
}

/// Downscale a 32-bit MIDI 2.0 Pitch Bend value to 14-bit MIDI 1.0 (`0..=16383`).
#[inline]
pub const fn scale_32_to_14(v: u32) -> u16 {
    (v >> 18) as u16
}

/// Typed representation of core MIDI 2.0 Universal MIDI Packet messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UmpMessage {
    /// UMP Type `0x0` Utility NOOP (`status = 0x0`).
    UtilityNoop,
    /// UMP Type `0x0` Utility Jitter Reduction Clock (`status = 0x1`).
    UtilityJrClock { sender_time: u16 },
    /// UMP Type `0x0` Utility Jitter Reduction Timestamp (`status = 0x2`).
    UtilityJrTimestamp { sender_time: u16 },
    /// UMP Type `0x1` System Common / System Real Time (32-bit).
    SystemRealtime {
        group: u8,
        status: u8,
        data1: u8,
        data2: u8,
    },
    /// UMP Type `0x2` MIDI 1.0 Channel Voice message (32-bit).
    Midi1ChannelVoice {
        group: u8,
        status: u8,
        channel: u8,
        data1: u8,
        data2: u8,
    },
    /// UMP Type `0x3` Data 64-bit SysEx7 packet (`status`: 0=complete, 1=start, 2=continue, 3=end).
    Data64SysEx7 {
        group: u8,
        status: u8,
        num_bytes: u8,
        payload: [u8; 6],
    },
    /// UMP Type `0x4` MIDI 2.0 Note Off (status `0x8`).
    Midi2NoteOff {
        group: u8,
        channel: u8,
        note: u8,
        attribute_type: u8,
        velocity: u16,
        attribute_data: u16,
    },
    /// UMP Type `0x4` MIDI 2.0 Note On (status `0x9`).
    Midi2NoteOn {
        group: u8,
        channel: u8,
        note: u8,
        attribute_type: u8,
        velocity: u16,
        attribute_data: u16,
    },
    /// UMP Type `0x4` MIDI 2.0 Poly Pressure (status `0xA`).
    Midi2PolyPressure {
        group: u8,
        channel: u8,
        note: u8,
        pressure: u32,
    },
    /// UMP Type `0x4` MIDI 2.0 Registered Per-Note Controller (status `0x0`).
    Midi2RegisteredPerNoteController {
        group: u8,
        channel: u8,
        note: u8,
        index: u8,
        data: u32,
    },
    /// UMP Type `0x4` MIDI 2.0 Assignable Per-Note Controller (status `0x1`).
    Midi2AssignablePerNoteController {
        group: u8,
        channel: u8,
        note: u8,
        index: u8,
        data: u32,
    },
    /// UMP Type `0x4` MIDI 2.0 Per-Note Pitch Bend (status `0x6`).
    Midi2PerNotePitchBend {
        group: u8,
        channel: u8,
        note: u8,
        data: u32,
    },
    /// UMP Type `0x4` MIDI 2.0 Control Change (status `0xB`).
    Midi2ControlChange {
        group: u8,
        channel: u8,
        index: u8,
        value: u32,
    },
    /// UMP Type `0x4` MIDI 2.0 Program Change with optional Bank Select (status `0xC`).
    Midi2ProgramChange {
        group: u8,
        channel: u8,
        option_flags: u8,
        program: u8,
        bank_msb: u8,
        bank_lsb: u8,
    },
    /// UMP Type `0x4` MIDI 2.0 Channel Pressure (status `0xD`).
    Midi2ChannelPressure {
        group: u8,
        channel: u8,
        pressure: u32,
    },
    /// UMP Type `0x4` MIDI 2.0 Channel Pitch Bend (status `0xE`).
    Midi2ChannelPitchBend { group: u8, channel: u8, data: u32 },
}

impl UmpMessage {
    /// Encode this typed message into a fixed-size [`UmpPacket`].
    #[inline]
    pub const fn to_packet(&self) -> UmpPacket {
        match *self {
            Self::UtilityNoop => UmpPacket::new_32(0),
            Self::UtilityJrClock { sender_time } => {
                UmpPacket::new_32((0x01 << 20) | (sender_time as u32))
            }
            Self::UtilityJrTimestamp { sender_time } => {
                UmpPacket::new_32((0x02 << 20) | (sender_time as u32))
            }
            Self::SystemRealtime {
                group,
                status,
                data1,
                data2,
            } => UmpPacket::new_32(
                (0x1 << 28)
                    | (((group & 0x0F) as u32) << 24)
                    | ((status as u32) << 16)
                    | (((data1 & 0x7F) as u32) << 8)
                    | ((data2 & 0x7F) as u32),
            ),
            Self::Midi1ChannelVoice {
                group,
                status,
                channel,
                data1,
                data2,
            } => UmpPacket::new_32(
                (0x2 << 28)
                    | (((group & 0x0F) as u32) << 24)
                    | (((status & 0xF0) as u32) << 16)
                    | (((channel & 0x0F) as u32) << 16)
                    | (((data1 & 0x7F) as u32) << 8)
                    | ((data2 & 0x7F) as u32),
            ),
            Self::Data64SysEx7 {
                group,
                status,
                num_bytes,
                payload,
            } => {
                let n = if num_bytes > 6 { 6 } else { num_bytes };
                let w0 = (0x3 << 28)
                    | (((group & 0x0F) as u32) << 24)
                    | (((status & 0x0F) as u32) << 20)
                    | ((n as u32) << 16)
                    | (((payload[0] & 0x7F) as u32) << 8)
                    | ((payload[1] & 0x7F) as u32);
                let w1 = (((payload[2] & 0x7F) as u32) << 24)
                    | (((payload[3] & 0x7F) as u32) << 16)
                    | (((payload[4] & 0x7F) as u32) << 8)
                    | ((payload[5] & 0x7F) as u32);
                UmpPacket::new_64(w0, w1)
            }
            Self::Midi2NoteOff {
                group,
                channel,
                note,
                attribute_type,
                velocity,
                attribute_data,
            } => {
                let w0 = midi2_header(group, 0x8, channel, note & 0x7F, attribute_type);
                let w1 = ((velocity as u32) << 16) | (attribute_data as u32);
                UmpPacket::new_64(w0, w1)
            }
            Self::Midi2NoteOn {
                group,
                channel,
                note,
                attribute_type,
                velocity,
                attribute_data,
            } => {
                let w0 = midi2_header(group, 0x9, channel, note & 0x7F, attribute_type);
                let w1 = ((velocity as u32) << 16) | (attribute_data as u32);
                UmpPacket::new_64(w0, w1)
            }
            Self::Midi2PolyPressure {
                group,
                channel,
                note,
                pressure,
            } => UmpPacket::new_64(midi2_header(group, 0xA, channel, note & 0x7F, 0), pressure),
            Self::Midi2RegisteredPerNoteController {
                group,
                channel,
                note,
                index,
                data,
            } => UmpPacket::new_64(midi2_header(group, 0x0, channel, note & 0x7F, index), data),
            Self::Midi2AssignablePerNoteController {
                group,
                channel,
                note,
                index,
                data,
            } => UmpPacket::new_64(midi2_header(group, 0x1, channel, note & 0x7F, index), data),
            Self::Midi2PerNotePitchBend {
                group,
                channel,
                note,
                data,
            } => UmpPacket::new_64(midi2_header(group, 0x6, channel, note & 0x7F, 0), data),
            Self::Midi2ControlChange {
                group,
                channel,
                index,
                value,
            } => UmpPacket::new_64(midi2_header(group, 0xB, channel, index & 0x7F, 0), value),
            Self::Midi2ProgramChange {
                group,
                channel,
                option_flags,
                program,
                bank_msb,
                bank_lsb,
            } => {
                let w0 = midi2_header(group, 0xC, channel, 0, option_flags & 0x01);
                let w1 = (((program & 0x7F) as u32) << 24)
                    | (((bank_msb & 0x7F) as u32) << 8)
                    | ((bank_lsb & 0x7F) as u32);
                UmpPacket::new_64(w0, w1)
            }
            Self::Midi2ChannelPressure {
                group,
                channel,
                pressure,
            } => UmpPacket::new_64(midi2_header(group, 0xD, channel, 0, 0), pressure),
            Self::Midi2ChannelPitchBend {
                group,
                channel,
                data,
            } => UmpPacket::new_64(midi2_header(group, 0xE, channel, 0, 0), data),
        }
    }

    /// Decode a raw [`UmpPacket`] into a typed [`UmpMessage`].
    #[inline]
    pub const fn from_packet(pkt: &UmpPacket) -> Option<Self> {
        let w0 = pkt.words[0];
        let mt = ((w0 >> 28) & 0x0F) as u8;
        let group = ((w0 >> 24) & 0x0F) as u8;
        match mt {
            0x0 if pkt.word_count >= 1 => {
                let status = ((w0 >> 20) & 0x0F) as u8;
                let data = (w0 & 0xFFFF) as u16;
                match status {
                    0x0 => Some(Self::UtilityNoop),
                    0x1 => Some(Self::UtilityJrClock { sender_time: data }),
                    0x2 => Some(Self::UtilityJrTimestamp { sender_time: data }),
                    _ => None,
                }
            }
            0x1 if pkt.word_count >= 1 => {
                let status = ((w0 >> 16) & 0xFF) as u8;
                let data1 = ((w0 >> 8) & 0x7F) as u8;
                let data2 = (w0 & 0x7F) as u8;
                Some(Self::SystemRealtime {
                    group,
                    status,
                    data1,
                    data2,
                })
            }
            0x2 if pkt.word_count >= 1 => {
                let status = ((w0 >> 16) & 0xF0) as u8;
                let channel = ((w0 >> 16) & 0x0F) as u8;
                let data1 = ((w0 >> 8) & 0x7F) as u8;
                let data2 = (w0 & 0x7F) as u8;
                Some(Self::Midi1ChannelVoice {
                    group,
                    status,
                    channel,
                    data1,
                    data2,
                })
            }
            0x3 if pkt.word_count >= 2 => {
                let w1 = pkt.words[1];
                let status = ((w0 >> 20) & 0x0F) as u8;
                let num_bytes = ((w0 >> 16) & 0x0F) as u8;
                let capped = if num_bytes > 6 { 6 } else { num_bytes };
                let payload = [
                    ((w0 >> 8) & 0x7F) as u8,
                    (w0 & 0x7F) as u8,
                    ((w1 >> 24) & 0x7F) as u8,
                    ((w1 >> 16) & 0x7F) as u8,
                    ((w1 >> 8) & 0x7F) as u8,
                    (w1 & 0x7F) as u8,
                ];
                Some(Self::Data64SysEx7 {
                    group,
                    status,
                    num_bytes: capped,
                    payload,
                })
            }
            0x4 if pkt.word_count >= 2 => {
                let w1 = pkt.words[1];
                let status = ((w0 >> 20) & 0x0F) as u8;
                let channel = ((w0 >> 16) & 0x0F) as u8;
                let b2 = ((w0 >> 8) & 0xFF) as u8;
                let b3 = (w0 & 0xFF) as u8;
                match status {
                    0x0 => Some(Self::Midi2RegisteredPerNoteController {
                        group,
                        channel,
                        note: b2 & 0x7F,
                        index: b3,
                        data: w1,
                    }),
                    0x1 => Some(Self::Midi2AssignablePerNoteController {
                        group,
                        channel,
                        note: b2 & 0x7F,
                        index: b3,
                        data: w1,
                    }),
                    0x6 => Some(Self::Midi2PerNotePitchBend {
                        group,
                        channel,
                        note: b2 & 0x7F,
                        data: w1,
                    }),
                    0x8 => Some(Self::Midi2NoteOff {
                        group,
                        channel,
                        note: b2 & 0x7F,
                        attribute_type: b3,
                        velocity: ((w1 >> 16) & 0xFFFF) as u16,
                        attribute_data: (w1 & 0xFFFF) as u16,
                    }),
                    0x9 => Some(Self::Midi2NoteOn {
                        group,
                        channel,
                        note: b2 & 0x7F,
                        attribute_type: b3,
                        velocity: ((w1 >> 16) & 0xFFFF) as u16,
                        attribute_data: (w1 & 0xFFFF) as u16,
                    }),
                    0xA => Some(Self::Midi2PolyPressure {
                        group,
                        channel,
                        note: b2 & 0x7F,
                        pressure: w1,
                    }),
                    0xB => Some(Self::Midi2ControlChange {
                        group,
                        channel,
                        index: b2 & 0x7F,
                        value: w1,
                    }),
                    0xC => Some(Self::Midi2ProgramChange {
                        group,
                        channel,
                        option_flags: b3 & 0x01,
                        program: ((w1 >> 24) & 0x7F) as u8,
                        bank_msb: ((w1 >> 8) & 0x7F) as u8,
                        bank_lsb: (w1 & 0x7F) as u8,
                    }),
                    0xD => Some(Self::Midi2ChannelPressure {
                        group,
                        channel,
                        pressure: w1,
                    }),
                    0xE => Some(Self::Midi2ChannelPitchBend {
                        group,
                        channel,
                        data: w1,
                    }),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Translate a legacy [`MidiEvent`] into an upgraded MIDI 2.0 / System [`UmpMessage`] per M2-104-UM.
    #[inline]
    pub const fn from_midi1(group: u8, event: MidiEvent) -> Self {
        let g = group & 0x0F;
        match event {
            MidiEvent::NoteOn(ch, note, vel) => {
                if vel == 0 {
                    Self::Midi2NoteOff {
                        group: g,
                        channel: ch & 0x0F,
                        note: note & 0x7F,
                        attribute_type: 0,
                        velocity: 0,
                        attribute_data: 0,
                    }
                } else {
                    Self::Midi2NoteOn {
                        group: g,
                        channel: ch & 0x0F,
                        note: note & 0x7F,
                        attribute_type: 0,
                        velocity: scale_7_to_16(vel),
                        attribute_data: 0,
                    }
                }
            }
            MidiEvent::NoteOff(ch, note, vel) => Self::Midi2NoteOff {
                group: g,
                channel: ch & 0x0F,
                note: note & 0x7F,
                attribute_type: 0,
                velocity: scale_7_to_16(vel),
                attribute_data: 0,
            },
            MidiEvent::PitchBend(ch, bend14) => Self::Midi2ChannelPitchBend {
                group: g,
                channel: ch & 0x0F,
                data: scale_14_to_32(bend14),
            },
            MidiEvent::ControlChange(ch, cc, val) => Self::Midi2ControlChange {
                group: g,
                channel: ch & 0x0F,
                index: cc & 0x7F,
                value: scale_7_to_32(val),
            },
            MidiEvent::ProgramChange(ch, prog) => Self::Midi2ProgramChange {
                group: g,
                channel: ch & 0x0F,
                option_flags: 0,
                program: prog & 0x7F,
                bank_msb: 0,
                bank_lsb: 0,
            },
            MidiEvent::Aftertouch(ch, pressure) => Self::Midi2ChannelPressure {
                group: g,
                channel: ch & 0x0F,
                pressure: scale_7_to_32(pressure),
            },
            MidiEvent::PolyPressure(ch, note, pressure) => Self::Midi2PolyPressure {
                group: g,
                channel: ch & 0x0F,
                note: note & 0x7F,
                pressure: scale_7_to_32(pressure),
            },
            MidiEvent::SongPositionPointer(pos) => Self::SystemRealtime {
                group: g,
                status: 0xF2,
                data1: (pos & 0x7F) as u8,
                data2: ((pos >> 7) & 0x7F) as u8,
            },
            MidiEvent::SystemRealtime(status) => Self::SystemRealtime {
                group: g,
                status,
                data1: 0,
                data2: 0,
            },
        }
    }

    /// Encode a [`MidiEvent`] directly as a UMP Type `0x2` (MIDI 1.0 Channel Voice) or `0x1` packet.
    #[inline]
    pub const fn from_midi1_packet(group: u8, event: MidiEvent) -> UmpPacket {
        let g = group & 0x0F;
        match event {
            MidiEvent::NoteOn(ch, note, vel) => Self::Midi1ChannelVoice {
                group: g,
                status: 0x90,
                channel: ch & 0x0F,
                data1: note & 0x7F,
                data2: vel & 0x7F,
            }
            .to_packet(),
            MidiEvent::NoteOff(ch, note, vel) => Self::Midi1ChannelVoice {
                group: g,
                status: 0x80,
                channel: ch & 0x0F,
                data1: note & 0x7F,
                data2: vel & 0x7F,
            }
            .to_packet(),
            MidiEvent::PitchBend(ch, bend14) => {
                let v = bend14 & 0x3FFF;
                Self::Midi1ChannelVoice {
                    group: g,
                    status: 0xE0,
                    channel: ch & 0x0F,
                    data1: (v & 0x7F) as u8,
                    data2: ((v >> 7) & 0x7F) as u8,
                }
                .to_packet()
            }
            MidiEvent::ControlChange(ch, cc, val) => Self::Midi1ChannelVoice {
                group: g,
                status: 0xB0,
                channel: ch & 0x0F,
                data1: cc & 0x7F,
                data2: val & 0x7F,
            }
            .to_packet(),
            MidiEvent::ProgramChange(ch, prog) => Self::Midi1ChannelVoice {
                group: g,
                status: 0xC0,
                channel: ch & 0x0F,
                data1: prog & 0x7F,
                data2: 0,
            }
            .to_packet(),
            MidiEvent::Aftertouch(ch, pressure) => Self::Midi1ChannelVoice {
                group: g,
                status: 0xD0,
                channel: ch & 0x0F,
                data1: pressure & 0x7F,
                data2: 0,
            }
            .to_packet(),
            MidiEvent::PolyPressure(ch, note, pressure) => Self::Midi1ChannelVoice {
                group: g,
                status: 0xA0,
                channel: ch & 0x0F,
                data1: note & 0x7F,
                data2: pressure & 0x7F,
            }
            .to_packet(),
            MidiEvent::SongPositionPointer(pos) => Self::SystemRealtime {
                group: g,
                status: 0xF2,
                data1: (pos & 0x7F) as u8,
                data2: ((pos >> 7) & 0x7F) as u8,
            }
            .to_packet(),
            MidiEvent::SystemRealtime(status) => Self::SystemRealtime {
                group: g,
                status,
                data1: 0,
                data2: 0,
            }
            .to_packet(),
        }
    }

    /// Downscale this [`UmpMessage`] to a legacy [`MidiEvent`] per M2-104-UM, if expressible.
    #[inline]
    pub const fn to_midi1(&self) -> Option<MidiEvent> {
        match *self {
            Self::Midi2NoteOn {
                channel,
                note,
                velocity,
                ..
            } => {
                let vel7 = if velocity == 0 {
                    0
                } else {
                    let s = scale_16_to_7(velocity);
                    if s == 0 {
                        1
                    } else {
                        s
                    }
                };
                if vel7 == 0 {
                    Some(MidiEvent::NoteOff(channel & 0x0F, note & 0x7F, 0))
                } else {
                    Some(MidiEvent::NoteOn(channel & 0x0F, note & 0x7F, vel7))
                }
            }
            Self::Midi2NoteOff {
                channel,
                note,
                velocity,
                ..
            } => Some(MidiEvent::NoteOff(
                channel & 0x0F,
                note & 0x7F,
                scale_16_to_7(velocity),
            )),
            Self::Midi2PolyPressure {
                channel,
                note,
                pressure,
                ..
            } => Some(MidiEvent::PolyPressure(
                channel & 0x0F,
                note & 0x7F,
                scale_32_to_7(pressure),
            )),
            Self::Midi2ControlChange {
                channel,
                index,
                value,
                ..
            } => Some(MidiEvent::ControlChange(
                channel & 0x0F,
                index & 0x7F,
                scale_32_to_7(value),
            )),
            Self::Midi2ProgramChange {
                channel, program, ..
            } => Some(MidiEvent::ProgramChange(channel & 0x0F, program & 0x7F)),
            Self::Midi2ChannelPressure {
                channel, pressure, ..
            } => Some(MidiEvent::Aftertouch(
                channel & 0x0F,
                scale_32_to_7(pressure),
            )),
            Self::Midi2ChannelPitchBend { channel, data, .. } => {
                Some(MidiEvent::PitchBend(channel & 0x0F, scale_32_to_14(data)))
            }
            Self::Midi1ChannelVoice {
                status,
                channel,
                data1,
                data2,
                ..
            } => match status & 0xF0 {
                0x80 => Some(MidiEvent::NoteOff(
                    channel & 0x0F,
                    data1 & 0x7F,
                    data2 & 0x7F,
                )),
                0x90 => {
                    if (data2 & 0x7F) == 0 {
                        Some(MidiEvent::NoteOff(channel & 0x0F, data1 & 0x7F, 0))
                    } else {
                        Some(MidiEvent::NoteOn(
                            channel & 0x0F,
                            data1 & 0x7F,
                            data2 & 0x7F,
                        ))
                    }
                }
                0xA0 => Some(MidiEvent::PolyPressure(
                    channel & 0x0F,
                    data1 & 0x7F,
                    data2 & 0x7F,
                )),
                0xB0 => Some(MidiEvent::ControlChange(
                    channel & 0x0F,
                    data1 & 0x7F,
                    data2 & 0x7F,
                )),
                0xC0 => Some(MidiEvent::ProgramChange(channel & 0x0F, data1 & 0x7F)),
                0xD0 => Some(MidiEvent::Aftertouch(channel & 0x0F, data1 & 0x7F)),
                0xE0 => {
                    let bend = (((data2 & 0x7F) as u16) << 7) | ((data1 & 0x7F) as u16);
                    Some(MidiEvent::PitchBend(channel & 0x0F, bend))
                }
                _ => None,
            },
            Self::SystemRealtime {
                status,
                data1,
                data2,
                ..
            } => match status {
                0xF2 => {
                    let pos = (((data2 & 0x7F) as u16) << 7) | ((data1 & 0x7F) as u16);
                    Some(MidiEvent::SongPositionPointer(pos))
                }
                0xF8 | 0xFA | 0xFB | 0xFC | 0xFE | 0xFF => Some(MidiEvent::SystemRealtime(status)),
                _ => None,
            },
            _ => None,
        }
    }
}

#[inline]
const fn midi2_header(group: u8, status: u8, channel: u8, b2: u8, b3: u8) -> u32 {
    (0x4 << 28)
        | (((group & 0x0F) as u32) << 24)
        | (((status & 0x0F) as u32) << 20)
        | (((channel & 0x0F) as u32) << 16)
        | ((b2 as u32) << 8)
        | (b3 as u32)
}

/// Pack raw 7-bit SysEx payload bytes (excluding `0xF0`/`0xF7` framing) into Type `0x3` packets.
///
/// Writes into caller-provided `out_packets` with zero heap allocations and returns packet count.
pub fn pack_sysex7(group: u8, data: &[u8], out_packets: &mut [UmpPacket]) -> usize {
    if out_packets.is_empty() {
        return 0;
    }
    if data.is_empty() {
        out_packets[0] = UmpMessage::Data64SysEx7 {
            group: group & 0x0F,
            status: 0x0,
            num_bytes: 0,
            payload: [0; 6],
        }
        .to_packet();
        return 1;
    }

    let total_chunks = data.len().div_ceil(6);
    if out_packets.len() < total_chunks {
        return 0;
    }

    let mut written = 0usize;
    for (idx, chunk) in data.chunks(6).enumerate() {
        let status = if total_chunks == 1 {
            0x0
        } else if idx == 0 {
            0x1
        } else if idx + 1 == total_chunks {
            0x3
        } else {
            0x2
        };
        let mut payload = [0u8; 6];
        for (slot, &b) in payload.iter_mut().zip(chunk.iter()) {
            *slot = b & 0x7F;
        }
        out_packets[written] = UmpMessage::Data64SysEx7 {
            group: group & 0x0F,
            status,
            num_bytes: chunk.len() as u8,
            payload,
        }
        .to_packet();
        written += 1;
    }
    written
}

/// Unpack a sequence of Type `0x3` SysEx7 [`UmpPacket`] frames into `out_data` with zero allocation.
///
/// Returns the byte count written once a complete `0x0` (single) or `0x1..0x3` sequence finishes,
/// or `None` if malformed or `out_data` overflows.
pub fn unpack_sysex7(packets: &[UmpPacket], out_data: &mut [u8]) -> Option<usize> {
    let mut offset = 0usize;
    let mut in_stream = false;
    let mut completed = false;

    for pkt in packets {
        let UmpMessage::Data64SysEx7 {
            status,
            num_bytes,
            payload,
            ..
        } = UmpMessage::from_packet(pkt)?
        else {
            return None;
        };
        let n = (num_bytes as usize).min(6);
        if offset + n > out_data.len() {
            return None;
        }
        out_data[offset..offset + n].copy_from_slice(&payload[..n]);
        offset += n;

        match status {
            0x0 if !in_stream => {
                completed = true;
                break;
            }
            0x1 if !in_stream => {
                in_stream = true;
            }
            0x2 if in_stream => {}
            0x3 if in_stream => {
                completed = true;
                break;
            }
            _ => return None,
        }
    }

    completed.then_some(offset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::allocator::AllocGuard;

    #[test]
    fn test_ump_m2_104_bit_scaling_roundtrip_exact() {
        for v in 0u8..=127 {
            assert_eq!(scale_16_to_7(scale_7_to_16(v)), v);
            assert_eq!(scale_32_to_7(scale_7_to_32(v)), v);
        }
        assert_eq!(scale_7_to_16(0), 0);
        assert_eq!(scale_7_to_16(64), 0x8000);
        assert_eq!(scale_7_to_16(127), 0xFFFF);
        assert_eq!(scale_7_to_32(0), 0);
        assert_eq!(scale_7_to_32(64), 0x8000_0000);
        assert_eq!(scale_7_to_32(127), 0xFFFF_FFFF);

        for v in [0u16, 1, 4096, 8192, 12000, 16383] {
            assert_eq!(scale_32_to_14(scale_14_to_32(v)), v);
        }
        assert_eq!(scale_14_to_32(8192), 0x8000_0000);
        assert_eq!(scale_14_to_32(16383), 0xFFFF_FFFF);
    }

    #[test]
    fn test_ump_message_packet_and_wire_roundtrip() {
        let msgs = [
            UmpMessage::UtilityJrClock {
                sender_time: 0xBEEF,
            },
            UmpMessage::SystemRealtime {
                group: 2,
                status: 0xF8,
                data1: 0,
                data2: 0,
            },
            UmpMessage::Midi2NoteOn {
                group: 3,
                channel: 5,
                note: 60,
                attribute_type: 1,
                velocity: 0xC000,
                attribute_data: 0x1234,
            },
            UmpMessage::Midi2ControlChange {
                group: 1,
                channel: 9,
                index: 74,
                value: 0xDEAD_BEEF,
            },
            UmpMessage::Midi2PerNotePitchBend {
                group: 0,
                channel: 4,
                note: 64,
                data: 0x8123_4567,
            },
            UmpMessage::Midi2ProgramChange {
                group: 7,
                channel: 15,
                option_flags: 1,
                program: 42,
                bank_msb: 12,
                bank_lsb: 34,
            },
        ];

        let mut buf = [0u8; 16];
        for msg in msgs {
            let pkt = msg.to_packet();
            let written = pkt.write_be_bytes(&mut buf);
            assert_eq!(written, (pkt.word_count as usize) * 4);
            let (decoded_pkt, consumed) = UmpPacket::read_be_packet(&buf[..written]).unwrap();
            assert_eq!(consumed, written);
            assert_eq!(decoded_pkt, pkt);
            assert_eq!(UmpMessage::from_packet(&decoded_pkt), Some(msg));
        }
    }

    #[test]
    fn test_ump_midi1_translation_preserves_semantics() {
        let events = [
            MidiEvent::NoteOn(2, 60, 100),
            MidiEvent::NoteOff(2, 60, 64),
            MidiEvent::ControlChange(4, 1, 96),
            MidiEvent::PitchBend(1, 10000),
            MidiEvent::Aftertouch(3, 88),
            MidiEvent::PolyPressure(5, 72, 55),
            MidiEvent::ProgramChange(6, 17),
            MidiEvent::SongPositionPointer(512),
            MidiEvent::SystemRealtime(0xF8),
        ];

        for ev in events {
            let ump = UmpMessage::from_midi1(0, ev);
            assert_eq!(ump.to_midi1(), Some(ev));
            let pkt1 = UmpMessage::from_midi1_packet(1, ev);
            assert_eq!(UmpMessage::from_packet(&pkt1).unwrap().to_midi1(), Some(ev));
        }
    }

    #[test]
    fn test_ump_sysex7_pack_unpack_roundtrip() {
        let payload = [
            0x7E, 0x7F, 0x06, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A,
        ];
        let mut pkts = [UmpPacket::new_32(0); 8];
        let count = pack_sysex7(2, &payload, &mut pkts);
        assert_eq!(count, 3);
        let mut out = [0u8; 32];
        let decoded_len = unpack_sysex7(&pkts[..count], &mut out).unwrap();
        assert_eq!(decoded_len, payload.len());
        assert_eq!(&out[..decoded_len], &payload);
    }

    #[test]
    fn test_ump_zero_alloc_under_guard() {
        let _guard = AllocGuard::new();
        let mut wire = [0u8; 16];
        let msg = UmpMessage::from_midi1(2, MidiEvent::NoteOn(3, 64, 110));
        let pkt = msg.to_packet();
        let n = pkt.write_be_bytes(&mut wire);
        let (rt_pkt, _) = UmpPacket::read_be_packet(&wire[..n]).unwrap();
        let rt_msg = UmpMessage::from_packet(&rt_pkt).unwrap();
        let back = rt_msg.to_midi1().unwrap();
        assert_eq!(back, MidiEvent::NoteOn(3, 64, 110));

        let sysex = [0x7E, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05];
        let mut pkts = [UmpPacket::new_32(0); 4];
        let cnt = pack_sysex7(0, &sysex, &mut pkts);
        let mut out = [0u8; 16];
        let len = unpack_sysex7(&pkts[..cnt], &mut out).unwrap();
        assert_eq!(len, sysex.len());
    }
}
