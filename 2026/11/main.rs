use std::iter::*;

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

fn part1(data: &Parsed) -> i64 {
    let mut acc = 2026;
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
    }
    acc
}

fn part2(_: &Parsed) -> i64 {
    0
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
    // use super::*;

    // fn example() -> Vec<String> {
    //     let s = include_str!("example.txt");
    //     s.lines().map(|x| x.to_string()).collect()
    // }

    // fn example() -> Vec<String> {
    // 	   vec![
    //         "0".into()
    //     ]
    // }

    // #[test]
    // fn test_part1() {
    //     assert_eq!(part1(&parse(&example())), 0);
    // }
}
