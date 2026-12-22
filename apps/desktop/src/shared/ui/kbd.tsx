import { Fragment } from "react";
import { cn } from "@/shared/lib/cn";

/** One keyboard key. */
export const Kbd = ({
  children,
  className,
  size = "md",
}: {
  children: string;
  className?: string;
  size?: "md" | "lg";
}) => (
  <kbd
    className={cn(
      "inline-flex items-center justify-center rounded-md border bg-card font-sans font-medium text-foreground shadow-[0_2px_0_var(--key-edge)]",
      size === "lg" ? "h-11 min-w-11 px-3.5 text-base" : "h-6 min-w-6 px-1.5 text-xs",
      className,
    )}
  >
    {children}
  </kbd>
);

/** A chord such as Ctrl + Win. */
export const KeyCombo = ({
  keys,
  size = "md",
  className,
}: {
  keys: string[];
  size?: "md" | "lg";
  className?: string;
}) => (
  <span className={cn("inline-flex items-center", size === "lg" ? "gap-2" : "gap-1", className)}>
    {keys.map((k, i) => (
      <Fragment key={k}>
        {i > 0 ? <span className="text-xs text-muted-foreground">+</span> : null}
        <Kbd size={size}>{k}</Kbd>
      </Fragment>
    ))}
  </span>
);
