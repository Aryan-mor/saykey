//! The macOS implementation against the real system. It presses keys and uses the clipboard, so it
//! only runs when asked: `cargo test -p saykey-platform --test macos -- --ignored --test-threads=1`.
#![cfg(target_os = "macos")]

use std::path::Path;
use std::process::Command;
use std::sync::mpsc::channel;
use std::thread::sleep;
use std::time::{Duration, Instant};

use objc2_core_graphics::{CGEvent, CGEventFlags, CGEventTapLocation};
use saykey_platform::hook::InputHook;
use saykey_platform::types::{HookResponse, KeyEvent, MouseResponse, TypingPermission};
use saykey_platform::{clipboard, inject, permission, system};

const DELAY: Duration = Duration::from_millis(20);
const SETTLE: Duration = Duration::from_millis(700);

fn output(program: &str, args: &[&str]) -> String {
    let out = Command::new(program).args(args).output().expect(program);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn pasteboard_text() -> String {
    let out = Command::new("pbpaste")
        .env("LC_CTYPE", "UTF-8")
        .output()
        .expect("pbpaste");
    String::from_utf8(out.stdout).expect("utf-8")
}

/// An untagged key press, as if it came from the keyboard.
fn press(keycode: u16) {
    press_with(keycode, CGEventFlags::empty());
}

fn press_with(keycode: u16, modifiers: CGEventFlags) {
    for down in [true, false] {
        let event = CGEvent::new_keyboard_event(None, keycode, down).expect("event");
        if !modifiers.is_empty() {
            CGEvent::set_flags(Some(&event), modifiers);
        }
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
        sleep(DELAY);
    }
}

/// Opens `file` in `TextEdit`. Asks no app by script, because macOS would ask the user to allow that.
fn open_in_text_edit(file: &Path) {
    output("open", &["-a", "TextEdit", &file.to_string_lossy()]);
    let until = Instant::now() + Duration::from_secs(60);
    // `focus` is only updated by a running main loop, which a test does not have.
    while !output(
        "lsappinfo",
        &["info", "-only", "name", output("lsappinfo", &["front"]).trim()],
    )
    .contains("TextEdit")
    {
        assert!(Instant::now() < until, "TextEdit never came to the front");
        sleep(SETTLE);
    }
    sleep(SETTLE * 4);
}

#[test]
#[ignore = "uses the clipboard"]
fn the_clipboard_is_put_back() {
    clipboard::set_private_text("what the user copied", 1, DELAY).expect("written");
    let snapshot = clipboard::snapshot(1_000_000, 1, DELAY).expect("read");
    clipboard::set_private_text("سلام, dictated", 1, DELAY).expect("written");
    let ours = clipboard::sequence();
    assert_eq!(pasteboard_text(), "سلام, dictated");
    clipboard::restore(&snapshot.expect("a snapshot"), 1, DELAY).expect("restored");
    assert_eq!(pasteboard_text(), "what the user copied");
    assert_ne!(clipboard::sequence(), ours);
}

#[test]
#[ignore = "reads the system"]
fn system_facts_are_known() {
    assert!(system::total_ram_bytes() > 1 << 30);
    assert!(system::ui_language().is_some());
}

#[test]
#[ignore = "presses keys, and needs the Accessibility permission"]
fn the_hook_sees_keys_and_holds_them_back() {
    assert_eq!(permission::typing(), TypingPermission::Granted);
    let (tx, rx) = channel::<KeyEvent>();
    let on_key = Box::new(move |e| {
        let _ = tx.send(e);
        HookResponse {
            swallow: true,
            mask_win: false,
        }
    });
    let hook = InputHook::install(on_key, Box::new(|_| MouseResponse::default())).expect("hook");
    sleep(SETTLE * 2);
    // Control, Command, F18.
    for keycode in [59, 55, 79] {
        press(keycode);
    }
    sleep(SETTLE);
    let seen: Vec<(u16, bool)> = rx.try_iter().map(|e| (e.vk, e.down)).collect();
    println!("the hook saw {seen:x?}");
    assert!(seen.contains(&(0x81, true)) && seen.contains(&(0x81, false)));
    inject::type_text("x", 50).expect("typed");
    sleep(SETTLE);
    assert_eq!(rx.try_iter().count(), 0, "the hook saw Saykey's own input");
    drop(hook);
}

#[test]
#[ignore = "types into TextEdit, and needs the Accessibility permission"]
fn text_reaches_the_focused_app() {
    const S_KEY: u16 = 1;
    // Its letters tell TextEdit that the file is UTF-8.
    let before = "سلام";
    let file = std::env::temp_dir().join("saykey-test.txt");
    std::fs::write(&file, before).expect("written");
    open_in_text_edit(&file);
    let typed = "Aa1! ß سلام 😀 the quick brown fox.";
    inject::type_text(typed, 50).expect("typed");
    clipboard::set_private_text(" Pasted, سلام.", 1, DELAY).expect("written");
    inject::release_modifiers(Duration::from_millis(100));
    inject::send_paste().expect("pasted");
    sleep(SETTLE * 2);
    press_with(S_KEY, CGEventFlags::MaskCommand);
    sleep(SETTLE * 3);
    let text = std::fs::read_to_string(&file).expect("read");
    output("pkill", &["-x", "TextEdit"]);
    assert_eq!(text, format!("{typed} Pasted, سلام.{before}"));
}
