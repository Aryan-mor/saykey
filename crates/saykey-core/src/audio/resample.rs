//! Streaming windowed-sinc resampler (any rate to any rate, mono).
//!
//! Each output sample is a Blackman-windowed sinc interpolation of the input around its fractional
//! position, with the cut-off below the lower of the two Nyquist rates, so downsampling does not alias.

use std::f64::consts::PI;

/// Zero crossings of the sinc on each side of the output position.
const LOBES: f64 = 8.0;
/// Cut-off as a fraction of the lower Nyquist rate.
const ROLLOFF: f64 = 0.92;

pub struct Resampler {
    step: f64,
    cutoff: f64,
    half: usize,
    buf: Vec<f32>,
    pos: f64,
    passthrough: bool,
}

impl Resampler {
    pub fn new(from: u32, to: u32) -> Self {
        let step = f64::from(from) / f64::from(to);
        let cutoff = (f64::from(to) / f64::from(from)).min(1.0) * ROLLOFF;
        let half = (LOBES / cutoff).ceil() as usize;
        Self {
            step,
            cutoff,
            half,
            buf: vec![0.0; half],
            pos: half as f64,
            passthrough: from == to,
        }
    }

    fn kernel(&self, x: f64) -> f64 {
        let w = x / self.half as f64;
        if w.abs() >= 1.0 {
            return 0.0;
        }
        let window = 0.42 + 0.5 * (PI * w).cos() + 0.08 * (2.0 * PI * w).cos();
        let arg = PI * self.cutoff * x;
        let sinc = if arg.abs() < 1e-9 { 1.0 } else { arg.sin() / arg };
        self.cutoff * sinc * window
    }

    /// Appends the resampled `input` to `out`.
    pub fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        if self.passthrough {
            out.extend_from_slice(input);
            return;
        }
        self.buf.extend_from_slice(input);
        while self.pos + (self.half as f64) < self.buf.len() as f64 {
            let center = self.pos.floor() as usize;
            let frac = self.pos - center as f64;
            let lo = center + 1 - self.half;
            let mut acc = 0.0f64;
            for (k, &x) in self.buf[lo..=center + self.half].iter().enumerate() {
                let d = (lo + k) as f64 - center as f64 - frac;
                acc += f64::from(x) * self.kernel(d);
            }
            out.push(acc as f32);
            self.pos += self.step;
        }
        let keep_from = (self.pos.floor() as usize).saturating_sub(self.half);
        self.buf.drain(..keep_from);
        self.pos -= keep_from as f64;
    }

    /// Pushes out the last samples still waiting for look-ahead.
    pub fn flush(&mut self, out: &mut Vec<f32>) {
        if !self.passthrough {
            let pad = vec![0.0; self.half * 2];
            self.process(&pad, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(rate: u32, hz: f64, secs: f64) -> Vec<f32> {
        (0..(f64::from(rate) * secs) as usize)
            .map(|i| (2.0 * PI * hz * i as f64 / f64::from(rate)).sin() as f32)
            .collect()
    }

    fn rms(x: &[f32]) -> f64 {
        (x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
    }

    #[test]
    fn length_ratio_holds_across_chunks() {
        let input = sine(48_000, 440.0, 1.0);
        let mut r = Resampler::new(48_000, 16_000);
        let mut out = Vec::new();
        for chunk in input.chunks(441) {
            r.process(chunk, &mut out);
        }
        r.flush(&mut out);
        assert!((out.len() as i64 - 16_000).abs() < 40, "{}", out.len());
    }

    #[test]
    fn passband_kept_and_alias_removed() {
        let mut r = Resampler::new(48_000, 16_000);
        let mut low = Vec::new();
        r.process(&sine(48_000, 1000.0, 0.5), &mut low);
        assert!((rms(&low[200..]) - 0.707).abs() < 0.03);

        let mut r = Resampler::new(48_000, 16_000);
        let mut high = Vec::new();
        r.process(&sine(48_000, 12_000.0, 0.5), &mut high);
        assert!(rms(&high[200..]) < 0.02);
    }

    #[test]
    fn same_rate_passes_through() {
        let mut r = Resampler::new(16_000, 16_000);
        let mut out = Vec::new();
        r.process(&[0.1, 0.2], &mut out);
        assert_eq!(out, [0.1, 0.2]);
    }
}
