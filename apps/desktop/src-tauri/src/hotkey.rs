//! The global hotkey: the hook thread decides in microseconds, a dispatcher thread does the work.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crossbeam_channel::{Receiver, Sender, bounded, unbounded};
use sayra_core::catalog::manifest::Catalog;
use sayra_core::dictation::hud::HudEvent;
use sayra_core::hotkey::machine::{Action, HotkeyMachine};
use sayra_core::hotkey::mouse::{Button, Replay};
use sayra_core::hotkey::recorder::{ChordRecorder, Recorded};
use sayra_core::settings::limits::MOUSE_CHORD_WINDOW_MS;
use sayra_core::settings::schema::{HotkeyBinding, HotkeySettings};
use sayra_core::sync::lock;
use sayra_platform::focus;
use sayra_platform::hook::{self, InputHook};
use sayra_platform::types::{
    Chord, DESKTOP_SHORTCUT_VK, HookResponse, KeyEvent, MouseButton, MouseEvent, MouseInput, MouseResponse,
};
use tauri::{Emitter, Manager};

use crate::dictation::engine::Job;
use crate::dictation::{Control, JobFlags, pump};
use crate::events::{HOTKEY_HELD, HOTKEY_RECORDED, HotkeyRecorded};
use crate::settings_sync;
use crate::state::AppState;
use crate::windows::{MAIN, open_main};

enum Dispatch {
    Action(Action),
    Recorded(Recorded),
    /// Keys held while recording a new hotkey.
    Held(HotkeyBinding),
}

/// Actions the hook could not queue because the dispatcher was behind.
static DROPPED: AtomicUsize = AtomicUsize::new(0);

const QUEUE: usize = 64;

/// Installs the hook and starts the dispatcher. Dropping the result removes the hook.
pub fn install(state: &Arc<AppState>, jobs: Sender<Job>) -> Result<InputHook, String> {
    let (tx, rx) = bounded::<Dispatch>(QUEUE);
    let (machine, recorder, key_tx) = (
        Arc::clone(&state.machine),
        Arc::clone(&state.recorder),
        tx.clone(),
    );
    let keys = Box::new(move |e: KeyEvent| on_key(&machine, &recorder, &key_tx, e));
    let (machine, recorder) = (Arc::clone(&state.machine), Arc::clone(&state.recorder));
    let mouse = Box::new(move |e: MouseEvent| on_mouse(&machine, &recorder, &tx, e));
    let hook = InputHook::install(keys, mouse).map_err(|e| e.to_string())?;
    follow_settings(&hook, &state.settings().hotkey);
    let state = Arc::clone(state);
    std::thread::Builder::new()
        .name("sayra-dispatch".into())
        .spawn(move || dispatch_loop(&state, &rx, &jobs))
        .map_err(|e| e.to_string())?;
    Ok(hook)
}

fn wants_mouse(hotkey: &HotkeySettings) -> bool {
    hotkey.mouse_chord && !hotkey.paused
}

/// The keys Sayra itself must not leave to the focused app; modifiers alone do no harm there.
fn reserved_chord(hotkey: &HotkeySettings) -> Option<Chord> {
    let b = hotkey.binding;
    let key = b.key.filter(|_| !hotkey.paused)?;
    Some(Chord {
        ctrl: b.ctrl,
        win: b.win,
        alt: b.alt,
        shift: b.shift,
        key,
    })
}

fn follow_settings(hook: &InputHook, hotkey: &HotkeySettings) {
    hook.watch_mouse(wants_mouse(hotkey));
    hook.reserve(reserved_chord(hotkey));
}

/// Brings the hook in line with changed settings.
pub fn sync(state: &AppState, hotkey: &HotkeySettings) {
    if let Some(hook) = state.app.try_state::<InputHook>() {
        follow_settings(&hook, hotkey);
    }
}

/// Tells the hook that a recording began or ended.
pub fn set_recording(state: &AppState, on: bool) {
    if let Some(hook) = state.app.try_state::<InputHook>() {
        hook.set_recording(on);
    }
}

