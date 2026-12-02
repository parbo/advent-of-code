use std::{collections::HashSet, iter::*};

type ParsedItem = char;
type Parsed = Vec<ParsedItem>;

fn part1(data: &Parsed) -> i64 {
    let mut ix = 0;
    let wps = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut last = 0;
    let mut dist = 0;
    if data[0] == 'r' {
        ix += 1;
    }
    for d in data {
        while *d != wps[ix % wps.len()] {
            ix += 1;
        }
        dist += ix - last;
        last = ix;
        ix += 1;
    }
    dist as i64
}

fn part2(data: &Parsed) -> i64 {
    let mut ix = 0;
    let wps = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut last = 0;
    let mut dist = 0;
    let mut taken = HashSet::new();
    while taken.len() < data.len() {
        let mut best = ix;
        let mut besti = 0;
        for (i, d) in data.iter().enumerate() {
            if taken.contains(&i) {
                continue;
            }
            let mut newix = ix;
            while *d != wps[newix % wps.len()] {
                newix += 1;
            }
            if newix == ix {
                newix += wps.len();
            }
            if newix > best {
                best = newix;
                besti = i;
            }
        }
        taken.insert(besti);
        ix = best;
        dist += ix - last;
        last = ix;
    }
    dist as i64
}

fn parse(lines: &[String]) -> Parsed {
    lines[0].chars().collect()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(&vec!['o', 'b', 'b', 'v', 'b']), 16);
        assert_eq!(part1(&vec!['v', 'b', 'g', 'y', 'o', 'r']), 30);
        assert_eq!(part1(&vec!['v', 'v', 'v', 'v', 'v', 'v']), 35);
        assert_eq!(part1(&vec!['r', 'o', 'y', 'g', 'b', 'v']), 11);
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(&vec!['g', 'r', 'o', 'o', 'v', 'y', 'y', 'o', 'y', 'o']),
            55
        );
        assert_eq!(part2(&vec!['r', 'y', 'b', 'r', 'y', 'b']), 32);
        assert_eq!(part2(&parse(&["roygbvroygbvroygbv".to_string()])), 103);
    }
}
