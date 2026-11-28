mod diagnostics;
mod dynamic;
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() { tauri::Builder::default().invoke_handler(tauri::generate_handler![diagnostics::probe, dynamic::fetch_catalog]).run(tauri::generate_context!()).expect("error running VideoHub"); }
