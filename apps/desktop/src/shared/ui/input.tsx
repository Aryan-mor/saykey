import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/cn";

const FIELD =
  "w-full rounded-md border border-input bg-card px-3 text-sm shadow-xs transition-[box-shadow,border-color] outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/30 disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-destructive/20";

/** A single-line text field. */
export const Input = ({ className, ...props }: ComponentProps<"input">) => (
  <input className={cn(FIELD, "h-9", className)} {...props} />
);

/** A multi-line text field. */
export const Textarea = ({ className, ...props }: ComponentProps<"textarea">) => (
  <textarea
    className={cn(FIELD, "min-h-24 resize-none py-2 leading-relaxed", className)}
    {...props}
  />
);
