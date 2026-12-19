#[cfg(feature = "gui")]
use super::*;

pub(super) fn show_hud_launchers_a(
    ui: &mut egui::Ui,
    state: &mut ModernInspectorState,
    active_kind: &str,
) -> bool {
    if active_kind == "CrystalResonator"
        || active_kind.contains("Crystal")
        || active_kind.contains("Bowl")
    {
        if ui.add(
        egui::Button::new(RichText::new("🔮 Open Crystal Resonator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(56, 189, 248)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive 2D stick-slip friction radar, hydro-acoustic water level & modal resonance doublets HUD").clicked() {
        state.requested_open_crystal_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind == "GlassArmonica"
        || active_kind == "FranklinGlassArmonica"
        || active_kind == "ArmonicaChassisResonator"
        || active_kind.contains("Armonica")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🍷 Open Glass Armonica HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(245, 158, 11)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(245, 158, 11),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open interactive 2D spindle speed, wet finger friction & circular modal ring HUD",
            )
            .clicked()
        {
            state.requested_open_armonica_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind == "FrenchHurdyGurdy"
        || active_kind.contains("HurdyGurdy")
        || active_kind.contains("Vielle")
    {
        if ui.add(
        egui::Button::new(RichText::new("🎻 Open Hurdy-Gurdy HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(16, 185, 129)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(16, 185, 129)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive rosined crank wheel speed, coup de poignet pulse & bourdon drone HUD").clicked() {
        state.requested_open_hurdy_gurdy_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind == "TrompetteChienBridge"
        || active_kind == "TrompetteBridge"
        || active_kind.contains("Trompette")
        || active_kind.contains("Chien")
    {
        if ui.add(
        egui::Button::new(RichText::new("🐕 Open Trompette Chien Bridge HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(239, 68, 68)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(239, 68, 68)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(239, 68, 68)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive chattering chien buzzing dog bridge obstacle collision phase canvas").clicked() {
        state.requested_open_trompette_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind == "AmbisonicRadarSpatializer"
        || active_kind == "HoaSpatializer"
        || active_kind == "Hoa5BinauralSpatializer"
        || active_kind == "Hoa5RadarView"
        || active_kind.contains("Ambisonic")
        || active_kind.contains("Hoa")
    {
        if ui.add(
        egui::Button::new(RichText::new("🌐 Open 5th-Order Ambisonic Radar HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(56, 189, 248)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive 3D spherical elevation/azimuth polar projection radar canvas & wavefront ripples HUD").clicked() {
        state.requested_open_hoa5_radar_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Neural")
        || active_kind.contains("Timbre")
        || active_kind.contains("Latent")
        || active_kind.contains("Resynthesizer")
        || active_kind == "NeuralMorphOrbView"
        || active_kind == "NeuralTimbreMorph"
        || active_kind == "NeuralWavetable"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🧬 Open 2D Neural Timbre Morph HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(244, 63, 94)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(244, 63, 94),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(244, 63, 94)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open interactive 2D latent space timbre morphing orb & spectral trajectory HUD",
            )
            .clicked()
        {
            state.requested_open_neural_morph_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("Export")
        || active_kind.contains("Stem")
        || active_kind.contains("Batch")
        || active_kind == "ExportPreset"
        || active_kind == "StemExportFormat"
    {
        if ui.add(
        egui::Button::new(RichText::new("📦 Open Multi-Track Stems Export Modal").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(14, 165, 233)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(14, 165, 233)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(14, 165, 233)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open production multi-track batch stem export modal and loudness compliance inspector").clicked() {
        state.requested_open_stems_export_modal = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Bowed")
        || active_kind.contains("Violin")
        || active_kind.contains("Cello")
        || active_kind == "BowedStringNode"
        || active_kind == "BowedString"
    {
        if ui.add(
        egui::Button::new(RichText::new("🎻 Open Bowed String Acoustic Friction HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(56, 189, 248)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(56, 189, 248)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive 2D stick-slip friction radar, Helmholtz resonance & Schelleng limits HUD").clicked() {
        state.requested_open_bowed_string_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Shakuhachi")
        || active_kind.contains("BambooFlute")
        || active_kind == "ShakuhachiNode"
        || active_kind == "Shakuhachi"
    {
        if ui.add(
        egui::Button::new(RichText::new("🎍 Open Shakuhachi Bamboo Flute HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(52, 211, 153)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(52, 211, 153)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Utaguchi blowing edge chiff, jet velocity & Meri/Kari pitch-bend HUD").clicked() {
        state.requested_open_shakuhachi_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Sitar")
        || active_kind == "SitarNode"
        || active_kind == "SitarModel"
        || active_kind.contains("Jawari")
    {
        if ui.add(
        egui::Button::new(RichText::new("🪕 Open Sitar Curved Jawari Bridge HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(245, 158, 11)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive curved Jawari buzz bridge, sympathetic Tarab bleed & lateral Meend pull HUD").clicked() {
        state.requested_open_sitar_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("TurkishNey")
        || active_kind.contains("Ney")
        || active_kind.contains("WoodwindJet")
        || active_kind == "TurkishNeyNode"
        || active_kind == "WoodwindJetNode"
    {
        if ui.add(
        egui::Button::new(RichText::new("🪈 Open Turkish Ney Flute Embouchure HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(45, 212, 191)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(45, 212, 191)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 212, 191)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Baspare horn lip jet vortex, acoustic bore circulation & octave overblowing HUD").clicked() {
        state.requested_open_turkish_ney_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Steelpan")
        || active_kind.contains("SteelDrum")
        || active_kind == "SteelpanNode"
        || active_kind == "SteelpanModel"
    {
        if ui.add(
        egui::Button::new(RichText::new("🛢 Open Caribbean Steelpan Annular Resonance HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Caribbean steelpan concave oil barrel bowl, annular ring resonance & modal strike HUD").clicked() {
        state.requested_open_steelpan_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Mbira")
        || active_kind.contains("Kalimba")
        || active_kind == "MbiraNode"
        || active_kind == "KalimbaNode"
        || active_kind == "MbiraKalimbaModel"
        || active_kind == "MbiraModel"
    {
        if ui.add(
        egui::Button::new(RichText::new("🎵 Open Lamellophone Mbira & Kalimba Tine HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 107, 43)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive lamellophone mbira & kalimba tine modal dispersion, acoustic buzz & pluck force HUD").clicked() {
        state.requested_open_mbira_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Koto")
        || active_kind.contains("Guzheng")
        || active_kind == "KotoNode"
        || active_kind == "KotoSynthesizer"
        || active_kind == "KotoStringVoice"
        || active_kind == "KotoSoundboard"
    {
        if ui.add(
        egui::Button::new(RichText::new("箏 Open Japanese Koto 13-String Zither HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(245, 158, 11)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Japanese 13-string Koto Paulownia zither, movable Ji bridges & Oshi-Ite string tension HUD").clicked() {
        state.requested_open_koto_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Gamelan")
        || active_kind.contains("Gender")
        || active_kind.contains("Jegogan")
        || active_kind.contains("Metallophone")
        || active_kind == "GamelanGender"
        || active_kind == "AcousticBalineseGamelanJegoganBronzeBar"
    {
        if ui.add(
        egui::Button::new(RichText::new("🔔 Open Balinese Gamelan Gender Metallophone HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(52, 211, 153)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(52, 211, 153)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Balinese Gamelan Gender bronze bar modal inharmonicity, bamboo resonator & ombak beating HUD").clicked() {
        state.requested_open_gamelan_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Dulcimer")
        || active_kind.contains("Cimbalom")
        || active_kind.contains("Santur")
        || active_kind.contains("Yangqin")
        || active_kind.contains("Psaltery")
        || active_kind == "DulcimerCimbalomModel"
    {
        if ui.add(
        egui::Button::new(RichText::new("🎼 Open Hammered Dulcimer & Cimbalom String Dispersion HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 107, 43)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Hammered Dulcimer & Cimbalom trapezoidal soundboard, dual bridges & hammer strike HUD").clicked() {
        state.requested_open_dulcimer_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Clavinet")
        || active_kind.contains("Clav")
        || active_kind == "ClavinetNode"
        || active_kind == "ClavinetD6"
    {
        if ui.add(
        egui::Button::new(RichText::new("⚡ Open Electromechanical Clavinet D6 String-Anvil HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(249, 115, 22)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(249, 115, 22)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(249, 115, 22)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Electromechanical Clavinet D6 rubber anvil contact, dual pickups & 4-way tone switches HUD").clicked() {
        state.requested_open_clavinet_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("ElectricPiano")
        || active_kind == "ElectricPianoModel"
        || active_kind == "ElectricPianoProfile"
        || active_kind.contains("Rhodes")
        || active_kind.contains("Wurlitzer")
    {
        if ui.add(
        egui::Button::new(RichText::new("⚡ Open Tine & Reed Electric Piano HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(251, 191, 36)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(251, 191, 36)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(251, 191, 36)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Electromechanical Rhodes/Wurlitzer tine tip alignment, pickup air-gap & barking overdrive HUD").clicked() {
        state.requested_open_electric_piano_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Tonewheel")
        || active_kind == "TonewheelOrgan"
        || active_kind == "TonewheelOrganModel"
        || active_kind == "TonewheelOrganNode"
        || active_kind == "TonewheelOrganProfile"
        || active_kind.contains("Hammond")
        || active_kind.contains("Drawbar")
    {
        if ui.add(
        egui::Button::new(RichText::new("🎹 Open 9-Drawbar Tonewheel Organ HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Hammond B3 9-drawbar harmonic register, percussion & scanner vibrato HUD").clicked() {
        state.requested_open_tonewheel_organ_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Piano")
        || active_kind.contains("GrandPiano")
        || active_kind == "GrandPianoModel"
        || active_kind == "ConcertGrandPianoNode"
    {
        if ui.add(
        egui::Button::new(RichText::new("🎹 Open Concert Grand Piano HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(229, 169, 60)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(229, 169, 60)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(229, 169, 60)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Concert Grand Piano 3-string unison prompt/aftersound phase portrait & felt dynamics HUD").clicked() {
        state.requested_open_grand_piano_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("PipeOrgan")
        || active_kind.contains("Organ")
        || active_kind.contains("Windchest")
        || active_kind == "PipeOrganModel"
    {
        if ui.add(
        egui::Button::new(RichText::new("⛪ Open Pipe Organ Windchest HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 180, 50)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 180, 50)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 50)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Pipe Organ windchest fluid jet dynamics, cutup ratio & 8-harmonic spectrum HUD").clicked() {
        state.requested_open_pipe_organ_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("WaveguideBrass")
        || active_kind.contains("BrassInstrument")
        || active_kind.contains("AcousticBrass")
        || active_kind == "WaveguideBrassModel"
        || active_kind == "WaveguideBrassNode"
        || active_kind == "BrassInstrumentProfile"
    {
        if ui.add(
        egui::Button::new(RichText::new("🎺 Open Waveguide Brass Acoustic Lip-Reed HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 215, 0)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Waveguide Brass Bernoulli lip-reed embouchure, 3-valve acoustic bore & bell radiation HUD").clicked() {
        state.requested_open_waveguide_brass_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("VocalTract")
        || active_kind.contains("VocalTractModel")
        || active_kind.contains("VowelSpace")
        || active_kind.contains("VocalFormant")
        || active_kind == "VocalTractNode"
        || active_kind == "VocalTractProfile"
    {
        if ui.add(
        egui::Button::new(RichText::new("🗣 Open Vocal Tract 44-Cylinder Area Function HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(52, 211, 153)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(52, 211, 153)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 211, 153)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Vocal Tract 44-cylinder area function, 9 vowel formant presets & articulatory tongue space HUD").clicked() {
        state.requested_open_vocal_tract_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Rotary")
        || active_kind.contains("Leslie")
        || active_kind.contains("DopplerSpeaker")
        || active_kind == "RotarySpeakerNode"
        || active_kind == "DualRotorLeslieDopplerSpeaker"
        || active_kind == "RotaryCabinetModel"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌪 Open Vintage Rotary Speaker Cabinet & Doppler HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Vintage Rotary Speaker dual horn/drum Doppler acceleration, rotor braking & stereo mic HUD").clicked() {
        state.requested_open_rotary_speaker_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("FreeReed")
        || active_kind.contains("Harmonium")
        || active_kind.contains("Accordion")
        || active_kind.contains("Bandoneon")
        || active_kind.contains("Bayan")
        || active_kind.contains("Cassotto")
        || active_kind == "FreeReedNode"
        || active_kind == "FreeReedVoice"
        || active_kind == "FreeReedOscillator"
    {
        if ui.add(
        egui::Button::new(RichText::new("🪗 Open Free-Reed Aeroelastic Phase Portrait HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(16, 185, 129)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(16, 185, 129)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Aeroelastic Free-Reed phase portrait, cassotto aperture vs stiffness & 5-rank musette beating HUD").clicked() {
        state.requested_open_free_reed_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Granular")
        || active_kind.contains("Grain")
        || active_kind == "GranularSynthNode"
        || active_kind == "GranularFreezeNode"
        || active_kind == "GranularPitchShifter"
    {
        if ui.add(
        egui::Button::new(RichText::new("☁ Open Granular Cloud Synthesis HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Granular Cloud Synthesis grain dispersion, pitch jitter & spray envelope HUD").clicked() {
        state.requested_open_granular_cloud_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Spring")
        || active_kind.contains("Lattice")
        || active_kind == "SpringLatticeNode"
        || active_kind == "SpringReverb"
        || active_kind == "SpringTankModel"
        || active_kind == "SpringMassLattice"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌀 Open Spring-Mass Lattice Deformation HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 170, 0)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 170, 0)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 0)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Spring-Mass Lattice 6x6 wireframe displacement, Duffing non-linearity & dispersion HUD").clicked() {
        state.requested_open_spring_lattice_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("WaveguideMesh")
        || active_kind.contains("MeshPlate")
        || active_kind.contains("MeshMembrane")
        || active_kind == "WaveguideMeshNode"
        || active_kind == "WaveguideMesh2D"
        || active_kind == "RectilinearWaveguideMesh"
        || active_kind == "WaveguideMeshBoundary"
        || active_kind == "WaveguideMesh"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌐 Open 2D Physical Waveguide Resonator Mesh HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive 2D Physical Waveguide Mesh 3D wireframe displacement, strike puck & boundary reflection HUD").clicked() {
        state.requested_open_waveguide_mesh_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("PluckedString")
        || active_kind.contains("CommutedPlucked")
        || active_kind == "PluckedStringNode"
        || active_kind == "CommutedPluckedStringNode"
        || active_kind == "CommutedPluckedString"
        || active_kind == "PluckedStringWaveguide"
        || active_kind == "KarplusStrong"
    {
        if ui.add(
        egui::Button::new(RichText::new("🎸 Open Plucked & Struck Waveguide String HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 215, 0)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Karplus-Strong Plucked String hammer/plectrum contact force, triangular deflection & dual polarization HUD").clicked() {
        state.requested_open_plucked_string_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Bellows")
        || active_kind.contains("Cassotto")
        || active_kind == "PneumaticBellows"
        || active_kind == "CassottoChamber"
        || active_kind == "AccordionBellows"
        || active_kind == "BellowsDynamics"
    {
        if ui.add(
        egui::Button::new(RichText::new("🪗 Open Bellows Compression Dynamics HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(217, 119, 6)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(217, 119, 6)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(217, 119, 6)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Pneumatic Bellows chamber pressure force, pallet valve velocity & push/pull airflow HUD").clicked() {
        state.requested_open_bellows_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Jawari")
        || active_kind.contains("Tarab")
        || active_kind == "JawariBridge"
        || active_kind == "TarabResonatorBank"
        || active_kind == "TarabStringResonator"
        || active_kind == "SitarGourdBody"
        || active_kind == "SitarBridge"
    {
        if ui.add(
        egui::Button::new(RichText::new("🪕 Open Sitar Curved Jawari Bridge HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(245, 158, 11)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(245, 158, 11)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive curved Jawari buzz bridge clearance gap, cotton Jiva thread & 13-string Tarab sympathetic spectrum HUD").clicked() {
        state.requested_open_jawari_bridge_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Soundboard")
        || active_kind.contains("SoundboardBridge")
        || active_kind == "SoundboardBridgeModel"
        || active_kind == "PianoSoundboard"
        || active_kind == "SpruceSoundboard"
    {
        if ui.add(
        egui::Button::new(RichText::new("🪵 Open Spruce Soundboard & Bridge HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(16, 185, 129)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(16, 185, 129)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Spruce Soundboard modal vibration heatmap, bridge mechanical impedance & decay scale HUD").clicked() {
        state.requested_open_soundboard_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Sympathetic")
        || active_kind.contains("SympatheticCoupling")
        || active_kind == "SympatheticCouplingModel"
        || active_kind == "SympatheticStringMatrix"
        || active_kind == "DroneStrings"
    {
        if ui.add(
        egui::Button::new(RichText::new("✨ Open Sympathetic Resonance Coupling HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Multi-String Sympathetic Resonance Energy Transfer Matrix (Cij) & open string excitation HUD").clicked() {
        state.requested_open_sympathetic_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("WoodwindJet")
        || active_kind.contains("FluteJet")
        || active_kind.contains("AirJet")
        || active_kind.contains("WoodwindModel")
        || active_kind == "WoodwindJetView"
        || active_kind == "AeroacousticFluteJetExciter"
        || active_kind == "AcousticConcertFluteAirJetModel"
        || active_kind == "WoodwindJetNode"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌬 Open Woodwind Air-Jet Embouchure HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Physical Modeling Woodwind Air-Jet Embouchure & Tonehole Radiation Impedance HUD").clicked() {
        state.requested_open_woodwind_jet_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Tonehole")
        || active_kind.contains("BoreModel")
        || active_kind == "ToneholeMatrixView"
        || active_kind == "ToneholeMatrix"
        || active_kind == "ToneholeGrid"
        || active_kind == "WoodwindToneholeGrid"
        || active_kind == "ToneholeLattice"
    {
        if ui.add(
        egui::Button::new(RichText::new("🕳 Open Woodwind 6-Tonehole Radiation HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 107, 43)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Woodwind 6-Tonehole Acoustic Radiation Matrix & Bore Standing Wave HUD").clicked() {
        state.requested_open_tonehole_matrix_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("PlateTank")
        || active_kind.contains("PlateReverb")
        || active_kind.contains("PlateDispersion")
        || active_kind == "PlateTankNode"
        || active_kind == "PlateDispersionView"
        || active_kind == "PlateReverbNode"
        || active_kind.contains("EMT140")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🛸 Open Plate Dispersion & APDN Reverb HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(0, 229, 255)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open interactive Mechanical Plate Dispersion & Allpass Delay Network Reverb HUD",
            )
            .clicked()
        {
            state.requested_open_plate_dispersion_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("PercussionMembrane")
        || active_kind.contains("MembranePercussion")
        || active_kind.contains("MembraneCavity")
        || active_kind.contains("MembraneResonator")
        || active_kind == "PercussionMembrane"
        || active_kind == "MembraneCavityView"
        || active_kind == "MembranePercussionModel"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🥁 Open Membrane Cavity & Drum Displacement HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(255, 170, 0)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 170, 0),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 0)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open interactive Membrane Cavity Phase Canvas & 2D Drum Displacement HUD",
            )
            .clicked()
        {
            state.requested_open_membrane_cavity_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("EmbouchureAngle")
        || active_kind.contains("ShakuhachiEmbouchure")
        || active_kind.contains("FluteEmbouchure")
        || active_kind == "EmbouchureAngleView"
        || active_kind == "EmbouchureAngle"
        || active_kind.contains("MeriKari")
        || active_kind.contains("Utaguchi")
    {
        if ui.add(
        egui::Button::new(RichText::new("🎋 Open Shakuhachi Embouchure & Meri/Kari HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Shakuhachi Embouchure splitting angle, Bernoulli blowing pressure & Meri/Kari radiation HUD").clicked() {
        state.requested_open_embouchure_angle_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("FrictionOrbit")
        || active_kind.contains("StickSlip")
        || active_kind.contains("BowedFriction")
        || active_kind == "FrictionOrbitView"
        || active_kind == "FrictionOrbit"
        || active_kind.contains("RosinHysteresis")
        || active_kind.contains("HelmholtzOrbit")
    {
        if ui.add(
        egui::Button::new(RichText::new("🎻 Open Bowed String Stick-Slip Friction & Orbit HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 107, 43)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 107, 43)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 107, 43)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Bowed String stick-slip friction characteristic, Helmholtz phase orbit & Rosin hysteresis HUD").clicked() {
        state.requested_open_friction_orbit_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("RankVoicing")
        || active_kind.contains("PipeOrganFlute")
        || active_kind.contains("OrganRank")
        || active_kind == "RankVoicingView"
        || active_kind == "RankVoicing"
        || active_kind.contains("FlueCutup")
        || active_kind.contains("PneumaticPipeOrganFluteRank")
    {
        if ui.add(
        egui::Button::new(RichText::new("⛪ Open Pipe Organ Rank Voicing & Flue Cutup HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 180, 50)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 180, 50)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 50)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Pipe Organ Rank Voicing mouth cutup, toe hole regulation aperture & acoustic radiation HUD").clicked() {
        state.requested_open_rank_voicing_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("TineResonator")
        || active_kind.contains("TinePickup")
        || active_kind.contains("TineResonatorPickup")
        || active_kind == "TineResonatorView"
        || active_kind == "TineResonator"
        || active_kind.contains("EpArticulation")
        || active_kind.contains("ElectricPiano")
    {
        if ui.add(
        egui::Button::new(RichText::new("🎹 Open Electric Piano Tine & Tremolo Orbit HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 183, 3)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 183, 3)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 183, 3)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Electric Piano Tine Resonator cantilever deflection, tonebar coupling & optical tremolo orbit HUD").clicked() {
        state.requested_open_tine_resonator_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("SpringReverb")
        || active_kind.contains("SpringTank")
        || active_kind.contains("AnalogSpring")
        || active_kind.contains("SpringMass")
        || active_kind == "SpringReverbView"
        || active_kind == "AnalogSpringReverbTank"
        || active_kind == "NonlinearSpringReverbTank"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌀 Open Spring Reverb Tank & Mechanical Dispersion HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Spring Reverb Tank helical coil simulation & mechanical boing chirp dispersion HUD").clicked() {
        state.requested_open_spring_reverb_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("CombResonator")
        || active_kind.contains("CombFilter")
        || active_kind.contains("ResonantComb")
        || active_kind == "CombResonatorView"
        || active_kind == "CombResonatorNode"
        || active_kind == "ResonantPhasedCombArray"
    {
        if ui.add(
        egui::Button::new(RichText::new("🪮 Open Spectral Comb Resonator & Matrix HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 215, 0)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Dynamic Spectral Comb Resonator harmonic teeth transfer curve & polarity matrix HUD").clicked() {
        state.requested_open_comb_resonator_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("WavefrontReflection")
        || active_kind.contains("Wavefront")
        || active_kind.contains("RaytracedEarlyReflection")
        || active_kind == "WavefrontReflectionView"
        || active_kind == "WavefrontReflectionNode"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌊 Open Wavefront Reflection Raytracing HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Neural Acoustic Wavefront Boundary Reflection Raytracing & Impulse Decay HUD").clicked() {
        state.requested_open_wavefront_reflection_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("DiffractivePropagation")
        || active_kind.contains("Diffraction")
        || active_kind == "DiffractivePropagationView"
        || active_kind == "DiffractivePropagationNode"
    {
        if ui.add(
        egui::Button::new(RichText::new("📐 Open Diffractive Wave Propagation HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 180, 0)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 180, 0)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 0)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Neural Acoustic Continuous Latent Diffractive Wave Propagation HUD").clicked() {
        state.requested_open_diffractive_propagation_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("MembraneResonator")
        || active_kind.contains("MembranePercussion")
        || active_kind == "MembraneResonatorView"
        || active_kind == "MembraneResonatorNode"
        || active_kind == "MembranePercussionModel"
    {
        if ui.add(
        egui::Button::new(RichText::new("🥁 Open Elastic Drumhead Membrane Resonator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 170, 0)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 170, 0)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 170, 0)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Physical Modeling Acoustic Membrane Percussion & Strike Velocity Resonance HUD").clicked() {
        state.requested_open_membrane_resonator_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("MembranePlate")
        || active_kind.contains("PlateResonator")
        || active_kind == "MembranePlateView"
        || active_kind == "MembranePlateModel"
    {
        if ui.add(
        egui::Button::new(RichText::new("🍽 Open Coupled 2D Membrane & Plate Resonator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Physical Modeling Acoustic Membrane/Plate Percussion & Boundary Strike Impedance HUD").clicked() {
        state.requested_open_membrane_plate_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Idiophone")
        || active_kind.contains("Marimba")
        || active_kind.contains("Xylophone")
        || active_kind.contains("Vibraphone")
        || active_kind == "IdiophoneSpectrum"
        || active_kind == "StruckIdiophoneResonatorNode"
        || active_kind == "IdiophoneResonator"
        || active_kind == "ModalIdiophoneResonator"
        || active_kind == "ModalIdiophoneChimeBank"
    {
        if ui.add(
        egui::Button::new(RichText::new("🎵 Open Struck Idiophone Modal Resonator HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 190, 40)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 190, 40)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 190, 40)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Physical Modeling Struck Idiophone Resonator Bank & Mallet Dynamics HUD").clicked() {
        state.requested_open_idiophone_spectrum_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Sonar")
        || active_kind.contains("Hydrophone")
        || active_kind == "SonarHydrophoneNode"
        || active_kind == "SonarHydrophoneView"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌊 Open Underwater Acoustic Sonar & Hydrophone HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 210, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 210, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 210, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Physical Modeling Underwater Acoustic Sonar & Ocean Hydrophone Cavitation HUD").clicked() {
        state.requested_open_sonar_hydrophone_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Hoa5")
        || active_kind.contains("Ambisonic5")
        || active_kind.contains("HOA5")
        || active_kind == "Hoa5BinauralView"
        || active_kind == "Hoa5BinauralNode"
        || active_kind == "Ambisonics5thOrderDecoder"
        || active_kind.contains("HigherOrderAmbisonics")
        || active_kind.contains("Hoa5thOrder")
    {
        if ui.add(
        egui::Button::new(RichText::new("🌐 Open 5th-Order Ambisonics HOA5 Binaural HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(157, 78, 221)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(157, 78, 221)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(157, 78, 221)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Broadcast Mastering Immersive 5th-Order (36-Channel) Higher-Order Ambisonics Spherical Virtualizer HUD").clicked() {
        state.requested_open_hoa5_binaural_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Mpegh")
        || active_kind.contains("MPEG-H")
        || active_kind.contains("MpegH")
        || active_kind == "Mpegh3DSpatializerView"
        || active_kind == "Mpegh3DSpatializerNode"
        || active_kind == "Mpegh3DObjectSpatializer"
        || active_kind.contains("MpeghSpatializer")
    {
        if ui.add(
        egui::Button::new(RichText::new("🎧 Open MPEG-H 3D Immersive Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 255, 180)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Broadcast Mastering Immersive MPEG-H 3D Audio Object Metadata Spatializer HUD").clicked() {
        state.requested_open_mpegh_3d_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Atmos916")
        || active_kind.contains("DolbyAtmos")
        || active_kind == "Atmos916Spatializer"
        || active_kind == "Atmos916SpatializerView"
        || active_kind.contains("AtmosBed")
        || active_kind.contains("AtmosSpatializer")
    {
        if ui.add(
        egui::Button::new(RichText::new("🎬 Open Dolby Atmos 9.1.6 3D Room Raytracer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 255, 180)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Broadcast Mastering Dolby Atmos 9.1.6 3D Acoustic Room Raytracing HUD").clicked() {
        state.requested_open_atmos_916_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Auro3d")
        || active_kind.contains("Auro-3D")
        || active_kind.contains("Auro131")
        || active_kind == "Auro3dSpatializer"
        || active_kind == "Auro3dSpatializerView"
        || active_kind.contains("AuroSpatializer")
    {
        if ui.add(
        egui::Button::new(RichText::new("🏔 Open Auro-3D 13.1 Tri-Level Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 171, 0)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 171, 0)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 171, 0)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Broadcast Mastering Auro-3D 13.1 Tri-Level Height Elevation Spatializer HUD").clicked() {
        state.requested_open_auro3d_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Nhk222")
        || active_kind.contains("NHK222")
        || active_kind == "Nhk222Spatializer"
        || active_kind == "Nhk222SpatializerView"
        || active_kind.contains("NhkSpatializer")
    {
        if ui.add(
        egui::Button::new(RichText::new("🛰 Open NHK 22.2 Super Hi-Vision Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Broadcast Mastering NHK 22.2 Super Hi-Vision Hemispherical Spatializer HUD").clicked() {
        state.requested_open_nhk222_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("WfsArray")
        || active_kind.contains("WfsAcoustic")
        || active_kind.contains("WfsPlanar")
        || active_kind == "WfsArraySpatializerNode"
        || active_kind == "WfsArraySpatializerView"
        || active_kind.contains("WaveFieldSynthesis")
    {
        if ui.add(
        egui::Button::new(RichText::new("🌊 Open WFS Holographic Acoustic Array HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 255, 180)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Broadcast Mastering Wave Field Synthesis (WFS) Holographic Linear Array HUD").clicked() {
        state.requested_open_wfs_array_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("BinauralSpatialPanner")
        || active_kind.contains("BinauralPanner")
        || active_kind == "BinauralPannerView"
        || active_kind == "BinauralSpatialPannerNode"
        || active_kind.contains("BinauralHrtf")
        || active_kind.contains("HrtfPanner")
    {
        if ui.add(
        egui::Button::new(RichText::new("🎧 Open Binaural HRTF 3D Orbit Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Spatial Binaural Head-Related Transfer Function (HRTF) 3D Orbit Spatializer HUD").clicked() {
        state.requested_open_binaural_panner_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("BinauralBrir")
        || active_kind.contains("PartitionedBinauralHrtfConvolver")
        || active_kind == "BinauralBrirView"
        || active_kind.contains("BrirSpatializer")
        || active_kind.contains("RoomImpulseResponse")
        || active_kind.contains("BinauralRoom")
    {
        if ui.add(
        egui::Button::new(RichText::new("🏛 Open Binaural BRIR Room Impulse Response HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 255, 180)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Multi-Source Binaural Room Impulse Response (BRIR) Acoustic Spatializer HUD").clicked() {
        state.requested_open_binaural_brir_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("ContinuousSpatialPanner")
        || active_kind.contains("DistanceDoppler")
        || active_kind.contains("DopplerSpatializer")
        || active_kind == "ContinuousSpatialPannerDoppler3D"
        || active_kind == "ContinuousDopplerView"
        || active_kind.contains("BinauralDoppler")
        || active_kind.contains("AmbisonicBFormatDoppler")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🚀 Open Continuous 3D Doppler Spatializer HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(56, 189, 248)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(56, 189, 248),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open interactive Continuous 3D Kinematic Spatializer & Doppler Shift Engine HUD",
            )
            .clicked()
        {
            state.requested_open_continuous_doppler_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("SpatialRoom")
        || active_kind.contains("ImageSourceRoom")
        || active_kind == "SpatialRoomNode"
        || active_kind == "SpatialRoomView"
        || active_kind.contains("RoomAcousticModel")
        || active_kind.contains("ShoeboxRoom")
    {
        if ui.add(
        egui::Button::new(RichText::new("🏛️ Open 3D Shoebox Room Acoustics & Reverb HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 255, 180)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive 3D Shoebox Room Acoustics & 6-Wall Early Reflection / Diffuse FDN Reverb HUD").clicked() {
        state.requested_open_spatial_room_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("RotaryDualHorn")
        || active_kind.contains("RotaryDualDrum")
        || active_kind.contains("RotarySpeakerAcousticDeflector")
        || active_kind.contains("RotaryDoppler")
        || active_kind.contains("RotaryCabinet")
        || active_kind.contains("DualRotorLeslie")
        || active_kind == "RotaryDopplerView"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌪️ Open Stereo Rotary Doppler & Acoustic Visualizer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Stereo Rotary Speaker Horn/Drum Doppler Acceleration & Dual-Mic Distance Visualizer HUD").clicked() {
        state.requested_open_rotary_doppler_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("VolumetricRaytracedRoomAcoustics")
        || active_kind.contains("BinauralRaytracedEarlyReflection")
        || active_kind.contains("RaytracedReverb")
        || active_kind == "RaytracedReverbView"
        || active_kind.contains("RaytracedEarlyReflection")
        || active_kind.contains("RaytracedRoom")
    {
        if ui.add(
        egui::Button::new(RichText::new("⚡ Open Acoustic Early Reflections Raytracer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 215, 0)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 215, 0)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open interactive Acoustic Early Reflections Stochastic Raytracer & Binaural Distance Attenuation HUD").clicked() {
        state.requested_open_raytraced_reverb_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("AtmosSurround")
        || active_kind.contains("SurroundStemSplitterBedObject")
        || active_kind.contains("SurroundDownmixer")
        || active_kind == "AtmosSurroundNode"
        || active_kind == "AtmosSurroundView"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌌 Open 7.1.4 Dolby Atmos Surround Bed HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open Master Broadcast 7.1.4 Dolby Atmos 3D Immersive Bed & Object Panning Radar HUD").clicked() {
        state.requested_open_atmos_surround_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("AtmosProximity")
        || active_kind.contains("Atmos916Spatializer")
        || active_kind == "AtmosProximityNode"
        || active_kind == "AtmosProximityView"
    {
        if ui.add(
        egui::Button::new(RichText::new("📡 Open 7.1.4 Dolby Atmos Spherical Proximity HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(255, 180, 0)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(255, 180, 0)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 180, 0)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open Broadcast Mastering Immersive 3D 7.1.4 Dolby Atmos Binaural Distance Compensation HUD").clicked() {
        state.requested_open_atmos_proximity_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("MpeghTrajectory")
        || active_kind.contains("MpegHTrajectory")
        || active_kind == "MpeghTrajectoryView"
        || active_kind == "MpeghTrajectoryNode"
        || active_kind == "MpeghTrajectorySpatializer"
    {
        if ui.add(
        egui::Button::new(RichText::new("💫 Open MPEG-H 3D Dynamic Trajectory HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open Broadcast Mastering Immersive MPEG-H 3D Dynamic Object-Based Audio Trajectory Panner HUD").clicked() {
        state.requested_open_mpegh_trajectory_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Nhk222Immersion")
        || active_kind.contains("NHK222Immersion")
        || active_kind == "Nhk222ImmersionView"
        || active_kind == "Nhk222ImmersionNode"
        || active_kind == "Nhk222Spatializer"
    {
        if ui.add(
        egui::Button::new(RichText::new("🌐 Open NHK 22.2 3-Layer Spherical Immersion HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 255, 180)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open Broadcast Mastering Immersive 22.2 Multichannel Audio (NHK 22.2) 3-Layer Spherical Listener Immersion HUD").clicked() {
        state.requested_open_nhk222_immersion_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("Hoa4")
        || active_kind.contains("HOA4")
        || active_kind == "Hoa4SpatializerView"
        || active_kind == "Hoa4Spatializer"
        || active_kind.contains("Ambisonics4thOrder")
        || active_kind.contains("Hoa4Sphere")
    {
        if ui.add(
        egui::Button::new(RichText::new("🌐 Open HOA 4th-Order 25-ch Spatializer HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 229, 255)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 229, 255)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open Broadcast Mastering Immersive Higher-Order Ambisonics 4th-Order 25-ch 3D Energy Density HUD").clicked() {
        state.requested_open_hoa4_spatializer_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("MpeghSpatializer")
        || active_kind.contains("MPEGHSpatializer")
        || active_kind == "MpeghSpatializerView"
        || active_kind == "MpeghSpatializerNode"
        || active_kind.contains("MpeghHrtf")
        || active_kind == "MpeghSpatialAudio"
    {
        if ui.add(
        egui::Button::new(RichText::new("📡 Open MPEG-H 3D Spatial Audio & HRTF HUD").font(FontId::proportional(10.5)).strong().color(Color32::from_rgb(0, 255, 180)))
            .fill(crate::theme::tinted_surface(ui, Color32::from_rgb(0, 255, 180)))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
            .rounding(Rounding::same(4.0))
    ).on_hover_text("Open Broadcast Mastering Immersive MPEG-H 3D Spatial Audio & Personalized HRTF Profile HUD").clicked() {
        state.requested_open_mpegh_spatializer_hud = true;
    }
        ui.add_space(4.0);
    } else if active_kind.contains("SpatialTrajectory")
        || active_kind == "SpatialTrajectoryView"
        || active_kind.contains("TrajectorySpline")
        || active_kind == "SpatialTrajectoryNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🚀 Open 3D Spatial Trajectory & Granular HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(0, 229, 255)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open 3D Spatial Trajectory Polar Canvas & Granular Grain Cloud Density HUD",
            )
            .clicked()
        {
            state.requested_open_spatial_trajectory_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("AmbisonicRadar")
        || active_kind == "AmbisonicRadarView"
        || active_kind.contains("AmbisonicPanner")
        || active_kind == "AmbisonicRadarNode"
        || active_kind.contains("SurroundPanner")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("📡 Open 3D Ambisonic Trajectory Radar HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(0, 255, 180)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 255, 180),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 255, 180)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open 3D Ambisonic Trajectory Radar & Multi-Channel Surround Sound Panner HUD",
            )
            .clicked()
        {
            state.requested_open_ambisonic_radar_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("HoaSpatializer")
        || active_kind == "HoaSpatializerView"
        || active_kind == "HoaSpatializerNode"
        || active_kind.contains("DolbyAtmos714")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌐 Open HOA 7.1.4 3D Spatializer HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(0, 229, 255)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Dolby Atmos HOA 7.1.4 3D Spatializer & Binaural Head-Tracking HUD")
            .clicked()
        {
            state.requested_open_hoa_spatializer_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralTimbreMorph")
        || active_kind.contains("TimbreMorph")
        || active_kind == "NeuralTimbreMorphView"
        || active_kind == "NeuralTimbreMorphNode"
        || active_kind == "NeuralTimbreMorphSynthesizer"
        || active_kind.contains("DiffusionVocoder")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🧬 Open Neural Timbre Morph HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(180, 90, 255)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(180, 90, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Timbre Morphing Diffusion Vocoder & Resynthesizer HUD")
            .clicked()
        {
            state.requested_open_neural_timbre_morph_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralRadiance")
        || active_kind.contains("NeRFAcoustic")
        || active_kind == "NeuralRadianceView"
        || active_kind == "NeuralRadianceNode"
        || active_kind.contains("ContinuousRadiance")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌐 Open Neural Radiance Field HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(157, 78, 221)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(157, 78, 221),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(157, 78, 221)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Acoustic HRTF/BRIR Continuous Radiance Field HUD")
            .clicked()
        {
            state.requested_open_neural_radiance_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralVocalStylizer")
        || active_kind.contains("VocalStylizer")
        || active_kind == "NeuralVocalStylizerView"
        || active_kind == "NeuralVocalStylizerNode"
        || active_kind.contains("VocalExpression")
        || active_kind.contains("MelismaResynthesizer")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎤 Open Neural Vocal Stylizer HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(255, 93, 143)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 93, 143),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 93, 143)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text(
                "Open Neural Polyphonic Vocal Stylizer & Microtonal Ornament Resynthesizer HUD",
            )
            .clicked()
        {
            state.requested_open_neural_vocal_stylizer_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralSpeechToSinging")
        || active_kind.contains("SpeechToSinging")
        || active_kind == "NeuralSpeechToSingingView"
        || active_kind == "NeuralSpeechToSingingNode"
        || active_kind.contains("SingingVoice")
        || active_kind.contains("ProsodyIntonation")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎙 Open Speech-to-Singing HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(0, 229, 255)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Speech-to-Singing Synthesis & Pitch Retuning HUD")
            .clicked()
        {
            state.requested_open_neural_speech_to_singing_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralChoirFormant")
        || active_kind.contains("ChoirFormant")
        || active_kind == "NeuralChoirFormantView"
        || active_kind == "NeuralChoirFormantNode"
        || active_kind.contains("ChoirEnsemble")
        || active_kind.contains("VowelTrajectory")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("👥 Open Choir Formant HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(255, 215, 0)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(255, 215, 0),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(255, 215, 0)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Polyphonic Choir Formant Morpher & Vowel Space HUD")
            .clicked()
        {
            state.requested_open_neural_choir_formant_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralVocoderMorph")
        || active_kind.contains("VocoderMorph")
        || active_kind == "NeuralVocoderMorphView"
        || active_kind == "NeuralVocoderMorphNode"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎙 Open Vocoder Morpher HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(0, 229, 255)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 229, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 229, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Multi-Stage Neural Vocoder Formant Morpher HUD")
            .clicked()
        {
            state.requested_open_neural_vocoder_morph_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralWavetable")
        || active_kind.contains("DifferentialWavetable")
        || active_kind == "NeuralWavetableView"
        || active_kind == "NeuralDifferentialWavetableLatentOscillator"
        || active_kind.contains("LatentWavetable")
        || active_kind == "NeuralDifferentiableLatentWavetableSynthesizer"
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🌊 Open Neural Wavetable HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(180, 90, 255)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(180, 90, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Wavetable Morphing Synthesizer HUD")
            .clicked()
        {
            state.requested_open_neural_wavetable_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralPhoneme")
        || active_kind.contains("PhonemeMorph")
        || active_kind == "NeuralPhonemeView"
        || active_kind == "NeuralPhonemeNode"
        || active_kind.contains("Phoneme")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🗣 Open Phoneme Morpher HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(180, 90, 255)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(180, 90, 255),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(180, 90, 255)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Audio Latent Style Transfer & Phoneme Morphing Vocoder HUD")
            .clicked()
        {
            state.requested_open_neural_phoneme_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralDereverb")
        || active_kind.contains("Dereverb")
        || active_kind == "NeuralDereverbView"
        || active_kind == "NeuralDereverbNode"
        || active_kind.contains("Deconvolution")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🏛 Open Neural Dereverb HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(0, 245, 212)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(0, 245, 212),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0, 245, 212)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Acoustic Blind Dereverberation & Deconvolution HUD")
            .clicked()
        {
            state.requested_open_neural_dereverb_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NeuralSuperResolution")
        || active_kind.contains("SuperResolution")
        || active_kind == "NeuralSuperResolutionView"
        || active_kind == "NeuralSuperResolutionNode"
        || active_kind.contains("SuperRes")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("✨ Open Super-Resolution HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(56, 189, 248)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(56, 189, 248),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Audio Super-Resolution & Bandwidth Extension HUD")
            .clicked()
        {
            state.requested_open_neural_super_resolution_hud = true;
        }
        ui.add_space(4.0);
    } else if active_kind.contains("NamAmp")
        || active_kind.contains("NamModel")
        || active_kind == "NamAmpView"
        || active_kind == "NamAmpNode"
        || active_kind.contains("NeuralAmp")
        || active_kind.contains("WaveNet")
    {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🎸 Open NAM Amp HUD")
                        .font(FontId::proportional(10.5))
                        .strong()
                        .color(Color32::from_rgb(245, 158, 11)),
                )
                .fill(crate::theme::tinted_surface(
                    ui,
                    Color32::from_rgb(245, 158, 11),
                ))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                .rounding(Rounding::same(4.0)),
            )
            .on_hover_text("Open Neural Amp Modeler (NAM) WaveNet Guitar & Bass Amplifier HUD")
            .clicked()
        {
            state.requested_open_nam_amp_hud = true;
        }
        ui.add_space(4.0);
    } else {
        return false;
    }
    true
}
