//! Puzzle input discovery, file reading, and the timed puzzle runner.

use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::Instant;

pub fn read_lines_from<P: AsRef<Path>>(filename: P) -> Vec<String> {
    let input = File::open(filename).unwrap();
    let buffered = BufReader::new(input);
    buffered
        .lines()
        .map_while(Result::ok)
        .map(|x| x.trim_end_matches('\n').to_string())
        .collect()
}

fn find_repo_root(starting_directory: &Path) -> Option<PathBuf> {
    let mut path: PathBuf = starting_directory.into();
    let file = Path::new(".git");

    loop {
        path.push(file);

        if path.is_dir() {
            path.pop();
            break Some(path);
        }

        if !(path.pop() && path.pop()) {
            // remove file && remove parent
            break None;
        }
    }
}

fn find_year(starting_directory: &Path) -> Option<usize> {
    let mut path: PathBuf = starting_directory.into();

    loop {
        if let Some(file) = path.file_name() {
            if path.is_dir() && file.len() == 4 {
                if let Some(year) = file.to_str().and_then(|x| x.parse::<usize>().ok()) {
                    break Some(year);
                }
            }
        }

        if !path.pop() {
            break None;
        }
    }
}

pub fn read_lines() -> (i32, Vec<String>) {
    let args: Vec<String> = env::args().collect();
    let bin = Path::new(&args[0]);
    let day = &bin.file_stem().unwrap().to_str().unwrap()[3..];
    let part = if args.len() > 1 {
        args[1].parse::<i32>().unwrap()
    } else {
        -1
    };
    let filename = if args.len() > 2 {
        PathBuf::from(&args[2])
    } else {
        let bin = std::fs::canonicalize(bin).unwrap_or_else(|_| bin.to_path_buf());
        let root = find_repo_root(&bin);
        let year = find_year(&bin);
        match (root, year) {
            (Some(root), Some(year)) => root
                .join("inputs")
                .join(year.to_string())
                .join(day)
                .join("input.txt"),
            _ => PathBuf::from(day).join("input.txt"),
        }
    };
    println!("reading from {}", filename.display());

    (part, read_lines_from(&filename))
}

pub fn run_main<T, F, G, H, A, B>(parse: F, part1: G, part2: H)
where
    F: Fn(&[String]) -> T,
    G: Fn(&T) -> A,
    H: Fn(&T) -> B,
    A: std::fmt::Display,
    B: std::fmt::Display,
{
    let start_time = Instant::now();
    let (part, lines) = read_lines();
    let io_time = Instant::now();
    let parsed = parse(&lines);
    let parse_time = Instant::now();
    let parts = if part > 0 { vec![part] } else { vec![1, 2] };
    println!(
        "read: {:?}, parse: {:?}\n",
        io_time.duration_since(start_time),
        parse_time.duration_since(io_time),
    );
    for part in parts {
        let part_time = Instant::now();
        if part == 1 {
            let result = part1(&parsed);
            let done_time = Instant::now();
            println!(
                "Part 1: {:<30} ({:?})",
                result,
                done_time.duration_since(part_time)
            );
        } else {
            let result = part2(&parsed);
            let done_time = Instant::now();
            println!(
                "Part 2: {:<30} ({:?})",
                result,
                done_time.duration_since(part_time)
            );
        };
    }
}
