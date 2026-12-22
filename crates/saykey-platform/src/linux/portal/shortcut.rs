//! The hotkey as a desktop shortcut. The desktop asks the user which keys to use, watches them, and
//! says when they go down and up.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use ashpd::desktop::CreateSessionOptions;
use ashpd::desktop::global_shortcuts::{
    BindShortcutsOptions, GlobalShortcuts, ListShortcutsOptions, NewShortcut, Shortcut,
};
use futures_util::StreamExt;
use futures_util::stream::select;

use super::{register, runtime};
use crate::types::{DESKTOP_SHORTCUT_VK, DesktopShortcut, KeyEvent, KeyHandler, PlatformError};

const ID: &str = "dictate";
/// Desktops do not accept modifiers alone, so this is the default hotkey plus Space.
const PREFERRED: &str = "CTRL+LOGO+space";
const RETRY: Duration = Duration::from_secs(30);

static CURRENT: Mutex<DesktopShortcut> = Mutex::new(DesktopShortcut {
    label: None,
    error: None,
});

pub fn current() -> DesktopShortcut {
    CURRENT.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn set(shortcut: DesktopShortcut) {
    *CURRENT.lock().unwrap_or_else(PoisonError::into_inner) = shortcut;
}

fn remember(shortcuts: &[Shortcut]) {
    let bound = shortcuts.iter().find(|s| s.id() == ID);
    set(DesktopShortcut {
        label: bound
            .map(|s| s.trigger_description().to_string())
            .filter(|l| !l.is_empty()),
        error: None,
    });
}

/// Calls `on_key` for the shortcut until the app ends, trying again when the desktop goes away.
pub fn watch(mut on_key: KeyHandler) -> Result<(), PlatformError> {
    runtime()?.spawn(async move {
        register().await;
        loop {
            let error = match run(&mut on_key).await {
                Ok(()) => "the desktop ended the shortcut".to_string(),
                Err(e) => e.to_string(),
            };
            log::warn!("no desktop shortcut: {error}");
            set(DesktopShortcut {
                label: None,
                error: Some(error),
            });
            tokio::time::sleep(RETRY).await;
        }
    });
    Ok(())
}

async fn run(on_key: &mut KeyHandler) -> Result<(), ashpd::Error> {
    enum Event {
        Key { down: bool, at: Duration },
        Changed,
        Closed,
    }
    let portal = GlobalShortcuts::new().await?;
    let session = portal.create_session(CreateSessionOptions::default()).await?;
    let down = portal.receive_activated().await?;
    let up = portal.receive_deactivated().await?;
    let changed = portal.receive_shortcuts_changed().await?;
    let closed = session.receive_closed().await?;

    let wanted = NewShortcut::new(ID, "Dictate while held").preferred_trigger(PREFERRED);
    let bound = portal
        .bind_shortcuts(&session, &[wanted], None, BindShortcutsOptions::default())
        .await?
        .response()?;
    remember(bound.shortcuts());
    log::info!("the desktop watches the shortcut");

    let keys = select(
        down.map(|e| Event::Key {
            down: true,
            at: e.timestamp(),
        }),
        up.map(|e| Event::Key {
            down: false,
            at: e.timestamp(),
        }),
    );
    let other = select(changed.map(|_| Event::Changed), closed.map(|_| Event::Closed));
    let mut events = Box::pin(select(keys, other));
    while let Some(event) = events.next().await {
        match event {
            Event::Key { down, at } => {
                on_key(KeyEvent {
                    vk: DESKTOP_SHORTCUT_VK,
                    down,
                    time_ms: at.as_millis() as u32,
                });
            }
            Event::Changed => {
                let listed = portal
                    .list_shortcuts(&session, ListShortcutsOptions::default())
                    .await?;
                remember(listed.response()?.shortcuts());
            }
            Event::Closed => break,
        }
    }
    Ok(())
}
