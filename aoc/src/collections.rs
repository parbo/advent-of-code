//! Collection types and frequency counting helpers.

pub use ahash::{AHashMap, AHashSet};
pub use counter::Counter;
pub use fnv::{FnvHashMap, FnvHashSet};
pub use rustc_hash::{FxHashMap, FxHashSet};
pub use smallvec::{smallvec, SmallVec};
use std::collections::{BTreeMap, HashMap};

pub fn count_hashed<'a, I, J>(items: I) -> HashMap<J, usize>
where
    I: IntoIterator<Item = &'a J>,
    J: Eq + Clone + std::hash::Hash + std::cmp::Eq + 'a,
{
    let mut counts = HashMap::new();
    items
        .into_iter()
        .for_each(|x| *counts.entry(x.clone()).or_insert(0) += 1);
    counts
}

pub fn count<'a, I, J>(items: I) -> BTreeMap<J, usize>
where
    I: IntoIterator<Item = &'a J>,
    J: Eq + Ord + Clone + std::cmp::Eq + std::cmp::Ord + 'a,
{
    let mut counts = BTreeMap::new();
    items
        .into_iter()
        .for_each(|x| *counts.entry(x.clone()).or_insert(0) += 1);
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count() {
        let t = vec!["a", "a", "b", "c", "a", "b"];
        let ch = count_hashed(&t);
        assert_eq!(ch.len(), 3);
        assert_eq!(ch.get("a"), Some(&3));
        assert_eq!(ch.get("b"), Some(&2));
        assert_eq!(ch.get("c"), Some(&1));
        assert_eq!(ch.get("d"), None);

        let c = count(&t);
        assert_eq!(c.len(), 3);
        assert_eq!(c.get("a"), Some(&3));
        assert_eq!(c.get("b"), Some(&2));
        assert_eq!(c.get("c"), Some(&1));
        assert_eq!(c.get("d"), None);
    }
}
