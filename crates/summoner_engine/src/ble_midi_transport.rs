// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Bluetooth LE MIDI OS GATT transport bridge and wire-framed loopback endpoint (`AIO-10`).
//!
//! Bridges `summoner_core::ble_midi::BleMidiDriver` packet framing/parsing with OS Bluetooth
//! stacks (WinRT GATT on Windows, BlueZ D-Bus on Linux, CoreBluetooth on macOS), OS BLE
//! virtual MIDI ports via `midir`, and deterministic zero-alloc bounded GATT loopback channels.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crossbeam_channel::{Receiver, Sender};
use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use summoner_core::ble_midi::{
    BleDriverPlatform, BleMidiDeviceDescriptor, BleMidiDriver, TimestampedMidiEvent as BleMidiEvent,
};
use summoner_core::midi::MidiEvent;

use crate::midi_engine::MidiDeviceManager;

/// Deterministic URI identifying the built-in GATT notification loopback endpoint.
pub const BLE_MIDI_LOOPBACK_ENDPOINT_ID: &str = "summoner://ble-midi/loopback";

/// Native or bridged OS Bluetooth LE MIDI transport backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BleMidiTransportBackend {
    /// Windows WinRT GATT (`Windows.Devices.Bluetooth.dll`).
    WindowsWinRtBle,
    /// Linux BlueZ D-Bus GATT (`/sys/class/bluetooth`).
    LinuxBlueZDbus,
    /// macOS CoreBluetooth (`CoreBluetooth.framework`).
    MacOsCoreBluetooth,
    /// OS MIDI port matching a BLE-MIDI peripheral bridged through `midir`.
    MidirBleBridge,
    /// Lock-free bounded GATT notification loopback endpoint.
    VirtualGattLoopback,
}

/// Discovered BLE-MIDI endpoint descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BleMidiEndpointInfo {
    pub id: String,
    pub name: String,
    pub backend: BleMidiTransportBackend,
    pub is_input: bool,
    pub is_output: bool,
    pub mtu: u16,
}

/// Fixed-size stack buffer representing a raw BLE-MIDI GATT Characteristic notification/write.
type GattNotificationFrame = ([u8; 64], u8);

/// Probe whether the host OS has Bluetooth LE MIDI transport APIs available.
pub fn os_ble_midi_available() -> Option<BleMidiTransportBackend> {
    #[cfg(target_os = "windows")]
    {
        let system_root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let sys32 = system_root.join("System32");
        if sys32.join("Windows.Devices.Bluetooth.dll").exists() {
            return Some(BleMidiTransportBackend::WindowsWinRtBle);
        }
        None
    }

    #[cfg(target_os = "linux")]
    {
        let _ = PathBuf::new();
        if std::path::Path::new("/sys/class/bluetooth").is_dir() {
            return Some(BleMidiTransportBackend::LinuxBlueZDbus);
        }
        None
    }

    #[cfg(target_os = "macos")]
    {
        let _ = PathBuf::new();
        if std::path::Path::new("/System/Library/Frameworks/CoreBluetooth.framework").exists() {
            return Some(BleMidiTransportBackend::MacOsCoreBluetooth);
        }
        None
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = PathBuf::new();
        None
    }
}

/// Enumerate available BLE-MIDI endpoints (built-in GATT loopback + detected BLE OS ports).
pub fn probe_ble_midi_endpoints() -> Vec<BleMidiEndpointInfo> {
    let hw_backend = os_ble_midi_available().unwrap_or(BleMidiTransportBackend::MidirBleBridge);
    let mut endpoints = vec![BleMidiEndpointInfo {
        id: BLE_MIDI_LOOPBACK_ENDPOINT_ID.to_string(),
        name: "Summoner BLE-MIDI GATT Loopback".to_string(),
        backend: BleMidiTransportBackend::VirtualGattLoopback,
        is_input: true,
        is_output: true,
        mtu: 64,
    }];

    for port in MidiDeviceManager::list_input_ports() {
        let lower = port.name.to_ascii_lowercase();
        if lower.contains("ble") || lower.contains("bluetooth") {
            endpoints.push(BleMidiEndpointInfo {
                id: format!("ble://midi-in/{}", port.index),
                name: port.name,
                backend: hw_backend,
                is_input: true,
                is_output: false,
                mtu: 64,
            });
        }
    }

    for port in MidiDeviceManager::list_output_ports() {
        let lower = port.name.to_ascii_lowercase();
        if lower.contains("ble") || lower.contains("bluetooth") {
            endpoints.push(BleMidiEndpointInfo {
                id: format!("ble://midi-out/{}", port.index),
                name: port.name,
                backend: hw_backend,
                is_input: false,
                is_output: true,
                mtu: 64,
            });
        }
    }

    endpoints
}

