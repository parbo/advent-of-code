//! Exact Gaussian elimination for sparse linear systems.
//!
//! Variable keys define the column order. Multiple right-hand sides share the
//! same coefficients, so coordinate systems can be solved in a single pass.

pub use num::rational::BigRational;
use num::{BigInt, Zero};
use std::collections::{BTreeMap, BTreeSet};

/// One sparse equation with `N` right-hand sides.
///
/// Each entry in `rhs` uses the same coefficients. Missing coefficients are zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinearEquation<K = String, T = i64, const N: usize = 1> {
    pub coefficients: BTreeMap<K, T>,
    pub rhs: [T; N],
}

/// Solve integer-coefficient equations using exact rational Gaussian elimination.
///
/// Keys may be any ordered, cloneable type; coefficients and right-hand sides
/// may be any cloneable integer type convertible to [`BigInt`]. Results use
/// arbitrary-precision rationals, with no rounding or fixed-width overflow.
/// Only variables uniquely determined by the equations are returned. Free
/// variables and variables depending on them are omitted. An inconsistent
/// system is an error.
///
/// ```
/// use std::collections::BTreeMap;
/// use aoc::{LinearEquation, solve_linear_system};
///
/// let equations = [
///     LinearEquation { coefficients: BTreeMap::from([('a', 1), ('b', 1)]), rhs: [7] },
///     LinearEquation { coefficients: BTreeMap::from([('b', 1)]), rhs: [4] },
/// ];
/// let solved = solve_linear_system(&equations).unwrap();
/// assert_eq!(solved[&'a'][0].to_integer(), 3.into());
/// ```
pub fn solve_linear_system<K: Ord + Clone, T: Clone + Into<BigInt>, const N: usize>(
    equations: &[LinearEquation<K, T, N>],
) -> Result<BTreeMap<K, [BigRational; N]>, String> {
    back_substitute(&forward_eliminate(equations))
}

fn exact_rows<K: Ord + Clone, T: Clone + Into<BigInt>, const N: usize>(
    linear: &[LinearEquation<K, T, N>],
) -> Vec<LinearEquation<K, BigRational, N>> {
    linear
        .iter()
        .map(|row| LinearEquation {
            coefficients: row
                .coefficients
                .iter()
                .map(|(name, value)| {
                    (
                        name.clone(),
                        BigRational::from_integer(value.clone().into()),
                    )
                })
                .collect(),
            rhs: row
                .rhs
                .clone()
                .map(|value| BigRational::from_integer(value.into())),
        })
        .collect()
}

fn forward_eliminate<K: Ord + Clone, T: Clone + Into<BigInt>, const N: usize>(
    linear: &[LinearEquation<K, T, N>],
) -> Vec<LinearEquation<K, BigRational, N>> {
    let mut lm = exact_rows(linear);
    for row in &mut lm {
        row.coefficients.retain(|_, value| !value.is_zero());
    }
    let mut columns = BTreeSet::new();
    linear
        .iter()
        .map(|x| x.coefficients.keys().cloned())
        .for_each(|x| columns.extend(x));
    let columns = columns.into_iter().collect::<Vec<_>>();
    let num_rows = lm.len();
    let mut col = 0;
    'rows: for i in 0..num_rows {
        loop {
            if col >= columns.len() {
                break 'rows;
            }
            // Find an unused row with a nonzero coefficient in this column.
            let mut r = i;
            while r < lm.len()
                && lm[r]
                    .coefficients
                    .get(&columns[col])
                    .is_none_or(|value| value.is_zero())
            {
                r += 1;
            }
            if r < lm.len() {
                lm.swap(i, r);
                break;
            } else {
                col += 1;
            }
        }
        let c = &columns[col];
        let num = lm[i].coefficients.get(c).unwrap().clone();
        // Normalize the pivot to 1 before eliminating the column below it.
        for value in lm[i].coefficients.values_mut() {
            *value /= &num;
        }
        for value in &mut lm[i].rhs {
            *value /= &num;
        }
        let (upper, lower) = lm.split_at_mut(i + 1);
        let pivot = &upper[i];
        for row in lower {
            let Some(factor) = row.coefficients.get(c).cloned() else {
                continue;
            };
            for (name, value) in &pivot.coefficients {
                *row.coefficients.entry(name.clone()).or_default() -= &factor * value;
            }
            row.coefficients.retain(|_, value| !value.is_zero());
            for axis in 0..N {
                row.rhs[axis] -= &factor * &pivot.rhs[axis];
            }
        }
        col += 1;
    }

    lm
}

