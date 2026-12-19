use crate::sampler::SampleBuffer;
use crate::traits::SignalProcessor;
use std::f32::consts::TAU;
use std::sync::Arc;
use summoner_core::audio::Sample;
use summoner_core::node::ProcessContext;

const MAX_GRAINS: usize = 64;

#[derive(Debug, Clone, Copy, Default)]
pub struct Grain {
    pub start_pos: f32,
    pub play_head: f32,
    pub duration_samples: f32,
    pub pitch_ratio: f32,
    pub active: bool,
}

#[derive(Debug, Clone)]
pub struct GranularSynthNode {
    pub buffer: Arc<SampleBuffer>,
    pub sample_rate: u32,
    pub grain_size_ms: f32,
    pub density: f32,
    pub spray: f32,
    pub pitch_jitter: f32,
    pub pitch_track_mode: bool,
    pub base_pitch_ratio: f32,
    pub grains: [Grain; MAX_GRAINS],
    pub trigger_timer: f32,
    seed: u64,
    midi_gated: bool,
    gate_env: f32,
    releasing: bool,
}

impl GranularSynthNode {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            buffer: Arc::new(SampleBuffer::new(Vec::new(), sample_rate, 1)),
            sample_rate,
            grain_size_ms: 50.0,
            density: 10.0,
            spray: 0.0,
            pitch_jitter: 0.0,
            pitch_track_mode: false,
            base_pitch_ratio: 1.0,
            grains: [Grain::default(); MAX_GRAINS],
            trigger_timer: f32::MAX,
            seed: 0xDEADBEEF12345678,
            midi_gated: false,
            gate_env: 1.0,
            releasing: false,
        }
    }

    /// Creates a `GranularSynthNode` pre-loaded with a built-in 440 Hz harmonic granular texture
    /// and smooth MIDI gate envelope so it plays immediately on `NoteOn` with zero external assets.
    pub fn new_with_fallback(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000);
        let len = sr as usize * 2;
        let root_hz = 440.0_f32;
        let mut data = Vec::with_capacity(len);
        for i in 0..len {
            let t = i as f32 / sr as f32;
            let phase = t * root_hz;
            // Harmonic pad shimmer with gentle slow timbre drift across the buffer
            let shimmer = 0.5 + 0.5 * (TAU * 0.5 * t).sin();
            let s = 0.55 * (TAU * phase).sin()
                + 0.25 * (TAU * phase * 2.0).sin()
                + (0.12 + 0.12 * shimmer) * (TAU * phase * 3.0).sin()
                + 0.08 * shimmer * (TAU * phase * 4.0).sin();
            data.push((s * 0.5).clamp(-1.0, 1.0));
        }

        let mut node = Self::new(sr);
        node.buffer = Arc::new(SampleBuffer::new(data, sr, 1));
        node.grain_size_ms = 75.0;
        node.density = 36.0;
        node.spray = 0.35;
        node.pitch_track_mode = true;
        node.midi_gated = true;
        node.gate_env = 0.0;
        node.trigger_timer = f32::MAX;
        node
    }

    pub fn load_buffer(&mut self, sample_buffer: Arc<SampleBuffer>) {
        self.buffer = sample_buffer;
    }

    pub fn set_note_pitch(&mut self, note_hz: f32, root_hz: f32) {
        if root_hz > 0.0 {
            self.base_pitch_ratio = note_hz / root_hz;
        }
    }

    pub fn set_midi_note(&mut self, note: u8) {
        let note_hz = 440.0 * 2.0f32.powf((note as f32 - 69.0) / 12.0);
        self.base_pitch_ratio = note_hz / 440.0;
    }

    fn next_prng(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let val = (self.seed >> 33) as f32 / 2147483648.0;
        val - 1.0 // -1.0 to 1.0
    }

    fn spawn_grain(&mut self) {
        if self.buffer.data.is_empty() {
            return;
        }

        let spray_offset = self.next_prng() * self.spray * self.sample_rate as f32;
        let pitch_jitter_semitones = self.next_prng() * self.pitch_jitter;

        // Find inactive slot
        if let Some(grain) = self.grains.iter_mut().find(|g| !g.active) {
            let base_start = 0.0;
            let buf_len = self.buffer.data.len() as f32;
            let start_pos = (base_start + spray_offset).clamp(0.0, (buf_len - 1.0).max(0.0));

            let grain_duration_sec = (self.grain_size_ms / 1000.0).max(0.005);
            let duration_samples = grain_duration_sec * self.sample_rate as f32;
            let base_ratio = if self.pitch_track_mode {
                self.base_pitch_ratio
            } else {
                1.0
            };
            let pitch_ratio = base_ratio * 2.0f32.powf(pitch_jitter_semitones / 12.0);

            *grain = Grain {
                start_pos,
                play_head: 0.0,
                duration_samples,
                pitch_ratio,
                active: true,
            };
        }
    }
}

impl SignalProcessor for GranularSynthNode {
    fn name(&self) -> &str {
        "GranularSynthNode"
    }

    fn handle_event(&mut self, event: &summoner_core::node::NodeEvent, ctx: &ProcessContext) {
        use summoner_core::node::NodeEvent;
        if let NodeEvent::SetParam { value, .. } = *event {
            if !value.is_finite() {
                return;
            }
        }
        match *event {
            NodeEvent::NoteOn { note, .. } => {
                self.pitch_track_mode = true;
                self.set_note_pitch(ctx.note_to_hz(note as i32), ctx.tuning_root_hz);
                self.releasing = false;
                if self.midi_gated {
                    self.trigger_timer = f32::MAX;
                }
                self.spawn_grain();
            }
            NodeEvent::NoteOff { .. } => {
                if self.midi_gated {
                    self.releasing = true;
                }
            }
            NodeEvent::SetParam { id: 0, value } => {
                self.grain_size_ms = value.clamp(5.0, 1000.0);
            }
            NodeEvent::SetParam { id: 1, value } => {
                self.density = value.clamp(0.0, 200.0);
            }
            NodeEvent::SetParam { id: 2, value } => {
                self.spray = value.clamp(0.0, 1.0);
            }
            NodeEvent::SetParam { .. } => {}
        }
    }

