#[cfg(feature = "vis")]
use aoc::GridDrawer;

#[cfg(feature = "vis")]
use std::collections::HashMap;

use std::iter::*;

use aoc::Itertools;

type ParsedItem = Vec<char>;
type Parsed = Vec<ParsedItem>;

fn is_match(barcode: &[char], instructions: &[char]) -> bool {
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
        if let Some(x) = repeat_n(['r', 'o', 'y', 'g', 'b', 'v'], n)
            .multi_cartesian_product()
            .find(|x| is_match(barcode, x))
        {
            return x.len() as i64;
        }
    }
    panic!();
}

fn part1(data: &Parsed) -> i64 {
    data.iter().map(|x| instructions(x)).sum()
}

#[cfg(feature = "vis")]
fn draw(data: &Parsed) {
    let mut gd = aoc::BitmapGridDrawer::new(
        |x| match x {
            'r' => [0xff, 0, 0],
            'o' => [0xff, 0x7f, 0],
            'y' => [0xff, 0xff, 0],
            'g' => [0, 0xff, 0],
            'b' => [0, 0, 0xff],
            'v' => [0x94, 0, 0xd3],
            _ => [0, 0, 0],
        },
        "ppm/day04/part2",
    );
    gd.set_bg([0, 0, 0]);
    let mut multi: Vec<char> = vec![];
    for d in data {
        multi.extend(d);
    }

    let szx = 2000;
    let szy = 140;

    for stride in 1..multi.len() {
        let num_rows = multi.len() / stride;
        let mut g = HashMap::new();
        g.insert([0, 0], ' ');
        g.insert([szx as i64, szy as i64], ' ');
        for col in 0..stride {
            for row in 0..num_rows {
                if col < szx && row < szy {
                    let pos = col + row * stride;
                    g.insert([col as i64, row as i64], multi[pos]);
                }
            }
        }
        gd.draw(&g);
    }
}

fn part2(data: &Parsed) -> i64 {
    let mut multi: Vec<char> = vec![];
    for d in data {
        multi.extend(d);
    }

    'sloop: for stride in 1..multi.len() {
        let num_rows = multi.len() / stride;
        for col in 0..stride {
            let mut curr = None;
            for row in 0..num_rows {
                let pos = col + row * stride;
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
        #[cfg(feature = "vis")]
        draw(data);

        return stride as i64;
    }
    panic!();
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