/// The keys to listen for: the user's choice, unless the desktop watches its own shortcut.
pub fn active_binding(hotkey: &HotkeySettings) -> HotkeyBinding {
    if hook::desktop_shortcut().is_none() {
        return hotkey.binding;
    }
    HotkeyBinding {
        ctrl: false,
        win: false,
        alt: false,
        shift: false,
        key: Some(DESKTOP_SHORTCUT_VK),
    }
}

fn queue_action(tx: &Sender<Dispatch>, action: Option<Action>) {
    if let Some(action) = action
        && tx.try_send(Dispatch::Action(action)).is_err()
    {
        DROPPED.fetch_add(1, Ordering::Relaxed);
    }
}

fn on_key(
    machine: &std::sync::Mutex<HotkeyMachine>,
    recorder: &std::sync::Mutex<Option<ChordRecorder>>,
    tx: &Sender<Dispatch>,
    e: KeyEvent,
) -> HookResponse {
    {
        let mut rec = lock(recorder);
        if let Some(r) = rec.as_mut() {
            let v = r.on_key(e.vk, e.down);
            if let Some(held) = v.held {
                let _ = tx.try_send(Dispatch::Held(held));
            }
            if let Some(done) = v.done {
                *rec = None;
                let _ = tx.try_send(Dispatch::Recorded(done));
            }
            return HookResponse {
                swallow: v.swallow,
                mask_win: v.mask_win,
            };
        }
    }
    let v = lock(machine).on_key(e.vk, e.down, e.time_ms);
    queue_action(tx, v.action);
    HookResponse {
        swallow: v.swallow,
        mask_win: v.mask_win,
    }
}

fn on_mouse(
    machine: &std::sync::Mutex<HotkeyMachine>,
    recorder: &std::sync::Mutex<Option<ChordRecorder>>,
    tx: &Sender<Dispatch>,
    e: MouseEvent,
) -> MouseResponse {
    let MouseEvent::Button { input, time_ms } = e else {
        return MouseResponse {
            inject: replay_inputs(lock(machine).on_mouse_timeout()),
            ..MouseResponse::default()
        };
    };
    if input.down && lock(recorder).is_some() {
        return MouseResponse::default();
    }
    let button = match input.button {
        MouseButton::Left => Button::Left,
        MouseButton::Right => Button::Right,
    };
    let v = lock(machine).on_mouse(button, input.down, time_ms);
    queue_action(tx, v.action);
    MouseResponse {
        swallow: v.swallow,
        inject: replay_inputs(v.replay),
        wait_ms: v.wait.then_some(MOUSE_CHORD_WINDOW_MS),
    }
}

fn replay_inputs(replay: Option<Replay>) -> &'static [MouseInput] {
    const LEFT_UP: MouseInput = MouseInput {
        button: MouseButton::Left,
        down: false,
    };
    const RIGHT_DOWN: MouseInput = MouseInput {
        button: MouseButton::Right,
        down: true,
    };
    const RIGHT_UP: MouseInput = MouseInput {
        button: MouseButton::Right,
        down: false,
    };
    match replay {
        None => &[],
        Some(Replay::LeftUp) => &[LEFT_UP],
        Some(Replay::RightDown) => &[RIGHT_DOWN],
        Some(Replay::RightClick) => &[RIGHT_DOWN, RIGHT_UP],
    }
}

fn dispatch_loop(state: &Arc<AppState>, rx: &Receiver<Dispatch>, jobs: &Sender<Job>) {
    for msg in rx {
        let dropped = DROPPED.swap(0, Ordering::Relaxed);
        if dropped > 0 {
            log::warn!("hotkey: {dropped} actions dropped, the dispatcher was busy");
        }
        match msg {
            Dispatch::Action(Action::Start) => start(state, jobs),
            Dispatch::Action(Action::Finish) => send(state, Control::Finish),
            Dispatch::Action(Action::Cancel) => send(state, Control::Cancel),
            Dispatch::Action(Action::Abort) => send(state, Control::Abort),
            Dispatch::Action(Action::Lock) => send(state, Control::Lock),
            Dispatch::Action(Action::CyclePin) => cycle_language(state),
            Dispatch::Recorded(r) => recorded(state, r),
            Dispatch::Held(b) => {
                let _ = state.app.emit_to(MAIN, HOTKEY_HELD, b);
            }
        }
    }
}

