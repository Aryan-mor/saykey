import type { ReactNode } from "react";

/** A step's heading, body and footer actions. */
export const StepFrame = ({
  title,
  description,
  children,
  footer,
}: {
  title: string;
  description: ReactNode;
  children: ReactNode;
  footer: ReactNode;
}) => (
  <div className="flex flex-col gap-6 animate-in fade-in-0 slide-in-from-bottom-2 duration-300">
    <div className="flex flex-col gap-1.5">
      <h1 className="font-display text-[26px] leading-tight font-semibold tracking-tight">
        {title}
      </h1>
      <p className="text-[14px] leading-relaxed text-muted-foreground">{description}</p>
    </div>
    <div className="flex flex-col gap-4">{children}</div>
    <div className="flex items-center justify-between gap-3 pt-2">{footer}</div>
  </div>
);
