import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/cn";

/** A raised surface. */
export const Card = ({ className, ...props }: ComponentProps<"div">) => (
  <div
    className={cn("rounded-xl border bg-card text-card-foreground shadow-xs", className)}
    {...props}
  />
);
