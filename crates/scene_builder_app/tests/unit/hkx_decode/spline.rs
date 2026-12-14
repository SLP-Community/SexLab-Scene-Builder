use super::*;

#[test]
fn degree1_spline_is_linear() {
    let s = Spline::<1>::new(1, vec![0.0, 0.0, 10.0, 10.0], vec![[0.0], [10.0]]).unwrap();
    assert!((s.at(2.5)[0] - 2.5).abs() < 1e-5);
    assert!((s.at(10.0)[0] - 10.0).abs() < 1e-5);
    assert!((s.at(99.0)[0] - 10.0).abs() < 1e-5); // clamped
}

#[test]
fn clamped_cubic_hits_its_end_points() {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 30.0, 30.0, 30.0, 30.0];
    let s = Spline::<1>::new(3, knots, vec![[1.0], [2.0], [3.0], [4.0]]).unwrap();
    assert!((s.at(0.0)[0] - 1.0).abs() < 1e-5);
    assert!((s.at(30.0)[0] - 4.0).abs() < 1e-5);
    assert!((s.at(15.0)[0] - 2.5).abs() < 1e-5); // evenly spaced control points stay linear
}
