use crate::state::{lock, state};
use tauri::AppHandle;

/// Native menus and notifications exist in English and Turkish; the window
/// has its own string tables.
pub fn is_turkish(app: &AppHandle) -> bool {
    lock(&state(app).settings).locale == "tr"
}
