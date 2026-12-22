//! Microphones and the microphone test.

use saykey_core::audio::capture::{DeviceInfo, input_devices};
use saykey_core::sync::lock;
use tauri::AppHandle;

use super::AppStateArg;
use crate::audio_test::MicTest;

#[tauri::command(async)]
pub fn list_microphones(state: AppStateArg<'_>) -> Vec<DeviceInfo> {
    let devices = input_devices();
    lock(&state.devices).clone_from(&devices);
    crate::tray::refresh(&state);
    devices
}

#[tauri::command(async)]
pub fn mic_test_start(
    app: AppHandle,
    state: AppStateArg<'_>,
    device_id: Option<String>,
) -> Result<(), String> {
    *lock(&state.mic_test) = None;
    let test = MicTest::start(app, device_id)?;
    *lock(&state.mic_test) = Some(test);
    Ok(())
}

#[tauri::command]
pub fn mic_test_stop(state: AppStateArg<'_>) {
    *lock(&state.mic_test) = None;
}
