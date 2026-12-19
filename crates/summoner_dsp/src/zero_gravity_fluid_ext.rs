// Summoner - Deterministic, Headless-First DAW
// Copyright (C) 2026 nilsanderselde - AGPLv3 License

//! Zero-Gravity Acoustic Fluid Dynamics & Molecular Synthesis Engine (Steps 1209-1215).

use std::f32::consts::PI;
use summoner_core::audio::Sample;
use summoner_core::node::{AudioNode, NodeEvent, ProcessContext};

// -----------------------------------------------------------------------------
// Step 1209: Sonoluminescence Sonifier Node
// -----------------------------------------------------------------------------

/// Sonoluminescence sonifier translating cavitation bubble implosions into sound pulses.
#[derive(Debug, Clone)]
pub struct SonoluminescenceSonifierNode {
    pub drive_freq_hz: f32,
    pub bubble_radius_um: f32,
    phase: f32,
    implosion_env: f32,
}

impl SonoluminescenceSonifierNode {
    pub fn new(drive_freq_hz: f32, bubble_radius_um: f32) -> Self {
        Self {
            drive_freq_hz: drive_freq_hz.clamp(100.0, 50000.0),
            bubble_radius_um: bubble_radius_um.clamp(1.0, 500.0),
            phase: 0.0,
            implosion_env: 0.0,
        }
    }
}

impl AudioNode for SonoluminescenceSonifierNode {
    fn name(&self) -> &str {
        "SonoluminescenceSonifierNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.drive_freq_hz = value.clamp(20.0, 20000.0),
                1 => self.bubble_radius_um = value.clamp(0.1, 100.0),
                _ => {}
            }
        }
    }

    fn process(
        &mut self,
        _input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if output.is_empty() {
            return;
        }
        let sample_rate = ctx.sample_rate as f32;
        let num_samples = output[0].len();

        for i in 0..num_samples {
            self.phase += self.drive_freq_hz / sample_rate;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                self.implosion_env = 1.0; // Instant implosion pulse
            }

            let click_pulse =
                self.implosion_env * (2.0 * PI * 8000.0 * (i as f32) / sample_rate).sin();
            self.implosion_env *= 0.95; // Fast decay picosecond shockwave approximation

            for out_ch in output.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = click_pulse.clamp(-1.0, 1.0);
                }
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Step 1210: Acoustic Metamaterial Negative-Index Refraction Filter
// -----------------------------------------------------------------------------

/// Acoustic metamaterial negative-index refraction filter bending sound waves unnaturally.
#[derive(Debug, Clone)]
pub struct MetamaterialRefractionFilterNode {
    pub refractive_index: f32, // negative value, e.g. -1.0
    pub resonance_freq_hz: f32,
    prev_input: f32,
    prev_output: f32,
}

impl MetamaterialRefractionFilterNode {
    pub fn new(refractive_index: f32, resonance_freq_hz: f32) -> Self {
        Self {
            refractive_index: refractive_index.clamp(-5.0, -0.1),
            resonance_freq_hz: resonance_freq_hz.clamp(20.0, 15000.0),
            prev_input: 0.0,
            prev_output: 0.0,
        }
    }
}

