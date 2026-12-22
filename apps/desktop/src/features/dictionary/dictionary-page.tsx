import {
  ArrowRightIcon,
  BookTextIcon,
  PencilIcon,
  PlusIcon,
  SearchIcon,
  Trash2Icon,
} from "lucide-react";
import { useState } from "react";
import { languageName } from "@/features/languages/language-utils";
import type { DictionaryEntry } from "@/shared/ipc/generated/DictionaryEntry";
import { useApp } from "@/shared/state/app-store";
import { Badge } from "@/shared/ui/badge";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { EmptyState } from "@/shared/ui/empty-state";
import { Input } from "@/shared/ui/input";
import { PageHeader } from "@/shared/ui/page-header";
import { EntryDialog } from "./entry-dialog";

type Editing = { entry: DictionaryEntry | null } | null;

/** Words and names Saykey should always write a certain way. */
export const DictionaryPage = () => {
  const { settings, update, boot } = useApp();
  const [query, setQuery] = useState("");
  const [editing, setEditing] = useState<Editing>(null);
  const entries = settings.dictionary;
  const q = query.trim().toLowerCase();
  const shown =
    q === "" ? entries : entries.filter((e) => `${e.from} ${e.to}`.toLowerCase().includes(q));
  const full = entries.length >= boot.limits.dictionaryMaxEntries;

  const remove = (id: string) => {
    update((s) => ({ ...s, dictionary: s.dictionary.filter((e) => e.id !== id) }));
  };

  return (
    <>
      <PageHeader
        title="Dictionary"
        description="Names, jargon and spellings Saykey should always get right."
        action={
          <Button
            disabled={full}
            onClick={() => {
              setEditing({ entry: null });
            }}
          >
            <PlusIcon /> Add word
          </Button>
        }
      />
      {entries.length > 6 ? (
        <div className="relative">
          <SearchIcon className="pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            className="ps-9"
            placeholder="Search your dictionary"
            aria-label="Search dictionary"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
            }}
          />
        </div>
      ) : null}
      <Card className="overflow-hidden">
        {entries.length === 0 ? (
          <EmptyState icon={BookTextIcon} title="Your dictionary is empty">
            Add a word when Saykey keeps writing it wrong, like a product name or a colleague’s
            name.
          </EmptyState>
        ) : (
          <ul className="divide-y">
            {shown.map((e) => (
              <li key={e.id} className="group flex items-center gap-3 px-4 py-2.5">
                <span className="min-w-0 truncate text-sm text-muted-foreground">{e.from}</span>
                <ArrowRightIcon className="size-3.5 shrink-0 text-muted-foreground/60" />
                <span className="min-w-0 flex-1 truncate text-sm font-medium">{e.to}</span>
                {e.lang === null ? null : <Badge>{languageName(boot.catalog, e.lang)}</Badge>}
                {e.caseSensitive ? <Badge>Aa</Badge> : null}
                <div className="flex opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100">
                  <Button
                    size="icon"
                    variant="ghost"
                    aria-label={`Edit ${e.from}`}
                    onClick={() => {
                      setEditing({ entry: e });
                    }}
                  >
                    <PencilIcon />
                  </Button>
                  <Button
                    size="icon"
                    variant="ghost"
                    aria-label={`Delete ${e.from}`}
                    onClick={() => {
                      remove(e.id);
                    }}
                  >
                    <Trash2Icon />
                  </Button>
                </div>
              </li>
            ))}
            {shown.length === 0 ? (
              <li className="px-4 py-5 text-[13px] text-muted-foreground">No matches.</li>
            ) : null}
          </ul>
        )}
      </Card>
      {editing === null ? null : (
        <EntryDialog
          key={editing.entry?.id ?? "new"}
          entry={editing.entry}
          open
          onOpenChange={(open) => {
            if (!open) {
              setEditing(null);
            }
          }}
        />
      )}
    </>
  );
};
