use std::{collections::HashMap, iter::*};

use aoc::Itertools;

type ParsedItem = i64;
type Parsed = Vec<ParsedItem>;

fn part1(data: &Parsed) -> i64 {
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for d in data {
        *counts.entry(*d).or_insert(0) += 1;
    }
    counts
        .iter()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .take(3)
        .map(|x| x.0)
        .product()
}

fn part2(data: &Parsed) -> i64 {
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for d in data {
        *counts.entry(*d).or_insert(0) += 1;
    }
    counts
        .iter()
        .sorted_by(|a, b| a.1.cmp(b.1))
        .take(3)
        .map(|x| x.0)
        .product()
}

fn parse(lines: &[String]) -> Parsed {
    lines.iter().map(|x| x.parse().unwrap()).collect()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}