fn send(state: &AppState, control: Control) {
    state.dictation.send(control);
}

fn start(state: &Arc<AppState>, jobs: &Sender<Job>) {
    if !state.models_ready() {
        lock(&state.machine).reset();
        let message = if state.is_installing() {
            "Models are still downloading"
        } else {
            "Finish setup to dictate"
        };
        log::info!("dictation not started: {message}");
        state.hud.flash(HudEvent::Error {
            message: message.into(),
        });
        if !state.is_installing() {
            open_main(&state.app, Some("onboarding"));
        }
        return;
    }
    let target = focus::foreground();
    let exe = target.as_ref().and_then(|f| f.exe.clone());
    let app_exe = target.filter(|f| !f.is_own).and_then(|f| f.exe);
    let settings = state.settings();
    let pinned = settings.languages.pinned_for(exe.as_deref()).map(str::to_string);
    let (control_tx, control_rx) = unbounded();
    let (audio_tx, audio_rx) = unbounded();
    let flags = Arc::new(JobFlags::default());
    let id = state.dictation.begin(control_tx, exe);
    log::info!("dictation started");
    state.hud.show();
    state.hud.emit(HudEvent::Listening {
        rtl: pinned
            .as_deref()
            .is_some_and(|lang| Catalog::embedded().is_rtl(lang)),
        lang: pinned.clone(),
        pinned: pinned.is_some(),
    });
    let device = settings.microphone.device_id;
    pump::spawn(
        Arc::clone(state),
        device,
        control_rx,
        audio_tx,
        Arc::clone(&flags),
    );
    if jobs
        .send(Job {
            id,
            audio: audio_rx,
            flags,
            app_exe,
            pinned,
        })
        .is_err()
    {
        log::error!("the engine thread is gone");
    }
    state.refresh_status();
}

/// The next pin after `current`: auto → each language in order → auto.
fn next_pin(langs: &[String], current: Option<&str>) -> Option<String> {
    match current {
        None => langs.first().cloned(),
        Some(c) => langs.iter().skip_while(|l| l.as_str() != c).nth(1).cloned(),
    }
}

/// Moves the app being dictated into to its next language, and remembers it for that app.
pub fn cycle_language(state: &Arc<AppState>) {
    if !state.dictation.is_active() {
        return;
    }
    let exe = state.dictation.exe();
    let languages = state.settings().languages;
    let next = next_pin(&languages.selected, languages.pinned_for(exe.as_deref()));
    choose_language(state, exe.as_deref(), next);
}

/// Sets the language of `exe` (`None`: the default for every other app). A recording in progress
/// follows if it is affected.
pub fn choose_language(state: &Arc<AppState>, exe: Option<&str>, lang: Option<String>) {
    let current = state.dictation.exe();
    let mut next = state.settings();
    let before = next.languages.pinned_for(current.as_deref()).map(str::to_string);
    next.languages.choose(exe, lang);
    let after = next.languages.pinned_for(current.as_deref()).map(str::to_string);
    if let Err(e) = settings_sync::apply(state, next) {
        log::warn!("{e}");
    }
    if before != after {
        state.dictation.send(Control::Pin(after));
    }
}

fn recorded(state: &AppState, r: Recorded) {
    log::info!("hotkey recorded: {r:?}");
    let payload = match r {
        Recorded::Binding(binding) => HotkeyRecorded::Binding { binding },
        Recorded::Cancelled => HotkeyRecorded::Cancelled,
    };
    let _ = state.app.emit_to(MAIN, HOTKEY_RECORDED, payload);
}

#[cfg(test)]
mod tests {
    use super::next_pin;

    #[test]
    fn pin_cycles_through_languages_then_auto() {
        let langs = vec!["en".to_string(), "fa".to_string()];
        assert_eq!(next_pin(&langs, None).as_deref(), Some("en"));
        assert_eq!(next_pin(&langs, Some("en")).as_deref(), Some("fa"));
        assert_eq!(next_pin(&langs, Some("fa")), None);
        assert_eq!(next_pin(&langs, Some("de")), None);
    }
}
