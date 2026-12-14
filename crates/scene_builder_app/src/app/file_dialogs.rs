use super::state::{DialogResult, SceneBuilderApp};
use rfd::FileDialog;
use scene_builder_core::project::ExportKind;
use std::thread;

impl SceneBuilderApp {
    pub(crate) fn spawn_open_dialog(&self) {
        let tx = self.dialog_tx.clone();
        thread::spawn(move || {
            let path = FileDialog::new()
                .add_filter("SLSB Project", &["json"])
                .pick_file();
            let _ = match path {
                Some(p) => tx.send(DialogResult::Open(p)),
                None => tx.send(DialogResult::Cancelled),
            };
        });
    }

    /// Single entry point for SLAL import: the user picks a folder, and the folder is scanned
    /// for SLAL JSONs. A folder holding just one JSON behaves like a plain file import; a
    /// folder with several is handled via the sidebar candidate dropdown.
    pub(crate) fn spawn_slal_import_dialog(&self) {
        let tx = self.dialog_tx.clone();
        thread::spawn(move || {
            let path = FileDialog::new().set_title("Import SLAL").pick_folder();
            let _ = match path {
                Some(p) => tx.send(DialogResult::OpenSLALPath(p)),
                None => tx.send(DialogResult::Cancelled),
            };
        });
    }

    pub(crate) fn spawn_offset_dialog(&self) {
        let tx = self.dialog_tx.clone();
        thread::spawn(move || {
            let path = FileDialog::new()
                .add_filter("Offset YAML", &["yaml", "yml"])
                .pick_file();
            let _ = match path {
                Some(p) => tx.send(DialogResult::OpenOffset(p)),
                None => tx.send(DialogResult::Cancelled),
            };
        });
    }

    pub(crate) fn spawn_position_hkx_dialog(&self, tab: usize, event_idx: usize) {
        let tx = self.dialog_tx.clone();
        thread::spawn(move || {
            let path = FileDialog::new()
                .add_filter("Havok Behavior", &["hkx"])
                .pick_file();
            let _ = match path {
                Some(p) => tx.send(DialogResult::PickPositionHkx {
                    tab,
                    event_idx,
                    path: p,
                }),
                None => tx.send(DialogResult::Cancelled),
            };
        });
    }

    pub(crate) fn spawn_save_as_dialog(&self) {
        let tx = self.dialog_tx.clone();
        let suggested = if self.package.pack_name.is_empty() {
            "project.slsb.json".into()
        } else {
            format!("{}.slsb.json", self.package.pack_name)
        };
        thread::spawn(move || {
            let path = FileDialog::new()
                .add_filter("SLSB Project", &["json"])
                .set_file_name(&suggested)
                .save_file();
            let _ = match path {
                Some(p) => tx.send(DialogResult::SaveAs(p)),
                None => tx.send(DialogResult::Cancelled),
            };
        });
    }

    pub(crate) fn spawn_export_dialog(&self, kind: ExportKind) {
        let tx = self.dialog_tx.clone();
        thread::spawn(move || {
            let path = FileDialog::new().pick_folder();
            let _ = match path {
                Some(p) => tx.send(DialogResult::ExportDir { path: p, kind }),
                None => tx.send(DialogResult::Cancelled),
            };
        });
    }

    pub(crate) fn spawn_enrich_fnis(&self) {
        let tx = self.dialog_tx.clone();
        thread::spawn(move || {
            let paths = FileDialog::new()
                .add_filter("FNIS AnimList", &["txt"])
                .pick_files();
            let _ = match paths {
                Some(p) if !p.is_empty() => tx.send(DialogResult::EnrichFNIS(p)),
                _ => tx.send(DialogResult::Cancelled),
            };
        });
    }
}
