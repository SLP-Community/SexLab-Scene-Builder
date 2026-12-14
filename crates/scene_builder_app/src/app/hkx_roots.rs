//! Folders searched for animation `.hkx` files, added to `hkx_index` for the current session.
//!
//! Shared by the position fields (existence badge, autocomplete) and the HKX preview, so it
//! lives with the app rather than with either window.

use std::path::PathBuf;

use super::state::SceneBuilderApp;

impl SceneBuilderApp {
    /// Search `dir` (recursively) for animation files and add them to the index for this session.
    pub(crate) fn add_hkx_root(&mut self, dir: PathBuf) {
        self.hkx_index.add_dir(&dir, true, || {});
    }
}
