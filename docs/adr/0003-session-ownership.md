# 0003: Owning streaming sessions with `self_cell`

**Status:** accepted

`tinyasr::Session<'m>` borrows its `Models`. Sessions must outlive a function call and move
between threads, and packs are shared by the residency manager.

**Decision:** `TinyAsrEngine` holds `Arc<Models>`; each session is a `self_cell` that owns a
clone of that `Arc` and the borrowing `Session`. No `unsafe`, no leaked models.

**Consequences:** a dropped pack is freed only after its last session ends, which is what we
want during a language switch.
