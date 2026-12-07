use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    iter::*,
};

use aoc::{BigRational, LinearEquation, Point, PointDisplay, solve_linear_system};
use num_traits::ToPrimitive;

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

type Linear = LinearEquation<String, i64, 2>;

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
    locmap.entry(a.to_string()).or_default().insert(loc);
}

fn make_locmap(data: &Parsed) -> HashMap<String, BTreeSet<Location>> {
    let mut locmap = HashMap::new();
    for d in data {
        match d {
            Location::At(a, _, _) => {
                add_loc(&mut locmap, a, d.clone());
            }
            Location::From(a, _x, _y, _b) => {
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

fn part1(data: &Parsed) -> PointDisplay {
    let locmap = make_locmap(data);
    let mut seen = HashSet::new();
    find(&locmap, &mut seen, "SHOVEL").unwrap().into()
}

fn part2(data: &Parsed) -> PointDisplay {
    let linear = make_linear(data);
    let solved = solve_linear_system(&linear).expect("Could not solve the equations");
    let target = solved
        .get("X")
        .expect("X is not uniquely determined")
        .clone();
    integer_point("X", target)
        .expect("X must have integer coordinates")
        .into()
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

    #[test]
    fn integer_coordinates_are_checked_without_rounding() {
        let fractional = [
            BigRational::from_integer(2.into()),
            BigRational::new(3.into(), 2.into()),
        ];
        assert!(integer_point("A", fractional).is_err());
        let too_large = BigRational::from_integer(num_traits::One::one())
            + BigRational::from_integer(i64::MAX.into());
        assert!(integer_point("A", [too_large.clone(), too_large]).is_err());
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
