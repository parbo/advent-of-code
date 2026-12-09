use std::{
    collections::{BinaryHeap, HashSet},
    iter::*,
};

use aoc::{EAST, Grid, GridDrawer, NORTH, Point, SOUTH, WEST, point_add};

// #[derive(parse_display::Display, parse_display::FromStr, Debug, Clone, PartialEq, Eq, Hash)]
// #[display("{thing}: {al}-{ah} or {bl}-{bh}")]
// struct Rule {
//     thing: String,
//     al: i64,
//     ah: i64,
//     bl: i64,
//     bh: i64,
// }

type ParsedItem = Vec<char>;
type Parsed = Vec<ParsedItem>;

fn connectable(c: char, dir: Point) -> bool {
    match dir {
        NORTH => ['|', '7', 'F'].contains(&c),
        EAST => ['-', '7', 'J'].contains(&c),
        SOUTH => ['|', 'L', 'J'].contains(&c),
        WEST => ['-', 'F', 'L'].contains(&c),
        _ => panic!(),
    }
}

fn unconnectable(c: char, dir: Point) -> bool {
    match dir {
        NORTH => ['#', 'L', 'J', '-'].contains(&c),
        EAST => ['#', 'L', 'F', '|'].contains(&c),
        SOUTH => ['#', 'F', '7', '-'].contains(&c),
        WEST => ['#', 'J', '7', '|'].contains(&c),
        _ => panic!(),
    }
}

fn cost(data: &Parsed) -> i64 {
    let mut tot = 0;
    for p in data.points() {
        let c = match data.get_value(p) {
            Some('#') => 0,
            Some('.') => 0,
            Some('|') => 2,
            Some('-') => 3,
            Some('F') => 5,
            Some('7') => 7,
            Some('L') => 11,
            Some('J') => 13,
            _ => panic!(),
        };
        tot += c * (1 + p[1] + 1000 * p[0]);
    }
    tot
}

