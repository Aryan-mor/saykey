import { ToggleGroup } from "radix-ui";
import type { ReactNode } from "react";
import { cn } from "@/shared/lib/cn";

/** One segment of a `Segmented` control. */
export interface Segment<T extends string> {
  value: T;
  label: ReactNode;
}

interface SegmentedProps<T extends string> {
  value: T;
  segments: readonly Segment<T>[];
  onChange: (value: T) => void;
  ariaLabel: string;
  className?: string;
}

/** A compact single-choice control for two to four options. */
export const Segmented = <T extends string>({
  value,
  segments,
  onChange,
  ariaLabel,
  className,
}: SegmentedProps<T>) => (
  <ToggleGroup.Root
    type="single"
    value={value}
    aria-label={ariaLabel}
    onValueChange={(next) => {
      const segment = segments.find((s) => s.value === next);
      if (segment) {
        onChange(segment.value);
      }
    }}
    className={cn("inline-flex rounded-lg bg-muted p-0.5", className)}
  >
    {segments.map((s) => (
      <ToggleGroup.Item
        key={s.value}
        value={s.value}
        className="inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-[13px] font-medium text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 data-[state=on]:bg-card data-[state=on]:text-foreground data-[state=on]:shadow-sm [&_svg]:size-4"
      >
        {s.label}
      </ToggleGroup.Item>
    ))}
  </ToggleGroup.Root>
);
