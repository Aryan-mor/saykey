fn main() {
    let commit = std::process::Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map_or_else(
            || "unknown".into(),
            |o| String::from_utf8_lossy(&o.stdout).trim().to_string(),
        );
    println!("cargo:rustc-env=SAYKEY_COMMIT={commit}");
    println!("cargo:rerun-if-changed=../../../.git/HEAD");
    // The icons are compiled into the exe, and Cargo does not track them by itself.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build();
}