fn deduce(data: &Parsed) -> Parsed {
    let mut g = data.clone();
    // let mut gd = aoc::PrintGridDrawer::new(|c| c);
    loop {
        let mut changed = false;
        for p in g.points() {
            if let Some('.') = g.get_value(p) {
                let v = (
                    g.get_value(point_add(p, NORTH)),
                    g.get_value(point_add(p, EAST)),
                    g.get_value(point_add(p, SOUTH)),
                    g.get_value(point_add(p, WEST)),
                );
                if let Some(c) = match v {
                    (None, None, Some(_), Some(_)) => Some('7'),
                    (None, Some(x), Some(_), Some(_)) if unconnectable(x, EAST) => Some('7'),
                    (Some(x), None, Some(_), Some(_)) if unconnectable(x, NORTH) => Some('7'),
                    (Some(x), Some(y), Some(_), Some(_))
                        if unconnectable(x, NORTH) && unconnectable(y, EAST) =>
                    {
                        Some('7')
                    }
                    (Some(_), None, None, Some(_)) => Some('J'),
                    (Some(_), Some(x), None, Some(_)) if unconnectable(x, EAST) => Some('J'),
                    (Some(_), None, Some(x), Some(_)) if unconnectable(x, SOUTH) => Some('J'),
                    (Some(_), Some(x), Some(y), Some(_))
                        if unconnectable(x, EAST) && unconnectable(y, SOUTH) =>
                    {
                        Some('J')
                    }
                    (Some(_), Some(_), None, None) => Some('L'),
                    (Some(_), Some(_), Some(x), None) if unconnectable(x, SOUTH) => Some('L'),
                    (Some(_), Some(_), None, Some(x)) if unconnectable(x, WEST) => Some('L'),
                    (Some(_), Some(_), Some(y), Some(x))
                        if unconnectable(y, SOUTH) && unconnectable(x, WEST) =>
                    {
                        Some('L')
                    }
                    (None, Some(_), Some(_), None) => Some('F'),
                    (Some(x), Some(_), Some(_), None) if unconnectable(x, NORTH) => Some('F'),
                    (None, Some(_), Some(_), Some(x)) if unconnectable(x, WEST) => Some('F'),
                    (Some(y), Some(_), Some(_), Some(x))
                        if unconnectable(y, NORTH) && unconnectable(x, WEST) =>
                    {
                        Some('F')
                    }
                    (Some(x), _, Some(y), _)
                        if unconnectable(x, NORTH) && unconnectable(y, SOUTH) =>
                    {
                        Some('-')
                    }
                    (None, _, Some(y), _) if unconnectable(y, SOUTH) => Some('-'),
                    (Some(x), _, None, _) if unconnectable(x, NORTH) => Some('-'),
                    (_, Some(x), _, Some(y))
                        if unconnectable(x, EAST) && unconnectable(y, WEST) =>
                    {
                        Some('|')
                    }
                    (_, None, _, Some(y)) if unconnectable(y, WEST) => Some('|'),
                    (_, Some(x), _, None) if unconnectable(x, EAST) => Some('|'),
                    (Some(x), Some(y), _, _) if connectable(x, NORTH) && connectable(y, EAST) => {
                        Some('L')
                    }
                    (_, Some(x), Some(y), _) if connectable(x, EAST) && connectable(y, SOUTH) => {
                        Some('F')
                    }
                    (_, _, Some(x), Some(y)) if connectable(x, SOUTH) && connectable(y, WEST) => {
                        Some('7')
                    }
                    (Some(x), _, _, Some(y)) if connectable(x, NORTH) && connectable(y, WEST) => {
                        Some('J')
                    }
                    (_, Some(x), _, Some(y)) if connectable(x, EAST) && connectable(y, WEST) => {
                        Some('-')
                    }
                    (Some(x), _, Some(y), _) if connectable(x, NORTH) && connectable(y, SOUTH) => {
                        Some('|')
                    }
                    _ => None,
                } {
                    g.set_value(p, c);
                    // gd.draw(&g);
                    // println!();
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    g
}

fn part1(data: &Parsed) -> i64 {
    let g = deduce(data);
    cost(&g)
}

fn walk(data: &Parsed, start: Point, p: Point, dir: Point, d: i64) -> Option<(i64, Point)> {
    if let Some(v) = data.get_value(p) {
        if start == p {
            if connectable(v, dir) {
                Some((d, p))
            } else {
                None
            }
        } else if let Some(nd) = match (v, dir) {
            ('.', _) => None,
            ('#', _) => return None,
            ('F', NORTH) => Some(EAST),
            ('F', WEST) => Some(SOUTH),
            ('J', EAST) => Some(NORTH),
            ('J', SOUTH) => Some(WEST),
            ('L', WEST) => Some(NORTH),
            ('L', SOUTH) => Some(EAST),
            ('7', EAST) => Some(SOUTH),
            ('7', NORTH) => Some(WEST),
            ('|', SOUTH) => Some(SOUTH),
            ('|', NORTH) => Some(NORTH),
            ('-', EAST) => Some(EAST),
            ('-', WEST) => Some(WEST),
            _ => None,
        } {
            walk(data, start, point_add(p, nd), nd, d + 1)
        } else {
            Some((d, p))
        }
    } else {
        None
    }
}

fn path_len(data: &Parsed, c: char, p: Point) -> Option<(i64, Point)> {
    match c {
        '|' | 'J' | 'L' => walk(data, p, point_add(p, NORTH), NORTH, 1),
        'F' | '-' => walk(data, p, point_add(p, EAST), EAST, 1),
        '7' => walk(data, p, point_add(p, SOUTH), SOUTH, 0),
        _ => panic!(),
    }
}

fn part2(data: &Parsed) -> i64 {
    let mut todo = BinaryHeap::new();
    let g = deduce(data);
    let next_p = g.points().find(|p| g.get_value(*p) == Some('.')).unwrap();
    todo.push((0, g, next_p));
    let mut best = 0;
    let mut best_g = None;
    let mut last = 0;
    let mut seen = HashSet::new();
    while let Some((pl, current, p)) = todo.pop() {
        if pl != last {
            dbg!(pl);
            last = pl;
        }
        if let Some('.') = current.get_value(p) {
            for c in ['F', 'J', 'L', '7', '|', '-'] {
                if let Some((new_pl, next_p)) = path_len(&current, c, p)
                    && new_pl > 0
                {
                    let mut new_curr = current.clone();
                    new_curr.set_value(p, c);
                    if seen.insert((new_curr.clone(), next_p)) {
                        todo.push((new_pl, new_curr, next_p));
                    }
                }
            }
        }
        if current.points().all(|p| current.get_value(p) != Some('.')) && pl > best {
            best = pl;
            best_g = Some(current);
        }
    }
    dbg!(best);
    let mut gd = aoc::PrintGridDrawer::new(|c| c);
    let g = best_g.unwrap();
    gd.draw(&g);
    cost(&g)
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
            "...#..".into(),
            "......".into(),
            "F...F.".into(),
            "L..7..".into(),
            "......".into(),
            "...#..".into(),
        ]
    }

    fn example2() -> Vec<String> {
        vec![
            "..........".into(),
            ".|.F..|...".into(),
            "..|....-..".into(),
            "...L.F-..J".into(),
            "L...#...-.".into(),
            ".....-...|".into(),
            "..7#L..|..".into(),
            "|.........".into(),
            "..||..-.-.".into(),
            "..........".into(),
        ]
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), 290521);
    }

    #[test]
    fn test_lgpart1() {
        assert_eq!(part1(&parse(&example2())), 1853455);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(&example())), 662985);
    }

    #[test]
    fn test_lgpart2() {
        assert_eq!(part2(&parse(&example2())), 2663193);
    }
}
