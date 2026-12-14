//! Skeleton and pose math for the HKX preview. Rotation + translation only:
//! scale is ignored on purpose (a stick figure does not need it, and some
//! exporters write garbage scale tracks).

/// Local bone transform. `r` is a quaternion in (x, y, z, w) order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Xform {
    pub t: [f32; 3],
    pub r: [f32; 4],
}

impl Default for Xform {
    fn default() -> Self {
        Self {
            t: [0.0; 3],
            r: [0.0, 0.0, 0.0, 1.0],
        }
    }
}

pub(crate) fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

pub(crate) fn quat_normalize(q: [f32; 4]) -> [f32; 4] {
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if n > 1e-8 {
        [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    }
}

/// Normalized lerp along the shortest arc.
pub(crate) fn quat_nlerp(a: [f32; 4], b: [f32; 4], f: f32) -> [f32; 4] {
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = a[i] + (sign * b[i] - a[i]) * f;
    }
    quat_normalize(out)
}

/// v' = v + 2w(u x v) + 2 u x (u x v), with q = (u, w).
fn quat_rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let u = [q[0], q[1], q[2]];
    let w = q[3];
    let c1 = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let c2 = [
        u[1] * c1[2] - u[2] * c1[1],
        u[2] * c1[0] - u[0] * c1[2],
        u[0] * c1[1] - u[1] * c1[0],
    ];
    [
        v[0] + 2.0 * (w * c1[0] + c2[0]),
        v[1] + 2.0 * (w * c1[1] + c2[1]),
        v[2] + 2.0 * (w * c1[2] + c2[2]),
    ]
}

/// parent ∘ child
fn compose(parent: &Xform, child: &Xform) -> Xform {
    let rt = quat_rotate(parent.r, child.t);
    Xform {
        t: [
            parent.t[0] + rt[0],
            parent.t[1] + rt[1],
            parent.t[2] + rt[2],
        ],
        r: quat_normalize(quat_mul(parent.r, child.r)),
    }
}

/// A Havok skeleton (the first `hkaSkeleton` of a skeleton.hkx).
#[derive(Debug, Clone)]
pub struct Skeleton {
    pub names: Vec<String>,
    /// Parent bone index per bone, -1 for roots.
    pub parents: Vec<i16>,
    pub reference: Vec<Xform>,
}

impl Skeleton {
    /// Model-space joint positions for a local pose. Havok requires parents to
    /// come before their children; a bone that breaks that is treated as a root.
    pub fn joint_positions(&self, local: &[Xform]) -> Vec<[f32; 3]> {
        let mut model: Vec<Xform> = Vec::with_capacity(local.len());
        for (i, x) in local.iter().enumerate() {
            let parent = self.parents.get(i).copied().unwrap_or(-1);
            let m = if parent >= 0 && (parent as usize) < i {
                compose(&model[parent as usize], x)
            } else {
                *x
            };
            model.push(m);
        }
        model.iter().map(|m| m.t).collect()
    }
}
