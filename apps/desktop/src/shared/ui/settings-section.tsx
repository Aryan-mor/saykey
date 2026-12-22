import type { ReactNode } from "react";
import { cn } from "@/shared/lib/cn";
import { Card } from "./card";

interface SectionProps {
  title?: string;
  description?: ReactNode;
  children: ReactNode;
  action?: ReactNode;
}

/** A titled card of setting rows. */
export const SettingsSection = ({ title, description, children, action }: SectionProps) => (
  <section className="flex flex-col gap-2.5">
    {title === undefined ? null : (
      <div className="flex items-end justify-between gap-4 px-1">
        <div>
          <h2 className="text-[13px] font-semibold text-foreground">{title}</h2>
          {description === undefined ? null : (
            <p className="mt-0.5 text-xs text-muted-foreground">{description}</p>
          )}
        </div>
        {action}
      </div>
    )}
    <Card className="divide-y overflow-hidden">{children}</Card>
  </section>
);

interface RowProps {
  label: ReactNode;
  description?: ReactNode;
  children?: ReactNode;
  htmlFor?: string;
  className?: string;
  disabled?: boolean;
}

/** One setting: label and help on the left, its control on the right. */
export const SettingRow = ({
  label,
  description,
  children,
  htmlFor,
  className,
  disabled,
}: RowProps) => (
  <div
    className={cn(
      "flex min-h-14 items-center justify-between gap-6 px-4 py-3",
      disabled && "opacity-55",
      className,
    )}
  >
    <div className="flex min-w-0 flex-col gap-0.5">
      <label htmlFor={htmlFor} className="text-sm font-medium">
        {label}
      </label>
      {description === undefined ? null : (
        <p className="text-[12.5px] leading-snug text-muted-foreground">{description}</p>
      )}
    </div>
    {children === undefined ? null : (
      <div className="flex shrink-0 items-center gap-2">{children}</div>
    )}
  </div>
);
