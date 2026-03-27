//! Native OS dialogs for file operations.

use rfd::FileDialog;
use std::path::PathBuf;

/// Opens a native folder picker dialog.
pub fn pick_folder() -> Option<PathBuf> {
    FileDialog::new().set_title("Open Folder").pick_folder()
}

/// Opens a native file picker dialog.
pub fn pick_file() -> Option<PathBuf> {
    FileDialog::new()
        .set_title("Open File")
        .add_filter("All Files", &["*"])
        .pick_file()
}

/// Opens a save file dialog.
pub fn save_file(default_name: &str) -> Option<PathBuf> {
    FileDialog::new()
        .set_title("Save File")
        .set_file_name(default_name)
        .save_file()
}

/// Opens a folder picker for clone target.
pub fn pick_clone_target() -> Option<PathBuf> {
    FileDialog::new()
        .set_title("Select Clone Destination")
        .pick_folder()
}
