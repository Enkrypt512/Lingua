#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

mod Generate;
mod Providers;
mod Settings;

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::State;

/// Shared application state.
pub struct App_State {
    cancel: AtomicBool,
}

#[tauri::command]
fn Load_Settings(app: tauri::AppHandle) -> Settings::Settings {
    Settings::Load(&app)
}

#[tauri::command]
fn Save_Settings(app: tauri::AppHandle, value: Settings::Settings) -> Result<(), String> {
    Settings::Save(&app, &value)
}

#[tauri::command]
async fn Generate_Test(
    app: tauri::AppHandle,
    state: State<'_, App_State>,
    Req: Generate::Generate_Request,
) -> Result<Vec<Generate::Question>, String> {
    state.cancel.store(false, Ordering::SeqCst);
    Generate::Generate(&app, &state.cancel, Req).await
}

#[tauri::command]
fn Cancel_Generation(state: State<'_, App_State>) {
    state.cancel.store(true, Ordering::SeqCst);
}

fn main() {
    tauri::Builder::default()
        .manage(App_State {
            cancel: AtomicBool::new(false),
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            Load_Settings,
            Save_Settings,
            Generate_Test,
            Cancel_Generation
        ])
        .run(tauri::generate_context!())
        .expect("failed to start the application");
}
