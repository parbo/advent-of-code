use std::{collections::HashMap, iter::*};

#[derive(
    parse_display::Display, parse_display::FromStr, Debug, Copy, Clone, PartialEq, Eq, Hash,
)]
enum Cond {
    #[display("<")]
    Lt,
    #[display(">")]
    Gt,
}

#[derive(
    parse_display::Display, parse_display::FromStr, Debug, Copy, Clone, PartialEq, Eq, Hash,
)]
enum Instruction {
    #[display("acc = acc + {0}")]
    Plus(i64),
    #[display("acc = {0} - acc")]
    Minus(i64),
    #[display("acc = acc + {0} if acc {1} {2}")]
    PlusCond(i64, Cond, i64),
    #[display("acc = {0} - acc if acc {1} {2}")]
    MinusCond(i64, Cond, i64),
}

type ParsedItem = Instruction;
type Parsed = Vec<ParsedItem>;

fn cond(c: Cond, a: i64, b: i64) -> bool {
    match c {
        Cond::Lt => a < b,
        Cond::Gt => a > b,
    }
}

fn solve(data: &Parsed, goal: i64) -> i64 {
    let mut acc = goal;
    for i in data {
        acc = match i {
            Instruction::Plus(x) => acc + *x,
            Instruction::Minus(x) => *x - acc,
            Instruction::PlusCond(x, c, y) => {
                if cond(*c, acc, *y) {
                    acc + *x
                } else {
                    acc
                }
            }
            Instruction::MinusCond(x, c, y) => {
                if cond(*c, acc, *y) {
                    *x - acc
                } else {
                    acc
                }
            }
        };
        // dbg!(acc);
    }
    acc
}

fn part1(data: &Parsed) -> i64 {
    solve(data, 2026)
}

fn solve2(
    data: &[Instruction],
    len: usize,
    goal: i64,
    memo: &mut HashMap<(usize, i64), i64>,
) -> i64 {
    if len == 0 {
        return 1;
    }
    if let Some(v) = memo.get(&(len, goal)) {
        return *v;
    }
    let i = data[len - 1];
    let n = match i {
        Instruction::Plus(x) => solve2(data, len - 1, goal - x, memo),
        Instruction::Minus(x) => solve2(data, len - 1, -(goal - x), memo),
        Instruction::PlusCond(x, c, y) => {
            let res = goal - x;
            let mut num = 0;
            if cond(c, res, y) {
                num += solve2(data, len - 1, res, memo);
            }
            if !cond(c, goal, y) {
                num += solve2(data, len - 1, goal, memo);
            }
            num
        }
        Instruction::MinusCond(x, c, y) => {
            let res = -(goal - x);
            let mut num = 0;
            if cond(c, res, y) {
                num += solve2(data, len - 1, res, memo);
            }
            if !cond(c, goal, y) {
                num += solve2(data, len - 1, goal, memo);
            }
            num
        }
    };
    memo.insert((len, goal), n);
    n
}

fn part2(data: &Parsed) -> i64 {
    let mut memo = HashMap::new();
    solve2(data, data.len(), 2026, &mut memo)
}

fn parse(lines: &[String]) -> Parsed {
    lines.iter().map(|x| x.parse().unwrap()).collect()
    // lines[0].iter().map(|x| x.parse().unwrap()).collect()
    // lines.iter().map(|x| aoc::things(x)).collect()
    // lines[0].iter().map(|x| aoc::things(x)).collect()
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
        assert_eq!(part1(&parse(&example())), 3545);
    }

    #[test]
    fn test_part2() {
        let data = parse(&example());

        for c in [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ] {
            assert_eq!(solve(&data, c), 2026);
        }

        assert_eq!(part2(&data), 40);
    }
}
