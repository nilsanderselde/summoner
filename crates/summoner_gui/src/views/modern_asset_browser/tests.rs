use super::*;

#[test]
fn test_asset_browser_favorites_and_auto_warp_preview() {
    let mut state = ModernAssetBrowserState::default();
    assert!(state.toggle_favorite("factory/kits/tr808_classic.toml"));
    assert_eq!(state.favorites.len(), 1);
    assert!(!state.toggle_favorite("factory/kits/tr808_classic.toml"));
    assert!(state.favorites.is_empty());

    // 1 second of 120 BPM pulsed sine (peaks at 0.0s, 0.5s, 1.0s)
    let mut mono = vec![0.0f32; 44100];
    for beat_idx in 0..2 {
        let start = beat_idx * 22050;
        for i in 0..2205 {
            let t = i as f32 / 44100.0;
            mono[start + i] = (2.0 * std::f32::consts::PI * 220.0 * t).sin() * (-t * 20.0).exp();
        }
    }
    let warped = state.preview_and_auto_warp_buffer("pulse_120.wav", &mono, 44100, 140.0);
    assert!(!warped.is_empty());
    assert!(state.detected_loop_tags.contains_key("pulse_120.wav"));
    assert!(warped.iter().all(|s| s.is_finite()));
}
