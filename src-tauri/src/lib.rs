mod scanner;

#[tauri::command]
fn get_snapshot(state: tauri::State<'_, scanner::ScannerState>) -> scanner::SystemSnapshot {
    scanner::collect_snapshot(&state)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(scanner::ScannerState::default())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_snapshot])
        .run(tauri::generate_context!())
        .expect("error while running ProcNest");
}

