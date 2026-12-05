//! String splitting, token extraction, and parsing helpers.

use crate::geometry::Point;
use itertools::Itertools;
pub use serde_scan::{from_str, scan};
use std::{error, fmt, num::ParseIntError, str::FromStr};

#[derive(Debug)]
pub enum ParseError {
    Generic,
    Parse(ParseIntError),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            ParseError::Generic => write!(f, "some error"),
            ParseError::Parse(..) => write!(f, "the provided string could not be parsed as int"),
        }
    }
}

impl error::Error for ParseError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match *self {
            ParseError::Parse(ref e) => Some(e),
            ParseError::Generic => None,
        }
    }
}

impl From<ParseIntError> for ParseError {
    fn from(err: ParseIntError) -> ParseError {
        ParseError::Parse(err)
    }
}

pub fn split(s: &str, pred: fn(char) -> bool) -> Vec<&str> {
    s.split(pred)
        .map(|w| w.trim())
        .filter(|x| !x.is_empty())
        .collect()
}

pub fn split_w(s: &str) -> Vec<&str> {
    s.split(|c: char| c.is_whitespace())
        .map(|w| w.trim())
        .filter(|x| !x.is_empty())
        .collect()
}

pub fn split_ch(s: &str, c: char) -> Vec<&str> {
    s.split(c)
        .map(|w| w.trim())
        .filter(|x| !x.is_empty())
        .collect()
}

pub fn split_str<'a>(s: &'a str, pat: &str) -> Vec<&'a str> {
    s.split(pat)
        .map(|w| w.trim())
        .filter(|x| !x.is_empty())
        .collect()
}

pub fn split_by_empty_line<'a, I, J>(lines: I) -> Vec<Vec<&'a str>>
where
    I: IntoIterator<Item = &'a J>,
    J: AsRef<str> + 'a,
{
    lines
        .into_iter()
        .chunk_by(|line| !AsRef::as_ref(line).is_empty())
        .into_iter()
        .map(|(_, group)| {
            group
                .map(|s| AsRef::as_ref(s))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|g| !g.is_empty())
        .collect()
}

pub fn parse_to_vec_of<'a, I, J, T, E>(items: I) -> Result<Vec<T>, ParseError>
where
    I: IntoIterator<Item = &'a J>,
    J: AsRef<str> + 'a,
    T: FromStr<Err = E>,
    E: Into<ParseError>,
{
    items
        .into_iter()
        .map(|x| T::from_str(AsRef::as_ref(x)).map_err(|x| -> ParseError { x.into() }))
        .collect()
}
pub fn get_char(s: &str, ix: usize) -> Option<char> {
    s.chars().nth(ix)
}

pub fn parse_char(s: &str, ix: usize) -> Result<char, ParseError> {
    get_char(s, ix).ok_or(ParseError::Generic)
}

pub fn parse_point(s: &str) -> Result<Point, ParseError> {
    let parts: Vec<&str> = s.split(',').map(|w| w.trim()).collect();
    if parts.len() == 2 {
        Ok([parts[0].parse()?, parts[1].parse()?])
    } else {
        Err(ParseError::Generic)
    }
}
pub fn things<T>(s: &str) -> Vec<T>
where
    T: std::str::FromStr,
{
    s.split(|c: char| c.is_whitespace() || [',', ';', ':', '|'].contains(&c))
        .filter_map(|x| x.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_by_empty_line() {
        let result =
            split_by_empty_line(&["apa", "giraff", "", "elefant", "", "lejon", "tiger", ""]);
        let expected = vec![
            vec!["apa", "giraff"],
            vec!["elefant"],
            vec!["lejon", "tiger"],
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_parse_point_ok() {
        let parsed = parse_point("12,42");
        assert!(parsed.is_ok());
        assert_eq!(parsed.unwrap(), [12, 42]);
    }

    #[test]
    fn test_parse_point_fail() {
        assert!(parse_point("1242").is_err());
        assert!(parse_point("12,,42").is_err());
        assert!(parse_point("12,42,").is_err());
        assert!(parse_point("12,a2").is_err());
        assert!(parse_point("a2,42").is_err());
    }

    #[test]
    fn test_things() {
        let [a, b, c, d] = things::<i64>("apa 1 giraff 3 elefant 5 6")[..] else {
            unreachable!()
        };
        assert_eq!(a, 1);
        assert_eq!(b, 3);
        assert_eq!(c, 5);
        assert_eq!(d, 6);
    }
}
