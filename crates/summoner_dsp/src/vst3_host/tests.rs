// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde
// Licensed under AGPL-3.0-or-later.

//! Unit tests for VST3 host COM ABI and instance lifecycle.

use super::*;
use crate::plugin_host::PluginFormat;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, Ordering};

#[test]
fn test_vst3_com_struct_alignments() {
    assert_eq!(std::mem::size_of::<TUID>(), 16);
    assert_eq!(std::mem::size_of::<ViewRect>(), 16);
    assert_eq!(std::mem::size_of::<ProcessSetup>(), 24);
}

#[test]
fn test_rust_bstream_read_write_seek() {
    let mut stream = RustBStream::new(Vec::new());
    let stream_ptr = &mut *stream as *mut RustBStream as *mut c_void;

    let test_data = b"Summoner VST3 State Chunk";
    let mut written = 0i32;
    unsafe {
        let res = rust_bstream_write(
            stream_ptr,
            test_data.as_ptr() as *const c_void,
            test_data.len() as i32,
            &mut written,
        );
        assert_eq!(res, K_RESULT_OK);
        assert_eq!(written, test_data.len() as i32);

        let mut tell_pos = 0i64;
        rust_bstream_tell(stream_ptr, &mut tell_pos);
        assert_eq!(tell_pos, test_data.len() as i64);

        let mut seek_pos = 0i64;
        rust_bstream_seek(stream_ptr, 0, 0, &mut seek_pos);
        assert_eq!(seek_pos, 0);

        let mut read_buf = vec![0u8; test_data.len()];
        let mut bytes_read = 0i32;
        let res_read = rust_bstream_read(
            stream_ptr,
            read_buf.as_mut_ptr() as *mut c_void,
            test_data.len() as i32,
            &mut bytes_read,
        );
        assert_eq!(res_read, K_RESULT_OK);
        assert_eq!(bytes_read, test_data.len() as i32);
        assert_eq!(&read_buf[..], test_data);
    }
}

#[test]
fn test_vst3_instance_processing_latency_and_bypass() {
    let desc = PluginDescriptor {
        name: "TestSynth".into(),
        vendor: "Steinberg".into(),
        format: PluginFormat::Vst3,
        path: PathBuf::from("plugins/test.vst3"),
        version: "1.0.0".into(),
        category: "Synth".into(),
        num_inputs: 2,
        num_outputs: 2,
    };

    let mut instance = Vst3PluginInstance::new(desc, 44100.0, 64);
    assert_eq!(instance.latency_samples(), 32);
    assert_eq!(instance.tail_samples(), 256);

    instance.set_parameter(0, 0.5); // 0.5 gain
    let in_l = vec![1.0f32; 64];
    let in_r = vec![1.0f32; 64];
    let mut out_l = vec![0.0f32; 64];
    let mut out_r = vec![0.0f32; 64];
    let ctx = ProcessContext::new(44100, 120.0, 0);

    instance.process(
        &[&in_l[..], &in_r[..]],
        &mut [&mut out_l[..], &mut out_r[..]],
        &ctx,
    );
    assert_eq!(out_l[0], 0.5);
    assert_eq!(out_r[0], 0.5);

    // Test bypass crossfade
    instance.set_bypass(true);
    // Process next block - it will crossfade from wet (0.5) to dry (1.0)
    instance.process(
        &[&in_l[..], &in_r[..]],
        &mut [&mut out_l[..], &mut out_r[..]],
        &ctx,
    );
    assert!(out_l[63] > 0.9); // By end of 64 samples, almost fully bypassed to dry (1.0)
}

#[test]
fn test_vst3_state_save_and_restore() {
    let desc = PluginDescriptor {
        name: "StatefulPlugin".into(),
        vendor: "Acme".into(),
        format: PluginFormat::Vst3,
        path: PathBuf::from("plugins/acme.vst3"),
        version: "2.0".into(),
        category: "FX".into(),
        num_inputs: 2,
        num_outputs: 2,
    };

    let mut instance = Vst3PluginInstance::new(desc, 48000.0, 128);
    instance.set_parameter(0, 1.75);
    instance.set_parameter(1, 5000.0);

    let saved = instance.save_state().unwrap();
    assert!(!saved.state_base64.is_empty());

    let mut instance2 = Vst3PluginInstance::new(instance.descriptor.clone(), 48000.0, 128);
    instance2.restore_state(&saved).unwrap();

    assert_eq!(instance2.get_parameter(0), Some(1.75));
    assert_eq!(instance2.get_parameter(1), Some(5000.0));
}

