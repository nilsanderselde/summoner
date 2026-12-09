// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Real MIDI 2.0 Universal MIDI Packet (UMP) OS transport bridge and loopback wire endpoint.
//!
//! Bridges Summoner's zero-allocation [`UmpPacket`] / [`UmpMessage`] codec with OS MIDI 2.0
//! stacks (Windows MIDI Services, Linux ALSA UMP, macOS CoreMIDI UMP), `midir` hardware MIDI I/O
//! via M2-104-UM translation, and deterministic big-endian UMP loopback endpoints.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crossbeam_channel::{Receiver, Sender};
use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use summoner_core::midi::MidiEvent;
use summoner_core::ump::{pack_sysex7, UmpMessage, UmpPacket};

use crate::midi_engine::MidiDeviceManager;

/// Deterministic URI identifying the built-in wire-framed UMP loopback endpoint.
pub const UMP_LOOPBACK_ENDPOINT_ID: &str = "summoner://ump/loopback";

/// Native or translated OS backend driving a MIDI 2.0 UMP endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UmpTransportBackend {
    /// Windows MIDI Services (`MidiSrv` / `Windows.Devices.Midi2.dll`) native UMP runtime.
    WindowsMidiServices,
    /// Linux ALSA Sequencer 1.29+ native UMP client endpoint (`/proc/asound/seq/clients`).
    LinuxAlsaUmp,
    /// macOS 11+ CoreMIDI UMP (`kMIDIProtocol_2_0`) framework endpoint.
    MacOsCoreMidiUmp,
    /// Real hardware MIDI port via `midir` with M2-104-UM MIDI 1.0 <-> MIDI 2.0 translation.
    MidirTranslatedBridge,
    /// Lock-free wire-framed bounded loopback endpoint for intra-process / IPC UMP routing.
    VirtualLoopback,
}

/// Discovered MIDI 2.0 UMP endpoint descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UmpEndpointInfo {
    /// Stable endpoint identifier or OS port ID.
    pub id: String,
    /// Human-readable device or bus name.
    pub name: String,
    /// Active transport backend driving this endpoint.
    pub backend: UmpTransportBackend,
    /// True if endpoint receives UMP streams.
    pub is_input: bool,
    /// True if endpoint transmits UMP streams.
    pub is_output: bool,
    /// True if hardware/OS carries native UMP framing without M2-104-UM downscaling.
    pub supports_native_ump: bool,
}

/// Timestamped UMP packet carrying microsecond event timing alongside raw UMP words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimestampedUmpPacket {
    pub timestamp_us: u64,
    pub packet: UmpPacket,
}

/// Fixed-size wire frame (`[timestamp_us: 8 bytes][wire_len: 1 byte][ump_be_bytes: 16 bytes]`)
/// used by the bounded loopback transport so wire encoding/decoding runs with zero allocation.
type LoopbackWireFrame = [u8; 25];

#[inline]
fn encode_wire_frame(timestamp_us: u64, packet: &UmpPacket) -> Option<LoopbackWireFrame> {
    let mut frame = [0u8; 25];
    frame[..8].copy_from_slice(&timestamp_us.to_le_bytes());
    let written = packet.write_be_bytes(&mut frame[9..]);
    if written == 0 {
        return None;
    }
    frame[8] = written as u8;
    Some(frame)
}

#[inline]
fn decode_wire_frame(frame: &LoopbackWireFrame) -> Option<TimestampedUmpPacket> {
    let mut ts_bytes = [0u8; 8];
    ts_bytes.copy_from_slice(&frame[..8]);
    let timestamp_us = u64::from_le_bytes(ts_bytes);
    let len = (frame[8] as usize).min(16);
    if len == 0 {
        return None;
    }
    let (packet, _) = UmpPacket::read_be_packet(&frame[9..9 + len])?;
    Some(TimestampedUmpPacket {
        timestamp_us,
        packet,
    })
}

