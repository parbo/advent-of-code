use std::iter::*;

use aoc::Grid;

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

fn part1(data: &Parsed) -> i64 {
    let mut tot = vec![];
    for g in data {
        let gs = split_grid(g);
        let mut sub_tot = 0;
        for gg in gs {
            let start = gg.points().find(|p| gg.get_value(*p) == Some('@')).unwrap();
            let goal = gg.points().find(|p| gg.get_value(*p) == Some('S')).unwrap();
            let (_cost, path) =
                aoc::astar_grid(&gg, |_p, v| *v != '#', |_, _, _, _| Some(1), start, goal).unwrap();
            sub_tot += path.len() - 1;
        }
        tot.push(sub_tot);
    }
    tot.into_iter().product::<usize>() as i64
}

fn part2(_: &Parsed) -> i64 {
    0
}

fn parse(lines: &[String]) -> Parsed {
    aoc::split_by_empty_line(lines)
        .iter()
        .map(|x| aoc::parse_grid(x))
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
}
