//! Rotation quantization formats (polar32, three-component 40/48/24 bit, uncompressed).

#[cfg(test)]
#[path = "../../../../../tests/unit/hkx_decode/quat.rs"]
mod tests;

use super::cursor::Cursor;

/// Byte alignment of a rotation channel's data, per quantization type.
pub(super) const ROT_ALIGN: [usize; 6] = [4, 1, 2, 1, 2, 4];
const INV_SQRT2: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Put the reconstructed largest component `w` at index `slot`; the three
/// stored components fill the remaining slots in order.
fn with_largest(c: [f32; 3], slot: usize, negative: bool) -> [f32; 4] {
    let mut w = (1.0 - c[0] * c[0] - c[1] * c[1] - c[2] * c[2])
        .max(0.0)
        .sqrt();
    if negative {
        w = -w;
    }
    let mut out = [0.0f32; 4];
    let mut src = c.iter();
    for (i, o) in out.iter_mut().enumerate() {
        *o = if i == slot {
            w
        } else {
            *src.next().unwrap_or(&0.0)
        };
    }
    out
}

pub(super) fn read_quat(c: &mut Cursor, quant: u8) -> Result<[f32; 4], String> {
    match quant {
        // POLAR32
        0 => {
            let v = u32::from_le_bytes(c.take(4)?.try_into().map_err(|_| "short quat")?);
            Ok(polar32(v))
        }
        // THREECOMP40: 3 x 12 bit, 2 bit slot, 1 bit sign
        1 => {
            let b = c.take(5)?;
            let mut v = 0u64;
            for (i, byte) in b.iter().enumerate() {
                v |= (*byte as u64) << (8 * i);
            }
            let comp = |shift: u32| (((v >> shift) & 0xFFF) as f32 - 2047.0) * (INV_SQRT2 / 2047.0);
            Ok(with_largest(
                [comp(0), comp(12), comp(24)],
                ((v >> 36) & 3) as usize,
                (v >> 38) & 1 != 0,
            ))
        }
        // THREECOMP48: 3 x 15 bit; slot and sign ride in the top bits
        2 => {
            let (x, y, z) = (c.u16()?, c.u16()?, c.u16()?);
            let slot = (((y >> 14) & 2) | ((x >> 15) & 1)) as usize;
            let comp = |w: u16| ((w & 0x7FFF) as f32 - 16383.0) * (INV_SQRT2 / 16383.0);
            Ok(with_largest(
                [comp(x), comp(y), comp(z)],
                slot,
                z >> 15 != 0,
            ))
        }
        // THREECOMP24: 3 x 7 bit
        3 => {
            let (a, b, d) = (c.u8()?, c.u8()?, c.u8()?);
            let slot = (((b >> 6) & 2) | ((a >> 7) & 1)) as usize;
            let comp = |w: u8| ((w & 0x7F) as f32 - 63.0) * (INV_SQRT2 / 63.0);
            Ok(with_largest([comp(a), comp(b), comp(d)], slot, d >> 7 != 0))
        }
        // UNCOMPRESSED
        5 => Ok([c.f32()?, c.f32()?, c.f32()?, c.f32()?]),
        q => Err(format!("unsupported rotation quantization {q}")),
    }
}

fn polar32(v: u32) -> [f32; 4] {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
    let r_raw = ((v >> 18) & 0x3FF) as f32 / 1023.0;
    let r = 1.0 - r_raw * r_raw;
    let phi_theta = (v & 0x3FFFF) as f32;
    let mut phi = phi_theta.sqrt().floor();
    let mut theta = 0.0f32;
    if phi > 0.0 {
        theta = FRAC_PI_4 * (phi_theta - phi * phi) / phi;
        phi *= FRAC_PI_2 / 511.0;
    }
    let mag = (1.0 - r * r).max(0.0).sqrt();
    let mut q = [
        phi.sin() * theta.cos() * mag,
        phi.sin() * theta.sin() * mag,
        phi.cos() * mag,
        r,
    ];
    for (i, comp) in q.iter_mut().enumerate() {
        if v & (0x1000_0000u32 << i) != 0 {
            *comp = -*comp;
        }
    }
    q
}
