//! Orbit camera and the perspective projection (Z up, like Skyrim).

use egui::{Pos2, Rect};

use super::fit::Fit;

pub(super) type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(a: V3) -> V3 {
    let n = dot(a, a).sqrt().max(1e-6);
    [a[0] / n, a[1] / n, a[2] / n]
}

/// Orbit camera around the scene. `zoom` scales the auto-fitted distance.
#[derive(Clone, Copy)]
pub struct Camera {
    pub(super) yaw: f32,
    pub(super) pitch: f32,
    pub(super) zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        // Skyrim characters face +Y; yaw 0 looks at them from the front.
        Self {
            yaw: 0.5,
            pitch: 0.15,
            zoom: 1.0,
        }
    }
}

pub(super) struct Projection {
    eye: V3,
    right: V3,
    up: V3,
    fwd: V3,
    center: Pos2,
    focal: f32,
}

impl Projection {
    pub(super) fn new(cam: &Camera, fit: &Fit, rect: Rect) -> Self {
        let dist = fit.extent * 1.5 * cam.zoom;
        let (sy, cy) = cam.yaw.sin_cos();
        let (sp, cp) = cam.pitch.sin_cos();
        let eye = [
            fit.target[0] + dist * sy * cp,
            fit.target[1] + dist * cy * cp,
            fit.target[2] + dist * sp,
        ];
        let fwd = normalize(sub(fit.target, eye));
        let right = normalize(cross(fwd, [0.0, 0.0, 1.0]));
        let up = cross(right, fwd);
        // ~45 degree vertical field of view.
        let focal = rect.height().min(rect.width()) * 0.5 / (22.5f32.to_radians()).tan();
        Self {
            eye,
            right,
            up,
            fwd,
            center: rect.center(),
            focal,
        }
    }

    pub(super) fn to_screen(&self, p: V3) -> Option<Pos2> {
        let d = sub(p, self.eye);
        let depth = dot(d, self.fwd);
        if depth < 0.01 {
            return None;
        }
        Some(Pos2::new(
            self.center.x + dot(d, self.right) / depth * self.focal,
            self.center.y - dot(d, self.up) / depth * self.focal,
        ))
    }
}
