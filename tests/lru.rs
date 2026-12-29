//! The curve, compared with a real LRU cache of every size.
use cachefit::LruCurve;
use lru::LruCache;
use proptest::prelude::*;
use std::num::NonZeroUsize;

#[derive(Debug, Clone, Copy)]
enum Event {
    Access(u16),
    Remove(u16),
    Reset,
}

/// Runs the events in a real cache and returns the hits since the last reset.
fn simulate(events: &[Event], capacity: usize) -> u64 {
    let mut cache = LruCache::new(NonZeroUsize::new(capacity).unwrap());
    let mut hits = 0;
    for event in events {
        match *event {
            Event::Access(key) => {
                if cache.get(&key).is_some() {
                    hits += 1;
                } else {
                    cache.put(key, ());
                }
            }
            Event::Remove(key) => {
                cache.pop(&key);
            }
            Event::Reset => hits = 0,
        }
    }
    hits
}

fn curve(events: &[Event]) -> LruCurve<u16> {
    let mut curve = LruCurve::new();
    for event in events {
        match *event {
            Event::Access(key) => {
                curve.access(key);
            }
            Event::Remove(key) => {
                curve.remove(&key);
            }
            Event::Reset => curve.reset_counts(),
        }
    }
    curve
}

fn agree(events: &[Event], capacities: impl IntoIterator<Item = usize>) {
    let curve = curve(events);
    for capacity in capacities {
        assert_eq!(
            curve.hits(capacity),
            simulate(events, capacity),
            "{capacity}"
        );
    }
}

/// Numbers with few that are very common and many that are rare.
fn skewed(count: usize, keys: f64, seed: u64) -> Vec<Event> {
    let mut state = seed;
    let mut random = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        #[allow(clippy::cast_precision_loss)]
        let uniform = (state >> 11) as f64 / (1_u64 << 53) as f64;
        uniform
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let key = |uniform: f64| keys.powf(uniform) as u16;
    (0..count).map(|_| Event::Access(key(random()))).collect()
}

#[test]
fn skewed_accesses() {
    let mut events = skewed(20_000, 1500.0, 1);
    agree(&events, (1..40).chain([100, 333, 800, 1400, 1500, 5000]));
    // With changes that remove one key out of every ten that are used.
    for i in (0..events.len()).step_by(10) {
        if let Event::Access(key) = events[i] {
            events[i] = Event::Remove(key);
        }
    }
    events.insert(7000, Event::Reset);
    agree(&events, (1..40).chain([100, 333, 800, 1400, 1500, 5000]));
}

#[test]
fn a_cycle_needs_room_for_all_of_it() {
    let events: Vec<_> = (0..5000).map(|i| Event::Access(i % 100)).collect();
    let curve = curve(&events);
    assert_eq!((curve.hits(99), curve.hits(100)), (0, 4900));
    assert_eq!(curve.points().collect::<Vec<_>>(), [(100, 4900)]);
    agree(&events, [1, 50, 99, 100, 101]);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1000, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn every_capacity_agrees(
        events in (1..30_u16).prop_flat_map(|keys| prop::collection::vec(
            prop_oneof![
                12 => (0..keys).prop_map(Event::Access),
                4 => (0..keys).prop_map(Event::Remove),
                1 => Just(Event::Reset),
            ],
            0..400,
        )),
    ) {
        agree(&events, 1..=32);
    }

}

proptest! {
    #![proptest_config(ProptestConfig { cases: 60, failure_persistence: None, ..ProptestConfig::default() })]

    /// Long enough to run out of places several times.
    #[test]
    fn it_does_not_depend_on_how_often_it_makes_room(
        blocks in prop::collection::vec((0..400_u16, 1..400_u16, any::<bool>()), 1..40),
    ) {
        let events: Vec<_> = blocks.into_iter().flat_map(|(start, count, remove)| {
            (start..start + count).map(move |key| {
                if remove { Event::Remove(key) } else { Event::Access(key) }
            })
        }).collect();
        agree(&events, [1, 2, 7, 50, 200, 399, 500, 799, 800]);
    }
}
