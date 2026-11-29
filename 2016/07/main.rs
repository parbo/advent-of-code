use std::iter::*;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum IpPart {
    Normal(Vec<char>),
    Hypernet(Vec<char>),
}

// fn to_string(ip: &[IpPart]) -> String {
//     ip.iter()
//         .map(|x| match x {
//             IpPart::Normal(c) => c.iter().collect::<String>(),
//             IpPart::Hypernet(c) => format!("[{}]", c.iter().collect::<String>()),
//         })
//         .join("")
// }

type ParsedItem = Vec<IpPart>;
type Parsed = Vec<ParsedItem>;

fn is_abba(cs: &[char]) -> bool {
    cs.len() == 4 && cs[0] != cs[1] && cs[0] == cs[3] && cs[1] == cs[2]
}

fn has_abba(cs: &[char]) -> bool {
    cs.windows(4).any(is_abba)
}

fn is_aba(cs: &[char]) -> bool {
    cs.len() == 3 && cs[0] != cs[1] && cs[0] == cs[2]
}

fn is_bab(a: &[char], b: &[char]) -> bool {
    is_aba(a) && is_aba(b) && a[0] == b[1] && a[1] == b[0] && a[1] == b[2] && a[2] == b[1]
}

fn has_bab(cs: &[char], a: &[char]) -> bool {
    cs.windows(3).any(|x| is_bab(x, a))
}

fn supports_tls(ip: &[IpPart]) -> bool {
    ip.iter()
        .filter_map(|x| {
            if let IpPart::Normal(cs) = x {
                Some(has_abba(cs))
            } else {
                None
            }
        })
        .any(|x| x)
        && ip
            .iter()
            .filter_map(|x| {
                if let IpPart::Hypernet(cs) = x {
                    Some(has_abba(cs))
                } else {
                    None
                }
            })
            .all(|x| !x)
}

fn supports_ssl(ip: &[IpPart]) -> bool {
    let abas: Vec<&[char]> = ip
        .iter()
        .filter(|x| matches!(x, IpPart::Normal(_)))
        .flat_map(|x| {
            if let IpPart::Normal(ipp) = x {
                ipp.as_slice().windows(3).filter(|c| is_aba(c))
            } else {
                panic!()
            }
        })
        .collect();
    for aba in abas {
        if ip
            .iter()
            .filter_map(|x| {
                if let IpPart::Hypernet(ipp) = x {
                    Some(has_bab(ipp, aba))
                } else {
                    None
                }
            })
            .any(|x| x)
        {
            return true;
        }
    }
    false
}

fn part1(data: &Parsed) -> i64 {
    data.iter().filter(|x| supports_tls(x)).count() as i64
}

fn part2(data: &Parsed) -> i64 {
    data.iter().filter(|x| supports_ssl(x)).count() as i64
}

fn make_ip(x: &str) -> Vec<IpPart> {
    let mut parsed = vec![];
    let mut hn = false;
    let mut curr = vec![];
    for c in x.chars() {
        match c {
            '[' => {
                assert!(!hn);
                assert!(!curr.is_empty());
                hn = true;
                parsed.push(IpPart::Normal(curr.clone()));
                curr = vec![];
            }
            ']' => {
                assert!(hn);
                assert!(!curr.is_empty());
                hn = false;
                parsed.push(IpPart::Hypernet(curr.clone()));
                curr = vec![];
            }
            x => {
                curr.push(x);
            }
        }
    }
    if !curr.is_empty() {
        assert!(!hn);
        parsed.push(IpPart::Normal(curr.clone()));
    }
    parsed
}

fn parse(lines: &[String]) -> Parsed {
    lines.iter().map(|x| make_ip(x)).collect()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn as_cs(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn test_part1() {
        assert!(is_abba(&as_cs("abba")));
        assert!(!is_abba(&as_cs("aaaa")));

        assert!(has_abba(&as_cs("abba")));
        assert!(has_abba(&as_cs("abbaa")));
        assert!(has_abba(&as_cs("aabba")));
        assert!(has_abba(&as_cs("aabbaa")));

        assert!(supports_tls(&make_ip("abba[mnop]qrst")));
        assert!(!supports_tls(&make_ip("abcd[bddb]xyyx")));
        assert!(!supports_tls(&make_ip("aaaa[qwer]tyui")));
        assert!(supports_tls(&make_ip("ioxxoj[asdfgh]zxcvbn")));
    }

    #[test]
    fn test_part2() {
        assert!(is_aba(&as_cs("aba")));
        assert!(!is_aba(&as_cs("aaa")));

        assert!(is_bab(&as_cs("aba"), &as_cs("bab")));
        assert!(!is_bab(&as_cs("aba"), &as_cs("bcb")));

        assert!(supports_ssl(&make_ip("aba[bab]xyz")));
        assert!(!supports_ssl(&make_ip("xyx[xyx]xyx")));
        assert!(supports_ssl(&make_ip("aaa[kek]eke")));
        assert!(supports_ssl(&make_ip("zazbz[bzb]cdb")));
    }
}
