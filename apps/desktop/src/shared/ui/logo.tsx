import { cn } from "@/shared/lib/cn";
import logoMark from "./logo-mark.svg";

/** The Saykey mark: a candy keycap with a striped "S" between voice bars. */
export const Logo = ({ className }: { className?: string }) => (
  <img src={logoMark} alt="" aria-hidden draggable={false} className={cn("size-8", className)} />
);