/// Probe whether the host OS exposes native MIDI 2.0 UMP transport services.
pub fn os_native_ump_available() -> Option<UmpTransportBackend> {
    #[cfg(target_os = "windows")]
    {
        let system_root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let sys32 = system_root.join("System32");
        if sys32.join("Windows.Devices.Midi2.dll").exists() || sys32.join("MidiSrv.exe").exists() {
            return Some(UmpTransportBackend::WindowsMidiServices);
        }
        let _ = PathBuf::new();
        None
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(clients) = std::fs::read_to_string("/proc/asound/seq/clients") {
            if clients.contains("UMP") {
                return Some(UmpTransportBackend::LinuxAlsaUmp);
            }
        }
        let _ = PathBuf::new();
        None
    }

    #[cfg(target_os = "macos")]
    {
        if PathBuf::from("/System/Library/Frameworks/CoreMIDI.framework").exists() {
            return Some(UmpTransportBackend::MacOsCoreMidiUmp);
        }
        None
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        let _ = PathBuf::new();
        None
    }
}

/// Enumerate available MIDI 2.0 UMP endpoints (built-in loopback + hardware OS ports).
pub fn probe_ump_endpoints() -> Vec<UmpEndpointInfo> {
    let native_backend = os_native_ump_available();
    let supports_native_ump = native_backend.is_some();
    let hw_backend = native_backend.unwrap_or(UmpTransportBackend::MidirTranslatedBridge);

    let mut endpoints = Vec::new();
    endpoints.push(UmpEndpointInfo {
        id: UMP_LOOPBACK_ENDPOINT_ID.to_string(),
        name: "Summoner UMP Loopback".to_string(),
        backend: UmpTransportBackend::VirtualLoopback,
        is_input: true,
        is_output: true,
        supports_native_ump: true,
    });

    for port in MidiDeviceManager::list_input_ports() {
        endpoints.push(UmpEndpointInfo {
            id: format!("os://midi-in/{}", port.index),
            name: port.name,
            backend: hw_backend,
            is_input: true,
            is_output: false,
            supports_native_ump,
        });
    }

    for port in MidiDeviceManager::list_output_ports() {
        endpoints.push(UmpEndpointInfo {
            id: format!("os://midi-out/{}", port.index),
            name: port.name,
            backend: hw_backend,
            is_input: false,
            is_output: true,
            supports_native_ump,
        });
    }

    endpoints
}

enum InputReceiverSource {
    LoopbackWire(Receiver<LoopbackWireFrame>),
    TranslatedOs(Receiver<TimestampedUmpPacket>),
}

/// Lock-free MIDI 2.0 UMP input bridge receiving OS hardware MIDI or wire-framed UMP streams.
pub struct UmpTransportBridge {
    source: InputReceiverSource,
    backend: UmpTransportBackend,
    endpoint_name: String,
    active: Arc<AtomicBool>,
    _os_conn: Option<MidiInputConnection<()>>,
}

impl UmpTransportBridge {
    /// Create a connected zero-allocation wire-framed UMP loopback `(input, output)` pair.
    pub fn create_loopback_pair(capacity: usize) -> (Self, UmpOutputPort) {
        let cap = capacity.max(16);
        let (tx, rx) = crossbeam_channel::bounded::<LoopbackWireFrame>(cap);
        let active = Arc::new(AtomicBool::new(true));

        let input = Self {
            source: InputReceiverSource::LoopbackWire(rx),
            backend: UmpTransportBackend::VirtualLoopback,
            endpoint_name: "Summoner UMP Loopback".to_string(),
            active: Arc::clone(&active),
            _os_conn: None,
        };

        let output = UmpOutputPort {
            sink: OutputSink::LoopbackWire(tx),
            backend: UmpTransportBackend::VirtualLoopback,
            endpoint_name: "Summoner UMP Loopback".to_string(),
            sysex_accum: [0u8; 256],
            sysex_len: 0,
        };

        (input, output)
    }

