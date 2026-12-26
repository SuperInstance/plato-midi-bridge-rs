use plato_midi_bridge::*;
use std::f64::consts::PI;

#[test]
fn perpendicular_projection_uses_the_doubled_angles() {
    let (x, y) = PenroseEncoder::project_perp(&[1.0; 5]);
    assert!(x.abs() < 1e-12 && y.abs() < 1e-12, "({x}, {y})");
    for k in 0..5 {
        let mut v = [0.0; 5];
        v[k] = 1.0;
        let (x, y) = PenroseEncoder::project_perp(&v);
        let a = 4.0 * PI * k as f64 / 5.0;
        assert!(
            (x - a.cos()).abs() < 1e-12 && (y - a.sin()).abs() < 1e-12,
            "{k}"
        );
    }
}

#[test]
fn intervals_wrap_for_any_number() {
    for a in 0..40usize {
        for b in 0..40usize {
            let want = (0..12)
                .find(|d| (a + d) % 12 == b % 12 || (b + d) % 12 == a % 12)
                .unwrap();
            assert_eq!(EisensteinLattice::interval(a, b), want, "{a} {b}");
        }
    }
}

#[test]
fn opposite_styles_are_not_merely_unrelated() {
    let a = StyleVector::new(&[1.0; 109]).unwrap();
    let b = StyleVector::new(&[-1.0; 109]).unwrap();
    let got = format!("{:?}", a.cosine_similarity(&b));
    assert!(got.contains("-1") || got.contains("-0.99999"), "{got}");
}

#[test]
fn tiling_lists_each_distinct_point_once() {
    let encoder = PenroseEncoder::new(Some(1.5));
    let v = [0.1, 0.2, 0.3, 0.05, 0.15];
    let key = |p: (f64, f64)| ((p.0 * 1e6).round() as i64, (p.1 * 1e6).round() as i64);
    for radius in 0..=2i32 {
        // Brute force over the whole cube, then drop repeats.
        let mut want = std::collections::BTreeSet::new();
        let side = 2 * radius + 1;
        for code in 0..side.pow(5) {
            let mut z = v;
            for (i, z) in z.iter_mut().enumerate() {
                *z += f64::from(code / side.pow(i as u32) % side - radius);
            }
            let (px, py, accepted) = encoder.encode(&z);
            if accepted {
                want.insert(key((px, py)));
            }
        }
        let got = encoder.generate_dense_tiling(&v, radius).unwrap();
        let keys: std::collections::BTreeSet<_> = got.iter().map(|&p| key(p)).collect();
        assert_eq!(got.len(), keys.len(), "radius {radius}");
        assert_eq!(keys, want, "radius {radius}");
    }
    assert!(encoder.generate_dense_tiling(&v, i32::MAX).is_none());
}
