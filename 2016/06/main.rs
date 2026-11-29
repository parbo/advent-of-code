use std::{collections::HashMap, iter::*};

use aoc::Itertools;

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

fn part1(data: &Parsed) -> String {
    let mut pw = vec![];
    for i in 0..data[0].len() {
        let mut counts: HashMap<char, usize> = HashMap::new();
        for w in data {
            *counts.entry(w[i]).or_insert(0) += 1;
        }
        let counts: Vec<(char, usize)> =
            counts.into_iter().sorted_by(|a, b| b.1.cmp(&a.1)).collect();
        pw.push(counts[0].0);
    }
    pw.iter().join("")
}

fn part2(data: &Parsed) -> String {
    let mut pw = vec![];
    for i in 0..data[0].len() {
        let mut counts: HashMap<char, usize> = HashMap::new();
        for w in data {
            *counts.entry(w[i]).or_insert(0) += 1;
        }
        let counts: Vec<(char, usize)> =
            counts.into_iter().sorted_by(|a, b| a.1.cmp(&b.1)).collect();
        pw.push(counts[0].0);
    }
    pw.iter().join("")
}

fn parse(lines: &[String]) -> Parsed {
    lines.iter().map(|x| x.chars().collect()).collect()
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
