//! What size should your cache be?
//!
//! Give it the keys that your program asks for, in order. In one pass it knows how many
//! would be found in an LRU cache of *every* size, exactly, without simulating each one.
//!
//! ```
//! use cachefit::LruCurve;
//!
//! let keys = ["home", "about", "home", "news", "home", "about"];
//! let curve: LruCurve<_> = keys.into_iter().collect();
//!
//! assert_eq!(curve.hits(1), 0);
//! assert_eq!(curve.hits(2), 2);
//! assert_eq!(curve.hits(3), 3);
//! assert_eq!(curve.capacity_for(0.5), Some(3)); // for half of them, 3 entries
//! assert_eq!(curve.capacity_for(0.9), None); // the first time is always a miss
//! ```
//!
//! # Method
//!
//! A key is found in an LRU cache with room for `n` entries if fewer than `n` other keys
//! have been asked for since the last time. Counting them once for each access gives the
//! answer for every size: Mattson, Gecsei, Slutz and Traiger,
//! "[Evaluation techniques for storage hierarchies](https://doi.org/10.1147/sj.92.0078)",
//! IBM Systems Journal 9(2), 1970. They are counted with a tree, as in Bennett and
//! Kruskal, "[LRU stack processing](https://doi.org/10.1147/rd.194.0353)", IBM Journal of
//! Research and Development 19(4), 1975.
//!
//! Each access takes a time proportional to the logarithm of the number of keys. The
//! memory depends on the number of different keys, not on the number of accesses.

mod marks;

use marks::Marks;
use std::{
    borrow::Borrow,
    collections::{BinaryHeap, HashMap},
    fmt,
    hash::{BuildHasher, Hash, RandomState},
};

/// The hits of an LRU cache as a function of its capacity.
///
/// It is exact for a cache that counts entries, not bytes, and where they do not expire
/// with time. Each different key is stored once. With `u64` keys, that is between 28 and 48
/// bytes for each one, with the key, and up to 59 while the table grows. With larger keys, it
/// is more: if they are long, give it a hash of them.
#[derive(Clone)]
pub struct LruCurve<K, S = RandomState> {
    /// When each key was last used, as a place in `uses`.
    keys: HashMap<K, usize, S>,
    /// The last use of each key and the gaps, in order of time.
    uses: Marks,
    /// The place of the next use.
    next: usize,
    /// The places of removed keys. In a cache, they are free entries.
    gaps: BinaryHeap<usize>,
    /// How many accesses need each capacity, from 1.
    needed: Vec<u64>,
    accesses: u64,
}

impl<K: Hash + Eq> LruCurve<K> {
    /// A curve without accesses.
    #[must_use]
    pub fn new() -> Self {
        Self::with_hasher(RandomState::new())
    }
}

impl<K: Hash + Eq, S: BuildHasher> LruCurve<K, S> {
    /// The same as [`new`](LruCurve::new) with another hasher, which can be faster.
    #[must_use]
    pub fn with_hasher(hasher: S) -> Self {
        Self {
            keys: HashMap::with_hasher(hasher),
            uses: Marks::new(0, 0),
            next: 0,
            gaps: BinaryHeap::new(),
            needed: Vec::new(),
            accesses: 0,
        }
    }

    /// Records that the program asks for a key, and stores it if it is not there, as a
    /// cache does.
    ///
    /// Returns the smallest capacity with which it would have been found, or `None` if
    /// it would not be in any cache: it is the first time, or it was removed.
    pub fn access(&mut self, key: K) -> Option<usize> {
        if self.next == self.uses.places() {
            self.compact();
        }
        let now = self.next;
        self.next += 1;
        self.accesses += 1;
        let last = self.keys.insert(key, now);
        let needed = last.map(|last| self.uses.total() - self.uses.before(last));
        // The new entry pushes the others back until the first free one, if there is any
        // before the place that the key had.
        let gap = self.gaps.peek().copied().filter(|gap| Some(*gap) > last);
        if let Some(gap) = gap {
            self.gaps.pop();
            self.gaps.extend(last);
            self.uses.clear(gap);
        } else if let Some(last) = last {
            self.uses.clear(last);
        }
        self.uses.set(now);
        if let Some(needed) = needed {
            if self.needed.len() < needed {
                self.needed.resize(needed, 0);
            }
            self.needed[needed - 1] += 1;
        }
        needed
    }

