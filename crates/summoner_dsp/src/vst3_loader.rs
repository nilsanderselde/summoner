// Summoner - Cross-Platform Dynamic VST3 Shared-Library Loader (V2.1 / PLG-1)
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Cross-platform dynamic `.vst3` shared-library loader using `libloading` and the
//! Steinberg VST3 COM `IPluginFactory` vtable ABI.

use std::ffi::c_void;
use std::path::{Path, PathBuf};

use crate::plugin_host::{PluginDescriptor, PluginFormat};
use crate::vst3_host::{
    c_char_array_to_string, GetPluginFactoryFn, IPluginFactoryVtbl, PClassInfo, PFactoryInfo,
    Vst3PluginInstance, K_RESULT_OK, TUID,
};

/// Metadata discovered from an exported VST3 COM `IPluginFactory` vtable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vst3DiscoveredClass {
    pub class_id: TUID,
    pub name: String,
    pub category: String,
    pub vendor: String,
    pub path: PathBuf,
}

/// Resolve the native executable payload inside a `.vst3` file or bundle directory
/// following Steinberg's Windows (`Contents/x86_64-win`, `arm64-win`), Linux
/// (`Contents/x86_64-linux`, `aarch64-linux`), and macOS (`Contents/MacOS`) layouts.
pub fn resolve_vst3_binary_path(path: &Path) -> Result<PathBuf, String> {
    if !path.exists() {
        return Err(format!(
            "VST3 plugin path does not exist: {}",
            path.display()
        ));
    }
    if path.is_file() {
        return Ok(path.to_path_buf());
    }
    if path.is_dir() {
        let contents = path.join("Contents");
        let arch_subdirs: &[&str] = &[
            #[cfg(target_os = "windows")]
            "x86_64-win",
            #[cfg(target_os = "windows")]
            "arm64-win",
            #[cfg(target_os = "linux")]
            "x86_64-linux",
            #[cfg(target_os = "linux")]
            "aarch64-linux",
            #[cfg(target_os = "macos")]
            "MacOS",
            "x86_64-win",
            "x86_64-linux",
            "aarch64-linux",
            "MacOS",
        ];

        for subdir in arch_subdirs {
            let dir = contents.join(subdir);
            if !dir.is_dir() {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                for ext in ["", ".vst3", ".so", ".dll", ".dylib"] {
                    let candidate = dir.join(format!("{}{}", stem, ext));
                    if candidate.is_file() {
                        return Ok(candidate);
                    }
                }
            }
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let candidate = entry.path();
                    if candidate.is_file() {
                        return Ok(candidate);
                    }
                }
            }
        }
        return Err(format!(
            "VST3 bundle directory contains no shared-library executable: {}",
            path.display()
        ));
    }
    Err(format!(
        "Unsupported VST3 plugin filesystem entry: {}",
        path.display()
    ))
}

/// Enumerate all exported VST3 COM classes via a `GetPluginFactory` entry point.
///
/// # Safety
/// `factory_fn` must return a valid COM `IPluginFactory` pointer or null.
pub unsafe fn enumerate_vst3_classes_from_factory_fn(
    factory_fn: GetPluginFactoryFn,
    path: &Path,
) -> Result<Vec<Vst3DiscoveredClass>, String> {
    let factory_ptr = factory_fn();
    if factory_ptr.is_null() {
        return Err("VST3 `GetPluginFactory` returned null".to_string());
    }
    let vtbl_ptr: *const IPluginFactoryVtbl = *factory_ptr;
    if vtbl_ptr.is_null() {
        return Err("VST3 `IPluginFactory` vtable pointer is null".to_string());
    }

    let factory_obj = factory_ptr as *mut c_void;
    let mut factory_info = PFactoryInfo {
        vendor: [0; 64],
        url: [0; 256],
        email: [0; 128],
        flags: 0,
    };
    let vendor = if ((*vtbl_ptr).get_factory_info)(factory_obj, &mut factory_info) == K_RESULT_OK {
        let v = c_char_array_to_string(&factory_info.vendor);
        if v.is_empty() {
            "ThirdParty".to_string()
        } else {
            v
        }
    } else {
        "ThirdParty".to_string()
    };

    let count = ((*vtbl_ptr).count_classes)(factory_obj).max(0);
    let mut classes = Vec::with_capacity(count as usize);
    for idx in 0..count {
        let mut class_info = PClassInfo {
            cid: [0; 16],
            cardinality: 0,
            category: [0; 32],
            name: [0; 64],
        };
        if ((*vtbl_ptr).get_class_info)(factory_obj, idx, &mut class_info) != K_RESULT_OK {
            continue;
        }
        let name = c_char_array_to_string(&class_info.name);
        let category = c_char_array_to_string(&class_info.category);
        classes.push(Vst3DiscoveredClass {
            class_id: class_info.cid,
            name: if name.is_empty() {
                format!("VST3 Class {}", idx)
            } else {
                name
            },
            category: if category.is_empty() {
                "Audio Module Class".to_string()
            } else {
                category
            },
            vendor: vendor.clone(),
            path: path.to_path_buf(),
        });
    }

    let _ = ((*vtbl_ptr).base.release)(factory_obj);
    Ok(classes)
}

