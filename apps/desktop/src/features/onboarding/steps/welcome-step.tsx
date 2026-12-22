import { ArrowRightIcon, LanguagesIcon, LockIcon, MousePointerClickIcon } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/shared/ui/button";
import { Logo } from "@/shared/ui/logo";

const Feature = ({
  icon,
  title,
  children,
}: {
  icon: ReactNode;
  title: string;
  children: ReactNode;
}) => (
  <li className="flex gap-3 rounded-xl border bg-card/70 p-3.5 text-start shadow-xs backdrop-blur">
    <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-accent text-accent-foreground [&_svg]:size-[18px]">
      {icon}
    </span>
    <div>
      <p className="text-sm font-medium">{title}</p>
      <p className="mt-0.5 text-[12.5px] leading-snug text-muted-foreground">{children}</p>
    </div>
  </li>
);

/** The first screen: what Saykey is. */
export const WelcomeStep = ({ onNext }: { onNext: () => void }) => (
  <div className="flex flex-col items-center gap-6 text-center animate-in fade-in-0 zoom-in-[0.98] duration-500">
    <Logo className="size-16 drop-shadow-xl" />
    <div className="flex flex-col gap-2">
      <h1 className="font-display text-[34px] leading-tight font-semibold tracking-tight">
        Talk instead of typing.
      </h1>
      <p className="mx-auto max-w-md text-[15px] leading-relaxed text-muted-foreground">
        Hold a shortcut, speak in any of your languages, and Saykey types it into whatever app you
        are using.
      </p>
    </div>
    <ul className="grid w-full gap-2.5">
      <Feature icon={<LockIcon />} title="Private by design">
        Runs entirely on this computer. Your voice is never uploaded.
      </Feature>
      <Feature icon={<LanguagesIcon />} title="Multilingual">
        Switch languages mid-thought. Saykey follows you.
      </Feature>
      <Feature icon={<MousePointerClickIcon />} title="Works everywhere">
        Email, chat, documents, code editors, any text field.
      </Feature>
    </ul>
    <Button size="lg" onClick={onNext} className="min-w-44">
      Get started <ArrowRightIcon />
    </Button>
  </div>
);
