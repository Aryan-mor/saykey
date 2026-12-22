import { PlusIcon, SearchIcon, XIcon } from "lucide-react";
import { useMemo, useState } from "react";
import type { Language } from "@/shared/ipc/generated/Language";
import { cn } from "@/shared/lib/cn";
import { useApp } from "@/shared/state/app-store";
import { Input } from "@/shared/ui/input";
import { POPULAR, searchLanguages, supportedLanguages } from "./language-utils";

interface PickerProps {
  value: string[];
  onChange: (next: string[]) => void;
  /** Shown first among the suggestions (e.g. from the keyboard layouts). */
  suggested?: string[];
}

const LanguageName = ({ lang }: { lang: Language }) => (
  <>
    <span>{lang.name}</span>
    {lang.nativeName === lang.name ? null : (
      <span className="text-muted-foreground" lang={lang.code} dir={lang.rtl ? "rtl" : "ltr"}>
        {lang.nativeName}
      </span>
    )}
  </>
);

/** Chooses the user's languages: removable chips, suggestions and search. */
export const LanguagePicker = ({ value, onChange, suggested = [] }: PickerProps) => {
  const { boot } = useApp();
  const max = boot.limits.maxLanguages;
  const all = useMemo(() => supportedLanguages(boot.catalog), [boot.catalog]);
  const byCode = useMemo(() => new Map(all.map((l) => [l.code, l])), [all]);
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const full = value.length >= max;

  const add = (code: string) => {
    if (!value.includes(code) && !full) {
      onChange([...value, code]);
    }
    setQuery("");
    setActive(0);
  };
  const remove = (code: string) => {
    onChange(value.filter((c) => c !== code));
  };

  const results = searchLanguages(all, query)
    .filter((l) => !value.includes(l.code))
    .slice(0, 7);
  const ideas = [...new Set([...suggested, ...POPULAR])]
    .filter((c) => !value.includes(c))
    .map((c) => byCode.get(c))
    .filter((l) => l !== undefined)
    .slice(0, 10);

  const onKey = (e: React.KeyboardEvent) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      setActive((i) => Math.min(results.length - 1, i + 1));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setActive((i) => Math.max(0, i - 1));
    } else if (e.key === "Enter") {
      e.preventDefault();
      const pick = results[active];
      if (pick) {
        add(pick.code);
      }
    }
  };

  return (
    <div className="flex flex-col gap-3">
      <ul className="flex min-h-9 flex-wrap gap-2" aria-label="Your languages">
        {value.length === 0 ? (
          <li className="flex items-center text-[13px] text-muted-foreground">
            No languages yet. Add at least one.
          </li>
        ) : null}
        {value.map((code, i) => {
          const lang = byCode.get(code);
          return (
            <li
              key={code}
              className="inline-flex h-9 items-center gap-2 rounded-full border bg-card ps-3.5 pe-1.5 text-sm shadow-xs animate-in fade-in-0 zoom-in-95"
            >
              {lang ? <LanguageName lang={lang} /> : code}
              {i === 0 && value.length > 1 ? (
                <span className="rounded-full bg-accent px-1.5 py-px text-[10.5px] font-medium text-accent-foreground">
                  first
                </span>
              ) : null}
              <button
                type="button"
                aria-label={`Remove ${lang?.name ?? code}`}
                onClick={() => {
                  remove(code);
                }}
                className="grid size-6 place-items-center rounded-full text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
              >
                <XIcon className="size-3.5" />
              </button>
            </li>
          );
        })}
      </ul>
      <div className="relative">
        <SearchIcon className="pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
        <Input
          className="ps-9"
          placeholder={full ? `Up to ${max} languages` : "Search 70+ languages…"}
          disabled={full}
          value={query}
          role="combobox"
          aria-expanded={results.length > 0}
          aria-controls="language-results"
          aria-label="Search languages"
          onChange={(e) => {
            setQuery(e.target.value);
            setActive(0);
          }}
          onKeyDown={onKey}
        />
        {results.length > 0 ? (
          <ul
            id="language-results"
            role="listbox"
            className="absolute inset-x-0 top-full z-20 mt-1.5 overflow-hidden rounded-lg border bg-popover p-1 shadow-lg animate-in fade-in-0 slide-in-from-top-1"
          >
            {results.map((l, i) => (
              <li key={l.code} role="option" aria-selected={i === active}>
                <button
                  type="button"
                  onMouseEnter={() => {
                    setActive(i);
                  }}
                  onClick={() => {
                    add(l.code);
                  }}
                  className={cn(
                    "flex w-full items-center gap-2 rounded-md px-2.5 py-1.5 text-start text-sm",
                    i === active && "bg-accent text-accent-foreground",
                  )}
                >
                  <LanguageName lang={l} />
                </button>
              </li>
            ))}
          </ul>
        ) : null}
        {query.trim() !== "" && results.length === 0 ? (
          <p className="mt-2 text-[12.5px] text-muted-foreground">
            No speech model covers “{query.trim()}” yet.
          </p>
        ) : null}
      </div>
      {ideas.length > 0 && !full ? (
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="me-1 text-[12px] text-muted-foreground">Add:</span>
          {ideas.map((l) => (
            <button
              key={l.code}
              type="button"
              onClick={() => {
                add(l.code);
              }}
              className={cn(
                "inline-flex h-7 items-center gap-1 rounded-full border border-dashed px-2.5 text-[12.5px] text-foreground/80 transition-colors hover:border-solid hover:border-primary/40 hover:bg-accent hover:text-accent-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none",
                suggested.includes(l.code) && "border-primary/40 text-accent-foreground",
              )}
            >
              <PlusIcon className="size-3" />
              {l.name}
            </button>
          ))}
        </div>
      ) : null}
    </div>
  );
};
