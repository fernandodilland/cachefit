//! Values from books, and the edges.
use cachefit::LruCurve;

fn misses(curve: &LruCurve<u8>, capacity: usize) -> u64 {
    curve.accesses() - curve.hits(capacity)
}

/// The reference string of Belady, Nelson and Shedler, "An anomaly in space-time
/// characteristics of certain programs running in a paging machine", Communications of
/// the ACM 12(6), 1969. With LRU there is no anomaly: 10 faults with 3 frames and 8
/// with 4.
#[test]
fn belady() {
    let curve: LruCurve<_> = [1, 2, 3, 4, 1, 2, 5, 1, 2, 3, 4, 5].into_iter().collect();
    let misses: Vec<_> = (0..=6).map(|capacity| misses(&curve, capacity)).collect();
    assert_eq!(misses, [12, 12, 12, 10, 8, 5, 5]);
}

/// The reference string of Silberschatz, Galvin and Gagne, "Operating System Concepts",
/// in the section about page replacement: 12 faults with LRU and 3 frames.
#[test]
fn operating_system_concepts() {
    let pages = [7, 0, 1, 2, 0, 3, 0, 4, 2, 3, 0, 3, 2, 1, 2, 0, 1, 7, 0, 1];
    let curve: LruCurve<_> = pages.into_iter().collect();
    assert_eq!(misses(&curve, 3), 12);
}

#[test]
fn without_accesses() {
    let mut curve = LruCurve::<u8>::new();
    assert_eq!(
        (curve.accesses(), curve.hits(9), curve.points().count()),
        (0, 0, 0)
    );
    assert!(curve.hit_ratio(9).abs() < f64::EPSILON);
    assert_eq!(curve.capacity_for(0.0), Some(0));
    assert_eq!(curve.capacity_for(0.1), None);
    assert!(!curve.remove(&1));
    curve.reset_counts();
    assert_eq!(curve.access(1), None);
}

#[test]
fn the_capacity_for_a_ratio_is_the_smallest_one() {
    // 1 needs one entry, 2 needs two, and 3 needs four.
    let curve: LruCurve<_> = [1, 1, 2, 3, 2, 4, 5, 3, 1, 1].into_iter().collect();
    for tenths in 0..=10 {
        let ratio = f64::from(tenths) / 10.0;
        let expected = (0..100).find(|capacity| curve.hit_ratio(*capacity) >= ratio);
        assert_eq!(curve.capacity_for(ratio), expected, "{ratio}");
    }
    assert_eq!(curve.capacity_for(-1.0), Some(0));
    assert_eq!(curve.capacity_for(f64::NAN), None);
    assert_eq!(curve.capacity_for(f64::INFINITY), None);
}

#[test]
fn access_says_the_capacity_that_it_needs() {
    let mut curve = LruCurve::new();
    let needed: Vec<_> = ["a", "a", "b", "c", "a"]
        .map(|key| curve.access(key.to_owned()))
        .into();
    assert_eq!(needed, [None, Some(1), None, None, Some(3)]);
    // The removed key leaves a free entry, so nothing is pushed out when it returns.
    assert!(curve.remove("c"));
    assert_eq!(curve.access("c".into()), None);
    assert_eq!(curve.access("b".into()), Some(3));
}

#[test]
fn the_keys_stay_after_a_reset() {
    let mut curve: LruCurve<_> = (0..10).collect();
    assert_eq!(curve.hits(usize::MAX), 0);
    curve.reset_counts();
    curve.extend(0..10);
    assert_eq!(
        (curve.accesses(), curve.hits(9), curve.hits(10)),
        (10, 0, 10)
    );
    assert_eq!(curve.capacity_for(1.0), Some(10));
}
