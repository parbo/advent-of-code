use std::iter::*;

type Parsed = (Vec<char>, usize, usize);

fn find(ranges: &[(usize, usize, usize, usize)], seed: &[char], pos: usize) -> char {
    if pos < seed.len() {
        return seed[pos];
    }
    let ix = match ranges.binary_search_by(|x| x.0.cmp(&pos)) {
        Ok(ix) => ix,
        Err(mut ix) => {
            assert!(ix <= ranges.len());
            if ix == ranges.len() {
                ix -= 1;
            }
            while ix > 0 && !(pos >= ranges[ix].0 && pos < ranges[ix].1) {
                ix -= 1;
            }
            ix
        }
    };
    let (to_s, _, _, from_e) = ranges[ix];
    let np = from_e - (pos - to_s);
    find(ranges, seed, np)
}

fn password(seed: &[char], p: usize, len: usize) -> String {
    let mut n = 1;
    let s = p - 1;
    let e = s + len;
    let mut pos = seed.len();
    let mut ranges = vec![(0, seed.len(), 0, seed.len())];
    while pos < e {
        ranges.push((pos, pos + n, n - 1, n + n - 1 - 1));
        pos += n;
        n += 1;
    }
    let mut pw = vec![];
    for i in s..e {
        pw.push(find(&ranges, seed, i));
    }
    pw.iter().collect()
}

fn part1(data: &Parsed) -> String {
    password(&data.0, data.1, data.2)
}

fn part2(data: &Parsed) -> String {
    password(&data.0, 100000000000000 + data.1, data.2)
}

fn parse(lines: &[String]) -> Parsed {
    (
        aoc::split_str(&lines[0], ": ")[1].chars().collect(),
        aoc::split_str(&lines[1], ": ")[1].parse().unwrap(),
        aoc::split_str(&lines[2], ": ")[1].parse().unwrap(),
    )
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<String> {
        vec![
            "Seed: abcde".into(),
            "Password start: 60".into(),
            "Password length: 8".into(),
        ]
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), "dceacbed");
    }

    #[test]
    fn test_pw() {
        let (seed, p, len) = parse(&example());
        assert_eq!(password(&seed, p, len), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(&example())), "edebcaac");
    }
}
