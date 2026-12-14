//! The skeleton dialog. It runs on its own thread so the UI never blocks.

use egui::Context;

use super::loader::start_skeleton_load;
use super::state::Shared;

pub(super) fn spawn_skeleton_dialog(sh: Shared, ctx: Context) {
    std::thread::spawn(move || {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Choose XPMSSE's skeleton.hkx or skeleton_female.hkx")
            .add_filter("Skeleton", &["hkx"])
            .pick_file()
        else {
            return;
        };
        let mut st = sh.state.lock().unwrap();
        st.chosen_skeleton = Some(path.clone());
        start_skeleton_load(&sh, &ctx, path, &mut st);
        drop(st);
        ctx.request_repaint_of(sh.viewport);
    });
}