    fn process_block(
        &mut self,
        _inputs: &[&[Sample]],
        outputs: &mut [&mut [Sample]],
        ctx: &ProcessContext,
    ) {
        if outputs.is_empty() || self.buffer.data.is_empty() {
            return;
        }

        let sample_rate = if ctx.sample_rate > 0 {
            ctx.sample_rate
        } else {
            self.sample_rate
        };
        if sample_rate == 0 {
            return;
        }

        let num_samples = outputs[0].len();
        let trigger_interval = if self.density > 0.0 {
            sample_rate as f32 / self.density
        } else {
            f32::MAX
        };

        let atk_inc = 1.0 / (0.012 * sample_rate as f32);
        let rel_inc = 1.0 / (0.035 * sample_rate as f32);

        for i in 0..num_samples {
            if self.midi_gated {
                if self.releasing {
                    self.gate_env = (self.gate_env - rel_inc).max(0.0);
                } else {
                    self.gate_env = (self.gate_env + atk_inc).min(1.0);
                }
                if self.gate_env <= 0.0 {
                    for out_ch in outputs.iter_mut() {
                        if i < out_ch.len() {
                            out_ch[i] = 0.0;
                        }
                    }
                    continue;
                }
            }

            // Trigger check
            if !self.midi_gated || !self.releasing {
                self.trigger_timer += 1.0;
                if self.trigger_timer >= trigger_interval {
                    self.trigger_timer = 0.0;
                    self.spawn_grain();
                }
            }

            let mut mixed_sample = 0.0f32;
            let buf_len = self.buffer.data.len();

            for grain in self.grains.iter_mut().filter(|g| g.active) {
                let current_buf_idx = grain.start_pos + grain.play_head * grain.pitch_ratio;

                if grain.play_head < grain.duration_samples
                    && (self.midi_gated || current_buf_idx < (buf_len as f32 - 1.0))
                {
                    let wrapped_idx = if self.midi_gated && buf_len > 1 {
                        current_buf_idx % ((buf_len - 1) as f32)
                    } else {
                        current_buf_idx
                    };
                    let idx_floor = (wrapped_idx.floor() as usize).min(buf_len - 1);
                    let frac = wrapped_idx - idx_floor as f32;
                    let s0 = self.buffer.data[idx_floor];
                    let s1 = self.buffer.data[(idx_floor + 1) % buf_len];
                    let raw_sample = s0 + frac * (s1 - s0);

                    // Hann window
                    let env_phase = grain.play_head / grain.duration_samples;
                    let env = 0.5 * (1.0 - (TAU * env_phase).cos());

                    mixed_sample += raw_sample * env;
                    grain.play_head += 1.0;
                } else {
                    grain.active = false;
                }
            }

            let final_sample = if self.midi_gated {
                (mixed_sample * 0.45 * self.gate_env).clamp(-1.0, 1.0)
            } else {
                mixed_sample
            };

            for out_ch in outputs.iter_mut() {
                if i < out_ch.len() {
                    out_ch[i] = final_sample;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use summoner_core::allocator::AllocGuard;
    use summoner_core::transport::Transport;

    #[test]
    fn test_granular_synth_node_output() {
        let mut granular = GranularSynthNode::new(44100);
        let sin_wave: Vec<f32> = (0..44100)
            .map(|i| (i as f32 * 440.0 * TAU / 44100.0).sin())
            .collect();
        granular.load_buffer(Arc::new(SampleBuffer::new(sin_wave, 44100, 1)));
        granular.density = 20.0;

        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut output_buf = vec![0.0f32; 1024];
        let dummy_in: [&[Sample]; 0] = [];

        granular.process_block(&dummy_in, &mut [&mut output_buf[..]], &ctx);

        let rms: f32 =
            (output_buf.iter().map(|s| s * s).sum::<f32>() / output_buf.len() as f32).sqrt();
        assert!(
            rms > 0.0,
            "GranularSynthNode RMS should be greater than zero when active"
        );
    }

    #[test]
    fn test_granular_synth_no_alloc_in_process() {
        let mut granular = GranularSynthNode::new(44100);
        let sin_wave: Vec<f32> = (0..44100)
            .map(|i| (i as f32 * 440.0 * TAU / 44100.0).sin())
            .collect();
        granular.load_buffer(Arc::new(SampleBuffer::new(sin_wave, 44100, 1)));
        granular.density = 20.0;

        let transport = Transport::new(44100, 120.0);
        let ctx = ProcessContext::from_transport(&transport);

        let mut output_buf = vec![0.0f32; 512];
        let dummy_in: [&[Sample]; 0] = [];

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = AllocGuard::new();
            granular.process_block(&dummy_in, &mut [&mut output_buf[..]], &ctx);
        }));

        assert!(
            result.is_ok(),
            "GranularSynthNode process_block caused allocation!"
        );
    }

    #[test]
    fn test_granular_pitch_track_mode() {
        let mut granular = GranularSynthNode::new(44100);
        granular.pitch_track_mode = true;
        granular.set_midi_note(69); // A4 = 440Hz -> ratio 1.0
        assert!((granular.base_pitch_ratio - 1.0).abs() < 1e-4);

        granular.set_midi_note(81); // A5 = 880Hz -> ratio 2.0
        assert!((granular.base_pitch_ratio - 2.0).abs() < 1e-4);
    }
}
