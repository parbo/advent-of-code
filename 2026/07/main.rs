use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    iter::*,
};

use aoc::{Point, PointDisplay};
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};

#[derive(
    parse_display::Display,
    parse_display::FromStr,
    Debug,
    Clone,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
)]
enum Location {
    #[display("{0} is at {1},{2}")]
    At(String, i64, i64),
    #[display("{0} is {1},{2} from {3}")]
    From(String, i64, i64, String),
    #[display("{0} is between {1} and {2}")]
    Between(String, String, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Linear<T = i64> {
    coefficients: BTreeMap<String, T>,
    rhs: [T; 2],
}

type ParsedItem = Location;
type Parsed = Vec<ParsedItem>;

fn find(
    data: &HashMap<String, BTreeSet<Location>>,
    seen: &mut HashSet<String>,
    needle: &str,
) -> Option<Point> {
    if let Some(nls) = data.get(needle)
        && seen.insert(needle.to_string())
    {
        for nl in nls {
            if let Some(p) = match nl {
                Location::At(_, x, y) => Some([*x, *y]),
                Location::From(_, x, y, b) => {
                    find(data, seen, b).map(|bloc| [bloc[0] + x, bloc[1] + y])
                }
                Location::Between(_, a, b) => {
                    if let Some(aloc) = find(data, seen, a)
                        && let Some(bloc) = find(data, seen, b)
                    {
                        let minx = bloc[0].min(aloc[0]);
                        let maxx = bloc[0].max(aloc[0]);
                        let miny = bloc[1].min(aloc[1]);
                        let maxy = bloc[1].max(aloc[1]);
                        Some([minx + (maxx - minx) / 2, miny + (maxy - miny) / 2])
                    } else {
                        None
                    }
                }
            } {
                return Some(p);
            }
        }
    }
    None
}

fn add_loc(locmap: &mut HashMap<String, BTreeSet<Location>>, a: &str, loc: Location) {
    locmap
        .entry(a.to_string())
        .or_insert_with(BTreeSet::new)
        .insert(loc);
}

fn make_locmap(data: &Parsed) -> HashMap<String, BTreeSet<Location>> {
    let mut locmap = HashMap::new();
    for d in data {
        match d {
            Location::At(a, _, _) => {
                add_loc(&mut locmap, a, d.clone());
            }
            Location::From(a, x, y, b) => {
                add_loc(&mut locmap, a, d.clone());
            }
            Location::Between(a, _, _) => {
                add_loc(&mut locmap, a, d.clone());
            }
        };
    }
    locmap
}

fn make_linear(data: &Parsed) -> Vec<Linear> {
    let mut linear = Vec::new();
    for d in data {
        match d {
            Location::At(a, x, y) => {
                linear.push(Linear {
                    coefficients: BTreeMap::from([(a.clone(), 1)]),
                    rhs: [*x, *y],
                });
            }
            Location::From(a, x, y, b) => {
                linear.push(Linear {
                    coefficients: BTreeMap::from([(a.clone(), 1), (b.clone(), -1)]),
                    rhs: [*x, *y],
                });
            }
            Location::Between(a, b, c) => {
                linear.push(Linear {
                    coefficients: BTreeMap::from([
                        (a.clone(), 2),
                        (b.clone(), -1),
                        (c.clone(), -1),
                    ]),
                    rhs: [0, 0],
                });
            }
        };
    }
    linear
}

fn find1(locmap: &HashMap<String, BTreeSet<Location>>) -> PointDisplay {
    let mut seen = HashSet::new();
    find(&locmap, &mut seen, "SHOVEL").unwrap().into()
}

fn exact_rows(linear: &[Linear]) -> Vec<Linear<BigRational>> {
    linear
        .iter()
        .map(|row| Linear {
            coefficients: row
                .coefficients
                .iter()
                .map(|(name, value)| (name.clone(), BigRational::from_integer((*value).into())))
                .collect(),
            rhs: row.rhs.map(|value| BigRational::from_integer(value.into())),
        })
        .collect()
}

fn forward_eliminate(linear: &[Linear]) -> Vec<Linear<BigRational>> {
    let mut lm = exact_rows(linear);
    for row in &mut lm {
        row.coefficients.retain(|_, value| !value.is_zero());
    }
    //    dbg!(&lm);
    let mut columns = BTreeSet::new();
    linear
        .iter()
        .map(|x| x.coefficients.keys().cloned())
        .for_each(|x| columns.extend(x));
    let mut columns = columns.into_iter().collect::<Vec<_>>();
    columns.sort();
    // Do gaussian elimination
    // linear is a sparse representation of the augmented matrix
    let num_rows = lm.len();
    let mut col = 0;
    'rows: for i in 0..num_rows {
        loop {
            if col >= columns.len() {
                break 'rows;
            }
            // Maybe swap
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
            for axis in 0..2 {
                row.rhs[axis] -= &factor * &pivot.rhs[axis];
            }
        }
        col += 1;
    }

    lm
}

fn back_substitute(
    rows: &[Linear<BigRational>],
) -> Result<BTreeMap<String, [BigRational; 2]>, String> {
    // Each pivot is expressed in terms of any remaining free variables.
    // Keeping these terms lets them cancel in earlier equations.
    let mut expressions: BTreeMap<String, (BTreeMap<String, BigRational>, [BigRational; 2])> =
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
                for axis in 0..2 {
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

fn integer_point(name: &str, rhs: [BigRational; 2]) -> Result<Point, String> {
    if !rhs.iter().all(|value| value.is_integer()) {
        return Err(format!("Non-integer coordinates for {name}: {rhs:?}"));
    }
    let convert = |axis: usize| {
        rhs[axis]
            .to_integer()
            .to_i64()
            .ok_or_else(|| format!("Coordinate for {name} is outside i64 range"))
    };
    Ok([convert(0)?, convert(1)?])
}

fn find2(linear: &[Linear]) -> PointDisplay {
    let lm = forward_eliminate(linear);
    let solved = back_substitute(&lm).expect("Could not back-substitute the equations");
    let target = solved
        .get("X")
        .expect("X is not uniquely determined")
        .clone();
    integer_point("X", target)
        .expect("X must have integer coordinates")
        .into()
}

fn part1(data: &Parsed) -> PointDisplay {
    let locmap = make_locmap(data);
    find1(&locmap)
}

fn part2(data: &Parsed) -> PointDisplay {
    let linear = make_linear(data);
    find2(&linear)
}

fn parse(lines: &[String]) -> Parsed {
    lines.iter().map(|x| x.parse().unwrap()).collect()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equation(terms: &[(&str, i64)], rhs: Point) -> Linear {
        Linear {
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
                Linear {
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
        assert!(integer_point("A", expected).is_err());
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
        assert_eq!(integer_point("A", solved["A"].clone()).unwrap(), [1, 1]);
        assert_eq!(integer_point("B", solved["B"].clone()).unwrap(), [0, 0]);
    }

    #[test]
    fn part2_allows_unrelated_fractional_coordinates() {
        let data = parse(&[
            "A is at 0,0".into(),
            "B is at 1,3".into(),
            "C is between A and B".into(),
            "X is at 8,12".into(),
        ]);
        assert_eq!(part2(&data), PointDisplay([8, 12]));
    }

    #[test]
    fn part2_solves_a_small_system_with_an_unrelated_free_variable() {
        let data = parse(&[
            "B is at 2,4".into(),
            "X is between A and B".into(),
            "A is +6,+8 from X".into(),
            "G is +0,+0 from H".into(),
        ]);
        assert_eq!(part2(&data), PointDisplay([8, 12]));
    }

    fn example() -> Vec<String> {
        vec![
            "A is at 10606,13707".into(),
            "B is +17,-161 from A".into(),
            "C is -91,+60 from D".into(),
            "E is at 10379,13888".into(),
            "G is +0,-0 from H".into(),
            "SHOVEL is between F and C".into(),
            "F is at 9960,13817".into(),
            "D is between E and B".into(),
        ]
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), aoc::PointDisplay([10185, 13797]));
    }
}
