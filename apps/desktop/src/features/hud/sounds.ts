let context: AudioContext | null = null;

const tone = (ctx: AudioContext, freq: number, start: number, length: number, gain: number) => {
  const osc = ctx.createOscillator();
  const amp = ctx.createGain();
  osc.type = "sine";
  osc.frequency.value = freq;
  amp.gain.setValueAtTime(0, ctx.currentTime + start);
  amp.gain.linearRampToValueAtTime(gain, ctx.currentTime + start + 0.012);
  amp.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + start + length);
  osc.connect(amp).connect(ctx.destination);
  osc.start(ctx.currentTime + start);
  osc.stop(ctx.currentTime + start + length + 0.02);
};

const audio = (): AudioContext => {
  context ??= new AudioContext();
  if (context.state === "suspended") {
    void context.resume();
  }
  return context;
};

/** The soft cues for start, success and failure. */
export const playCue = (cue: "start" | "done" | "error"): void => {
  const ctx = audio();
  switch (cue) {
    case "start":
      tone(ctx, 660, 0, 0.09, 0.05);
      tone(ctx, 880, 0.07, 0.12, 0.05);
      break;
    case "done":
      tone(ctx, 988, 0, 0.16, 0.04);
      break;
    case "error":
      tone(ctx, 330, 0, 0.22, 0.05);
      break;
  }
};
