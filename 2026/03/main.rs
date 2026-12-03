use std::{
    collections::{HashMap, HashSet},
    iter::*,
};

use aoc::{point_add, Grid, GridDrawer};

type ParsedItem = Vec<char>;
type Parsed = Vec<ParsedItem>;

fn rotate(v: aoc::Point) -> aoc::Point {
    [v[1], -v[0]]
}

fn make_square(v: aoc::Point) -> [aoc::Point; 4] {
    let a = v;
    let b = point_add(rotate(v), a);
    let c = point_add(rotate(rotate(v)), b);
    let d = point_add(rotate(rotate(rotate(v))), c);
    [a, b, c, d]
}

fn part1(data: &Parsed) -> i64 {
    let (tl, br) = data.extents();
    let mx = ((br[0] - tl[0]).abs()).max((br[1] - tl[1]).abs());
    let mut squares = 0;
    data.points().for_each(|x| {
        for w in 1..=mx {
            let corners = [
                [x[0], x[1]],
                [x[0] + w, x[1]],
                [x[0], x[1] + w],
                [x[0] + w, x[1] + w],
            ];
            let is_square = corners
                .iter()
                .map(|p| data.get_value(*p))
                .all(|c| c == Some('#'));
            if is_square {
                squares += 1;
            }
        }
    });
    squares
}

fn part2(data: &Parsed) -> i64 {
    for v in [[4, 0], [3, 1], [2, 2], [1, 3]] {
        let s = make_square(v);
        let mut g = HashMap::new();
        for p in s {
            g.insert(p, '#');
        }
        let mut gd = aoc::PrintGridDrawer::new(|c| c);
        gd.draw(&g);
        println!();
    }
    let (tl, br) = data.extents();
    let mx = ((br[0] - tl[0]).abs()).max((br[1] - tl[1]).abs());
    let mut squares = HashSet::new();
    data.points().for_each(|x| {
        for w in 1..=mx {
            for ww in 0..w {
                let corners = make_square([ww, w - ww]);
                let corners = [
                    point_add(corners[0], x),
                    point_add(corners[1], x),
                    point_add(corners[2], x),
                    point_add(corners[3], x),
                ];
                let is_square = corners
                    .iter()
                    .map(|p| data.get_value(*p))
                    .all(|c| c == Some('#'));
                if is_square {
                    squares.insert(corners);
                }
            }
        }
    });
    squares.len() as i64
}

fn parse(lines: &[String]) -> Parsed {
    aoc::parse_grid(lines)
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<String> {
        vec![
            "#...#".into(),
            ".....".into(),
            ".....".into(),
            ".....".into(),
            "#...#".into(),
        ]
    }

    fn example2() -> Vec<String> {
        vec![
            "#####".into(),
            "#####".into(),
            "#####".into(),
            "#####".into(),
            "#####".into(),
        ]
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), 1);
        assert_eq!(part1(&parse(&example2())), 30);
    }
}
