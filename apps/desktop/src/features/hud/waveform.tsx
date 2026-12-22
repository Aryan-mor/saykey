import { cn } from "@/shared/lib/cn";

/** Live input bars (levels 0–1, newest last). */
export const Waveform = ({
  levels,
  className,
}: {
  levels: readonly number[];
  className?: string;
}) => (
  <div className={cn("flex h-7 items-center gap-[3px]", className)} aria-hidden>
    {levels.map((l, i) => (
      <span
        key={i}
        className="w-[3px] rounded-full bg-gradient-to-t from-candy-sky via-candy-grape to-candy-pink transition-[height] duration-75 ease-out"
        style={{ height: `${Math.round(4 + Math.min(1, l * 1.8) * 24)}px` }}
      />
    ))}
  </div>
);
