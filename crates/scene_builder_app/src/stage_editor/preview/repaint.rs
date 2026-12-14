//! A helper to wake the stage editor window (which hosts the preview) from background threads.

use egui::{Context, ViewportId};

/// For background work: wake the main window and the stage editor when it finishes.
pub(crate) fn repaint_hook(
    ctx: &Context,
    viewport: ViewportId,
) -> impl FnOnce() + Send + 'static + use<> {
    let ctx = ctx.clone();
    move || {
        ctx.request_repaint_of(viewport);
        ctx.request_repaint();
    }
}
