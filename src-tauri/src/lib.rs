mod diagnostics;
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() { tauri::Builder::default().invoke_handler(tauri::generate_handler![diagnostics::probe]).run(tauri::generate_context!()).expect("error running VideoHub"); }
