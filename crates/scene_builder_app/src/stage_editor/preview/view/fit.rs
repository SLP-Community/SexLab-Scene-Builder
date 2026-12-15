//! How to frame the scene, and which bones to draw.

use super::camera::V3;
use crate::stage_editor::preview::hkx::pose::Skeleton;

/// How to frame the scene, plus per-bone drawing hints. Computed per set of actors.
pub struct Fit {
    pub(super) target: V3,
    pub(super) extent: f32,
    pub(super) floor_z: f32,
    /// Bones that are not drawn: helpers (weapon mounts, cameras, ...).
    pub(super) hidden: Vec<bool>,
    /// Bones whose line to their parent is not drawn.
    pub(super) unlinked: Vec<bool>,
    /// 1 = left, 2 = right, 0 = middle.
    pub(super) side: Vec<u8>,
}

fn is_helper(lower: &str) -> bool {
    [
        "weapon",
        "quiver",
        "shield",
        "animobject",
        "camera",
        "magicnode",
        "cme ",
        "wing",
        "item0",
        "eyebone",
        "x_npc",
        "magiceffects",
        "skirt",
        "anus",
        "belly",
    ]
    .iter()
    .any(|k| lower.contains(k))
}

impl Fit {
    /// `poses`: joint positions of every drawn actor (any moment of the clip).
    pub fn from_poses(skel: &Skeleton, poses: &[Vec<V3>]) -> Self {
        let lower: Vec<String> = skel.names.iter().map(|n| n.to_ascii_lowercase()).collect();
        let hidden: Vec<bool> = lower.iter().map(|n| is_helper(n)).collect();
        let unlinked: Vec<bool> = lower
            .iter()
            .enumerate()
            .map(|(i, n)| {
                n.contains("npc com")
                    && skel
                        .parents
                        .get(i)
                        .and_then(|&p| usize::try_from(p).ok())
                        .and_then(|p| lower.get(p))
                        .is_some_and(|parent| parent.contains("npc root"))
            })
            .collect();
        let side: Vec<u8> = lower
            .iter()
            .map(|n| {
                if n.contains(" l ") {
                    1
                } else if n.contains(" r ") {
                    2
                } else {
                    0
                }
            })
            .collect();

        let mut vals: [Vec<f32>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        for pose in poses {
            for (i, j) in pose.iter().enumerate() {
                if hidden.get(i).copied().unwrap_or(false) {
                    continue;
                }
                for axis in 0..3 {
                    if j[axis].is_finite() {
                        vals[axis].push(j[axis]);
                    }
                }
            }
        }
        // Frame the 2%..98% range per axis so a stray bone cannot blow up the view.
        let mut lo = [0.0f32; 3];
        let mut hi = [0.0f32; 3];
        for axis in 0..3 {
            let v = &mut vals[axis];
            if v.is_empty() {
                continue;
            }
            v.sort_by(|a, b| a.total_cmp(b));
            lo[axis] = v[(v.len() - 1) * 2 / 100];
            hi[axis] = v[(v.len() - 1) * 98 / 100];
        }
        let target = [
            (lo[0] + hi[0]) * 0.5,
            (lo[1] + hi[1]) * 0.5,
            (lo[2] + hi[2]) * 0.5,
        ];
        let extent = (0..3).map(|a| hi[a] - lo[a]).fold(0.0f32, f32::max).max(0.1);
        Self {
            target,
            extent,
            floor_z: lo[2],
            hidden,
            unlinked,
            side,
        }
    }
}
