import { useCallback, useEffect, useState } from "react";
import type { HistoryEntry } from "@/shared/ipc/generated/HistoryEntry";
import { call } from "@/shared/ipc/transport";

const PAGE = 50;
const SEARCH_DELAY_MS = 200;

/** A page-by-page, searchable view of the history. */
export const useHistory = (query: string) => {
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [more, setMore] = useState(false);
  const [loading, setLoading] = useState(true);

  const load = useCallback(async (q: string, offset: number) => {
    const rows = await call("historyList", { query: q === "" ? null : q, limit: PAGE, offset });
    setEntries((prev) => (offset === 0 ? rows : [...prev, ...rows]));
    setMore(rows.length === PAGE);
    setLoading(false);
  }, []);

  useEffect(() => {
    const timer = window.setTimeout(() => void load(query.trim(), 0), SEARCH_DELAY_MS);
    return () => {
      window.clearTimeout(timer);
    };
  }, [query, load]);

  const loadMore = () => void load(query.trim(), entries.length);
  const remove = (id: number) => {
    setEntries((prev) => prev.filter((e) => e.id !== id));
    void call("historyDelete", { id });
  };
  const clear = () => {
    setEntries([]);
    void call("historyClear");
  };
  return { entries, more, loading, loadMore, remove, clear };
};

const dayKey = (ms: number) => new Date(ms).toDateString();

const dayLabel = (ms: number, day: string, today: string, yesterday: string): string => {
  if (day === today) {
    return "Today";
  }
  if (day === yesterday) {
    return "Yesterday";
  }
  return new Date(ms).toLocaleDateString(undefined, { dateStyle: "full" });
};

/** Groups entries (newest first) by calendar day. */
export const groupByDay = (
  entries: HistoryEntry[],
): { day: string; label: string; entries: HistoryEntry[] }[] => {
  const today = dayKey(Date.now());
  const yesterday = dayKey(Date.now() - 86_400_000);
  const groups: { day: string; label: string; entries: HistoryEntry[] }[] = [];
  for (const e of entries) {
    const day = dayKey(e.createdAt);
    let group = groups.at(-1);
    if (group?.day !== day) {
      group = { day, label: dayLabel(e.createdAt, day, today, yesterday), entries: [] };
      groups.push(group);
    }
    group.entries.push(e);
  }
  return groups;
};
