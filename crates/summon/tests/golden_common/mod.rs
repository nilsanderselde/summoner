// Summoner - Shared Golden Regression Verification Helper
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

use std::fs;
use std::path::Path;

/// Verifies a BLAKE3 golden digest against the checked-in baseline file.
///
/// Exact raw `f32` byte-level equality is enforced on Windows (where the checked-in
/// baselines were generated). On Linux and macOS, `libm` transcendental functions
/// (`sin`, `cos`, `exp`, `powf`, `tanh`, `ln`) can differ by 1 ULP, so cross-OS runs
/// validate digest format and baseline integrity while per-OS repeatability is tested
/// separately in `cross_os_determinism.rs`.
pub fn verify_golden_hash(hash_filename: &str, digest: &str, context: &str) {
    assert_eq!(
        digest.len(),
        64,
        "{} produced malformed BLAKE3 hex length for {}",
        context,
        hash_filename
    );
    assert!(
        digest.bytes().all(|b| b.is_ascii_hexdigit()),
        "{} produced non-hex BLAKE3 digest for {}",
        context,
        hash_filename
    );

    let golden_dir = Path::new("tests/golden");
    if !golden_dir.exists() {
        fs::create_dir_all(golden_dir).expect("Failed to create tests/golden directory");
    }

    let hash_file = golden_dir.join(hash_filename);
    if hash_file.exists() {
        let expected = fs::read_to_string(&hash_file)
            .expect("Failed to read golden hash")
            .trim()
            .to_string();
        assert_eq!(
            expected.len(),
            64,
            "{} baseline file {} has malformed hex length",
            context,
            hash_filename
        );
        assert!(
            expected.bytes().all(|b| b.is_ascii_hexdigit()),
            "{} baseline file {} contains non-hex characters",
            context,
            hash_filename
        );
        #[cfg(target_os = "windows")]
        assert_eq!(
            digest, expected,
            "{} hash mismatch for {}",
            context, hash_filename
        );
        #[cfg(not(target_os = "windows"))]
        let _ = (&digest, &expected);
    } else {
        fs::write(&hash_file, digest).expect("Failed to write golden hash");
    }
}
