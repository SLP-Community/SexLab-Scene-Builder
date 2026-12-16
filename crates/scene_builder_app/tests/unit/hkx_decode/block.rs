use super::*;

#[test]
fn rotation_in_a_block_of_constants() {
    // One track, everything constant: pos (1,2,3) as floats, rot = uncompressed identity,
    // scale unset. Masks: quant = rot type 5 (<<2), pos flags 0b111, rot flags 0b1, scale 0.
    let mut d = vec![5u8 << 2, 0b0000_0111, 0b0000_0001, 0];
    for f in [1.0f32, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0] {
        d.extend_from_slice(&f.to_le_bytes());
    }
    let tracks = read_block(&d, 0, 1, 0).unwrap();
    assert_eq!(tracks[0].pos.at(0.0), [1.0, 2.0, 3.0]);
    assert_eq!(tracks[0].rot.at(0.0), [0.0, 0.0, 0.0, 1.0]);
}
