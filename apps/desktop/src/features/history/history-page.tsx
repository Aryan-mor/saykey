import { CheckIcon, CopyIcon, HistoryIcon, SearchIcon, Trash2Icon } from "lucide-react";
import { useState } from "react";
import { languageName } from "@/features/languages/language-utils";
import type { HistoryEntry } from "@/shared/ipc/generated/HistoryEntry";
import type { Retention } from "@/shared/ipc/generated/Retention";
import { formatDuration } from "@/shared/lib/format";
import { useApp } from "@/shared/state/app-store";
import { Badge } from "@/shared/ui/badge";
import { Button } from "@/shared/ui/button";
import { Card } from "@/shared/ui/card";
import { Dialog } from "@/shared/ui/dialog";
import { EmptyState } from "@/shared/ui/empty-state";
import { Input } from "@/shared/ui/input";
import { PageHeader } from "@/shared/ui/page-header";
import { Select, type SelectOption } from "@/shared/ui/select";
import { Spinner } from "@/shared/ui/spinner";
import { groupByDay, useHistory } from "./use-history";

const RETENTION: SelectOption<Retention>[] = [
  { value: "off", label: "Don’t keep history" },
  { value: "days7", label: "Keep for 7 days" },
  { value: "days30", label: "Keep for 30 days" },
  { value: "forever", label: "Keep forever" },
];

const Entry = ({ entry, onDelete }: { entry: HistoryEntry; onDelete: () => void }) => {
  const { boot } = useApp();
  const [copied, setCopied] = useState(false);
  const rtl = boot.catalog.languages.find((l) => l.code === entry.lang)?.rtl ?? false;
  const copy = () => {
    void navigator.clipboard.writeText(entry.text).then(() => {
      setCopied(true);
      window.setTimeout(() => {
        setCopied(false);
      }, 1200);
    });
  };
  return (
    <li className="group flex gap-4 px-4 py-3">
      <time className="w-16 shrink-0 pt-0.5 whitespace-nowrap text-[12px] text-muted-foreground tabular-nums">
        {new Date(entry.createdAt).toLocaleTimeString(undefined, {
          hour: "2-digit",
          minute: "2-digit",
        })}
      </time>
      <div className="flex min-w-0 flex-1 flex-col gap-1.5">
        <p
          className="selectable text-sm leading-relaxed"
          dir={rtl ? "rtl" : "ltr"}
          lang={entry.lang}
        >
          {entry.text}
        </p>
        <div className="flex items-center gap-1.5">
          <Badge>{languageName(boot.catalog, entry.lang)}</Badge>
          {entry.app === null ? null : <Badge>{entry.app.replace(/\.exe$/i, "")}</Badge>}
          <span className="text-[11.5px] text-muted-foreground">
            {formatDuration(entry.durationMs)}
          </span>
        </div>
      </div>
      <div className="flex shrink-0 items-start opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100">
        <Button size="icon" variant="ghost" aria-label="Copy" onClick={copy}>
          {copied ? <CheckIcon className="text-success" /> : <CopyIcon />}
        </Button>
        <Button size="icon" variant="ghost" aria-label="Delete" onClick={onDelete}>
          <Trash2Icon />
        </Button>
      </div>
    </li>
  );
};

const emptyText = (off: boolean, query: string): { title: string; hint: string | null } => {
  if (query !== "") {
    return { title: "No matches", hint: null };
  }
  if (off) {
    return { title: "History is off", hint: "Choose how long to keep it above." };
  }
  return { title: "Nothing here yet", hint: "Your dictations will appear here." };
};

interface EntriesProps {
  loading: boolean;
  groups: ReturnType<typeof groupByDay>;
  empty: { title: string; hint: string | null };
  onDelete: (id: number) => void;
}

const Entries = ({ loading, groups, empty, onDelete }: EntriesProps) => {
  if (loading) {
    return (
      <div className="grid place-items-center py-16">
        <Spinner />
      </div>
    );
  }
  if (groups.length === 0) {
    return (
      <Card>
        <EmptyState icon={HistoryIcon} title={empty.title}>
          {empty.hint}
        </EmptyState>
      </Card>
    );
  }
  return groups.map((g) => (
    <section key={g.day} className="flex flex-col gap-2">
      <h2 className="px-1 text-[12px] font-semibold text-muted-foreground">{g.label}</h2>
      <Card className="overflow-hidden">
        <ul className="divide-y">
          {g.entries.map((e) => (
            <Entry
              key={e.id}
              entry={e}
              onDelete={() => {
                onDelete(e.id);
              }}
            />
          ))}
        </ul>
      </Card>
    </section>
  ));
};

/** Past dictations, searchable, with a retention choice. */
export const HistoryPage = () => {
  const { settings, patch } = useApp();
  const [query, setQuery] = useState("");
  const [confirming, setConfirming] = useState(false);
  const history = useHistory(query);
  const off = settings.history.retention === "off";
  const groups = groupByDay(history.entries);
  return (
    <>
      <PageHeader
        title="History"
        description="Everything you dictated, stored only on this computer."
        action={
          <Select
            ariaLabel="Keep history"
            value={settings.history.retention}
            options={RETENTION}
            onChange={(retention) => {
              patch("history", { retention });
            }}
          />
        }
      />
      <div className="flex items-center gap-2">
        <div className="relative flex-1">
          <SearchIcon className="pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            className="ps-9"
            placeholder="Search history"
            aria-label="Search history"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
            }}
          />
        </div>
        <Button
          variant="outline"
          disabled={history.entries.length === 0}
          onClick={() => {
            setConfirming(true);
          }}
        >
          <Trash2Icon /> Clear all
        </Button>
      </div>
      <Entries
        loading={history.loading}
        groups={groups}
        empty={emptyText(off, query)}
        onDelete={history.remove}
      />
      {history.more ? (
        <Button variant="ghost" className="self-center" onClick={history.loadMore}>
          Show more
        </Button>
      ) : null}
      <Dialog
        open={confirming}
        onOpenChange={setConfirming}
        title="Clear all history?"
        description="Every saved transcript is deleted from this computer. This cannot be undone."
        footer={
          <>
            <Button
              variant="ghost"
              onClick={() => {
                setConfirming(false);
              }}
            >
              Cancel
            </Button>
            <Button
              variant="destructive"
              onClick={() => {
                history.clear();
                setConfirming(false);
              }}
            >
              Clear history
            </Button>
          </>
        }
      />
    </>
  );
};
