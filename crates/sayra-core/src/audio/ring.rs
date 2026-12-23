//! The whole utterance at 16 kHz, kept for language-ID and cross-pack replay.

pub struct UtteranceBuffer {
    samples: Vec<f32>,
    cap: usize,
}

impl UtteranceBuffer {
    pub fn new(max_secs: u32, rate: u32) -> Self {
        Self {
            samples: Vec::with_capacity(rate as usize * 10),
            cap: (max_secs * rate) as usize,
        }
    }

    /// Appends audio; returns false once the cap is reached (the rest is dropped).
    pub fn push(&mut self, pcm: &[f32]) -> bool {
        let room = self.cap - self.samples.len();
        self.samples.extend_from_slice(&pcm[..pcm.len().min(room)]);
        self.samples.len() < self.cap
    }

    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    pub fn secs(&self, rate: u32) -> f32 {
        self.samples.len() as f32 / rate as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_at_max() {
        let mut b = UtteranceBuffer::new(1, 4);
        assert!(b.push(&[0.0; 3]));
        assert!(!b.push(&[0.0; 3]));
        assert_eq!(b.samples().len(), 4);
    }
}
