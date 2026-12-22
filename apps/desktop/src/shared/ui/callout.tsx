import { cva, type VariantProps } from "class-variance-authority";
import { AlertTriangleIcon, CircleAlertIcon, InfoIcon, SparklesIcon } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/shared/lib/cn";

const calloutVariants = cva(
  "flex gap-3 rounded-lg border px-3.5 py-3 text-[13px] leading-relaxed",
  {
    variants: {
      tone: {
        info: "border-border bg-muted/60 text-foreground [&>svg]:text-muted-foreground",
        brand:
          "border-primary/20 bg-accent/60 text-accent-foreground [&>svg]:text-accent-foreground",
        warning: "border-warning/30 bg-warning/10 text-foreground [&>svg]:text-warning",
        danger: "border-destructive/30 bg-destructive/8 text-foreground [&>svg]:text-destructive",
      },
    },
    defaultVariants: { tone: "info" },
  },
);

const ICONS = {
  info: InfoIcon,
  brand: SparklesIcon,
  warning: AlertTriangleIcon,
  danger: CircleAlertIcon,
} as const;

type CalloutProps = VariantProps<typeof calloutVariants> & {
  title?: string;
  children?: ReactNode;
  action?: ReactNode;
  className?: string;
};

/** A highlighted note: tips, warnings, errors. */
export const Callout = ({ tone, title, children, action, className }: CalloutProps) => {
  const Icon = ICONS[tone ?? "info"];
  return (
    <div
      className={cn(calloutVariants({ tone }), className)}
      role={tone === "danger" ? "alert" : "note"}
    >
      <Icon className="mt-0.5 size-4 shrink-0" />
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        {title === undefined ? null : <p className="font-medium">{title}</p>}
        {children === undefined ? null : <div className="text-muted-foreground">{children}</div>}
      </div>
      {action === undefined ? null : <div className="flex shrink-0 items-center">{action}</div>}
    </div>
  );
};