fn back_substitute<K: Ord + Clone, const N: usize>(
    rows: &[LinearEquation<K, BigRational, N>],
) -> Result<BTreeMap<K, [BigRational; N]>, String> {
    // Each pivot is expressed in terms of any remaining free variables.
    // Keeping these terms lets them cancel in earlier equations.
    let mut expressions: BTreeMap<K, (BTreeMap<K, BigRational>, [BigRational; N])> =
        BTreeMap::new();
    for row in rows.iter().rev() {
        let mut terms = row
            .coefficients
            .iter()
            .filter(|(_, value)| !value.is_zero());
        let Some((pivot, coefficient)) = terms.next() else {
            if row.rhs.iter().any(|value| !value.is_zero()) {
                return Err(format!("Inconsistent equation: 0 = {:?}", row.rhs));
            }
            continue;
        };

        let mut rhs = row.rhs.clone();
        let mut free = BTreeMap::new();
        for (name, value) in terms {
            if let Some((dependencies, known_rhs)) = expressions.get(name) {
                for axis in 0..N {
                    rhs[axis] -= value * &known_rhs[axis];
                }
                for (dependency, factor) in dependencies {
                    *free
                        .entry(dependency.clone())
                        .or_insert_with(BigRational::zero) -= value * factor;
                }
            } else {
                // This variable has no pivot, so its value remains free.
                *free.entry(name.clone()).or_insert_with(BigRational::zero) -= value;
            }
        }
        for value in &mut rhs {
            *value /= coefficient;
        }
        free.retain(|_, value| !value.is_zero());
        for value in free.values_mut() {
            *value /= coefficient;
        }
        expressions.insert(pivot.clone(), (free, rhs));
    }

    let mut solved = BTreeMap::new();
    for (name, (dependencies, rhs)) in expressions {
        if !dependencies.is_empty() {
            continue;
        }
        solved.insert(name, rhs);
    }
    Ok(solved)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equation(terms: &[(&str, i64)], rhs: [i64; 2]) -> LinearEquation<String, i64, 2> {
        LinearEquation {
            coefficients: terms
                .iter()
                .map(|(name, value)| (name.to_string(), *value))
                .collect(),
            rhs,
        }
    }

    #[test]
    fn forward_elimination_cancels_pivot_and_introduces_terms() {
        let rows = vec![
            equation(&[("A", 2), ("B", 1)], [7, 11]),
            equation(&[("A", 3)], [6, 9]),
        ];
        assert_eq!(
            forward_eliminate(&rows),
            vec![
                LinearEquation {
                    coefficients: BTreeMap::from([
                        ("A".into(), BigRational::from_integer(1.into())),
                        ("B".into(), BigRational::new(1.into(), 2.into())),
                    ]),
                    rhs: [
                        BigRational::new(7.into(), 2.into()),
                        BigRational::new(11.into(), 2.into())
                    ],
                },
                exact_rows(&[equation(&[("B", 1)], [3, 5])]).remove(0),
            ]
        );
    }

    #[test]
    fn forward_elimination_handles_redundant_rows() {
        let rows = vec![
            equation(&[("A", 1)], [3, 5]),
            equation(&[("B", 1)], [4, 6]),
            equation(&[("A", 1), ("B", 1)], [7, 11]),
        ];
        assert_eq!(
            forward_eliminate(&rows),
            exact_rows(&[rows[0].clone(), rows[1].clone(), equation(&[], [0, 0])])
        );
    }

    #[test]
    fn forward_elimination_skips_zero_columns_and_swaps_rows() {
        let rows = vec![
            equation(&[("A", 0), ("B", 0)], [0, 0]),
            equation(&[("A", 0), ("B", 2)], [8, 12]),
        ];
        assert_eq!(
            forward_eliminate(&rows),
            exact_rows(&[equation(&[("B", 1)], [4, 6]), equation(&[], [0, 0])])
        );
    }

    #[test]
    fn back_substitution_solves_both_coordinates() {
        let rows = vec![
            equation(&[("A", 2), ("B", 3)], [16, 22]),
            equation(&[("B", -2)], [-4, -8]),
            equation(&[], [0, 0]),
        ];
        assert_eq!(
            back_substitute(&exact_rows(&rows)).unwrap(),
            BTreeMap::from([
                (
                    "A".into(),
                    [5, 5].map(|v| BigRational::from_integer(v.into()))
                ),
                (
                    "B".into(),
                    [2, 4].map(|v| BigRational::from_integer(v.into()))
                ),
            ])
        );
    }

    #[test]
    fn back_substitution_cancels_free_dependencies() {
        let rows = vec![
            equation(&[("A", 1), ("B", 1), ("C", -1)], [3, 5]),
            equation(&[("B", 2), ("C", -2)], [0, 0]),
        ];
        assert_eq!(
            back_substitute(&exact_rows(&rows)).unwrap(),
            BTreeMap::from([(
                "A".into(),
                [3, 5].map(|v| BigRational::from_integer(v.into()))
            ),])
        );
    }

    #[test]
    fn back_substitution_rejects_inconsistency() {
        assert!(back_substitute(&exact_rows(&[equation(&[], [0, 1])])).is_err());
    }

    #[test]
    fn back_substitution_preserves_fractional_coordinates() {
        let rows = vec![
            equation(&[("A", 2), ("B", -2)], [0, 0]),
            equation(&[("B", 2)], [4, 3]),
        ];
        let solved = back_substitute(&exact_rows(&rows)).unwrap();
        let expected = [
            BigRational::from_integer(2.into()),
            BigRational::new(3.into(), 2.into()),
        ];
        assert_eq!(solved["A"], expected);
        assert_eq!(solved["B"], expected);
    }

    #[test]
    fn elimination_handles_intermediates_larger_than_i64() {
        let scale = i64::MAX;
        let rows = vec![
            equation(&[("A", scale), ("B", 1)], [scale, scale]),
            equation(&[("A", scale - 1), ("B", 1)], [scale - 1, scale - 1]),
        ];
        let eliminated = forward_eliminate(&rows);
        let solved = back_substitute(&eliminated).unwrap();
        assert_eq!(
            solved["A"],
            [1, 1].map(|v| BigRational::from_integer(v.into()))
        );
        assert_eq!(
            solved["B"],
            [0, 0].map(|v| BigRational::from_integer(v.into()))
        );
    }

    #[test]
    fn solves_scalar_equations_with_numeric_keys() {
        let rows = [
            LinearEquation {
                coefficients: BTreeMap::from([(0usize, 2i32), (1, 1)]),
                rhs: [5],
            },
            LinearEquation {
                coefficients: BTreeMap::from([(1usize, 2i32)]),
                rhs: [3],
            },
        ];
        let solved = solve_linear_system(&rows).unwrap();
        assert_eq!(solved[&0][0], BigRational::new(7.into(), 4.into()));
        assert_eq!(solved[&1][0], BigRational::new(3.into(), 2.into()));
    }

    #[test]
    fn solves_three_right_hand_sides() {
        let rows = [LinearEquation {
            coefficients: BTreeMap::from([('a', 2)]),
            rhs: [2, 4, 6],
        }];
        assert_eq!(
            solve_linear_system(&rows).unwrap()[&'a'],
            [1, 2, 3].map(|v| BigRational::from_integer(v.into()))
        );
    }

    #[test]
    fn empty_and_inconsistent_systems() {
        let empty: [LinearEquation; 0] = [];
        assert!(solve_linear_system(&empty).unwrap().is_empty());
        let rows = [equation(&[("A", 1)], [1, 1]), equation(&[("A", 1)], [1, 2])];
        assert!(solve_linear_system(&rows).is_err());
    }
}
