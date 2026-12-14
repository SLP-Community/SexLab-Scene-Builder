//! Uniform B-splines (de Boor) and the channel / track types built from them.

#[cfg(test)]
#[path = "../../../../../tests/unit/hkx_decode/spline.rs"]
mod tests;

pub(super) const MAX_DEGREE: usize = 7;

#[derive(Clone)]
pub(super) struct Spline<const N: usize> {
    degree: usize,
    knots: Vec<f32>,
    pts: Vec<[f32; N]>,
}

impl<const N: usize> Spline<N> {
    pub(super) fn new(degree: usize, knots: Vec<f32>, pts: Vec<[f32; N]>) -> Result<Self, String> {
        if degree > MAX_DEGREE || pts.len() < degree + 1 || knots.len() != pts.len() + degree + 1 {
            return Err("malformed spline channel".into());
        }
        Ok(Self { degree, knots, pts })
    }

    /// de Boor evaluation at `u` (in frames), clamped to the valid knot range.
    pub(super) fn at(&self, u: f32) -> [f32; N] {
        let p = self.degree;
        let n = self.pts.len() - 1;
        let u = u.clamp(self.knots[p], self.knots[n + 1].max(self.knots[p]));
        // Knot span k: the last k in p..=n with knots[k] <= u.
        let mut k = p;
        while k < n && self.knots[k + 1] <= u {
            k += 1;
        }
        let mut d = [[0.0f32; N]; MAX_DEGREE + 1];
        for j in 0..=p {
            d[j] = self.pts[j + k - p];
        }
        for r in 1..=p {
            for j in (r..=p).rev() {
                let left = self.knots[j + k - p];
                let right = self.knots[j + 1 + k - r];
                let span = right - left;
                let a = if span > 1e-9 { (u - left) / span } else { 0.0 };
                for c in 0..N {
                    d[j][c] = (1.0 - a) * d[j - 1][c] + a * d[j][c];
                }
            }
        }
        d[p]
    }
}

#[derive(Clone)]
pub(super) enum Chan<const N: usize> {
    Fixed([f32; N]),
    Spline(Spline<N>),
}

impl<const N: usize> Chan<N> {
    pub(super) fn at(&self, u: f32) -> [f32; N] {
        match self {
            Chan::Fixed(v) => *v,
            Chan::Spline(s) => s.at(u),
        }
    }
}

pub(super) struct Track {
    pub(super) pos: Chan<3>,
    pub(super) rot: Chan<4>,
}
