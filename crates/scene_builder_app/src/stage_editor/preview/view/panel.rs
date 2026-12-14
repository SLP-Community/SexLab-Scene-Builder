//! Playback clock and the bottom control panel (play/pause, timeline).

use egui::{Align, Color32, Context, Layout, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::draw;
use crate::stage_editor::preview::dialogs::spawn_skeleton_dialog;
use crate::stage_editor::preview::loader::sync;
use crate::stage_editor::preview::state::{PreviewState, Shared, SkelPhase};
use crate::widgets::panel_collapse::{Chevron, paint_rail_header};

/// The expanded preview panel: collapse header, canvas and playback controls.
/// Returns true when the user clicked the header to collapse it.
pub(crate) fn show(ui: &mut Ui, sh: &Shared) -> bool {
    // Whole header row is the collapse target, like the main window's side panels.
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    paint_rail_header(ui, rect, "HKX Preview", None, Chevron::Left, resp.hovered());
    ui.add_space(4.0);

    let mut change_skeleton = false;
    {
        let mut st = sh.state.lock().unwrap();
        sync(sh, &mut st, ui.ctx());
        advance(ui.ctx(), &mut st);
        egui::Panel::bottom("hkx_preview_controls")
            .frame(egui::Frame::NONE)
            .show(ui, |ui| change_skeleton = controls(ui, &mut st));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| draw::canvas(ui, &mut st));
    }
    if change_skeleton {
        spawn_skeleton_dialog(sh.clone(), ui.ctx().clone());
    }
    resp.clicked()
}

/// Advance the playback clock. Call once per frame before drawing.
pub fn advance(ctx: &Context, st: &mut PreviewState) {
    if !matches!(st.skel, SkelPhase::Ready(_)) {
        return;
    }
    let duration = st.duration();
    if !st.playing || duration <= 0.0 {
        return;
    }
    st.time += ctx.input(|i| i.stable_dt).min(0.1);
    if st.time >= duration {
        if st.looping {
            st.time %= duration;
        } else {
            st.time = duration;
            st.playing = false;
        }
    }
    ctx.request_repaint();
}

/// Returns true when the user asked to pick another skeleton.
pub fn controls(ui: &mut Ui, st: &mut PreviewState) -> bool {
    let mut change_skeleton = false;
    let duration = st.duration();
    // The active position's playable clips (name, length), to mark where one ends and the
    // next begins and to name the one playing.
    let bones = st.bones();
    let segments: Vec<(String, f32)> = st
        .actors
        .get(st.active)
        .map(|a| {
            a.playable(bones)
                .into_iter()
                .map(|(e, c)| (e.to_string(), c.duration))
                .collect()
        })
        .unwrap_or_default();
    let PreviewState {
        actors,
        active,
        playing,
        looping,
        time,
        ..
    } = st;
    ui.add_space(4.0);

    let has_clip = duration > 0.0;
    if !has_clip {
        *time = 0.0;
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                has_clip,
                egui::Button::new(if *playing { "Pause" } else { "Play" }),
            )
            .clicked()
        {
            if !*playing && *time >= duration {
                *time = 0.0;
            }
            *playing = !*playing;
        }
        ui.checkbox(looping, "Loop");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.monospace(format!("{:.2} / {:.2}s", *time, duration));
        });
    });
    // Timeline gets its own full-width row.
    let mut bounds = Vec::new();
    let mut acc = 0.0;
    for (_, d) in segments.iter().take(segments.len().saturating_sub(1)) {
        acc += d;
        bounds.push(acc);
    }
    timeline(ui, time, duration, &bounds);

    // The clip playing right now (the first part's name while nothing is playable yet).
    let current = {
        let mut start = 0.0;
        let mut found = None;
        for (i, (name, d)) in segments.iter().enumerate() {
            if *time < start + d || i + 1 == segments.len() {
                found = Some(name.clone());
                break;
            }
            start += d;
        }
        found.or_else(|| {
            actors
                .get(*active)
                .and_then(|a| a.parts.first())
                .map(|p| p.event.clone())
        })
    };
    ui.horizontal(|ui| {
        if let Some(name) = current {
            ui.add(egui::Label::new(format!("{name}.hkx")).truncate());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            change_skeleton = ui.small_button("Load Skeleton").clicked();
        });
    });
    ui.add_space(4.0);
    change_skeleton
}

/// Seekable timeline: a visible rail with the elapsed part filled in, a splitter at each
/// point where one clip of the sequence ends and the next starts (`bounds`, in seconds)
/// and a playhead. Pressing or dragging anywhere on it seeks.
fn timeline(ui: &mut Ui, time: &mut f32, duration: f32, bounds: &[f32]) {
    const KNOB_R: f32 = 6.5;
    const RAIL_H: f32 = 6.0;
    let enabled = duration > 0.0;
    let (rect, resp) = ui.allocate_exact_size(
        vec2(ui.available_width(), 2.0 * KNOB_R + 6.0),
        Sense::click_and_drag(),
    );
    let (x0, x1) = (
        rect.left() + KNOB_R,
        (rect.right() - KNOB_R).max(rect.left() + KNOB_R + 1.0),
    );
    let x_at = |t: f32| x0 + (t / duration.max(0.001)).clamp(0.0, 1.0) * (x1 - x0);

    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    if enabled && resp.is_pointer_button_down_on() {
        if let Some(p) = resp.interact_pointer_pos() {
            *time = ((p.x - x0) / (x1 - x0)).clamp(0.0, 1.0) * duration;
        }
    }

    let vis = ui.visuals();
    let dim = |c: Color32| if enabled { c } else { c.gamma_multiply(0.45) };
    let text = vis.text_color();
    let accent = vis.selection.bg_fill;
    let cy = rect.center().y;
    let painter = ui.painter_at(rect);

    let rail = Rect::from_min_max(pos2(x0, cy - RAIL_H / 2.0), pos2(x1, cy + RAIL_H / 2.0));
    painter.rect_filled(rail, RAIL_H / 2.0, dim(text.gamma_multiply(0.22)));
    let head = x_at(*time);
    if enabled {
        let done = Rect::from_min_max(rail.min, pos2(head, rail.max.y));
        painter.rect_filled(done, RAIL_H / 2.0, accent);
    }
    for &t in bounds {
        let x = x_at(t);
        painter.line_segment(
            [
                pos2(x, cy - RAIL_H / 2.0 - 3.0),
                pos2(x, cy + RAIL_H / 2.0 + 3.0),
            ],
            Stroke::new(2.0, dim(text.gamma_multiply(0.8))),
        );
    }
    painter.circle(
        pos2(head, cy),
        KNOB_R,
        dim(accent),
        Stroke::new(1.5, dim(text)),
    );
}
