use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
    iter::*,
};

use aoc::{DIRECTIONS, Grid, Point, point_add};

type ParsedItem = Vec<Vec<char>>;
type Parsed = Vec<ParsedItem>;

fn split_grid(g: &ParsedItem) -> Vec<ParsedItem> {
    let (min, max) = g.extents();
    let splits = (min[0]..=max[0])
        .filter(|x| (min[1]..=max[1]).all(|y| g.get_value([*x, y]) == Some('#')))
        .collect::<Vec<i64>>();
    let mut gs = vec![];
    for w in splits.windows(2) {
        let start = w[0];
        let end = w[1];
        let mut gg = vec![vec!['#'; (end + 1 - start) as usize]; g.len()];
        gg.blit_rect([0, 0], g, [start, 0], [end, g.len() as i64]);
        gs.push(gg);
    }
    gs
}

fn solve(gg: &ParsedItem) -> i64 {
    let start = gg.points().find(|p| gg.get_value(*p) == Some('@')).unwrap();
    let goal = gg.points().find(|p| gg.get_value(*p) == Some('S')).unwrap();
    let (_cost, path) =
        aoc::astar_grid(gg, |_p, v| *v != '#', |_, _, _, _| Some(1), start, goal).unwrap();
    (path.len() - 1) as i64
}

fn part1(data: &Parsed) -> i64 {
    data.iter()
        .map(|g| split_grid(g).iter().map(solve).sum::<i64>())
        .product()
}

fn broadcast(grid: &ParsedItem) -> i64 {
    let robots = grid
        .points()
        .filter(|p| grid.get_value(*p) == Some('@'))
        .collect::<Vec<_>>();
    let shelters = grid
        .points()
        .filter(|p| grid.get_value(*p) == Some('S'))
        .collect::<Vec<_>>();
    let score = |rs: &[Point]| {
        rs.iter()
            .map(|r| {
                shelters
                    .iter()
                    .map(|s| aoc::manhattan(*r, *s))
                    .min()
                    .unwrap()
            })
            .sum::<i64>()
    };
    let mut todo = BinaryHeap::from([Reverse((score(&robots), robots, vec![]))]);
    let mut seen = HashSet::new();
    let mut best = i64::MAX;
    while let Some(Reverse((s, rs, instr))) = todo.pop() {
        // dbg!(&rs, &instr);
        // dbg!(instr.len());
        if rs.iter().all(|p| grid.get_value(*p) == Some('S')) {
            // dbg!(&rs, &instr);
            dbg!(instr.len());
            let ns = instr.len() as i64;
            if ns < best {
                best = ns;
            }
        }
        if s > best {
            break;
        }
        for d in DIRECTIONS {
            let new_robots = rs
                .iter()
                .map(|p| {
                    let np = point_add(*p, d);
                    if grid.get_value(np) == Some('#') {
                        *p
                    } else {
                        np
                    }
                })
                .collect::<Vec<_>>();
            if seen.insert(new_robots.clone()) {
                let mut new_instr = instr.clone();
                new_instr.push(d);
                todo.push(Reverse((score(&new_robots), new_robots, new_instr)));
            }
        }
    }
    best
}

fn part2(data: &Parsed) -> i64 {
    data.iter().map(broadcast).product()
}

fn parse(lines: &[String]) -> Parsed {
    aoc::split_by_empty_line(lines)
        .iter()
        .map(aoc::parse_grid)
        .collect()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<String> {
        let s = include_str!("example.txt");
        s.lines().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), 48384);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(&example())), 21 * 16 * 34);
    }
}