    /// Records that a key is removed from the cache, for example because its value has
    /// changed. Returns whether it was there. It does not count as an access.
    pub fn remove<Q>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let last = self.keys.remove(key);
        self.gaps.extend(last);
        last.is_some()
    }

    /// Forgets the counts but not the keys, as if the cache were already full of them.
    ///
    /// Use it after a first part of the accesses, so that the misses of a cache that
    /// starts empty do not count, or to have the curve of each hour.
    pub fn reset_counts(&mut self) {
        self.needed.clear();
        self.accesses = 0;
    }

    /// Makes room for more uses, keeping only the order of the last ones.
    fn compact(&mut self) {
        // The gaps older than every key change nothing: no entry is pushed back so far.
        let oldest = self.keys.values().min().copied().unwrap_or(self.next);
        let uses = &mut self.uses;
        self.gaps.retain(|gap| {
            let keep = *gap > oldest;
            if !keep {
                uses.clear(*gap);
            }
            keep
        });
        for last in self.keys.values_mut() {
            *last = uses.before(*last);
        }
        self.gaps = self.gaps.drain().map(|gap| uses.before(gap)).collect();
        self.next = uses.total();
        self.uses = Marks::new(self.next.saturating_mul(4).max(1024), self.next);
    }
}

impl<K, S> LruCurve<K, S> {
    /// How many accesses have been recorded.
    #[must_use]
    pub fn accesses(&self) -> u64 {
        self.accesses
    }

    /// How many accesses would have been found in a cache with room for `capacity`
    /// entries.
    ///
    /// It adds up one number for each entry. For many capacities use
    /// [`points`](Self::points).
    #[must_use]
    pub fn hits(&self, capacity: usize) -> u64 {
        self.needed.iter().take(capacity).sum()
    }

    /// The share of accesses that would have been found, from 0 to 1. It is 0 if there
    /// are none.
    #[must_use]
    pub fn hit_ratio(&self, capacity: usize) -> f64 {
        self.ratio(self.hits(capacity))
    }

    /// The smallest capacity with at least this [`hit_ratio`](Self::hit_ratio), or
    /// `None` if no cache is large enough.
    ///
    /// The most that can be reached is `hit_ratio(usize::MAX)`, because the first access
    /// to each key is always a miss.
    #[must_use]
    pub fn capacity_for(&self, hit_ratio: f64) -> Option<usize> {
        let enough = |hits| self.ratio(hits) >= hit_ratio;
        if enough(0) {
            return Some(0);
        }
        self.points()
            .find(|(_, hits)| enough(*hits))
            .map(|(capacity, _)| capacity)
    }

    /// Every capacity that has more hits than the one before, with its
    /// [`hits`](Self::hits). Between two of them, more capacity does not help.
    pub fn points(&self) -> impl Iterator<Item = (usize, u64)> {
        let mut hits = 0;
        (1..).zip(&self.needed).filter_map(move |(capacity, more)| {
            hits += more;
            (*more > 0).then_some((capacity, hits))
        })
    }

    #[allow(clippy::cast_precision_loss)]
    fn ratio(&self, hits: u64) -> f64 {
        hits as f64 / self.accesses.max(1) as f64
    }
}

impl<K: Hash + Eq, S: BuildHasher + Default> Default for LruCurve<K, S> {
    fn default() -> Self {
        Self::with_hasher(S::default())
    }
}

impl<K: Hash + Eq, S: BuildHasher> Extend<K> for LruCurve<K, S> {
    fn extend<T: IntoIterator<Item = K>>(&mut self, keys: T) {
        for key in keys {
            self.access(key);
        }
    }
}

impl<K: Hash + Eq, S: BuildHasher + Default> FromIterator<K> for LruCurve<K, S> {
    fn from_iter<T: IntoIterator<Item = K>>(keys: T) -> Self {
        let mut curve = Self::default();
        curve.extend(keys);
        curve
    }
}

impl<K, S> fmt::Debug for LruCurve<K, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LruCurve")
            .field("keys", &self.keys.len())
            .field("accesses", &self.accesses)
            .field("hits", &self.hits(usize::MAX))
            .finish_non_exhaustive()
    }
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