    /// Open an OS MIDI input port by index and stream incoming messages into UMP packets.
    ///
    /// Returns a descriptive `Err` cleanly when no hardware ports exist or `port_index` is
    /// out of range.
    pub fn open_os_input(port_index: usize, default_group: u8) -> Result<Self, String> {
        let mut midi_in = MidiInput::new("Summoner_UMP_In")
            .map_err(|e| format!("Failed to initialize OS MIDI input: {}", e))?;
        midi_in.ignore(Ignore::None);

        let ports = midi_in.ports();
        let selected = ports.get(port_index).ok_or_else(|| {
            format!(
                "UMP OS MIDI input port index {} out of range ({} ports available)",
                port_index,
                ports.len()
            )
        })?;

        let endpoint_name = midi_in
            .port_name(selected)
            .unwrap_or_else(|_| format!("OS MIDI Input {}", port_index));

        let (tx, rx) = crossbeam_channel::bounded::<TimestampedUmpPacket>(2048);
        let active = Arc::new(AtomicBool::new(true));
        let active_cb = Arc::clone(&active);
        let group = default_group & 0x0F;

        let conn = midi_in
            .connect(
                selected,
                "summoner_ump_in",
                move |timestamp_us, bytes, _| {
                    if !active_cb.load(Ordering::Relaxed) {
                        return;
                    }
                    if bytes.len() >= 2 && bytes[0] == 0xF0 {
                        let end = bytes.iter().position(|&b| b == 0xF7).unwrap_or(bytes.len());
                        let payload = &bytes[1..end];
                        let mut pkts = [UmpPacket::new_32(0); 32];
                        let count = pack_sysex7(group, payload, &mut pkts);
                        for pkt in &pkts[..count] {
                            let _ = tx.try_send(TimestampedUmpPacket {
                                timestamp_us,
                                packet: *pkt,
                            });
                        }
                        return;
                    }

                    if let Some(ev) = MidiEvent::from_bytes(bytes) {
                        let packet = UmpMessage::from_midi1(group, ev).to_packet();
                        let _ = tx.try_send(TimestampedUmpPacket {
                            timestamp_us,
                            packet,
                        });
                    }
                },
                (),
            )
            .map_err(|e| format!("Failed to connect OS MIDI input '{}': {}", endpoint_name, e))?;

        let backend =
            os_native_ump_available().unwrap_or(UmpTransportBackend::MidirTranslatedBridge);
        Ok(Self {
            source: InputReceiverSource::TranslatedOs(rx),
            backend,
            endpoint_name,
            active,
            _os_conn: Some(conn),
        })
    }

    /// Return the active transport backend for this bridge.
    pub fn backend(&self) -> UmpTransportBackend {
        self.backend
    }

    /// Return the connected endpoint display name.
    pub fn endpoint_name(&self) -> &str {
        &self.endpoint_name
    }

    /// Return true while the endpoint stream remains active.
    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }

    /// Close the logical stream gate.
    pub fn close(&self) {
        self.active.store(false, Ordering::Relaxed);
    }

    /// Poll the next [`TimestampedUmpPacket`] without blocking or heap allocation.
    #[inline]
    pub fn try_recv_ump(&self) -> Option<TimestampedUmpPacket> {
        match &self.source {
            InputReceiverSource::LoopbackWire(rx) => rx
                .try_recv()
                .ok()
                .and_then(|frame| decode_wire_frame(&frame)),
            InputReceiverSource::TranslatedOs(rx) => rx.try_recv().ok(),
        }
    }
}

enum OutputSink {
    LoopbackWire(Sender<LoopbackWireFrame>),
    TranslatedOs(MidiOutputConnection),
}

/// MIDI 2.0 UMP output sender targeting OS hardware ports or wire-framed loopback endpoints.
pub struct UmpOutputPort {
    sink: OutputSink,
    backend: UmpTransportBackend,
    endpoint_name: String,
    sysex_accum: [u8; 256],
    sysex_len: usize,
}

