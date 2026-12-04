use std::{fs::File, io::Write, iter::*};

use aoc::Itertools;

type ParsedItem = Vec<char>;
type Parsed = Vec<ParsedItem>;

fn is_match(barcode: &[char], instructions: &[char]) -> bool {
    //dbg!(barcode, instructions);
    let mut ix = 0;
    while ix < barcode.len() {
        if barcode[ix] != '?' && barcode[ix] != instructions[ix % instructions.len()] {
            return false;
        }
        ix += 1;
    }
    true
}

fn instructions(barcode: &[char]) -> i64 {
    for n in 1..=barcode.len() {
        dbg!(n, barcode.len());
        if let Some(x) = repeat_n(['r', 'o', 'y', 'g', 'b', 'v'], n)
            .multi_cartesian_product()
            .find(|x| is_match(barcode, x))
        {
            return x.len() as i64;
        }
    }
    dbg!(barcode);
    panic!();
}

fn matches_pat(bc: &[char], pat: &[char]) -> bool {
    let mut ix = 0;
    if pat.len() > bc.len() {
        return false;
    }
    while ix < pat.len() {
        if bc[ix] != '?' && bc[ix] != pat[ix] {
            return false;
        }
        ix += 1;
    }
    true
}

fn find_all(barcode: &[char], pat: &[char]) -> Vec<usize> {
    let mut matches = vec![];
    for i in 0..barcode.len() {
        if matches_pat(&barcode[i..], pat) {
            matches.push(i);
        }
    }
    matches
}

fn find_all_exact(barcode: &[char], pat: &[char]) -> Vec<usize> {
    let mut matches = vec![];
    for i in 0..barcode.len() {
        if barcode[i..].starts_with(pat) {
            matches.push(i);
        }
    }
    matches
}

fn part1(data: &Parsed) -> i64 {
    data.iter().map(|x| instructions(x)).sum()
}

fn part2(data: &Parsed) -> i64 {
    let mut multi = vec![];
    for d in data {
        multi.extend(d);
    }
    let s = multi
        .iter()
        .map(|x| if *x == '?' { ' ' } else { *x })
        .collect::<String>();
    // if let Ok(mut f) = File::create_new("barcode.txt") {
    //     write!(f, "{}", &s).expect("Could not write");
    // }
    let ss = aoc::split_w(&s)
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>();
    let counts = aoc::count(&ss);
    let mut all_exact_matches: Vec<usize> = vec![];
    for (k, v) in counts.iter().sorted_by(|a, b| b.0.len().cmp(&a.0.len())) {
        let pat = k.chars().collect::<Vec<char>>();
        let matches = find_all(&multi, &pat);
        let exact_matches = find_all_exact(&multi, &pat);
        if exact_matches.len() == 1 {
            all_exact_matches.extend(&exact_matches);
        }
        let matches2 = matches
            .iter()
            .map(|x| (*x, multi[*x..(x + pat.len())].to_vec()))
            .collect::<Vec<_>>();
        if k.len() > 7 {
            println!("{}: {}, {:?}, {:?}", k, v, exact_matches, matches);
        }
    }
    let all_exact_matches = all_exact_matches
        .into_iter()
        .map(|x| x as i64)
        .collect::<Vec<_>>();
    println!(
        "{:?}, {:?}",
        all_exact_matches,
        aoc::lcm_arr(&all_exact_matches)
    );
    println!("{}", s);
    'oloop: for offs in 0..multi.len() {
        'sloop: for stride in 1..multi.len() {
            let mut num_rows = multi.len() / stride;
            for col in 0..stride {
                let mut curr = None;
                for row in 0..num_rows {
                    let pos = offs + col + row * stride;
                    if pos < multi.len() {
                        let c = multi[pos];
                        if c != '?' {
                            if let Some(crr) = curr
                                && c != crr
                            {
                                continue 'sloop;
                            }
                            curr = Some(c);
                        }
                    }
                }
            }
            println!("lined up at {}, {}", offs, stride);
            if let Ok(mut f) = File::create_new("barcode_rows.txt") {
                write!(f, "{}", &s).expect("Could not write");
                for row in 0..num_rows {
                    for col in 0..stride {
                        let pos = offs + col + row * stride;
                        if pos < multi.len() {
                            let c = multi[pos];
                            if c != '?' {
                                print!("{}", c);
                                write!(f, "{}", c);
                            } else {
                                print!(" ");
                                write!(f, " ");
                            }
                        }
                    }
                    println!();
                    writeln!(f);
                }
            }
            break 'oloop;
        }
    }
    panic!();
    instructions(&multi)
}

fn parse(lines: &[String]) -> Parsed {
    lines.iter().map(|x| x.chars().collect()).collect()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<String> {
        vec![
            "rgbrgbrgbr".into(),
            "?rv".into(),
            "o??v???y".into(),
            "??bg?v??".into(),
            "??b?????".into(),
            "???".into(),
        ]
    }

    fn as_ch(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn test_match() {
        assert!(is_match(&as_ch("??bg?v??"), &as_ch("bvbg")));
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), 16);
    }
}
