use aoc::Itertools;
use md5::{Digest, Md5};
use std::iter::*;

// #[derive(parse_display::Display, parse_display::FromStr, Debug, Clone, PartialEq, Eq, Hash)]
// #[display("{thing}: {al}-{ah} or {bl}-{bh}")]
// struct Rule {
//     thing: String,
//     al: i64,
//     ah: i64,
//     bl: i64,
//     bh: i64,
// }

type Parsed = String;

fn find_pw(id: &str) -> String {
    let mut index = 0;
    let mut pw = "".to_string();
    loop {
        let mut hasher = Md5::new();
        hasher.update(id);
        hasher.update(index.to_string());
        let hash = hasher.finalize();
        let hash = hash.iter().map(|x| format!("{:02x?}", *x)).join("");
        if hash.starts_with("00000") {
            pw.push(hash.chars().nth(5).unwrap());
        }
        if pw.len() == 8 {
            break;
        }
        index += 1;
    }
    pw
}

fn find_pw2(id: &str) -> String {
    let mut index = 0;
    let mut pw: Vec<Option<char>> = vec![None; 8];
    let mut found = 0;
    loop {
        let mut hasher = Md5::new();
        hasher.update(id);
        hasher.update(index.to_string());
        let hash = hasher.finalize();
        let hash = hash.iter().map(|x| format!("{:02x?}", *x)).join("");
        if hash.starts_with("00000") {
            // println!("{:?}", hash);
            let pos = hash.chars().nth(5).unwrap();
            let val = hash.chars().nth(6).unwrap();
            if let Some(pos) = pos.to_digit(10) {
                if pos < 8 {
                    let v = pw[pos as usize];
                    if v.is_none() {
                        pw[pos as usize] = Some(val);
                        // println!("{:?}", pw);
                        found += 1;
                    }
                }
            }
        }
        if found == 8 {
            break;
        }
        index += 1;
    }
    pw.iter().map(|x| x.unwrap()).join("")
}

fn part1(data: &Parsed) -> String {
    find_pw(data)
}

fn part2(data: &Parsed) -> String {
    find_pw2(data)
}

fn parse(lines: &[String]) -> Parsed {
    lines[0].clone()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<String> {
        vec!["abc".into()]
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), "18f47a30");
    }
}
