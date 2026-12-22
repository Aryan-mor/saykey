const UNITS = ["B", "KB", "MB", "GB"] as const;

/** `62386224` → `"59.5 MB"`. */
export const formatBytes = (bytes: number): string => {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const digits = value >= 100 || unit === 0 ? 0 : 1;
  return `${value.toFixed(digits)} ${UNITS[unit] ?? "B"}`;
};

/** `4200` → `"4.2 s"`, `95000` → `"1:35"`. */
export const formatDuration = (ms: number): string => {
  const secs = ms / 1000;
  if (secs < 60) {
    return `${secs.toFixed(1)} s`;
  }
  const whole = Math.round(secs);
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
};

const relative = new Intl.RelativeTimeFormat(undefined, { numeric: "auto" });
const STEPS: [Intl.RelativeTimeFormatUnit, number][] = [
  ["second", 60],
  ["minute", 60],
  ["hour", 24],
  ["day", 7],
];

/** A Unix-ms time as "3 minutes ago", or a date when older than a week. */
export const formatWhen = (ms: number, now = Date.now()): string => {
  let delta = (ms - now) / 1000;
  for (const [unit, size] of STEPS) {
    if (Math.abs(delta) < size) {
      return relative.format(Math.round(delta), unit);
    }
    delta /= size;
  }
  return new Date(ms).toLocaleDateString(undefined, { dateStyle: "medium" });
};

/** `0.8` → `"80%"`. */
export const formatPercent = (value: number): string => `${Math.round(value * 100)}%`;
