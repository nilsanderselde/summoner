#[cfg(feature = "gui")]
use super::*;

pub(super) fn show_hud_launchers_d(
    ui: &mut egui::Ui,
    state: &mut ModernInspectorState,
    active_kind: &str,
) -> bool {
    if active_kind.contains("NeuralTimbreMorph")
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
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(157, 78, 221),
                        )),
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
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(255, 93, 143),
                        )),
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
                        .color(crate::theme::readable_accent(
                            ui,
                            Color32::from_rgb(0, 245, 212),
                        )),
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
