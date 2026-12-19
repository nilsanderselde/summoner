#[cfg(feature = "gui")]
use super::*;

pub(super) fn show_hud_launchers_b(
    ui: &mut egui::Ui,
    state: &mut ModernInspectorState,
    active_kind: &str,
) -> bool {
    if active_kind.contains("NeuralInpaint")
        || active_kind.contains("Inpaint")
        || active_kind == "NeuralInpaintView"
        || active_kind == "NeuralInpaintNode"
        || active_kind.contains("SpectralRepair")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🩹 Open Inpainter HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Diffusion Audio Inpainter & Generative Spectral Repair HUD")
            .clicked()
        {
            state.requested_open_neural_inpaint_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralTimbre")
        || active_kind.contains("TimbreTransfer")
        || active_kind == "NeuralTimbreView"
        || active_kind == "NeuralTimbreNode"
        || active_kind.contains("LatentFlow")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🧬 Open Timbre HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(244, 63, 94),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(244, 63, 94),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(244, 63, 94)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Timbre Transfer Morphing Resynthesizer HUD")
            .clicked()
        {
            state.requested_open_neural_timbre_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Bitcrusher")
        || active_kind.contains("BitCrush")
        || active_kind == "BitcrusherMorphView"
        || active_kind == "BitcrusherNode"
        || active_kind.contains("SampleRateReduction")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎛 Open Bitcrusher Morphology HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 107, 43),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 107, 43),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Tactile Bitcrusher & Quantization Morphology HUD")
            .clicked()
        {
            state.requested_open_bitcrusher_morph_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("BbdChorus")
        || active_kind.contains("Chorus")
        || active_kind == "BbdChorusView"
        || active_kind == "EffectChorus"
        || active_kind.contains("BucketBrigade")
        || active_kind.contains("LissajousChorus")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📻 Open BBD Chorus HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Multi-Voice Analog Bucket-Brigade (BBD) Chorus Matrix HUD")
            .clicked()
        {
            state.requested_open_bbd_chorus_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Tube")
        || active_kind.contains("Vacuum")
        || active_kind.contains("Triode")
        || active_kind == "TubeBiasView"
        || active_kind == "TubeSaturation"
        || active_kind.contains("TubeAmp")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("⚡ Open Vacuum Tube Bias HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 215, 0),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 215, 0),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Physical Vacuum Tube Triode Bias & Harmonic Distortion HUD")
            .clicked()
        {
            state.requested_open_tube_bias_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Tape")
        || active_kind.contains("Hysteresis")
        || active_kind == "TapeSaturationView"
        || active_kind == "TapeSaturation"
        || active_kind.contains("TapeWarmth")
        || active_kind.contains("ReelToReel")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📼 Open Tape Saturation HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 179, 0),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 179, 0),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 179, 0)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Analog Reel-to-Reel Tape Saturation & Magnetic Hysteresis HUD")
            .clicked()
        {
            state.requested_open_tape_saturation_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Ladder")
        || active_kind.contains("Moog")
        || active_kind.contains("Tb303")
        || active_kind == "LadderFilterView"
        || active_kind == "LadderFilter"
        || active_kind.contains("FilterLadder")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎛 Open Ladder Filter HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open Analog Ladder 24dB/oct Diode/Transistor Filter & Self-Oscillation HUD",
            )
            .clicked()
        {
            state.requested_open_ladder_filter_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Granular")
        || active_kind.contains("Freeze")
        || active_kind.contains("Grain")
        || active_kind == "GranularFreezeView"
        || active_kind == "GranularFreeze"
        || active_kind.contains("CloudFreeze")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("❄ Open Granular Freeze HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 255, 180),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 255, 180),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Granular Spectral Cloud Freeze & Grain Trajectory HUD")
            .clicked()
        {
            state.requested_open_granular_freeze_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("AutoWah")
        || active_kind.contains("Wah")
        || active_kind == "AutoWahView"
        || active_kind == "AutoWahNode"
        || active_kind.contains("WahFilter")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎛 Open Auto-Wah HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(6, 214, 160),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(6, 214, 160),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(6, 214, 160)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Dynamic Resonant Auto-Wah Filter HUD")
            .clicked()
        {
            state.requested_open_auto_wah_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Formant")
        || active_kind.contains("Vowel")
        || active_kind == "FormantFilterView"
        || active_kind == "FormantFilterNode"
        || active_kind.contains("FormantFilter")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🗣 Open Formant Filter HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 215, 0),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 215, 0),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open 5-Vowel Phonetic Formant Filter Resonator HUD")
            .clicked()
        {
            state.requested_open_formant_filter_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Limiter")
        || active_kind.contains("TruePeak")
        || active_kind == "OversampledLimiterNode"
        || active_kind == "TruePeakOversampledLimiter"
        || active_kind.contains("PeakLimiter")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🛡️ Open True-Peak Limiter HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Mastering True-Peak 8x Oversampled Limiter & Noise Shaping HUD")
            .clicked()
        {
            state.requested_open_oversampled_limiter_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("VariMu")
        || active_kind.contains("VariableMu")
        || active_kind == "VariMuMasterNode"
        || active_kind == "VariMuMasterLimiter"
        || active_kind == "MasterStereoVariMuLimiter"
        || active_kind.contains("ValveLimiter")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📻 Open Vari-Mu Compressor HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 170, 50),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 170, 50),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 50)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open Mastering Dual-Mono Variable-Mu Vacuum Tube Optical Compressor HUD",
            )
            .clicked()
        {
            state.requested_open_vari_mu_master_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("ThroughZero")
        || active_kind.contains("Flanger")
        || active_kind == "ThroughZeroFlangerNode"
        || active_kind == "EffectFlanger"
        || active_kind.contains("TapeFlanger")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌀 Open Through-Zero Flanger HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Analog Tape Flanger & Feedback Through-Zero Delay Modulator HUD")
            .clicked()
        {
            state.requested_open_through_zero_flanger_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Multitap")
        || active_kind.contains("MultiTap")
        || active_kind == "MultitapDelayNode"
        || active_kind.contains("TapDelay")
        || active_kind == "MultiTapModulatedDiffuser"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎛️ Open Multi-Tap Delay HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(56, 189, 248),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(56, 189, 248),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open Multi-Tap Delay Matrix & Stereo Spatial Tap-Tempo Bounce Editor HUD",
            )
            .clicked()
        {
            state.requested_open_multitap_delay_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("FrequencyShift")
        || active_kind.contains("FreqShift")
        || active_kind == "FrequencyShifterNode"
        || active_kind == "FrequencyShifter"
        || active_kind == "FrequencyShifterRingModulator"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎛 Open Frequency Shifter HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Frequency Shifter & SSB Quadrature Modulator HUD")
            .clicked()
        {
            state.requested_open_frequency_shifter_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("OpticalCompressor")
        || active_kind.contains("OptoComp")
        || active_kind == "OpticalCompressorNode"
        || active_kind.contains("VactrolCompressor")
        || active_kind == "OpticalTubeCompressorLimiter"
        || active_kind == "OptoelectronicVactrolOptocoupler"
        || active_kind == "OpticalVactrolPeakMasterCompressor"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("💡 Open Optical Compressor HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 215, 0),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 215, 0),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Vintage Optical & VCA Compressor Knee & Gain Transfer Curve HUD")
            .clicked()
        {
            state.requested_open_optical_compressor_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("HarmonicExciter")
        || active_kind.contains("Exciter")
        || active_kind == "HarmonicExciterNode"
        || active_kind == "AuralExciter"
        || active_kind.contains("TapeExciter")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("✨ Open Harmonic Exciter HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Dynamic Harmonic Exciter & Psychoacoustic Brilliance HUD")
            .clicked()
        {
            state.requested_open_harmonic_exciter_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("DynamicStereoWidth")
        || active_kind.contains("MasteringDynamicStereoWidthImager")
        || active_kind.contains("EllipticalBassMono")
        || active_kind == "DynamicStereoWidthNode"
        || active_kind.contains("SidePhaseUnmasker")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌐 Open Dynamic Stereo Width HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 215, 0),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 215, 0),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Mastering Dynamic Stereo Width & Bass Mono HUD")
            .clicked()
        {
            state.requested_open_dynamic_stereo_width_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("StereoWidener")
        || active_kind.contains("StereoWidth")
        || active_kind == "StereoWidenerNode"
        || active_kind.contains("HaasWidener")
        || active_kind.contains("TransientSplayStereoWidener")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("↔ Open Stereo Widener HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 255, 180),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 255, 180),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Psychoacoustic Stereo Widener & Vector Scope HUD")
            .clicked()
        {
            state.requested_open_stereo_widener_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Subharmonic")
        || active_kind.contains("SubBass")
        || active_kind == "SubharmonicSynthNode"
        || active_kind == "SubharmonicGenerator"
        || active_kind.contains("SubSynth")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🔊 Open Subharmonic Synth HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(180, 90, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(180, 90, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Psychoacoustic Subharmonic Synth & Phase Alignment HUD")
            .clicked()
        {
            state.requested_open_subharmonic_synth_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("TapeFlutter")
        || active_kind.contains("TapeWow")
        || active_kind == "TapeFlutterNode"
        || active_kind == "TapeWowFlutter"
        || active_kind.contains("ReelFlutter")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📼 Open Tape Wow/Flutter HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 107, 43),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 107, 43),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Analog Tape Wow/Flutter & Hysteresis Saturation HUD")
            .clicked()
        {
            state.requested_open_tape_flutter_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("TransientDesigner")
        || active_kind.contains("TransientShaper")
        || active_kind == "TransientDesignerNode"
        || active_kind == "TransientShaperNode"
        || active_kind.contains("TransientPunch")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("💥 Open Transient Designer HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Tactile Transient Designer & Harmonic Punch HUD")
            .clicked()
        {
            state.requested_open_transient_designer_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("UpwardCompressor")
        || active_kind.contains("MultibandUpward")
        || active_kind.contains("OttCompressor")
        || active_kind == "UpwardCompressorNode"
        || active_kind.contains("MultibandOtt")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("⬆ Open Upward OTT HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 255, 180),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 255, 180),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Mastering Multiband Upward Compressor (OTT) HUD")
            .clicked()
        {
            state.requested_open_upward_compressor_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("ResonanceSuppressor")
        || active_kind.contains("ResonanceNotch")
        || active_kind == "ResonanceSuppressorNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎯 Open Resonance Suppressor HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Multi-Band Dynamic Resonance Suppressor & Notch HUD")
            .clicked()
        {
            state.requested_open_resonance_suppressor_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("FmMatrix")
        || active_kind.contains("FmSynthesizer")
        || active_kind.contains("Dx7")
        || active_kind == "FmMatrixNode"
        || active_kind == "FmMatrixSynthesizer"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎛 Open FM Matrix HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 215, 0),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 215, 0),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open 6-Operator FM Matrix Synthesizer HUD")
            .clicked()
        {
            state.requested_open_fm_matrix_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("SpectralDeEsser")
        || active_kind.contains("DeEsser")
        || active_kind.contains("Deesser")
        || active_kind == "SpectralDeEsserNode"
        || active_kind == "DynamicSpectralDeEsser"
        || active_kind == "LinearPhaseDeEsser"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎙 Open Spectral De-Esser HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Dynamic Spectral De-Esser & Sibilance Reduction HUD")
            .clicked()
        {
            state.requested_open_spectral_deesser_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("SpectralMatchingEq")
        || active_kind.contains("MatchingEq")
        || active_kind == "SpectralMatchingEqNode"
        || active_kind.contains("SpectrumMatching")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📊 Open Spectral Matching EQ HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 255, 180),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 255, 180),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open 64-Band Dynamic Linear-Phase Spectral Matching Equalizer HUD")
            .clicked()
        {
            state.requested_open_spectral_matching_eq_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("MultibandSaturator")
        || active_kind.contains("MultibandSaturation")
        || active_kind == "MultibandSaturatorNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🔥 Open Multiband Saturator HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 107, 43),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 107, 43),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Master Bus Dynamic Multiband Saturator & Harmonic Warmth HUD")
            .clicked()
        {
            state.requested_open_multiband_saturator_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("MultibandImager")
        || active_kind.contains("MultibandStereoImager")
        || active_kind.contains("StereoImager")
        || active_kind == "MultibandImagerNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌐 Open Multiband Imager HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Multiband Stereo Imager & Spectral Correlation Matrix HUD")
            .clicked()
        {
            state.requested_open_multiband_imager_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("MultibandClipper")
        || active_kind.contains("MasteringClipper")
        || active_kind == "MultibandClipperNode"
        || active_kind == "TriBandMasteringClipper"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("✂ Open Multiband Clipper HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Mastering Linear-Phase Dynamic Multiband Clipper HUD")
            .clicked()
        {
            state.requested_open_multiband_clipper_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("MultibandExpander")
        || active_kind.contains("MasteringMidSideMultibandExpander")
        || active_kind == "MultibandExpanderNode"
        || active_kind.contains("MidSideMultibandExpander")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📈 Open Multiband Expander HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 255, 180),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 255, 180),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open 4-Band Dynamic Expander & Noise Gate HUD")
            .clicked()
        {
            state.requested_open_multiband_expander_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("MultibandDecompressor")
        || active_kind.contains("DynamicDecompressor")
        || active_kind == "MultibandDecompressorNode"
        || active_kind.contains("UpwardDecompressor")
        || active_kind.contains("MasteringDecompressor")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📈 Open Multiband De-Compressor HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Mastering Linear-Phase Multiband Upward De-Compressor HUD")
            .clicked()
        {
            state.requested_open_multiband_decompressor_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("DynamicCrestShaper")
        || active_kind.contains("CrestShaper")
        || active_kind == "DynamicCrestShaperNode"
        || active_kind.contains("PunchLeveler")
        || active_kind.contains("MasteringCrestShaper")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("💥 Open Dynamic Crest Shaper HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(217, 70, 239),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(217, 70, 239),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(217, 70, 239)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Mastering Multi-Band Dynamic Crest Shaper & Punch Leveler HUD")
            .clicked()
        {
            state.requested_open_dynamic_crest_shaper_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("LinearPhaseCrossover")
        || active_kind.contains("LinPhaseCrossover")
        || active_kind == "LinearPhaseCrossoverNode"
        || active_kind.contains("MultibandCrossover")
        || active_kind.contains("LinearPhaseLimiter")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎚 Open Linear-Phase Crossover HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 255, 180),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 255, 180),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Mastering Dynamic Linear-Phase Crossover & Multiband Limiter HUD")
            .clicked()
        {
            state.requested_open_linear_phase_crossover_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("ParallelTransientSaturator")
        || active_kind.contains("TransientSaturator")
        || active_kind == "ParallelTransientSaturatorNode"
        || active_kind.contains("ParallelSaturator")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🔥 Open Parallel Transient Saturator HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 107, 43),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 107, 43),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Mastering Multi-Bus Parallel Dynamic Transient/Body Saturator HUD")
            .clicked()
        {
            state.requested_open_parallel_transient_saturator_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("MidSideFocuser")
        || active_kind.contains("SideFocuser")
        || active_kind == "MidSideFocuserNode"
        || active_kind.contains("MonoBassFocuser")
        || active_kind.contains("MidPunchFocuser")
    {
        if ui.add(
        egui::Button::new(RichText::new("🎯 Open Mid/Side Focuser HUD").font(FontId::proportional(10.5)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255))))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open Mastering Linear-Phase Stereo Mid/Side Dynamic Punch & Multiband Mono-Bass Focuser HUD").clicked() {
        state.requested_open_midside_focuser_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("TransientClipper")
        || active_kind.contains("ClipperNode")
        || active_kind == "TransientClipperNode"
        || active_kind.contains("DynamicClipper")
        || active_kind.contains("MasterClipper")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("💥 Open Transient Clipper HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 107, 107),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 107, 107),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 107)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open Mastering Multi-Band Dynamic Transient Clipper & Oversampled Ceiling HUD",
            )
            .clicked()
        {
            state.requested_open_transient_clipper_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("TapeFlux")
        || active_kind.contains("TapeFluxMaster")
        || active_kind == "TapeFluxMasterNode"
        || active_kind.contains("MasteringTape")
        || active_kind.contains("MagneticTape")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📼 Open Tape Flux Master HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(235, 94, 40),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(235, 94, 40),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(235, 94, 40)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open Mastering Multi-Stage Magnetic Tape Flux Saturation & HF Hysteresis HUD",
            )
            .clicked()
        {
            state.requested_open_tape_flux_master_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Declick")
        || active_kind.contains("DeClick")
        || active_kind.contains("VinylRestoration")
        || active_kind.contains("TransientDeclicker")
        || active_kind == "TransientDeclickerNode"
        || active_kind.contains("ClickRepair")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🧹 Open Transient De-Clicker HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Linear-Phase Dynamic Transient De-Clicker & Vinyl Restoration HUD")
            .clicked()
        {
            state.requested_open_transient_declicker_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("TransientGate")
        || active_kind.contains("SidechainGate")
        || active_kind.contains("NoiseGate")
        || active_kind == "TransientGateNode"
        || active_kind.contains("HysteresisGate")
        || active_kind.contains("TransientExpanderGate")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("⚡ Open Transient Gate HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 255, 180),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 255, 180),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Dynamic Transient Sidechain Expander/Gate & Hysteresis HUD")
            .clicked()
        {
            state.requested_open_transient_gate_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("DialogGating")
        || active_kind.contains("DialogGate")
        || active_kind.contains("LoudnessGating")
        || active_kind == "DialogGatingNode"
        || active_kind.contains("SpeechNormalization")
        || active_kind.contains("BS1770")
        || active_kind.contains("ItuLoudness")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎙 Open Dialog Gating HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 229, 255),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Broadcast Mastering ITU-R BS.1770-4 Dialog Gating HUD")
            .clicked()
        {
            state.requested_open_dialog_gating_hud = true;
        }
        ui.add_space(4.0);
    } else {
        return false;
    }
    true
}