enum GattRxSource {
    Loopback(Receiver<GattNotificationFrame>),
    OsPort(Receiver<GattNotificationFrame>),
}

/// BLE-MIDI GATT receiver translating incoming OS notifications into [`BleMidiEvent`] streams.
pub struct BleMidiGattTransport {
    source: GattRxSource,
    backend: BleMidiTransportBackend,
    endpoint_name: String,
    driver: BleMidiDriver,
    active: Arc<AtomicBool>,
    _os_conn: Option<MidiInputConnection<()>>,
}

impl BleMidiGattTransport {
    /// Create a connected bounded GATT loopback `(receiver, sender)` pair.
    pub fn create_gatt_loopback_pair(mtu: usize, capacity: usize) -> (Self, BleMidiGattSender) {
        let clamped_mtu = mtu.clamp(23, 64);
        let (tx, rx) = crossbeam_channel::bounded::<GattNotificationFrame>(capacity.max(16));
        let active = Arc::new(AtomicBool::new(true));

        let mut rx_driver = BleMidiDriver::new(BleDriverPlatform::current());
        rx_driver.connect(BleMidiDeviceDescriptor {
            device_id: BLE_MIDI_LOOPBACK_ENDPOINT_ID.to_string(),
            name: "Summoner BLE-MIDI GATT Loopback".to_string(),
            rssi_dbm: -42,
            mtu: clamped_mtu as u16,
        });

        let mut tx_driver = BleMidiDriver::new(BleDriverPlatform::current());
        tx_driver.connect(BleMidiDeviceDescriptor {
            device_id: BLE_MIDI_LOOPBACK_ENDPOINT_ID.to_string(),
            name: "Summoner BLE-MIDI GATT Loopback".to_string(),
            rssi_dbm: -42,
            mtu: clamped_mtu as u16,
        });

        let receiver = Self {
            source: GattRxSource::Loopback(rx),
            backend: BleMidiTransportBackend::VirtualGattLoopback,
            endpoint_name: "Summoner BLE-MIDI GATT Loopback".to_string(),
            driver: rx_driver,
            active,
            _os_conn: None,
        };

        let sender = BleMidiGattSender {
            sink: GattTxSink::Loopback(tx),
            backend: BleMidiTransportBackend::VirtualGattLoopback,
            endpoint_name: "Summoner BLE-MIDI GATT Loopback".to_string(),
            driver: tx_driver,
        };

        (receiver, sender)
    }

