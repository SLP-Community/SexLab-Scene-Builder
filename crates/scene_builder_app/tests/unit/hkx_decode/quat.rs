use super::*;

#[test]
fn threecomp40_identity() {
    // All components at the midpoint (0), largest component w at slot 3.
    let v: u64 = 2047 | (2047 << 12) | (2047 << 24) | (3 << 36);
    let bytes = v.to_le_bytes()[..5].to_vec();
    let mut c = Cursor {
        buf: &bytes,
        base: 0,
        pos: 0,
    };
    let q = read_quat(&mut c, 1).unwrap();
    assert!(q[0].abs() < 1e-5 && q[1].abs() < 1e-5 && q[2].abs() < 1e-5);
    assert!((q[3] - 1.0).abs() < 1e-5);
}
