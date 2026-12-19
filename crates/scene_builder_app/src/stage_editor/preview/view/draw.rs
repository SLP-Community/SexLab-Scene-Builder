//! Drawing the stick figures of all actors (the active one highlighted) and the
//! messages shown instead when there is nothing to draw yet.

use egui::{Align2, Color32, FontId, Painter, Sense, Stroke, Ui, Vec2};

use super::camera::{Camera, Projection, V3};
use super::fit::Fit;
use crate::stage_editor::preview::hkx::pose::Skeleton;
use crate::stage_editor::preview::hkx::sample;
use crate::stage_editor::preview::state::{Actor, ActorState, PreviewState, SkelPhase};

const OTHER_ACTORS: [(u8, u8, u8); 6] = [
    (120, 200, 140),
    (210, 170, 100),
    (170, 140, 220),
    (220, 130, 160),
    (110, 200, 215),
    (205, 205, 110),
];

#[derive(Clone, Copy)]
enum Style {
    /// The actor whose tab is open: thick, left blue / right orange.
    Active,
    /// Everyone else: thin, one color per actor.
    Other(Color32),
}

fn draw_figure(
    painter: &Painter,
    proj: &Projection,
    fit: &Fit,
    skel: &Skeleton,
    joints: &[V3],
    style: Style,
    neutral: Color32,
) {
    let (width, radius): (f32, f32) = match style {
        Style::Active => (2.5, 3.0),
        Style::Other(_) => (1.5, 2.0),
    };
    for (i, &parent) in skel.parents.iter().enumerate() {
        if i >= joints.len() || fit.hidden.get(i).copied().unwrap_or(false) {
            continue;
        }
        let color = match style {
            Style::Other(c) => c,
            Style::Active => match fit.side.get(i).copied().unwrap_or(0) {
                1 => Color32::from_rgb(90, 170, 255),
                2 => Color32::from_rgb(255, 140, 90),
                _ => neutral,
            },
        };
        let p = parent as isize;
        if p >= 0
            && (p as usize) < joints.len()
            && !fit.hidden.get(p as usize).copied().unwrap_or(false)
            && !fit.unlinked.get(i).copied().unwrap_or(false)
        {
            if let (Some(a), Some(b)) = (
                proj.to_screen(joints[p as usize]),
                proj.to_screen(joints[i]),
            ) {
                painter.line_segment([a, b], Stroke::new(width, color));
            }
        }
        if let Some(pt) = proj.to_screen(joints[i]) {
            painter.circle_filled(pt, radius, color);
        }
    }
}

/// Where an actor is in its own clip. Clips of different length each loop on their own.
fn clip_time(duration: f32, time: f32, looping: bool) -> f32 {
    if duration <= 0.0 {
        0.0
    } else if looping {
        time % duration
    } else {
        time.min(duration)
    }
}

/// Why (part of) an actor cannot be shown, or `None` if every part is ready.
fn problem_text(a: &Actor) -> Option<String> {
    if a.parts.is_empty() {
        return Some(
            "This position has no .hkx yet.\nUse Choose\u{2026} in the stage editor.".into(),
        );
    }
    a.parts.iter().find_map(|p| match &p.state {
        ActorState::Missing => Some(format!(
            "Can't find \"{}.hkx\".\nImport its SLAL Dir, or pick the file with Choose\u{2026}.",
            p.event
        )),
        ActorState::Loading => Some("Loading animation\u{2026}".into()),
        ActorState::Failed(e) => Some(format!("Cannot preview \"{}\":\n{e}", p.event)),
        ActorState::Ready(_) => None,
    })
}

fn status_text(actors: &[Actor], active: usize) -> String {
    match actors.get(active) {
        None => "No stage is being edited.".into(),
        Some(a) => problem_text(a).unwrap_or_else(|| {
            "This animation doesn't fit the human skeleton (a creature animation?).".into()
        }),
    }
}

/// Joints scaled about the model origin, which sits at the feet.
fn scaled(mut joints: Vec<V3>, scale: f32) -> Vec<V3> {
    for j in &mut joints {
        *j = [j[0] * scale, j[1] * scale, j[2] * scale];
    }
    joints
}

/// Joint positions of an actor's whole sequence at `time`: its clips play back to back
/// (parts that are not ready or don't fit the skeleton are skipped).
fn sample_actor(skel: &Skeleton, a: &Actor, time: f32, looping: bool) -> Option<Vec<V3>> {
    let clips = a.playable(skel.names.len());
    let total: f32 = clips.iter().map(|(_, c)| c.duration).sum();
    let mut t = clip_time(total, time, looping);
    let last = clips.len().checked_sub(1)?;
    for (i, (_, clip)) in clips.iter().enumerate() {
        if t < clip.duration || i == last {
            return Some(scaled(sample::pose(skel, clip, t), a.scale));
        }
        t -= clip.duration;
    }
    None
}