#[cfg(target_os = "windows")]
type PlatformExitFn = unsafe extern "system" fn() -> u8;
#[cfg(not(target_os = "windows"))]
type PlatformExitFn = unsafe extern "C" fn() -> bool;

/// Dynamically loaded VST3 shared library module (`GetPluginFactory` + platform init/exit).
#[derive(Debug)]
pub struct DynamicVst3Module {
    factory_fn: GetPluginFactoryFn,
    exit_fn: Option<PlatformExitFn>,
    path: PathBuf,
    // Keep `libloading::Library` last so `Drop` calls exit_fn before unloading.
    _library: libloading::Library,
}

unsafe impl Send for DynamicVst3Module {}

impl DynamicVst3Module {
    /// Load a `.vst3` file or bundle directory via `libloading`, run platform module
    /// initialization if exported, and bind `GetPluginFactory`.
    pub fn open(path: &Path) -> Result<Self, String> {
        let binary_path = resolve_vst3_binary_path(path)?;
        let library = unsafe { libloading::Library::new(&binary_path) }.map_err(|err| {
            format!(
                "Failed to dynamically load VST3 binary {}: {}",
                binary_path.display(),
                err
            )
        })?;

        let mut exit_fn: Option<PlatformExitFn> = None;

        #[cfg(target_os = "windows")]
        unsafe {
            if let Ok(init_sym) = library.get::<unsafe extern "system" fn() -> u8>(b"InitDll\0") {
                if (*init_sym)() == 0 {
                    return Err(format!(
                        "VST3 `InitDll()` returned false for {}",
                        binary_path.display()
                    ));
                }
                if let Ok(exit_sym) = library.get::<PlatformExitFn>(b"ExitDll\0") {
                    exit_fn = Some(*exit_sym);
                }
            }
        }

        #[cfg(target_os = "linux")]
        unsafe {
            if let Ok(entry_sym) =
                library.get::<unsafe extern "C" fn(*mut c_void) -> bool>(b"ModuleEntry\0")
            {
                if !(*entry_sym)(std::ptr::null_mut()) {
                    return Err(format!(
                        "VST3 `ModuleEntry()` returned false for {}",
                        binary_path.display()
                    ));
                }
                if let Ok(exit_sym) = library.get::<PlatformExitFn>(b"ModuleExit\0") {
                    exit_fn = Some(*exit_sym);
                }
            }
        }

        #[cfg(target_os = "macos")]
        unsafe {
            if let Ok(entry_sym) =
                library.get::<unsafe extern "C" fn(*mut c_void) -> bool>(b"bundleEntry\0")
            {
                if !(*entry_sym)(std::ptr::null_mut()) {
                    return Err(format!(
                        "VST3 `bundleEntry()` returned false for {}",
                        binary_path.display()
                    ));
                }
                if let Ok(exit_sym) = library.get::<PlatformExitFn>(b"bundleExit\0") {
                    exit_fn = Some(*exit_sym);
                }
            }
        }

        let factory_fn: GetPluginFactoryFn = unsafe {
            let sym = library
                .get::<GetPluginFactoryFn>(b"GetPluginFactory\0")
                .map_err(|err| {
                    if let Some(ex) = exit_fn {
                        let _ = ex();
                    }
                    format!(
                        "VST3 binary {} missing `GetPluginFactory` symbol: {}",
                        binary_path.display(),
                        err
                    )
                })?;
            *sym
        };

        Ok(Self {
            factory_fn,
            exit_fn,
            path: binary_path,
            _library: library,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn enumerate_classes(&self) -> Result<Vec<Vst3DiscoveredClass>, String> {
        unsafe { enumerate_vst3_classes_from_factory_fn(self.factory_fn, &self.path) }
    }

    /// Instantiate a [`Vst3PluginInstance`] bound directly to the loaded `GetPluginFactory`.
    pub fn instantiate(
        &self,
        sample_rate: f64,
        max_block_size: usize,
    ) -> Result<Vst3PluginInstance, String> {
        let classes = self.enumerate_classes()?;
        let primary = classes
            .iter()
            .find(|c| c.category.contains("Audio Module"))
            .or_else(|| classes.first())
            .ok_or_else(|| {
                format!(
                    "VST3 binary {} exported zero classes from `GetPluginFactory`",
                    self.path.display()
                )
            })?;

        let desc = PluginDescriptor {
            name: primary.name.clone(),
            vendor: primary.vendor.clone(),
            format: PluginFormat::Vst3,
            path: self.path.clone(),
            version: "3.7".to_string(),
            category: primary.category.clone(),
            num_inputs: 2,
            num_outputs: 2,
        };
        Vst3PluginInstance::from_factory_fn(desc, self.factory_fn, sample_rate, max_block_size)
    }
}

impl Drop for DynamicVst3Module {
    fn drop(&mut self) {
        if let Some(exit_fn) = self.exit_fn.take() {
            unsafe {
                let _ = exit_fn();
            }
        }
    }
}

/// Open a `.vst3` binary or bundle directory and enumerate all exported plugin classes.
pub fn scan_vst3_bundle(path: &Path) -> Result<Vec<PluginDescriptor>, String> {
    let module = DynamicVst3Module::open(path)?;
    let classes = module.enumerate_classes()?;
    Ok(classes
        .into_iter()
        .map(|c| PluginDescriptor {
            name: c.name,
            vendor: c.vendor,
            format: PluginFormat::Vst3,
            path: c.path,
            version: "3.7".to_string(),
            category: c.category,
            num_inputs: 2,
            num_outputs: 2,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vst3_host::{FUnknownVtbl, TResult, K_NOT_IMPLEMENTED};
    use std::ffi::c_char;
    use std::sync::atomic::{AtomicI32, Ordering};

    fn copy_str_to_c_array<const N: usize>(src: &str, dest: &mut [c_char; N]) {
        dest.fill(0);
        for (i, b) in src.bytes().take(N.saturating_sub(1)).enumerate() {
            dest[i] = b as c_char;
        }
    }

    #[test]
    fn test_dynamic_vst3_loader_handles_missing_invalid_and_bundle_layouts() {
        let missing = PathBuf::from("nonexistent_vst3_dir_9999/Missing.vst3");
        let err = DynamicVst3Module::open(&missing).unwrap_err();
        assert!(err.contains("does not exist"));

        let temp_root =
            std::env::temp_dir().join(format!("summoner_vst3_loader_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&temp_root);

        // Non-binary garbage `.vst3` file must fail cleanly without panicking
        let invalid_file = temp_root.join("Broken.vst3");
        std::fs::write(&invalid_file, b"not a valid native vst3").unwrap();
        let err_file = DynamicVst3Module::open(&invalid_file).unwrap_err();
        assert!(err_file.contains("Failed to dynamically load VST3 binary"));

        // Empty `.vst3` bundle directory must report missing executable payload
        let empty_bundle = temp_root.join("Empty.vst3");
        let _ = std::fs::create_dir_all(&empty_bundle);
        let err_bundle = resolve_vst3_binary_path(&empty_bundle).unwrap_err();
        assert!(err_bundle.contains("no shared-library executable"));

        // Steinberg bundle directory layout (`Contents/x86_64-linux/MySynth.so`)
        let bundle = temp_root.join("MySynth.vst3");
        let bin = bundle
            .join("Contents")
            .join("x86_64-linux")
            .join("MySynth.so");
        let _ = std::fs::create_dir_all(bin.parent().unwrap());
        std::fs::write(&bin, b"dummy").unwrap();
        assert_eq!(resolve_vst3_binary_path(&bundle).unwrap(), bin);

        let _ = std::fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn test_dynamic_vst3_com_factory_abi_enumeration() {
        #[repr(C)]
        struct MockVst3Factory {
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
            let f = &*(this as *mut MockVst3Factory);
            f.ref_count.fetch_add(1, Ordering::SeqCst) as u32 + 1
        }
        unsafe extern "system" fn release(this: *mut c_void) -> u32 {
            let f = &*(this as *mut MockVst3Factory);
            let next = f.ref_count.fetch_sub(1, Ordering::SeqCst) - 1;
            if next <= 0 {
                drop(Box::from_raw(this as *mut MockVst3Factory));
                0
            } else {
                next as u32
            }
        }
        unsafe extern "system" fn get_factory_info(
            _this: *mut c_void,
            info: *mut PFactoryInfo,
        ) -> TResult {
            copy_str_to_c_array("Summoner VST3 Lab", &mut (*info).vendor);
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
                return K_NOT_IMPLEMENTED;
            }
            (*info).cid = [0xAA; 16];
            copy_str_to_c_array("Audio Module Class", &mut (*info).category);
            copy_str_to_c_array("Summoner HyperComp", &mut (*info).name);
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

        static MOCK_VTBL: IPluginFactoryVtbl = IPluginFactoryVtbl {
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

        unsafe extern "system" fn mock_get_plugin_factory() -> *mut *const IPluginFactoryVtbl {
            let boxed = Box::new(MockVst3Factory {
                vtbl: &MOCK_VTBL,
                ref_count: AtomicI32::new(1),
            });
            Box::into_raw(boxed) as *mut *const IPluginFactoryVtbl
        }

        let dummy_path = PathBuf::from("HyperComp.vst3");
        let classes =
            unsafe { enumerate_vst3_classes_from_factory_fn(mock_get_plugin_factory, &dummy_path) }
                .expect("COM factory enumeration should succeed");
        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].vendor, "Summoner VST3 Lab");
        assert_eq!(classes[0].name, "Summoner HyperComp");
        assert_eq!(classes[0].category, "Audio Module Class");
        assert_eq!(classes[0].class_id, [0xAA; 16]);
    }
}
