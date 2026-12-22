import { Slider as SliderPrimitive } from "radix-ui";
import { cn } from "@/shared/lib/cn";

interface SliderProps {
  value: number;
  min: number;
  max: number;
  step: number;
  onChange: (value: number) => void;
  /** Called once the user lets go (save here, not on every move). */
  onCommit?: (value: number) => void;
  className?: string;
  ariaLabel: string;
}

/** A single-thumb slider. */
export const Slider = ({
  value,
  min,
  max,
  step,
  onChange,
  onCommit,
  className,
  ariaLabel,
}: SliderProps) => (
  <SliderPrimitive.Root
    value={[value]}
    min={min}
    max={max}
    step={step}
    onValueChange={([v]) => {
      if (v !== undefined) {
        onChange(v);
      }
    }}
    onValueCommit={([v]) => {
      if (v !== undefined) {
        onCommit?.(v);
      }
    }}
    className={cn("relative flex w-48 touch-none items-center select-none", className)}
  >
    <SliderPrimitive.Track className="relative h-1.5 w-full grow overflow-hidden rounded-full bg-input">
      <SliderPrimitive.Range className="absolute h-full bg-primary" />
    </SliderPrimitive.Track>
    <SliderPrimitive.Thumb
      aria-label={ariaLabel}
      className="block size-4 rounded-full border-2 border-primary bg-card shadow-sm transition-[box-shadow] outline-none hover:ring-4 hover:ring-ring/20 focus-visible:ring-4 focus-visible:ring-ring/40"
    />
  </SliderPrimitive.Root>
);