impl AudioNode for MetamaterialRefractionFilterNode {
    fn name(&self) -> &str {
        "MetamaterialRefractionFilterNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.resonance_freq_hz = value.clamp(20.0, 18000.0),
                1 => self.refractive_index = value.clamp(-5.0, 5.0),
                _ => {}
            }
        }
    }

    fn process(
        &mut self,
        input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if output.is_empty() {
            return;
        }
        let num_samples = output[0].len();
        let n = self.refractive_index;

        for i in 0..num_samples {
            let in_sample = if !input.is_empty() && i < input[0].len() {
                input[0][i]
            } else {
                0.0
            };
            // Phase velocity reversal & negative dispersion
            let out_sample =
                (n * (in_sample - self.prev_input) + 0.9 * self.prev_output).clamp(-1.0, 1.0);
            self.prev_input = in_sample;
            self.prev_output = out_sample;

            for out_ch in output.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = out_sample;
                }
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Step 1211: Interstellar Medium (ISM) Shockwave Reverb Node
// -----------------------------------------------------------------------------

/// Interstellar medium (ISM) shockwave reverb modeling supernova remnant acoustic expansion.
#[derive(Debug, Clone)]
pub struct IsmShockwaveReverbNode {
    pub shock_velocity_kms: f32,
    pub blast_radius_pc: f32,
    comb_buffers: [Vec<f32>; 4],
    comb_positions: [usize; 4],
}

impl IsmShockwaveReverbNode {
    pub fn new(shock_velocity_kms: f32, blast_radius_pc: f32) -> Self {
        let delays = [1117, 1357, 1621, 1889];
        let mut buffers = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        for k in 0..4 {
            buffers[k] = vec![0.0; delays[k]];
        }
        Self {
            shock_velocity_kms: shock_velocity_kms.clamp(100.0, 10000.0),
            blast_radius_pc: blast_radius_pc.clamp(0.1, 50.0),
            comb_buffers: buffers,
            comb_positions: [0; 4],
        }
    }
}

impl AudioNode for IsmShockwaveReverbNode {
    fn name(&self) -> &str {
        "IsmShockwaveReverbNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.shock_velocity_kms = value.clamp(1.0, 10000.0),
                1 => self.blast_radius_pc = value.clamp(0.01, 1000.0),
                _ => {}
            }
        }
    }

    fn process(
        &mut self,
        input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if output.is_empty() {
            return;
        }
        let num_samples = output[0].len();
        let feedback = (0.85 + (self.blast_radius_pc / 500.0)).clamp(0.70, 0.98);

        for i in 0..num_samples {
            let in_sample = if !input.is_empty() && i < input[0].len() {
                input[0][i]
            } else {
                0.0
            };
            let mut wet = 0.0;

            for k in 0..4 {
                let len = self.comb_buffers[k].len();
                let pos = self.comb_positions[k];
                let out_val = self.comb_buffers[k][pos];
                wet += out_val;

                self.comb_buffers[k][pos] = in_sample + out_val * feedback;
                self.comb_positions[k] = (pos + 1) % len;
            }

            let out_sample = (in_sample * 0.4 + wet * 0.15).clamp(-1.0, 1.0);

            for out_ch in output.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = out_sample;
                }
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Step 1212: Gravitational Wave Chirp Synthesizer Node
// -----------------------------------------------------------------------------

/// Gravitational wave chirp synthesizer modeling binary black hole coalescence frequencies.
#[derive(Debug, Clone)]
pub struct GravitationalWaveChirpNode {
    pub mass1_solar: f32,
    pub mass2_solar: f32,
    pub chirp_progress: f32,
    phase: f32,
}

impl GravitationalWaveChirpNode {
    pub fn new(mass1_solar: f32, mass2_solar: f32) -> Self {
        Self {
            mass1_solar: mass1_solar.clamp(1.0, 100.0),
            mass2_solar: mass2_solar.clamp(1.0, 100.0),
            chirp_progress: 0.0,
            phase: 0.0,
        }
    }

    /// Calculate instantaneous GW chirp frequency (Hz).
    pub fn chirp_freq(&self) -> f32 {
        let m_chirp = ((self.mass1_solar * self.mass2_solar).powf(3.0 / 5.0))
            / (self.mass1_solar + self.mass2_solar).powf(1.0 / 5.0);
        let base_f = 30.0 + (m_chirp * 2.0);
        base_f * (1.0 + self.chirp_progress.powi(3) * 15.0)
    }
}

impl AudioNode for GravitationalWaveChirpNode {
    fn name(&self) -> &str {
        "GravitationalWaveChirpNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.mass1_solar = value.clamp(1.0, 100.0),
                1 => self.mass2_solar = value.clamp(1.0, 100.0),
                2 => self.chirp_progress = value.clamp(0.0, 1.0),
                _ => {}
            }
        }
    }

    fn process(
        &mut self,
        _input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if output.is_empty() {
            return;
        }
        let sample_rate = ctx.sample_rate as f32;
        let num_samples = output[0].len();

        for i in 0..num_samples {
            self.chirp_progress += 0.5 / sample_rate;
            if self.chirp_progress >= 1.0 {
                self.chirp_progress = 0.0; // Loop chirp inspiral
            }

            let freq = self.chirp_freq();
            self.phase += 2.0 * PI * freq / sample_rate;
            if self.phase > 2.0 * PI {
                self.phase -= 2.0 * PI;
            }

            let strain_amplitude = self.chirp_progress.sqrt();
            let out_sample = (self.phase.sin() * strain_amplitude).clamp(-1.0, 1.0);

            for out_ch in output.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = out_sample;
                }
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Step 1213: Casimir Effect Quantum Vacuum Fluctuation Noise Node
// -----------------------------------------------------------------------------

/// Casimir effect quantum vacuum fluctuation noise node.
#[derive(Debug, Clone)]
pub struct CasimirVacuumNoiseNode {
    pub plate_distance_nm: f32,
    pub plate_area_mm2: f32,
    lfsr: u32,
}

impl CasimirVacuumNoiseNode {
    pub fn new(plate_distance_nm: f32, plate_area_mm2: f32) -> Self {
        Self {
            plate_distance_nm: plate_distance_nm.clamp(1.0, 1000.0),
            plate_area_mm2: plate_area_mm2.clamp(0.1, 100.0),
            lfsr: 0xCA5101F,
        }
    }

    fn next_rand(&mut self) -> f32 {
        self.lfsr ^= self.lfsr << 13;
        self.lfsr ^= self.lfsr >> 17;
        self.lfsr ^= self.lfsr << 5;
        ((self.lfsr as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }

    /// Calculate Casimir attractive force scaling factor F = -hbar * c * pi^2 * A / (240 * d^4).
    pub fn force_scale(&self) -> f32 {
        let d4 = (self.plate_distance_nm / 100.0).powi(4);
        (self.plate_area_mm2 / d4.max(0.001)).clamp(0.01, 10.0)
    }
}

impl AudioNode for CasimirVacuumNoiseNode {
    fn name(&self) -> &str {
        "CasimirVacuumNoiseNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id: 0, value } = *event {
            if value.is_finite() {
                self.plate_distance_nm = value.clamp(1.0, 1000.0);
            }
        }
    }

    fn process(
        &mut self,
        _input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if output.is_empty() {
            return;
        }
        let num_samples = output[0].len();
        let scale = self.force_scale() * 0.05;

        for i in 0..num_samples {
            let vacuum_fluctuation = self.next_rand() * scale;

            for out_ch in output.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = vacuum_fluctuation.clamp(-1.0, 1.0);
                }
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Step 1214: Acoustic Cloaking Spatializer Node
// -----------------------------------------------------------------------------

/// Acoustic cloaking spatializer rendering soundfield invisibility zones around virtual objects.
#[derive(Debug, Clone)]
pub struct AcousticCloakingSpatializerNode {
    pub inner_radius_m: f32,
    pub outer_radius_m: f32,
    pub cloaking_factor: f32,
}

impl AcousticCloakingSpatializerNode {
    pub fn new(inner_radius_m: f32, outer_radius_m: f32) -> Self {
        Self {
            inner_radius_m: inner_radius_m.clamp(0.1, 10.0),
            outer_radius_m: outer_radius_m.clamp(0.2, 20.0),
            cloaking_factor: 0.95,
        }
    }
}

impl AudioNode for AcousticCloakingSpatializerNode {
    fn name(&self) -> &str {
        "AcousticCloakingSpatializerNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.cloaking_factor = value.clamp(0.0, 1.0),
                1 => self.inner_radius_m = value.clamp(0.05, 10.0),
                2 => self.outer_radius_m = value.clamp(0.1, 20.0),
                _ => {}
            }
        }
    }

    fn process(
        &mut self,
        input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        _ctx: &ProcessContext,
    ) {
        if output.is_empty() {
            return;
        }
        let num_samples = output[0].len();
        // Route audio around cloak boundary with zero scattering (attenuate internal obstacle reflections)
        let pass_through = 1.0 - (self.cloaking_factor * 0.8);

        for i in 0..num_samples {
            let in_sample = if !input.is_empty() && i < input[0].len() {
                input[0][i]
            } else {
                0.0
            };
            let cloaked_sample = in_sample * pass_through;

            for out_ch in output.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = cloaked_sample;
                }
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Step 1215: Thermonuclear Plasma Fusion Resonance Synthesizer
// -----------------------------------------------------------------------------

/// Thermonuclear plasma fusion resonance synthesizer modeling tokamak D-T fusion ion cyclotron resonance.
#[derive(Debug, Clone)]
pub struct FusionResonanceSynthNode {
    pub ion_temperature_kev: f32,
    pub icrf_freq_mhz: f32,
    phase: f32,
    lfsr: u32,
}

impl FusionResonanceSynthNode {
    pub fn new(ion_temperature_kev: f32, icrf_freq_mhz: f32) -> Self {
        Self {
            ion_temperature_kev: ion_temperature_kev.clamp(1.0, 50.0),
            icrf_freq_mhz: icrf_freq_mhz.clamp(10.0, 100.0),
            phase: 0.0,
            lfsr: 0xF751000,
        }
    }

    fn next_rand(&mut self) -> f32 {
        self.lfsr ^= self.lfsr << 13;
        self.lfsr ^= self.lfsr >> 17;
        self.lfsr ^= self.lfsr << 5;
        ((self.lfsr as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }
}

impl AudioNode for FusionResonanceSynthNode {
    fn name(&self) -> &str {
        "FusionResonanceSynthNode"
    }

    fn handle_event(&mut self, event: &NodeEvent, _ctx: &ProcessContext) {
        if let NodeEvent::SetParam { id, value } = *event {
            if !value.is_finite() {
                return;
            }
            match id {
                0 => self.ion_temperature_kev = value.clamp(0.1, 100.0),
                1 => self.icrf_freq_mhz = value.clamp(1.0, 500.0),
                _ => {}
            }
        }
    }

    fn process(
        &mut self,
        _input: &[&[Sample]],
        output: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if output.is_empty() {
            return;
        }
        let sample_rate = ctx.sample_rate as f32;
        let num_samples = output[0].len();
        // Downscale MHz ion cyclotron resonance frequency into audible sub-harmonics
        let audio_harm =
            (self.icrf_freq_mhz * 20.0 + self.ion_temperature_kev * 10.0).clamp(50.0, 3000.0);

        for i in 0..num_samples {
            self.phase += 2.0 * PI * audio_harm / sample_rate;
            if self.phase > 2.0 * PI {
                self.phase -= 2.0 * PI;
            }

            let plasma_noise = self.next_rand() * 0.1 * (self.ion_temperature_kev / 10.0);
            let fusion_tone = self.phase.sin() * 0.5;
            let out_sample = (fusion_tone + plasma_noise).clamp(-1.0, 1.0);

            for out_ch in output.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = out_sample;
                }
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Step 1216: Unit Tests
// -----------------------------------------------------------------------------