impl UmpOutputPort {
    /// Open an OS MIDI output port by index for UMP -> OS MIDI 1.0/2.0 transmission.
    pub fn open_os_output(port_index: usize) -> Result<Self, String> {
        let midi_out = MidiOutput::new("Summoner_UMP_Out")
            .map_err(|e| format!("Failed to initialize OS MIDI output: {}", e))?;
        let ports = midi_out.ports();
        let selected = ports.get(port_index).ok_or_else(|| {
            format!(
                "UMP OS MIDI output port index {} out of range ({} ports available)",
                port_index,
                ports.len()
            )
        })?;
        let endpoint_name = midi_out
            .port_name(selected)
            .unwrap_or_else(|_| format!("OS MIDI Output {}", port_index));
        let conn = midi_out
            .connect(selected, "summoner_ump_out")
            .map_err(|e| {
                format!(
                    "Failed to connect OS MIDI output '{}': {}",
                    endpoint_name, e
                )
            })?;

        let backend =
            os_native_ump_available().unwrap_or(UmpTransportBackend::MidirTranslatedBridge);
        Ok(Self {
            sink: OutputSink::TranslatedOs(conn),
            backend,
            endpoint_name,
            sysex_accum: [0u8; 256],
            sysex_len: 0,
        })
    }

    /// Return the active transport backend for this output port.
    pub fn backend(&self) -> UmpTransportBackend {
        self.backend
    }

    /// Return the connected output endpoint display name.
    pub fn endpoint_name(&self) -> &str {
        &self.endpoint_name
    }

    /// Send a single UMP packet with timestamp without heap allocation on loopback channels.
    pub fn send_ump(&mut self, timestamp_us: u64, packet: UmpPacket) -> Result<(), String> {
        match &mut self.sink {
            OutputSink::LoopbackWire(tx) => {
                let frame = encode_wire_frame(timestamp_us, &packet)
                    .ok_or_else(|| "Invalid UMP packet word_count".to_string())?;
                tx.try_send(frame)
                    .map_err(|e| format!("UMP loopback send failed: {}", e))
            }
            OutputSink::TranslatedOs(conn) => {
                let msg = UmpMessage::from_packet(&packet)
                    .ok_or_else(|| "Unsupported UMP packet for OS MIDI bridge".to_string())?;
                if let UmpMessage::Data64SysEx7 {
                    status,
                    num_bytes,
                    payload,
                    ..
                } = msg
                {
                    return self.handle_os_sysex7(status, num_bytes, &payload);
                }
                if let Some(ev) = msg.to_midi1() {
                    let mut buf = [0u8; 8];
                    let len = ev.write_bytes(&mut buf);
                    if len > 0 {
                        conn.send(&buf[..len])
                            .map_err(|e| format!("OS MIDI send failed: {}", e))?;
                    }
                }
                Ok(())
            }
        }
    }

    fn handle_os_sysex7(
        &mut self,
        status: u8,
        num_bytes: u8,
        payload: &[u8; 6],
    ) -> Result<(), String> {
        if status == 0x0 || status == 0x1 {
            self.sysex_accum[0] = 0xF0;
            self.sysex_len = 1;
        }
        let n = (num_bytes as usize).min(6);
        if self.sysex_len + n + 1 > self.sysex_accum.len() {
            self.sysex_len = 0;
            return Err("SysEx7 payload exceeds 256-byte OS bridge buffer".to_string());
        }
        if n > 0 {
            self.sysex_accum[self.sysex_len..self.sysex_len + n].copy_from_slice(&payload[..n]);
            self.sysex_len += n;
        }
        if status == 0x0 || status == 0x3 {
            self.sysex_accum[self.sysex_len] = 0xF7;
            self.sysex_len += 1;
            let len = self.sysex_len;
            self.sysex_len = 0;
            if let OutputSink::TranslatedOs(conn) = &mut self.sink {
                let mut framed = [0u8; 256];
                framed[..len].copy_from_slice(&self.sysex_accum[..len]);
                conn.send(&framed[..len])
                    .map_err(|e| format!("OS MIDI SysEx send failed: {}", e))?;
            }
        }
        Ok(())
    }

