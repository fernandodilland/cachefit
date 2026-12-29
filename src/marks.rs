/// A row of places, some of them marked, that counts the marks before any place.
///
/// The marks are bits, and a binary indexed tree has the marks of each group of 64:
/// Fenwick, "A new data structure for cumulative frequency tables", Software: Practice
/// and Experience 24(3), 1994, <https://doi.org/10.1002/spe.4380240306>.
#[derive(Debug, Clone)]
pub(crate) struct Marks {
    groups: Vec<u64>,
    /// Counted from 1, so the first one is not used.
    tree: Vec<usize>,
    total: usize,
}

const GROUP: usize = u64::BITS as usize;

impl Marks {
    /// At least `places` places, of which the first `total` are marked.
    pub(crate) fn new(places: usize, total: usize) -> Self {
        let count = places.max(total).div_ceil(GROUP);
        let groups: Vec<_> = (0..count)
            .map(|group| match total.saturating_sub(group * GROUP) {
                marked @ 0..GROUP => (1 << marked) - 1,
                _ => u64::MAX,
            })
            .collect();
        let mut tree = vec![0; count + 1];
        for (i, group) in (1..).zip(&groups) {
            tree[i] += group.count_ones() as usize;
            let parent = i + (i & i.wrapping_neg());
            if parent <= count {
                tree[parent] += tree[i];
            }
        }
        Self {
            groups,
            tree,
            total,
        }
    }

    pub(crate) fn places(&self) -> usize {
        self.groups.len() * GROUP
    }

    pub(crate) fn total(&self) -> usize {
        self.total
    }

    /// Marks a place that was not marked.
    pub(crate) fn set(&mut self, place: usize) {
        self.groups[place / GROUP] |= 1 << (place % GROUP);
        self.total += 1;
        self.update(place, |count| *count += 1);
    }

    /// Removes a mark.
    pub(crate) fn clear(&mut self, place: usize) {
        self.groups[place / GROUP] &= !(1 << (place % GROUP));
        self.total -= 1;
        self.update(place, |count| *count -= 1);
    }

    fn update(&mut self, place: usize, change: impl Fn(&mut usize)) {
        let mut i = place / GROUP + 1;
        while let Some(count) = self.tree.get_mut(i) {
            change(count);
            i += i & i.wrapping_neg();
        }
    }

    /// How many marks there are before a place.
    pub(crate) fn before(&self, place: usize) -> usize {
        let earlier = self.groups[place / GROUP] & ((1 << (place % GROUP)) - 1);
        let mut count = earlier.count_ones() as usize;
        let mut i = place / GROUP;
        while i > 0 {
            count += self.tree[i];
            i &= i - 1;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn agree(marks: &Marks, expected: &[bool]) {
        let mut before = 0;
        for (place, marked) in expected.iter().enumerate() {
            assert_eq!(marks.before(place), before, "{place}");
            before += usize::from(*marked);
        }
        assert_eq!(marks.total(), before);
    }

    #[test]
    fn the_first_ones_are_marked() {
        for total in [0, 1, 63, 64, 65, 128, 700] {
            let marks = Marks::new(700, total);
            assert_eq!(marks.places(), 704);
            agree(&marks, &(0..704).map(|i| i < total).collect::<Vec<_>>());
        }
    }

    proptest! {
        #[test]
        fn agrees_with_counting_one_by_one(
            total in 0..500_usize,
            changes in prop::collection::vec(0..512_usize, 0..200),
        ) {
            let mut marks = Marks::new(512, total);
            let mut expected: Vec<_> = (0..512).map(|i| i < total).collect();
            for place in changes {
                if expected[place] {
                    marks.clear(place);
                } else {
                    marks.set(place);
                }
                expected[place] = !expected[place];
            }
            agree(&marks, &expected);
        }
    }
}
