use std::{collections::HashMap, iter::*};

type Parsed = (Vec<char>, usize, usize);

fn part1(data: &Parsed) -> String {
    let mut seed = data.0.clone();
    let mut n = 1;
    let s = data.1 - 1;
    let e = s + data.2;
    while seed.len() < e {
        for i in (0..n).rev() {
            seed.push(seed[n + i - 1]);
        }
        n += 1;
    }
    seed[s..e].iter().collect()
}

fn part2(data: &Parsed) -> String {
    let mut seed = data.0.clone();
    let mut n = 1;
    let s = 100000000000000 + data.1 - 1;
    let e = s + data.2;
    let mut pos = 0;
    let mut rep = 0;
    let mut offset = 0;
    'outer: while seed.len() < e {
        // 'inner: for offs in 0..seed.len() {
        //     for i in 10..seed.len() {
        //         if offs + i >= seed.len() {
        //             break 'inner;
        //         }
        //         if let Some(p) = seed[(offs + i)..]
        //             .windows(i)
        //             .position(|window| window == &seed[offs..(offs + i)])
        //         {
        //             offset = offs;
        //             pos = p;
        //             rep = i;
        //             break 'outer;
        //         }
        //     }
        // }
        pos = seed.len();
        for i in (0..n).rev() {
            seed.push(seed[n + i - 1]);
        }
        dbg!(n, &seed[pos..].iter().collect::<String>());
        n += 1;
        if seed.len() > 5000 {
            break;
        }
    }
    //    dbg!(n, offset, pos, rep, seed);
    //    seed[s..e].iter().collect()
    "123".into()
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
    fn test_part2() {
        assert_eq!(part2(&parse(&example())), "edebcaac");
    }
}
