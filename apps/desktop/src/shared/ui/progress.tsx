import { Progress as ProgressPrimitive } from "radix-ui";
import { cn } from "@/shared/lib/cn";

/** A progress bar; `value` from 0 to 1, or `null` while unknown. */
export const Progress = ({ value, className }: { value: number | null; className?: string }) => (
  <ProgressPrimitive.Root
    value={value === null ? null : Math.round(value * 100)}
    className={cn("relative h-1.5 w-full overflow-hidden rounded-full bg-muted", className)}
  >
    <ProgressPrimitive.Indicator
      className={cn(
        "h-full rounded-full bg-gradient-to-r from-brand-from to-brand-to transition-[width] duration-300",
        value === null && "w-1/3 animate-pulse",
      )}
      style={value === null ? undefined : { width: `${Math.max(2, value * 100)}%` }}
    />
  </ProgressPrimitive.Root>
);
