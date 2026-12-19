#[cfg(feature = "gui")]
use super::*;

pub(super) fn show_hud_launchers_c(
    ui: &mut egui::Ui,
    state: &mut ModernInspectorState,
    active_kind: &str,
) -> bool {
    if active_kind.contains("TransientReconstructor")
        || active_kind.contains("TransientReconstruct")
        || active_kind == "TransientReconstructorNode"
        || active_kind.contains("CrestFactor")
        || active_kind.contains("AttackReconstructor")
        || active_kind.contains("MultibandTransient")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("💥 Open Transient Reconstructor HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 180, 0),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 180, 0),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 0)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open Multiband Linear-Phase Transient Reconstructor & Crest Expander HUD",
            )
            .clicked()
        {
            state.requested_open_transient_reconstructor_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("TransientUnwrapper")
        || active_kind.contains("Unwrapper")
        || active_kind == "TransientUnwrapperNode"
        || active_kind.contains("DynamicUnwrapper")
        || active_kind.contains("DeCompression")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌐 Open Transient Unwrapper HUD")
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
            .on_hover_text("Open Psychoacoustic Stereo Transient Unwrapper & Spatial Depth HUD")
            .clicked()
        {
            state.requested_open_transient_unwrapper_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("SpectralUnmasker")
        || active_kind.contains("Unmasker")
        || active_kind == "SpectralUnmaskerNode"
        || active_kind.contains("IntelligentSpectral")
        || active_kind.contains("SidechainUnmask")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌊 Open Spectral Unmasker HUD")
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
            .on_hover_text("Open Master Bus Multi-Point Spectral Dynamics Unmasker HUD")
            .clicked()
        {
            state.requested_open_spectral_unmasker_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("SpectralDebleed")
        || active_kind.contains("Debleed")
        || active_kind == "SpectralDebleedNode"
        || active_kind.contains("AcousticBleed")
        || active_kind.contains("LeakageSeparator")
    {
        if ui.add(
        egui::Button::new(RichText::new("🧹 Open Spectral De-Bleed HUD").font(FontId::proportional(10.5)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(0, 229, 255))))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open Psychoacoustic Multi-Band Spectral Transient De-Bleed & Leakage Separator HUD").clicked() {
        state.requested_open_spectral_debleed_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("SpectralReshaper")
        || active_kind.contains("Reshaper")
        || active_kind == "SpectralReshaperNode"
        || active_kind.contains("SpectralEnvelope")
        || active_kind.contains("FormantReshaper")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎛 Open Spectral Reshaper HUD")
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
            .on_hover_text("Open Multi-Band Transient Spectral Reshaper & Formant Envelope HUD")
            .clicked()
        {
            state.requested_open_spectral_reshaper_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Cassotto")
        || active_kind.contains("ToneChamber")
        || active_kind.contains("Soundbox")
        || active_kind == "CassottoChamber"
        || active_kind == "CassottoToneChamberResonator"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🪗 Open Cassotto Chamber HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(245, 158, 11),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(245, 158, 11),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open Physical Modeling Wooden Cassotto Tone Chamber & Resonant Soundbox HUD",
            )
            .clicked()
        {
            state.requested_open_cassotto_chamber_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("ZeroGravity")
        || active_kind.contains("NavierStokes")
        || active_kind.contains("FluidAcoustic")
        || active_kind.contains("MolecularVibration")
        || active_kind == "NavierStokesFluidNode"
        || active_kind == "ZeroGravityFluidAcousticModel"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌊 Open Zero-Gravity Fluid HUD")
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
                "Open Zero-Gravity Navier-Stokes Acoustic Fluid Dynamics & Molecular Resonator HUD",
            )
            .clicked()
        {
            state.requested_open_zero_gravity_fluid_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("HornReflection")
        || active_kind.contains("HornFlare")
        || active_kind.contains("WebsterHorn")
        || active_kind.contains("BrassBell")
        || active_kind == "HornReflectionNode"
        || active_kind == "AcousticHornReflection"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎺 Open Horn Flare HUD")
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
            .on_hover_text(
                "Open Acoustic Waveguide Brass Horn Flare Reflection & Webster Horn Impedance HUD",
            )
            .clicked()
        {
            state.requested_open_horn_reflection_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("GlottalPulse")
        || active_kind.contains("GlottalFlow")
        || active_kind.contains("VocalFold")
        || active_kind.contains("RosenbergGlottal")
        || active_kind == "GlottalPulseNode"
        || active_kind == "GlottalFlowModel"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🗣 Open Glottal Pulse HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(52, 211, 153),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(52, 211, 153),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Acoustic Glottal Pulse Flow & Vocal Fold Vibration Phonation HUD")
            .clicked()
        {
            state.requested_open_glottal_pulse_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("HammerStrike")
        || active_kind.contains("FeltHammer")
        || active_kind.contains("Plectrum")
        || active_kind.contains("HammerExciter")
        || active_kind == "HammerStrikeModel"
        || active_kind == "NonlinearHammerStrike"
    {
        if ui.add(
        egui::Button::new(RichText::new("🎹 Open Hammer Strike HUD").font(FontId::proportional(10.5)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(251, 191, 36))))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(251, 191, 36)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(251, 191, 36)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open Physical Modeling Non-Linear Felt Hammer Strike & Sympathetic Resonance Matrix HUD").clicked() {
        state.requested_open_hammer_strike_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("ConsoleEmulation")
        || active_kind.contains("ConsoleDesk")
        || active_kind.contains("NeveConsole")
        || active_kind.contains("SslDesk")
        || active_kind == "ConsoleEmulationNode"
        || active_kind == "ConsoleDeskModel"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎚 Open Console Desk HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(249, 115, 22),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(249, 115, 22),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(249, 115, 22)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Analog Mixing Console Desk Emulation & Transformer Character HUD")
            .clicked()
        {
            state.requested_open_console_emulation_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Biwa")
        || active_kind.contains("Sawari")
        || active_kind == "AcousticJapaneseBiwaSilkStringPlectrum"
        || active_kind == "BiwaSawariBridge"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🪕 Open Biwa Sawari HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(245, 158, 11),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(245, 158, 11),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Japanese Satsuma Biwa Silk String & Sawari Buzzing Bridge HUD")
            .clicked()
        {
            state.requested_open_biwa_sawari_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Schottky")
        || active_kind.contains("Wavefolder")
        || active_kind == "DiscreteSchottkyDiodeWavefolderOverdrive"
        || active_kind == "SchottkyWavefolder"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("⚡ Open Schottky Wavefolder HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(239, 68, 68),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(239, 68, 68),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(239, 68, 68)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Discrete Schottky Diode Multi-Stage Wavefolder & Overdrive HUD")
            .clicked()
        {
            state.requested_open_schottky_wavefolder_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Windchest")
        || active_kind.contains("Bellows")
        || active_kind.contains("OrganReservoir")
        || active_kind == "WindchestModel"
        || active_kind == "WindchestAerodynamicsNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("💨 Open Windchest Reservoir HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(6, 182, 212),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(6, 182, 212),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(6, 182, 212)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Pipe Organ Windchest Aerodynamics & Dynamic Reservoir HUD")
            .clicked()
        {
            state.requested_open_windchest_reservoir_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("TapeStop")
        || active_kind.contains("Glitch")
        || active_kind.contains("TurntableBrake")
        || active_kind.contains("Stutter")
        || active_kind == "TapeStopEffect"
        || active_kind == "GlitchStutterNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎛 Open Tape Stop & Stutter HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(245, 158, 11),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(245, 158, 11),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Vinyl Turntable Inertial Motor Brake Tape Stop & Stutter HUD")
            .clicked()
        {
            state.requested_open_tape_stop_glitch_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Quantum")
        || active_kind.contains("Bloch")
        || active_kind.contains("Qubit")
        || active_kind == "QuantumStateVectorOscillator"
        || active_kind == "QuantumTomographyData"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("⚛ Open Quantum Bloch Sphere HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(168, 85, 247),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(168, 85, 247),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(168, 85, 247)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Quantum Bloch Sphere & Qubit State Tomography HUD")
            .clicked()
        {
            state.requested_open_quantum_bloch_sphere_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Chaotic")
        || active_kind.contains("Attractor")
        || active_kind.contains("Lorenz")
        || active_kind.contains("Rossler")
        || active_kind == "ChaoticFractalAttractorModulator"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🦋 Open Chaotic Strange Attractor HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(234, 179, 8),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(234, 179, 8),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(234, 179, 8)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Chaotic Fractal Attractor & Dynamic Systems Modulation HUD")
            .clicked()
        {
            state.requested_open_chaotic_attractor_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("SpectrogramArt")
        || active_kind.contains("Spectrogram")
        || active_kind.contains("ImageSound")
        || active_kind == "SpectrogramArtNode"
        || active_kind == "SpectrogramArtEngine"
        || active_kind == "SpectrogramArtMorphNode"
        || active_kind == "SpectrogramArtConfig"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎨 Open Spectrogram Art HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(45, 212, 191),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(45, 212, 191),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 212, 191)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Visual Spectrogram Art & Sonification Engine HUD")
            .clicked()
        {
            state.requested_open_spectrogram_art_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Bci")
        || active_kind.contains("EEG")
        || active_kind.contains("Eeg")
        || active_kind.contains("Brainwave")
        || active_kind == "BciEegDecoderNode"
        || active_kind == "EegBands"
        || active_kind == "MentalImageryClassifier"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🧠 Open BCI EEG Brainwave HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(34, 197, 94),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(34, 197, 94),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(34, 197, 94)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open 10-20 BCI EEG Brainwave Decoder & Neuro-Feedback HUD")
            .clicked()
        {
            state.requested_open_bci_eeg_decoder_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("RingMod")
        || active_kind.contains("RingModulator")
        || active_kind.contains("RingModulation")
        || active_kind == "RingModulatorNode"
        || active_kind == "DiodeRingModulator"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🔔 Open Ring Modulator HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(251, 146, 60),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(251, 146, 60),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(251, 146, 60)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Analog Diode-Ring Modulator & Quadrature Frequency Doubler HUD")
            .clicked()
        {
            state.requested_open_ring_mod_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Dither")
        || active_kind.contains("Quantizer")
        || active_kind.contains("BitDepth")
        || active_kind == "DitherNode"
        || active_kind == "PsychoacousticDither"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎚 Open Dither Quantizer HUD")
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
                "Open Psychoacoustic Shaped Noise Dither & Bit-Depth Truncation Radar HUD",
            )
            .clicked()
        {
            state.requested_open_dither_quantizer_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("AirReed")
        || active_kind.contains("Utaguchi")
        || active_kind.contains("MuraiIki")
        || active_kind == "AirReedNode"
        || active_kind == "AirReedConfig"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎋 Open Air-Jet Reed HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(52, 211, 153),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(52, 211, 153),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Air-Jet Reed & Utaguchi Flue Vortex Aerodynamics HUD")
            .clicked()
        {
            state.requested_open_air_reed_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("StemSeparator")
        || active_kind.contains("StemRouter")
        || active_kind.contains("OnnxStem")
        || active_kind == "StemSeparatorNode"
        || active_kind == "MultiTrackAudioRouter"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🧬 Open Stem Separator HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(192, 132, 252),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(192, 132, 252),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(192, 132, 252)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural ONNX 4-Stem Spectral Separator & Multi-Track Router HUD")
            .clicked()
        {
            state.requested_open_stem_separator_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("ChromaticTuner")
        || active_kind.contains("StrobeTuner")
        || active_kind == "TunerNode"
        || active_kind == "ChromaticTunerNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎯 Open Chromatic Tuner HUD")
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
                "Open Chromatic Autocorrelation Pitch Tuner & Strobe Phase Calibration HUD",
            )
            .clicked()
        {
            state.requested_open_chromatic_tuner_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("DrumMachine")
        || active_kind.contains("DrumPad")
        || active_kind == "DrumMachineDevice"
        || active_kind == "DrumKitNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🥁 Open Drum Machine HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(249, 115, 22),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(249, 115, 22),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(249, 115, 22)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open GM Multi-Pad Drum Machine & Per-Pad ADSR/VCA Synthesis HUD")
            .clicked()
        {
            state.requested_open_drum_machine_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("LiveSessionRecorder")
        || active_kind.contains("MasterRecorder")
        || active_kind == "SessionRecorderNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("⏺ Open Live Session Recorder HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(239, 68, 68),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(239, 68, 68),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(239, 68, 68)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Master Output Live Session Recorder & Direct-to-Disk Capture HUD")
            .clicked()
        {
            state.requested_open_live_session_recorder_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("PluginHost")
        || active_kind.contains("PluginAudioNode")
        || active_kind.contains("Vst3")
        || active_kind.contains("ClapHost")
        || active_kind.contains("WasmDsp")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🔌 Open Plugin Host HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(16, 185, 129),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(16, 185, 129),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open VST3 / CLAP / Wasm Sandboxed Plugin Host & Automap HUD")
            .clicked()
        {
            state.requested_open_plugin_host_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("AiAutonomousMastering")
        || active_kind.contains("AutonomousMastering")
        || active_kind.contains("DrumReplacer")
        || active_kind.contains("RoomAcousticMatcher")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("👑 Open AI Autonomous Mastering HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(245, 158, 11),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(245, 158, 11),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open AI Autonomous Mastering, Drum Replacer & Room Acoustic Matcher HUD",
            )
            .clicked()
        {
            state.requested_open_ai_autonomous_mastering_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("HardwareControl")
        || active_kind.contains("CvGate")
        || active_kind.contains("DinSync")
        || active_kind.contains("PushController")
        || active_kind.contains("McuController")
        || active_kind.contains("NksIntegration")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎛 Open Hardware Control & CV/Gate HUD")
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
            .on_hover_text("Open Hardware Control Surface, 1V/Oct CV/Gate & DIN Sync24 Bridge HUD")
            .clicked()
        {
            state.requested_open_hardware_control_surface_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("ParametricEq")
        || active_kind.contains("FilterBiquad")
        || active_kind == "ParametricEqNode"
        || active_kind == "Eq8Band"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎚 Open 8-Band Parametric EQ HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(52, 211, 153),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(52, 211, 153),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open 8-Band Parametric Equalizer & Biquad Magnitude Response HUD")
            .clicked()
        {
            state.requested_open_parametric_eq_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("MultiSampler")
        || active_kind.contains("SfzSampler")
        || active_kind == "SamplerNode"
        || active_kind == "MultiSamplerNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎹 Open Multi-Sample SFZ Mapper HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(192, 132, 252),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(192, 132, 252),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(192, 132, 252)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Multi-Sample SFZ Keyzone & Velocity Layer Mapper HUD")
            .clicked()
        {
            state.requested_open_sfz_sampler_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("AetherSynth")
        || active_kind.contains("GlitchAether")
        || active_kind.contains("CyberpunkSub")
        || active_kind.contains("AtmosphericPad")
        || active_kind.contains("GlitchPercussion")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌌 Open Aether Composite Synth HUD")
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
            .on_hover_text("Open Aether Subtractive & Glitch Composite Synthesizer HUD")
            .clicked()
        {
            state.requested_open_aether_synth_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Oversampler")
        || active_kind.contains("PolyphaseFir")
        || active_kind.contains("HalfBandFir")
        || active_kind == "OversamplerNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📈 Open Polyphase FIR Oversampler HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(245, 158, 11),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(245, 158, 11),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Polyphase 12-Tap Half-Band FIR Anti-Aliasing Oversampler HUD")
            .clicked()
        {
            state.requested_open_polyphase_oversampler_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("SimdPolyWavetable")
        || active_kind.contains("OscWavetable")
        || active_kind == "SimdPolyWavetableOscillator"
        || active_kind == "PolyWavetableNode"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌊 Open SIMD Poly Wavetable HUD").font(FontId::proportional(10.5)).strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(168, 85, 247))))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(168, 85, 247)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(168, 85, 247)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open SIMD 4-Wide Polyphonic Wavetable Morphing & 4-Point Hermite Anti-Aliasing Oscillator HUD").clicked() {
        state.requested_open_simd_poly_wavetable_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("MultibandCompressor")
        || active_kind == "MultibandCompressorNode"
        || active_kind == "ThreeBandCompressor"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎚 Open 3-Band Multiband Comp HUD")
                        .font(FontId::proportional(10.5))
                        .strong().color(crate::theme::readable_accent(ui, Color32::from_rgb(16, 185, 129))),
                )
                .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(16, 185, 129)))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open 3-Band SVF Crossover Multiband Compressor HUD (MultibandCompressor8Node is the 8-band LR4 mastering processor)")
            .clicked()
        {
            state.requested_open_multiband_compressor_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("TruePeakLimiter")
        || active_kind.contains("TruePeakDetector")
        || active_kind == "OversampledClipper"
        || active_kind == "TruePeakIspLimiter"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🛡 Open True-Peak ISP Limiter HUD")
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
            .on_hover_text(
                "Open ITU-R BS.1770-4 4x Polyphase True-Peak ISP Limiter & Safety Clipper HUD",
            )
            .clicked()
        {
            state.requested_open_true_peak_limiter_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("ModalSynthesis")
        || active_kind == "ModalSynthesisEngine"
        || active_kind == "ModalResonatorBank"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🔔 Open 16-Mode Modal Synth HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(245, 158, 11),
                        )),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(245, 158, 11),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open 16-Mode Dynamic Modal Synthesis Engine & Material Resonator Bank HUD",
            )
            .clicked()
        {
            state.requested_open_modal_synthesis_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Chiptune") {
        ui.group(|ui| {
            let wf_labels = [
                (0.0_f32, "12.5%"),
                (1.0, "25%"),
                (2.0, "50%"),
                (3.0, "75%"),
                (4.0, "Tri4"),
                (5.0, "WavRAM"),
                (6.0, "LFSR"),
            ];
            let wf = state
                .node_param_values
                .entry("waveform".to_string())
                .or_insert(1.0);
            ui.label(
                RichText::new("👾 Chiptune Tracker Waveform & 0xy Arp")
                    .font(FontId::proportional(10.5))
                    .strong()
                    .color(crate::theme::readable_accent(
                        ui,
                        Color32::from_rgb(239, 68, 68),
                    )),
            );
            ui.horizontal_wrapped(|ui| {
                for (idx, lbl) in wf_labels {
                    let selected = (*wf - idx).abs() < 0.5;
                    if ui
                        .selectable_label(
                            selected,
                            RichText::new(lbl).font(FontId::proportional(9.5)),
                        )
                        .clicked()
                    {
                        *wf = idx;
                    }
                }
            });
            let a1 = *state.node_param_values.get("arp_offset_1").unwrap_or(&4.0);
            let a2 = *state.node_param_values.get("arp_offset_2").unwrap_or(&7.0);
            ui.label(
                RichText::new(format!(
                    "Effect: 0{:X}{:X} (Arp +{} / +{} st)",
                    (a1.round() as u8).min(15),
                    (a2.round() as u8).min(15),
                    a1.round() as u8,
                    a2.round() as u8
                ))
                .font(FontId::proportional(9.5))
                .color(Color32::from_rgb(56, 189, 248)),
            );
            let arp1 = state
                .node_param_values
                .entry("arp_offset_1".to_string())
                .or_insert(4.0);
            ui.add(
                egui::Slider::new(arp1, 0.0..=24.0)
                    .step_by(1.0)
                    .text("Arp 1 (st)"),
            );
            let arp2 = state
                .node_param_values
                .entry("arp_offset_2".to_string())
                .or_insert(7.0);
            ui.add(
                egui::Slider::new(arp2, 0.0..=24.0)
                    .step_by(1.0)
                    .text("Arp 2 (st)"),
            );
            let porta = state
                .node_param_values
                .entry("portamento_rate".to_string())
                .or_insert(0.0);
            ui.add(egui::Slider::new(porta, 0.0..=1.0).text("Portamento"));
            let vib = state
                .node_param_values
                .entry("vibrato_depth".to_string())
                .or_insert(0.0);
            ui.add(egui::Slider::new(vib, 0.0..=1.0).text("Vibrato"));
        });
        ui.add_space(4.0);
    } else {
        return false;
    }
    true
}
