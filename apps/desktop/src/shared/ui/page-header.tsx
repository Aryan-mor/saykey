import type { ReactNode } from "react";

/** The title block at the top of a settings page. */
export const PageHeader = ({
  title,
  description,
  action,
}: {
  title: string;
  description?: ReactNode;
  action?: ReactNode;
}) => (
  <header className="flex items-start justify-between gap-6">
    <div className="flex flex-col gap-1">
      <h1 className="font-display text-[26px] leading-tight font-semibold tracking-tight">
        {title}
      </h1>
      {description === undefined ? null : (
        <p className="max-w-xl text-[13.5px] text-muted-foreground">{description}</p>
      )}
    </div>
    {action}
  </header>
);
