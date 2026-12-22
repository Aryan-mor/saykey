import { cn } from "@/shared/lib/cn";

const SEGMENTS = 28;

/** A segmented input level bar (level 0–1). */
export const LevelMeter = ({ level, className }: { level: number; className?: string }) => {
  const lit = Math.round(Math.min(1, level * 1.2) * SEGMENTS);
  return (
    <div
      className={cn("flex h-7 items-center gap-[3px]", className)}
      role="meter"
      aria-label="Input level"
      aria-valuemin={0}
      aria-valuemax={1}
      aria-valuenow={Number(level.toFixed(2))}
    >
      {Array.from({ length: SEGMENTS }, (_, i) => (
        <span
          key={i}
          className={cn(
            "h-full flex-1 rounded-[2px] bg-muted transition-colors duration-75",
            i < lit &&
              (i > SEGMENTS * 0.85 ? "bg-warning" : "bg-gradient-to-t from-brand-from to-brand-to"),
          )}
        />
      ))}
    </div>
  );
};