#[test]
fn test_m4_vst3_com_factory_vtable_and_sandbox_ipc_roundtrip() {
    #[repr(C)]
    struct TestComFactory {
        vtbl: *const IPluginFactoryVtbl,
        ref_count: AtomicI32,
    }

    unsafe extern "system" fn qi(
        _this: *mut c_void,
        _iid: *const TUID,
        obj: *mut *mut c_void,
    ) -> TResult {
        *obj = std::ptr::null_mut();
        K_NOT_IMPLEMENTED
    }
    unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
        let f = &*(this as *mut TestComFactory);
        f.ref_count.fetch_add(1, Ordering::SeqCst) as u32 + 1
    }
    unsafe extern "system" fn release(this: *mut c_void) -> u32 {
        let f = &*(this as *mut TestComFactory);
        let next = f.ref_count.fetch_sub(1, Ordering::SeqCst) - 1;
        if next == 0 {
            let _ = Box::from_raw(this as *mut TestComFactory);
        }
        next as u32
    }
    unsafe extern "system" fn get_factory_info(
        _this: *mut c_void,
        info: *mut PFactoryInfo,
    ) -> TResult {
        let vendor = b"Summoner COM Audio\0";
        for (i, &b) in vendor.iter().enumerate() {
            (*info).vendor[i] = b as c_char;
        }
        K_RESULT_OK
    }
    unsafe extern "system" fn count_classes(_this: *mut c_void) -> i32 {
        1
    }
    unsafe extern "system" fn get_class_info(
        _this: *mut c_void,
        index: i32,
        info: *mut PClassInfo,
    ) -> TResult {
        if index != 0 {
            return K_INVALID_ARGUMENT;
        }
        (*info).cid = [0x42; 16];
        let name = b"SummonerResonator\0";
        for (i, &b) in name.iter().enumerate() {
            (*info).name[i] = b as c_char;
        }
        K_RESULT_OK
    }
    unsafe extern "system" fn create_instance(
        _this: *mut c_void,
        _cid: *const TUID,
        _iid: *const TUID,
        obj: *mut *mut c_void,
    ) -> TResult {
        *obj = std::ptr::null_mut();
        K_NOT_IMPLEMENTED
    }

    static TEST_VTBL: IPluginFactoryVtbl = IPluginFactoryVtbl {
        base: FUnknownVtbl {
            query_interface: qi,
            add_ref,
            release,
        },
        get_factory_info,
        count_classes,
        get_class_info,
        create_instance,
    };

    unsafe extern "system" fn get_test_plugin_factory() -> *mut *const IPluginFactoryVtbl {
        let boxed = Box::new(TestComFactory {
            vtbl: &TEST_VTBL,
            ref_count: AtomicI32::new(1),
        });
        Box::into_raw(boxed) as *mut *const IPluginFactoryVtbl
    }

    let desc = PluginDescriptor {
        name: "Placeholder".into(),
        vendor: "Unknown".into(),
        format: PluginFormat::Vst3,
        path: PathBuf::from("plugins/resonator.vst3"),
        version: "1.0.0".into(),
        category: "Fx".into(),
        num_inputs: 2,
        num_outputs: 2,
    };

    let mut instance =
        Vst3PluginInstance::from_factory_fn(desc, get_test_plugin_factory, 48000.0, 128)
            .expect("COM factory binding should succeed");
    assert!(instance.factory_bound);
    assert_eq!(instance.descriptor.vendor, "Summoner COM Audio");
    assert_eq!(instance.descriptor.name, "SummonerResonator");
    assert_eq!(instance.class_id, [0x42; 16]);
    assert_eq!(AudioNode::latency_samples(&instance), 32);

    // Parameter 1 activates Cytomic SVF processing
    instance.set_parameter(1, 500.0);
    assert!(instance.svf_enabled);

    // Out-of-process sandbox IPC frame round-trip
    let ipc_frame = Vst3SandboxIpcFrame {
        block_frames: 64,
        channels: 2,
        param_updates: vec![(0, 0.75), (1, 1500.0)],
        audio_samples: vec![0.25, -0.25, 0.5, -0.5],
    };
    let encoded = ipc_frame.encode_bytes();
    let decoded =
        Vst3SandboxIpcFrame::decode_bytes(&encoded).expect("IPC frame decode should succeed");
    assert_eq!(decoded, ipc_frame);
}
