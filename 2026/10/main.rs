use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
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
    let rooms = split_grid(grid);
    let (robots, shelters): (Vec<_>, Vec<_>) = rooms
        .iter()
        .map(|room| {
            (
                room.points()
                    .find(|p| room.get_value(*p) == Some('@'))
                    .unwrap(),
                room.points()
                    .find(|p| room.get_value(*p) == Some('S'))
                    .unwrap(),
            )
        })
        .unzip();
    // Each broadcast moves every robot at most one step. The largest distance
    // to its own shelter is therefore a lower bound on broadcasts remaining.
    let score = |rs: &[Point]| {
        rs.iter()
            .zip(&shelters)
            .map(|(r, s)| aoc::manhattan(*r, *s))
            .max()
            .unwrap()
    };
    let mut costs = HashMap::from([(robots.clone(), 0)]);
    let mut todo = BinaryHeap::from([Reverse((score(&robots), 0, robots))]);
    while let Some(Reverse((_, cost, rs))) = todo.pop() {
        if cost != costs[&rs] {
            continue;
        }
        if rs == shelters {
            return cost;
        }
        for d in DIRECTIONS {
            let new_robots = rs
                .iter()
                .zip(&rooms)
                .map(|(p, room)| {
                    let np = point_add(*p, d);
                    match room.get_value(np) {
                        Some(v) if v != '#' => np,
                        _ => *p,
                    }
                })
                .collect::<Vec<_>>();
            let new_cost = cost + 1;
            let best_cost = costs.entry(new_robots.clone()).or_insert(i64::MAX);
            if new_cost < *best_cost {
                *best_cost = new_cost;
                todo.push(Reverse((
                    score(&new_robots) + new_cost,
                    new_cost,
                    new_robots,
                )));
            }
        }
    }
    panic!("No broadcast sequence reaches all shelters")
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

    #[test]
    fn test_broadcast_examples() {
        let lengths = parse(&example()).iter().map(broadcast).collect::<Vec<_>>();
        assert_eq!(lengths, [21, 16, 34]);
    }
}
