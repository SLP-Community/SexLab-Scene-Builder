//! Reading one time block: per-track masks, then position / rotation / scale channels.

#[cfg(test)]
#[path = "../../../../../tests/unit/hkx_decode/block.rs"]
mod tests;

use super::cursor::Cursor;
use super::quat::{read_quat, ROT_ALIGN};
use super::spline::{Chan, Spline, Track, MAX_DEGREE};

fn read_knots(c: &mut Cursor) -> Result<(usize, Vec<f32>), String> {
    let items = c.u16()? as usize;
    let degree = c.u8()? as usize;
    if degree > MAX_DEGREE {
        return Err("unsupported spline degree".into());
    }
    let mut knots = Vec::with_capacity(items + degree + 2);
    for _ in 0..items + degree + 2 {
        knots.push(c.u8()? as f32);
    }
    Ok((degree, knots))
}

fn read_vec3(c: &mut Cursor, quant: u8, flags: u8, rest: f32) -> Result<Chan<3>, String> {
    let is_spline = |axis: usize| flags & (0x10 << axis) != 0;
    let is_const = |axis: usize| flags & (1 << axis) != 0;
    let mut fixed = [rest; 3];

    if flags & 0xF0 == 0 {
        for a in 0..3 {
            if is_const(a) {
                fixed[a] = c.f32()?;
            }
        }
        c.align(4);
        return Ok(Chan::Fixed(fixed));
    }

    let (degree, knots) = read_knots(c)?;
    c.align(4);
    let mut range = [(0.0f32, 0.0f32); 3];
    for a in 0..3 {
        if is_spline(a) {
            range[a] = (c.f32()?, c.f32()?);
        } else if is_const(a) {
            fixed[a] = c.f32()?;
        }
    }
    let count = knots.len() - degree - 1;
    let mut pts = Vec::with_capacity(count);
    for _ in 0..count {
        let mut p = fixed;
        for a in 0..3 {
            if is_spline(a) {
                let t = if quant == 0 {
                    c.u8()? as f32 / 255.0
                } else {
                    c.u16()? as f32 / 65535.0
                };
                p[a] = range[a].0 + (range[a].1 - range[a].0) * t;
            }
        }
        pts.push(p);
    }
    c.align(4);
    Ok(Chan::Spline(Spline::new(degree, knots, pts)?))
}

fn read_rot(c: &mut Cursor, quant: u8, flags: u8) -> Result<Chan<4>, String> {
    let align = *ROT_ALIGN
        .get(quant as usize)
        .ok_or("unsupported rotation quantization")?;
    let chan = if flags & 0xF0 != 0 {
        let (degree, knots) = read_knots(c)?;
        c.align(align);
        let count = knots.len() - degree - 1;
        let mut pts = Vec::with_capacity(count);
        for _ in 0..count {
            pts.push(read_quat(c, quant)?);
        }
        Chan::Spline(Spline::new(degree, knots, pts)?)
    } else if flags & 0x0F != 0 {
        c.align(align);
        Chan::Fixed(read_quat(c, quant)?)
    } else {
        Chan::Fixed([0.0, 0.0, 0.0, 1.0])
    };
    c.align(4);
    Ok(chan)
}

pub(super) fn read_block(
    data: &[u8],
    offset: usize,
    tracks: usize,
    float_tracks: usize,
) -> Result<Vec<Track>, String> {
    let mut c = Cursor {
        buf: data,
        base: offset,
        pos: offset,
    };
    let mut masks = Vec::with_capacity(tracks);
    for _ in 0..tracks {
        let m = c.take(4)?;
        masks.push([m[0], m[1], m[2], m[3]]);
    }
    c.take(float_tracks)?;
    c.align(4);

    let mut out = Vec::with_capacity(tracks);
    for m in masks {
        let pos = read_vec3(&mut c, m[0] & 0x3, m[1], 0.0)?;
        let rot = read_rot(&mut c, (m[0] >> 2) & 0xF, m[2])?;
        // Scale is not used by the preview, but it must be consumed.
        read_vec3(&mut c, (m[0] >> 6) & 0x3, m[3], 1.0)?;
        out.push(Track { pos, rot });
    }
    Ok(out)
}
