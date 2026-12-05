use std::{collections::HashSet, iter::*};

use aoc::{digits, from_digits, Itertools};

#[derive(parse_display::Display, parse_display::FromStr, Debug, Clone, PartialEq, Eq, Hash)]
enum Button {
    #[display("[bksp]")]
    Bksp,
    #[display("[oct]")]
    Oct,
    #[display("[*{0}]")]
    Mul(u64),
    #[display("[/{0}]")]
    Div(u64),
    #[display("[{0}->{1}]")]
    Replace(u64, u64),
    #[display("[{0}]")]
    Append(u64),
}

type ParsedItem = Button;
type Parsed = Vec<ParsedItem>;

fn operation(b: &Button, n: u64) -> u64 {
    let nn = match b {
        Button::Bksp => n / 10,
        Button::Oct => from_digits(digits(n, 8), 10),
        Button::Mul(x) => n * x,
        Button::Div(x) => n / x,
        Button::Replace(x, y) => {
            from_digits(digits(n, 10).map(|d| if d == *x { *y } else { d }), 10)
        }
        Button::Append(x) => n * 10 + x,
    };
    if nn > 9999 {
        n
    } else {
        nn
    }
}

fn calculate(btns: &[Button]) -> u64 {
    let mut n = 0;
    for b in btns {
        n = operation(b, n);
    }
    n
}

fn part1(data: &Parsed) -> u64 {
    let mut nums = HashSet::new();
    for n in 0..=3 {
        repeat_n(data.iter().cloned(), n)
            .multi_cartesian_product()
            .map(|x| calculate(&x))
            .for_each(|x| {
                nums.insert(x);
            });
    }
    nums.iter().sum()
}

fn part2(data: &Parsed) -> u64 {
    let mut nums = HashSet::from([0]);
    let mut todo = vec![0];
    while let Some(v) = todo.pop() {
        for b in data {
            let nv = operation(b, v);
            if nv != v && nums.insert(nv) {
                todo.push(nv);
            }
        }
    }
    nums.iter().sum()
}

fn parse(lines: &[String]) -> Parsed {
    aoc::things(&lines[0])
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<String> {
        vec!["[9] [*9] [/2] [1->9] [oct] [bksp]".into()]
    }

    #[test]
    fn test_buttons() {
        assert_eq!(operation(&Button::Bksp, 26), 2);
        assert_eq!(operation(&Button::Bksp, 2), 0);
        assert_eq!(operation(&Button::Oct, 123), 173);
        assert_eq!(operation(&Button::Oct, 173), 255);
        assert_eq!(operation(&Button::Replace(1, 8), 101), 808);
        assert_eq!(operation(&Button::Replace(0, 8), 0), 8);
        assert_eq!(operation(&Button::Div(7), 118), 16);
        assert_eq!(operation(&Button::Div(7), 16), 2);
        assert_eq!(operation(&Button::Mul(11), 0), 0);
        assert_eq!(operation(&Button::Mul(11), 123), 1353);
        assert_eq!(operation(&Button::Append(3), 0), 3);
        assert_eq!(operation(&Button::Append(3), 3), 33);
    }

    #[test]
    fn test_calculate() {
        assert_eq!(calculate(&aoc::things("[9] [oct] [/2]")), 5);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), 4268);
    }
}