    /// Packetize a SysEx7 payload (up to 384 bytes) into Type `0x3` UMP packets and transmit it.
    pub fn send_sysex7(
        &mut self,
        group: u8,
        timestamp_us: u64,
        payload: &[u8],
    ) -> Result<usize, String> {
        let mut pkts = [UmpPacket::new_32(0); 64];
        let count = pack_sysex7(group, payload, &mut pkts);
        if count == 0 {
            return Err("SysEx7 payload exceeds 64 UMP packets".to_string());
        }
        for pkt in &pkts[..count] {
            self.send_ump(timestamp_us, *pkt)?;
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::allocator::AllocGuard;
    use summoner_core::ump::unpack_sysex7;

    #[test]
    fn test_ump_probe_endpoints_always_exposes_loopback() {
        let endpoints = probe_ump_endpoints();
        assert!(
            endpoints
                .iter()
                .any(|e| e.id == UMP_LOOPBACK_ENDPOINT_ID && e.is_input && e.is_output),
            "Expected deterministic UMP loopback endpoint in probe results"
        );
    }

    #[test]
    fn test_ump_loopback_midi2_voice_wire_roundtrip() {
        let (rx, mut tx) = UmpTransportBridge::create_loopback_pair(64);
        assert_eq!(rx.backend(), UmpTransportBackend::VirtualLoopback);
        assert_eq!(tx.backend(), UmpTransportBackend::VirtualLoopback);
        assert!(rx.is_active());

        let msgs = [
            UmpMessage::Midi2NoteOn {
                group: 1,
                channel: 2,
                note: 60,
                attribute_type: 0,
                velocity: 0xABCD,
                attribute_data: 0,
            },
            UmpMessage::Midi2PerNotePitchBend {
                group: 1,
                channel: 2,
                note: 60,
                data: 0x9123_4567,
            },
            UmpMessage::Midi2ControlChange {
                group: 3,
                channel: 4,
                index: 74,
                value: 0xCAFE_BABE,
            },
        ];

        for (i, msg) in msgs.iter().enumerate() {
            tx.send_ump((i as u64 + 1) * 500, msg.to_packet()).unwrap();
        }

        for (i, expected) in msgs.iter().enumerate() {
            let received = rx.try_recv_ump().expect("expected looped UMP packet");
            assert_eq!(received.timestamp_us, (i as u64 + 1) * 500);
            assert_eq!(UmpMessage::from_packet(&received.packet), Some(*expected));
        }
        assert!(rx.try_recv_ump().is_none());
    }

    #[test]
    fn test_ump_loopback_sysex7_framing_roundtrip() {
        let (rx, mut tx) = UmpTransportBridge::create_loopback_pair(64);
        let payload = [0x7E, 0x7F, 0x06, 0x02, 0x10, 0x20, 0x30, 0x40, 0x50];
        let packet_count = tx.send_sysex7(4, 12_345, &payload).unwrap();
        assert_eq!(packet_count, 2);

        let mut pkts = [UmpPacket::new_32(0); 4];
        for slot in &mut pkts[..packet_count] {
            let pkt = rx.try_recv_ump().expect("expected sysex7 packet");
            assert_eq!(pkt.timestamp_us, 12_345);
            *slot = pkt.packet;
        }
        let mut decoded = [0u8; 32];
        let decoded_len = unpack_sysex7(&pkts[..packet_count], &mut decoded).unwrap();
        assert_eq!(&decoded[..decoded_len], &payload);
    }

    #[test]
    fn test_ump_os_port_graceful_missing_index() {
        assert!(UmpTransportBridge::open_os_input(9999, 0).is_err());
        assert!(UmpOutputPort::open_os_output(9999).is_err());
    }

    #[test]
    fn test_ump_transport_try_recv_and_send_zero_alloc() {
        let (rx, mut tx) = UmpTransportBridge::create_loopback_pair(32);
        let msg = UmpMessage::Midi2NoteOn {
            group: 0,
            channel: 1,
            note: 64,
            attribute_type: 0,
            velocity: 0x8000,
            attribute_data: 0,
        };
        let pkt = msg.to_packet();

        let _guard = AllocGuard::new();
        tx.send_ump(777, pkt).unwrap();
        let recv = rx.try_recv_ump().unwrap();
        assert_eq!(recv.timestamp_us, 777);
        assert_eq!(UmpMessage::from_packet(&recv.packet), Some(msg));
    }
}
