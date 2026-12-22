# 0001: Own streaming resampler

**Status:** accepted

Microphones deliver 44.1 or 48 kHz; the engine needs 16 kHz. `rubato` 1.x moved to an
`audioadapter` buffer API that adds allocations and conversions on our hot path for no gain at
one fixed ratio and mono audio.

**Decision:** a small streaming Blackman-windowed sinc resampler in
`saykey-core/src/audio/resample.rs` (8 lobes, cutoff 0.92 × Nyquist), unit-tested for the length ratio
across chunks, passband preservation with alias removal, and same-rate pass-through.

**Consequences:** ~150 lines we own; no dependency churn. Revisit if we need multi-channel or
variable-rate conversion.
