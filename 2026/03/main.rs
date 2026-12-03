use std::iter::*;

use aoc::Grid;

type ParsedItem = Vec<char>;
type Parsed = Vec<ParsedItem>;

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

fn part2(_: &Parsed) -> i64 {
    0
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
