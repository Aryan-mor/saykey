import { CheckIcon } from "lucide-react";
import { Fragment } from "react";
import { cn } from "@/shared/lib/cn";

/** Progress through the onboarding steps. */
export const Stepper = ({ steps, current }: { steps: readonly string[]; current: number }) => (
  <ol className="flex items-center gap-2" aria-label="Setup progress">
    {steps.map((label, i) => {
      const done = i < current;
      const active = i === current;
      return (
        <Fragment key={label}>
          {i > 0 ? (
            <li
              aria-hidden
              className={cn(
                "h-px w-6 bg-border transition-colors",
                done || active ? "bg-primary/50" : null,
              )}
            />
          ) : null}
          <li className="flex items-center gap-1.5" aria-current={active ? "step" : undefined}>
            <span
              className={cn(
                "grid size-5 place-items-center rounded-full border text-[10.5px] font-semibold transition-colors",
                done && "border-primary bg-primary text-primary-foreground",
                active && "border-primary text-accent-foreground",
                !done && !active && "text-muted-foreground",
              )}
            >
              {done ? <CheckIcon className="size-3" strokeWidth={3} /> : i + 1}
            </span>
            <span
              className={cn(
                "text-[12.5px]",
                active ? "font-medium text-foreground" : "text-muted-foreground",
              )}
            >
              {label}
            </span>
          </li>
        </Fragment>
      );
    })}
  </ol>
);