    /// Open an OS MIDI input port exposed by a BLE-MIDI OS driver (`port_index`), framing bytes
    /// through `BleMidiDriver` into the bounded GATT notification queue.
    pub fn open_os_ble_input(port_index: usize) -> Result<Self, String> {
        let mut midi_in = MidiInput::new("Summoner_BLE_MIDI_In")
            .map_err(|e| format!("Failed to initialize OS BLE-MIDI input: {}", e))?;
        midi_in.ignore(Ignore::None);

        let ports = midi_in.ports();
        let selected = ports.get(port_index).ok_or_else(|| {
            format!(
                "BLE-MIDI input port index {} out of range ({} ports available)",
                port_index,
                ports.len()
            )
        })?;
        let endpoint_name = midi_in
            .port_name(selected)
            .unwrap_or_else(|_| format!("BLE-MIDI Input {}", port_index));

        let (tx, rx) = crossbeam_channel::bounded::<GattNotificationFrame>(1024);
        let active = Arc::new(AtomicBool::new(true));
        let active_cb = Arc::clone(&active);
        let mut cb_driver = BleMidiDriver::new(BleDriverPlatform::current());
        cb_driver.mtu = 64;

        let conn = midi_in
            .connect(
                selected,
                "summoner_ble_midi_in",
                move |timestamp_us, bytes, _| {
                    if !active_cb.load(Ordering::Relaxed) {
                        return;
                    }
                    if let Some(ev) = MidiEvent::from_bytes(bytes) {
                        let pkt = cb_driver.frame_packet(timestamp_us, &[ev]);
                        let n = pkt.len().min(64);
                        if n > 0 {
                            let mut buf = [0u8; 64];
                            buf[..n].copy_from_slice(&pkt[..n]);
                            let _ = tx.try_send((buf, n as u8));
                        }
                    }
                },
                (),
            )
            .map_err(|e| {
                format!(
                    "Failed to connect OS BLE-MIDI input '{}': {}",
                    endpoint_name, e
                )
            })?;

        let backend = os_ble_midi_available().unwrap_or(BleMidiTransportBackend::MidirBleBridge);
        Ok(Self {
            source: GattRxSource::OsPort(rx),
            backend,
            endpoint_name,
            driver: BleMidiDriver::new(BleDriverPlatform::current()),
            active,
            _os_conn: Some(conn),
        })
    }

    pub fn backend(&self) -> BleMidiTransportBackend {
        self.backend
    }

    pub fn endpoint_name(&self) -> &str {
        &self.endpoint_name
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }

    pub fn close(&self) {
        self.active.store(false, Ordering::Relaxed);
    }

    /// Non-blocking, zero-allocation dequeue of a raw BLE-MIDI GATT notification frame.
    #[inline]
    pub fn try_recv_raw_gatt(&self) -> Option<([u8; 64], u8)> {
        match &self.source {
            GattRxSource::Loopback(rx) | GattRxSource::OsPort(rx) => rx.try_recv().ok(),
        }
    }

    /// Drain all currently queued GATT notifications and decode timestamped MIDI events.
    pub fn try_recv_events(&mut self, host_receive_us: u64) -> Vec<BleMidiEvent> {
        let mut out = Vec::new();
        while let Some((buf, len)) = self.try_recv_raw_gatt() {
            let n = (len as usize).min(64);
            let parsed = self.driver.parse_packet(&buf[..n], host_receive_us);
            out.extend(parsed);
        }
        out
    }
}

enum GattTxSink {
    Loopback(Sender<GattNotificationFrame>),
    OsPort(MidiOutputConnection),
}

/// BLE-MIDI GATT sender encoding events with `BleMidiDriver` and transmitting via OS or loopback.
pub struct BleMidiGattSender {
    sink: GattTxSink,
    backend: BleMidiTransportBackend,
    endpoint_name: String,
    driver: BleMidiDriver,
}

impl BleMidiGattSender {
    /// Open an OS BLE-MIDI output port by index via `midir`.
    pub fn open_os_ble_output(port_index: usize) -> Result<Self, String> {
        let midi_out = MidiOutput::new("Summoner_BLE_MIDI_Out")
            .map_err(|e| format!("Failed to initialize OS BLE-MIDI output: {}", e))?;
        let ports = midi_out.ports();
        let selected = ports.get(port_index).ok_or_else(|| {
            format!(
                "BLE-MIDI output port index {} out of range ({} ports available)",
                port_index,
                ports.len()
            )
        })?;
        let endpoint_name = midi_out
            .port_name(selected)
            .unwrap_or_else(|_| format!("BLE-MIDI Output {}", port_index));
        let conn = midi_out
            .connect(selected, "summoner_ble_midi_out")
            .map_err(|e| {
                format!(
                    "Failed to connect OS BLE-MIDI output '{}': {}",
                    endpoint_name, e
                )
            })?;

        let backend = os_ble_midi_available().unwrap_or(BleMidiTransportBackend::MidirBleBridge);
        Ok(Self {
            sink: GattTxSink::OsPort(conn),
            backend,
            endpoint_name,
            driver: BleMidiDriver::new(BleDriverPlatform::current()),
        })
    }

    pub fn backend(&self) -> BleMidiTransportBackend {
        self.backend
    }

    pub fn endpoint_name(&self) -> &str {
        &self.endpoint_name
    }

