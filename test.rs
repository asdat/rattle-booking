include!("build/lib.rs");
fn main() {
    for a in 0..10 {
        for b in a + 1..=10 {
            for c in 0..=10 {
                for d in 0..=10 {
                    let out = step(a, b, 1, 0, 0, 0, 1, 2, 1, c, d, 0);
                    let accepted = c < d && (b <= c || d <= a);
                    if !accepted {
                        assert_eq!(out, (a, b, 1, 0, 0, 0, 1, 0));
                        continue;
                    }
                    let (s, t, i, u, v, j, l, ok) = out;
                    assert_eq!(ok, 1);
                    assert!(s < t && t <= u && u < v);
                    assert_eq!(
                        step(s, t, i, u, v, j, l, 3, 2, 0, 0, 1),
                        (c, d, 2, 0, 0, 0, 3, 1)
                    );
                    assert_eq!(
                        step(s, t, i, u, v, j, l, 3, 2, 0, 0, 2),
                        (a, b, 1, 0, 0, 0, 3, 1)
                    );
                    assert_eq!(step(s, t, i, u, v, j, l, 2, 2, 0, 0, 2).7, 0);
                    assert_eq!(step(s, t, i, u, v, j, l, 3, 1, 11, 12, 0).7, 0);
                }
            }
        }
    }
    assert_eq!(
        step(0, 0, 0, 0, 0, 0, 0, 1, 1, 0, u64::MAX, 0),
        (0, u64::MAX, 1, 0, 0, 0, 1, 1)
    );
    assert_eq!(step(1, 4, 1, 2, 5, 2, 2, 3, 2, 0, 0, 1).7, 0);
}
