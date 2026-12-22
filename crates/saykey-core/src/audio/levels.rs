//! Loudness bars for the HUD waveform: one value in 0..=1 per window of audio.

/// dBFS mapped to 0; louder rises linearly to 1 at 0 dBFS.
const FLOOR_DB: f32 = -60.0;

pub struct LevelMeter {
    window: usize,
    acc: f32,
    n: usize,
}

impl LevelMeter {
    pub fn new(rate: u32, window_ms: u32) -> Self {
        Self {
            window: (rate * window_ms / 1000).max(1) as usize,
            acc: 0.0,
            n: 0,
        }
    }

    /// Feeds samples; appends one level per completed window.
    pub fn push(&mut self, samples: &[f32], out: &mut Vec<f32>) {
        for s in samples {
            self.acc += s * s;
            self.n += 1;
            if self.n == self.window {
                out.push(level((self.acc / self.n as f32).sqrt()));
                self.acc = 0.0;
                self.n = 0;
            }
        }
    }
}

fn level(rms: f32) -> f32 {
    let db = 20.0 * rms.max(1e-9).log10();
    ((db - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_and_full_scale() {
        let mut m = LevelMeter::new(16_000, 20);
        let mut out = Vec::new();
        m.push(&vec![0.0; 320], &mut out);
        m.push(&vec![1.0; 320], &mut out);
        m.push(&[0.5; 10], &mut out);
        assert_eq!(out.len(), 2);
        assert!(out[0] < 0.01 && out[1] > 0.99);
    }
}