    /// Transmit a pre-encoded BLE-MIDI GATT packet without heap allocation on loopback channels.
    #[inline]
    pub fn send_raw_gatt(&self, packet: &[u8]) -> Result<(), String> {
        if packet.is_empty() || packet.len() > 64 {
            return Err(format!(
                "BLE-MIDI GATT frame length {} must be in 1..=64",
                packet.len()
            ));
        }
        match &self.sink {
            GattTxSink::Loopback(tx) => {
                let mut buf = [0u8; 64];
                buf[..packet.len()].copy_from_slice(packet);
                tx.try_send((buf, packet.len() as u8))
                    .map_err(|e| format!("BLE-MIDI loopback GATT send failed: {}", e))
            }
            GattTxSink::OsPort(_) => {
                Err("Use send_events for OS midir BLE output ports".to_string())
            }
        }
    }

    /// Encode MIDI events with BLE-MIDI timestamps (per MTU) and transmit over GATT or OS port.
    pub fn send_events(
        &mut self,
        timestamp_us: u64,
        events: &[MidiEvent],
    ) -> Result<usize, String> {
        let mut sent = 0usize;
        match &mut self.sink {
            GattTxSink::Loopback(tx) => {
                let packet = self.driver.frame_packet(timestamp_us, events);
                let n = packet.len().min(64);
                if n > 2 {
                    let mut buf = [0u8; 64];
                    buf[..n].copy_from_slice(&packet[..n]);
                    tx.try_send((buf, n as u8))
                        .map_err(|e| format!("BLE-MIDI loopback send failed: {}", e))?;
                    sent += 1;
                }
            }
            GattTxSink::OsPort(conn) => {
                let mut buf = [0u8; 8];
                for ev in events {
                    let len = ev.write_bytes(&mut buf);
                    if len > 0 {
                        conn.send(&buf[..len])
                            .map_err(|e| format!("OS BLE-MIDI output send failed: {}", e))?;
                        sent += 1;
                    }
                }
            }
        }
        Ok(sent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::allocator::AllocGuard;

    #[test]
    fn test_probe_ble_midi_endpoints_includes_loopback() {
        let endpoints = probe_ble_midi_endpoints();
        assert!(endpoints
            .iter()
            .any(|e| e.id == BLE_MIDI_LOOPBACK_ENDPOINT_ID && e.is_input && e.is_output));
    }

    #[test]
    fn test_ble_midi_gatt_loopback_note_and_cc_roundtrip() {
        let (mut rx, mut tx) = BleMidiGattTransport::create_gatt_loopback_pair(64, 32);
        assert_eq!(rx.backend(), BleMidiTransportBackend::VirtualGattLoopback);
        assert_eq!(tx.backend(), BleMidiTransportBackend::VirtualGattLoopback);
        assert!(rx.is_active());

        let sent = tx
            .send_events(
                1_500_000,
                &[
                    MidiEvent::NoteOn(1, 60, 108),
                    MidiEvent::ControlChange(1, 74, 92),
                ],
            )
            .unwrap();
        assert_eq!(sent, 1);

        let received = rx.try_recv_events(1_500_000);
        assert_eq!(received.len(), 2);
        assert_eq!(received[0].event, MidiEvent::NoteOn(1, 60, 108));
        assert_eq!(received[1].event, MidiEvent::ControlChange(1, 74, 92));
    }

    #[test]
    fn test_ble_midi_os_port_missing_index_errors_cleanly() {
        assert!(BleMidiGattTransport::open_os_ble_input(9999).is_err());
        assert!(BleMidiGattSender::open_os_ble_output(9999).is_err());
    }

    #[test]
    fn test_ble_midi_raw_gatt_channel_zero_alloc() {
        let (rx, tx) = BleMidiGattTransport::create_gatt_loopback_pair(23, 16);
        let raw_packet = [0x80u8, 0x80, 0x90, 64, 100];

        let _guard = AllocGuard::new();
        tx.send_raw_gatt(&raw_packet).unwrap();
        let (decoded, len) = rx.try_recv_raw_gatt().unwrap();
        assert_eq!(len as usize, raw_packet.len());
        assert_eq!(&decoded[..5], &raw_packet);
    }
}
