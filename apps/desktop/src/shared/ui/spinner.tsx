import { LoaderCircleIcon } from "lucide-react";
import { cn } from "@/shared/lib/cn";

/** A small busy indicator. */
export const Spinner = ({ className }: { className?: string }) => (
  <LoaderCircleIcon className={cn("size-4 animate-spin", className)} aria-hidden />
);
