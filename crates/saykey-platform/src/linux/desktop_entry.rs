//! The portals identify an app by a desktop entry named after its id. The package's own entry has
//! another name and an `AppImage` installs none, so Saykey writes a hidden one.

use std::path::PathBuf;

pub const APP_ID: &str = "app.saykey.desktop";

fn applications_dir() -> Option<PathBuf> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))?;
    Some(data.join("applications"))
}

/// `AppImage`s run from a temporary mount; the file the user started is in `APPIMAGE`.
fn executable() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
}

fn entry(exec: &str) -> String {
    let quoted = exec.replace('\\', r"\\").replace('"', "\\\"");
    format!(
        "[Desktop Entry]\nType=Application\nName=Saykey\nIcon=saykey\nExec=\"{quoted}\"\nNoDisplay=true\n"
    )
}

/// Writes the entry if it is missing or out of date.
pub fn ensure() -> std::io::Result<()> {
    let (Some(dir), Some(exe)) = (applications_dir(), executable()) else {
        return Ok(());
    };
    let path = dir.join(format!("{APP_ID}.desktop"));
    let wanted = entry(&exe.to_string_lossy());
    if std::fs::read_to_string(&path).is_ok_and(|current| current == wanted) {
        return Ok(());
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(path, wanted)
}
