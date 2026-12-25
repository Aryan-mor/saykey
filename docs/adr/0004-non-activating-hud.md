# 0004: A non-activating HUD window

**Status:** accepted

The HUD must show over the app being dictated into without taking keyboard focus; otherwise the
text would be inserted into the HUD.

**Decision:** the HUD is a Tauri webview window created hidden, transparent and
`focusable(false)`; `sayra-platform` then sets `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW |
WS_EX_TOPMOST` (removing `WS_EX_APPWINDOW`), subclasses it to answer `WM_MOUSEACTIVATE` with
`MA_NOACTIVATE`, and shows it with `SWP_NOACTIVATE`. Verified at runtime: extended style
`0x08000198`, hidden until the first recording; when shown with a live preview over Notepad,
Notepad stayed the foreground window.

**Consequences:** the ✕ button still receives clicks without activation. The HUD hides itself
after each final state (`ttl_ms`), and the Rust side hides the window too.

On Windows the hidden HUD's web view is set to WebView2's low memory level, and back to normal
before it is shown. Its scripts keep running. In a debug build this took WebView2's private
working set from about 71 MB to 17–36 MB; committed memory did not change.
