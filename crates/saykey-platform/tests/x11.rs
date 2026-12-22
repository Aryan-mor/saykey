//! The X11 implementation against a real X server, window manager and GTK app. Run it with
//! `xvfb-run -a scripts/test-x11.sh`; on your own desktop it would press keys and use the clipboard.
#![cfg(target_os = "linux")]

use std::io::Write as _;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread::sleep;
use std::time::{Duration, Instant};

use saykey_platform::hook::InputHook;
use saykey_platform::types::{Chord, HookResponse, KeyEvent, MouseResponse};
use saykey_platform::{clipboard, focus, inject};

const RETRIES: u32 = 5;
const DELAY: Duration = Duration::from_millis(20);
const SETTLE: Duration = Duration::from_millis(400);

fn run(program: &str, args: &[&str]) -> String {
    let out = Command::new(program).args(args).output().expect(program);
    String::from_utf8(out.stdout).expect("utf-8")
}

fn copy_elsewhere(text: &str) {
    let mut xclip = Command::new("xclip")
        .args(["-selection", "clipboard"])
        .stdin(Stdio::piped())
        .spawn()
        .expect("xclip");
    let mut stdin = xclip.stdin.take().expect("stdin");
    stdin.write_all(text.as_bytes()).expect("written");
    drop(stdin);
    xclip.wait().expect("xclip copied");
    sleep(SETTLE);
}

fn clipboard_text() -> String {
    run("xclip", &["-selection", "clipboard", "-o"])
}

/// A window with a text field, which prints its text when Enter is pressed.
fn open_field() -> Child {
    let field = Command::new("zenity")
        .args(["--entry", "--title=field", "--text="])
        .stdout(Stdio::piped())
        .spawn()
        .expect("zenity");
    let until = Instant::now() + Duration::from_secs(15);
    while focus::foreground().and_then(|f| f.exe).as_deref() != Some("zenity") {
        assert!(Instant::now() < until, "the field never got the focus");
        sleep(Duration::from_millis(50));
    }
    sleep(SETTLE);
    field
}

fn submit(field: Child) -> String {
    sleep(SETTLE);
    run("xdotool", &["key", "Return"]);
    let out = field.wait_with_output().expect("zenity ended");
    String::from_utf8(out.stdout)
        .expect("utf-8")
        .trim_end()
        .to_string()
}

fn watch_keys() -> (InputHook, Receiver<KeyEvent>) {
    let (tx, rx) = channel();
    let on_key = Box::new(move |e| {
        let _ = tx.send(e);
        HookResponse::default()
    });
    let hook = InputHook::install(on_key, Box::new(|_| MouseResponse::default())).expect("hook");
    sleep(SETTLE);
    (hook, rx)
}

fn seen(rx: &Receiver<KeyEvent>) -> Vec<(u16, bool)> {
    sleep(SETTLE);
    rx.try_iter().map(|e| (e.vk, e.down)).collect()
}

#[test]
#[ignore = "needs an X server of its own"]
fn the_hook_sees_the_hotkey_whatever_is_focused() {
    let field = open_field();
    let (_hook, keys) = watch_keys();
    run("xdotool", &["keydown", "Control_L", "keydown", "Super_L"]);
    run("xdotool", &["keyup", "Super_L", "keyup", "Control_L"]);
    let expected = [(0xA2, true), (0x5B, true), (0x5B, false), (0xA2, false)];
    assert_eq!(seen(&keys), expected);
    submit(field);
}

#[test]
#[ignore = "needs an X server of its own"]
fn a_hotkey_with_a_letter_is_held_back_and_its_release_is_seen() {
    let field = open_field();
    let (hook, keys) = watch_keys();
    hook.reserve(Some(Chord {
        ctrl: true,
        win: false,
        alt: false,
        shift: true,
        key: u16::from(b'D'),
    }));
    sleep(SETTLE);
    run(
        "xdotool",
        &["keydown", "Control_L", "keydown", "Shift_L", "keydown", "d"],
    );
    // Long enough for the key to repeat.
    sleep(SETTLE * 3);
    let held = seen(&keys);
    assert!(held.contains(&(0x44, true)), "{held:x?}");
    assert!(
        held.iter().all(|&(_, down)| down),
        "released too early: {held:x?}"
    );
    run(
        "xdotool",
        &["keyup", "d", "keyup", "Shift_L", "keyup", "Control_L"],
    );
    assert_eq!(seen(&keys), [(0x44, false), (0xA0, false), (0xA2, false)]);
    hook.reserve(None);
    run("xdotool", &["type", "ok"]);
    assert_eq!(submit(field), "ok");
}

#[test]
#[ignore = "needs an X server of its own"]
fn escape_belongs_to_saykey_only_while_recording() {
    let mut field = open_field();
    let (hook, keys) = watch_keys();
    hook.set_recording(true);
    sleep(SETTLE);
    run("xdotool", &["key", "Escape"]);
    assert_eq!(seen(&keys), [(0x1B, true), (0x1B, false)]);
    assert!(
        field.try_wait().expect("status").is_none(),
        "Escape reached the app"
    );
    hook.set_recording(false);
    sleep(SETTLE);
    run("xdotool", &["key", "Escape"]);
    sleep(SETTLE);
    assert!(
        field.try_wait().expect("status").is_some(),
        "Escape is still held back"
    );
}

#[test]
#[ignore = "needs an X server of its own"]
fn the_clipboard_is_put_back() {
    copy_elsewhere("what the user copied");
    let snapshot = clipboard::snapshot(1_000_000, RETRIES, DELAY).expect("read");
    clipboard::set_private_text("سلام, dictated", RETRIES, DELAY).expect("written");
    let ours = clipboard::sequence();
    assert_eq!(clipboard_text(), "سلام, dictated");
    assert_eq!(clipboard::sequence(), ours);
    clipboard::restore(&snapshot.expect("a snapshot"), RETRIES, DELAY).expect("restored");
    assert_eq!(clipboard_text(), "what the user copied");
    copy_elsewhere("something newer");
    assert_ne!(clipboard::sequence(), ours);
}

#[test]
#[ignore = "needs an X server of its own"]
fn pasting_reaches_the_field_and_not_the_hook() {
    let field = open_field();
    let (_hook, keys) = watch_keys();
    clipboard::set_private_text("Hallo, سلام!", RETRIES, DELAY).expect("written");
    inject::release_modifiers(Duration::from_millis(100));
    inject::send_paste().expect("pasted");
    assert_eq!(seen(&keys), []);
    assert_eq!(submit(field), "Hallo, سلام!");
}

#[test]
#[ignore = "needs an X server of its own"]
fn typing_covers_characters_the_layout_lacks() {
    let text = "Aa1! ß é سلام دنیا 你好 😀 the quick brown fox";
    let field = open_field();
    inject::type_text(text, 50).expect("typed");
    assert_eq!(submit(field), text);
}

#[test]
#[ignore = "needs an X server of its own"]
fn modifiers_still_held_are_released() {
    let field = open_field();
    run("xdotool", &["keydown", "Control_L"]);
    inject::release_modifiers(Duration::from_millis(100));
    inject::type_text("abc", 50).expect("typed");
    assert_eq!(submit(field), "abc");
}
