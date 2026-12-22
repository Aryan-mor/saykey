import { cn } from "@/shared/lib/cn";
import logoMark from "./logo-mark.svg";

/** The Saykey mark: a coral keycap with a cream "S" between voice bars. */
export const Logo = ({ className }: { className?: string }) => (
  <img src={logoMark} alt="" aria-hidden draggable={false} className={cn("size-8", className)} />
);
