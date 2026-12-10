//! Shortest-path search over arbitrary states, without an explicit graph.

use crate::collections::FxHashMap;
use num::Zero;
use std::{cmp::Reverse, collections::BinaryHeap, hash::Hash};

struct SearchNode<S, C> {
    state: S,
    cost: C,
    parent: Option<usize>,
}

/// Finds a shortest path using A*.
///
/// `successors` yields `(next_state, edge_cost)` pairs. `heuristic` estimates
/// the remaining cost from a state to a goal. To guarantee a shortest path,
/// the heuristic must never overestimate the remaining cost and must be zero
/// at goals. An inconsistent heuristic is supported: states are reopened when
/// a cheaper route is found. Use [`dijkstra`] if you have no heuristic.
///
/// Returns the total edge cost and the path, including the start and goal,
/// or `None` if the reachable states are exhausted without finding a goal.
/// States need not implement `Ord`. Costs must be ordered, support addition
/// and zero (for example, `u64` or `i64`), and all cost sums must fit the type.
///
/// ```
/// use aoc::astar;
///
/// let (cost, path) = astar(
///     0u32,
///     |&state| state == 6,
///     |&state| (1..=2).filter_map(move |step| {
///         (state + step <= 6).then_some((state + step, 1u32))
///     }),
///     |&state| (6 - state).div_ceil(2),
/// ).unwrap();
/// assert_eq!(cost, 3);
/// assert_eq!(path, [0, 2, 4, 6]);
/// ```
///
/// # Panics
///
/// Panics if a generated edge has a negative cost.
pub fn astar<S, C, I>(
    start: S,
    mut is_goal: impl FnMut(&S) -> bool,
    mut successors: impl FnMut(&S) -> I,
    mut heuristic: impl FnMut(&S) -> C,
) -> Option<(C, Vec<S>)>
where
    S: Clone + Eq + Hash,
    C: Copy + Ord + Zero,
    I: IntoIterator<Item = (S, C)>,
{
    let zero = C::zero();
    let mut frontier = BinaryHeap::from([Reverse((heuristic(&start), 0usize))]);
    let mut best = FxHashMap::default();
    best.insert(start.clone(), 0usize);
    let mut nodes = vec![SearchNode {
        state: start,
        cost: zero,
        parent: None,
    }];

    while let Some(Reverse((_, index))) = frontier.pop() {
        let current = &nodes[index];
        // An improved route leaves the previous queue entry obsolete.
        if best[&current.state] != index {
            continue;
        }
        let cost = current.cost;
        if is_goal(&current.state) {
            let mut path = Vec::new();
            let mut cursor = Some(index);
            while let Some(index) = cursor {
                path.push(nodes[index].state.clone());
                cursor = nodes[index].parent;
            }
            path.reverse();
            return Some((cost, path));
        }

        for (next, edge_cost) in successors(&nodes[index].state) {
            assert!(edge_cost >= zero, "edge costs must be nonnegative");
            let next_cost = cost + edge_cost;
            if best
                .get(&next)
                .is_some_and(|&previous| nodes[previous].cost <= next_cost)
            {
                continue;
            }

            let estimate = next_cost + heuristic(&next);
            let next_index = nodes.len();
            best.insert(next.clone(), next_index);
            nodes.push(SearchNode {
                state: next,
                cost: next_cost,
                parent: Some(index),
            });
            // The index breaks ties, so states themselves need no ordering.
            frontier.push(Reverse((estimate, next_index)));
        }
    }
    None
}

/// Finds a shortest path using Dijkstra's algorithm (A* with a zero heuristic).
///
/// `successors` yields `(next_state, edge_cost)` pairs with nonnegative costs.
/// Returns the total cost and the path including both endpoints, or `None` if
/// no goal is reachable. All cost sums must fit the cost type.
///
/// ```
/// use aoc::dijkstra;
///
/// let result = dijkstra(
///     'A',
///     |&state| state == 'C',
///     |&state| match state {
///         'A' => vec![('B', 2u64), ('C', 9)],
///         'B' => vec![('C', 3)],
///         _ => vec![],
///     },
/// );
/// assert_eq!(result, Some((5, vec!['A', 'B', 'C'])));
/// ```
///
/// # Panics
///
/// Panics if a generated edge has a negative cost.
pub fn dijkstra<S, C, I>(
    start: S,
    is_goal: impl FnMut(&S) -> bool,
    successors: impl FnMut(&S) -> I,
) -> Option<(C, Vec<S>)>
where
    S: Clone + Eq + Hash,
    C: Copy + Ord + Zero,
    I: IntoIterator<Item = (S, C)>,
{
    astar(start, is_goal, successors, |_| C::zero())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn improves_routes_and_skips_stale_entries() {
        let mut expansions = [0; 3];
        let result = dijkstra(
            0usize,
            |&state| state == 3,
            |&state| {
                expansions[state] += 1;
                match state {
                    0 => vec![(1, 10u32), (2, 1)],
                    2 => vec![(1, 1)],
                    _ => vec![],
                }
            },
        );
        assert_eq!(result, None);
        assert_eq!(expansions, [1, 1, 1]);
    }

    #[test]
    fn reopens_states_with_an_admissible_inconsistent_heuristic() {
        let result = astar(
            'S',
            |&state| state == 'G',
            |&state| match state {
                'S' => vec![('A', 3i64), ('B', 1)],
                'B' => vec![('A', 1)],
                'A' => vec![('G', 3)],
                _ => vec![],
            },
            |&state| if state == 'B' { 4 } else { 0 },
        );
        assert_eq!(result, Some((5, vec!['S', 'B', 'A', 'G'])));
    }

    #[test]
    fn states_need_no_ordering() {
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        struct State(u8);

        let result = dijkstra(
            State(0),
            |state| state.0 == 2,
            |state| {
                let value = state.0;
                (value < 2).then_some((State(value + 1), 1u32))
            },
        );
        assert_eq!(result, Some((2, vec![State(0), State(1), State(2)])));
    }

    #[test]
    fn start_can_already_be_a_goal() {
        let result = dijkstra(
            42,
            |&state| state == 42,
            |_| -> Vec<(i32, u32)> { panic!("a goal should not be expanded") },
        );
        assert_eq!(result, Some((0, vec![42])));
    }

    #[test]
    fn zero_cost_cycles_do_not_prevent_finding_a_goal() {
        let result = dijkstra(
            0u8,
            |&state| state == 2,
            |&state| match state {
                0 => vec![(1, 0u32), (2, 5)],
                1 => vec![(0, 0), (2, 2)],
                _ => vec![],
            },
        );
        assert_eq!(result, Some((2, vec![0, 1, 2])));
    }

    #[test]
    #[should_panic(expected = "edge costs must be nonnegative")]
    fn rejects_negative_edges() {
        dijkstra(0, |&state| state == 1, |_| [(1, -1i64)]);
    }
}