fn message(ui: &mut Ui, text: &str) {
    ui.centered_and_justified(|ui| {
        ui.label(text);
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_scene(
    ui: &mut Ui,
    skel: &Skeleton,
    actors: &[Actor],
    active: usize,
    time: f32,
    looping: bool,
    cam: &mut Camera,
    fit_slot: &mut Option<(usize, Fit)>,
) {
    let mut drawn: Vec<(usize, Vec<V3>)> = Vec::new();
    for (i, a) in actors.iter().enumerate() {
        if let Some(pose) = sample_actor(skel, a, time, looping) {
            drawn.push((i, pose));
        }
    }
    if drawn.is_empty() {
        message(ui, &status_text(actors, active));
        return;
    }

    if fit_slot.as_ref().map_or(true, |(n, _)| *n != drawn.len()) {
        // Frame every clip of every drawn actor, at its first moment.
        let bones = skel.names.len();
        let rest: Vec<Vec<V3>> = drawn
            .iter()
            .flat_map(|(i, _)| {
                let scale = actors[*i].scale;
                actors[*i].playable(bones).into_iter().map(move |(_, c)| (c, scale))
            })
            .map(|(c, scale)| scaled(sample::pose(&skel, c, 0.0), scale))
            .collect();
        *fit_slot = Some((drawn.len(), Fit::from_poses(&skel, &rest)));
    }
    let Some((_, fit)) = fit_slot.as_ref() else {
        return;
    };

    let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    let rect = resp.rect;
    if resp.dragged() {
        let d = resp.drag_delta();
        cam.yaw += d.x * 0.01;
        cam.pitch = (cam.pitch + d.y * 0.01).clamp(-1.4, 1.4);
    }
    if resp.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            cam.zoom = (cam.zoom * (-scroll * 0.002).exp()).clamp(0.2, 5.0);
        }
    }
    if resp.double_clicked() {
        *cam = Camera::default();
    }

    painter.rect_filled(rect, 0.0, ui.visuals().extreme_bg_color);
    let proj = Projection::new(cam, fit, rect);

    // Floor grid under the feet.
    let grid = Stroke::new(1.0_f32, ui.visuals().text_color().gamma_multiply(0.3));
    let (cx, cy, fz, h) = (fit.target[0], fit.target[1], fit.floor_z, fit.extent);
    for i in -4..=4 {
        let o = i as f32 * h / 4.0;
        for (a, b) in [
            ([cx + o, cy - h, fz], [cx + o, cy + h, fz]),
            ([cx - h, cy + o, fz], [cx + h, cy + o, fz]),
        ] {
            if let (Some(pa), Some(pb)) = (proj.to_screen(a), proj.to_screen(b)) {
                painter.line_segment([pa, pb], grid);
            }
        }
    }

    // Others first, the highlighted actor on top.
    drawn.sort_by_key(|(i, _)| *i == active);
    let neutral = ui.visuals().text_color();
    // The pastel palette vanishes on a light background: darken it and make it more opaque there.
    let (shade, alpha) = if ui.visuals().dark_mode {
        (1.0, 170)
    } else {
        (0.55, 235)
    };
    for (i, joints) in &drawn {
        let (r, g, b) = OTHER_ACTORS[*i % OTHER_ACTORS.len()];
        let c = |v: u8| (v as f32 * shade) as u8;
        let style = if *i == active {
            Style::Active
        } else {
            Style::Other(Color32::from_rgba_unmultiplied(c(r), c(g), c(b), alpha))
        };
        draw_figure(&painter, &proj, fit, &skel, joints, style, neutral);
    }
    // The highlighted actor is missing altogether, or some part of its sequence is.
    let notice = if drawn.iter().any(|(i, _)| *i == active) {
        actors.get(active).and_then(problem_text)
    } else {
        Some(status_text(actors, active))
    };
    if let Some(first) = notice {
        let at = rect.left_top() + Vec2::splat(8.0);
        painter.text(
            at,
            Align2::LEFT_TOP,
            first.lines().next().unwrap_or(""),
            FontId::proportional(12.0),
            ui.visuals().warn_fg_color,
        );
    }
}

pub fn canvas(ui: &mut Ui, st: &mut PreviewState) {
    let PreviewState {
        skel,
        actors,
        active,
        time,
        looping,
        cam,
        fit,
        ..
    } = st;
    match skel {
        SkelPhase::Loading => message(ui, "Loading skeleton\u{2026}"),
        SkelPhase::Need => message(
            ui,
            "No skeleton loaded.\nUse 'Load Skeleton' to select skeleton.hkx or skeleton_female.hkx\n(either gender; tested with XPMSSE's skeleton).",
        ),
        SkelPhase::Failed(e) => message(ui, &format!("Cannot load the skeleton:\n{e}")),
        SkelPhase::Ready(s) => draw_scene(ui, s, actors, *active, *time, *looping, cam, fit),
    }
}
