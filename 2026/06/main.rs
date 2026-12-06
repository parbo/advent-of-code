#[cfg(feature = "vis")]
use aoc::GridDrawer;

use std::{
    collections::{HashMap, HashSet},
    iter::*,
};

use aoc::{Grid, PointDisplay, point_add};

type ParsedItem = (i64, Vec<i64>);
type Parsed = Vec<ParsedItem>;
type Graph = HashMap<i64, HashSet<i64>>;

fn make_graph(data: &Parsed) -> Graph {
    let mut g = HashMap::new();
    for (from, to) in data {
        let e = g.entry(*from).or_insert_with(HashSet::new);
        for t in to {
            e.insert(*t);
        }
        for t in to {
            g.entry(*t).or_insert_with(HashSet::new).insert(*from);
        }
    }
    g
}

fn get_conn(g: &Graph, max_n: usize) -> HashSet<i64> {
    g.iter()
        .filter_map(|x| if x.1.len() <= max_n { Some(*x.0) } else { None })
        .collect()
}

fn peel(g: &Graph) -> Graph {
    let mut gg = g.clone();
    let sides = get_conn(&gg, 3);
    for s in &sides {
        gg.remove(s);
    }
    for v in gg.values_mut() {
        for s in &sides {
            v.remove(s);
        }
    }
    gg
}

fn make_square(g: &Graph) -> HashMap<aoc::Point, i64> {
    #[cfg(feature = "vis")]
    let mut gd = aoc::BitmapGridDrawer::new(
        |c| {
            [
                (c & 0xffi64) as u8,
                (c >> 8 & 0xffi64) as u8,
                (c >> 16 & 0xffi64) as u8,
            ]
        },
        "ppm/day6/part2",
    );
    #[cfg(feature = "vis")]
    gd.set_bg([0, 0, 0]);

    let mut grid = HashMap::new();
    let mut rem_g = g.clone();
    let mut lvl = 0i64;
    #[cfg(feature = "vis")]
    {
        let w = g.len().isqrt() as i64 - 1;
        grid.set_value([w, w], 0);
    }
    loop {
        let mut corners = get_conn(&rem_g, 2);
        let mut sides = get_conn(&rem_g, 3)
            .difference(&corners)
            .cloned()
            .collect::<HashSet<i64>>();
        let next_tl = if lvl == 0 {
            *corners.iter().next().unwrap()
        } else {
            let above = grid[&[lvl, lvl - 1]];
            *corners
                .iter()
                .find(|&&corner| g[&corner].contains(&above))
                .unwrap()
        };
        corners.remove(&next_tl);
        let mut pos = [lvl, lvl];
        let mut next = if rem_g[&next_tl].is_empty() {
            grid.set_value(pos, next_tl);
            #[cfg(feature = "vis")]
            gd.draw(&grid);
            break;
        } else if lvl == 0 {
            *rem_g[&next_tl].iter().next().unwrap()
        } else {
            let above = grid[&[lvl + 1, lvl - 1]];
            *rem_g[&next_tl]
                .iter()
                .find(|&&neighbor| g[&neighbor].contains(&above))
                .unwrap()
        };
        sides.remove(&next);
        let mut dir = aoc::EAST;
        grid.set_value(pos, next_tl);
        #[cfg(feature = "vis")]
        gd.draw(&grid);
        pos = point_add(pos, dir);
        grid.set_value(pos, next);
        #[cfg(feature = "vis")]
        gd.draw(&grid);
        loop {
            pos = point_add(pos, dir);
            next = if let Some(nn) = rem_g[&next].intersection(&sides).next() {
                *nn
            } else if let Some(nc) = rem_g[&next].intersection(&corners).next() {
                dir = *aoc::DIRECTION_ROTATE_RIGHT.get(&dir).unwrap();
                *nc
            } else {
                break;
            };
            corners.remove(&next);
            sides.remove(&next);
            grid.set_value(pos, next);
            #[cfg(feature = "vis")]
            gd.draw(&grid);
            assert!(pos[0] >= 0);
            assert!(pos[1] >= 0);
        }
        lvl += 1;
        rem_g = peel(&rem_g);
    }
    grid
}

fn part1(data: &Parsed) -> i64 {
    let mut g = make_graph(data);
    while g.len() > 1 {
        g = peel(&g);
    }
    let mut it = g.iter().take(1).map(|x| *x.0);
    it.next().unwrap()
}

fn get_coord(s: &HashMap<aoc::Point, i64>, val: i64) -> aoc::Point {
    for p in s.points() {
        if let Some(v) = s.get_value(p)
            && v == val
        {
            return p;
        }
    }
    panic!()
}

fn part2(data: &Parsed) -> PointDisplay {
    let g = make_graph(data);
    let s = make_square(&g);
    let a = get_coord(&s, 1);
    let b = get_coord(&s, 2);
    let c = get_coord(&s, 3);
    let e = [47, 30];
    let f = [29, 59];
    let g = [56, 35];
    let p = [[b[0] - a[0], c[0] - a[0]], [b[1] - a[1], c[1] - a[1]]];
    let q = [[f[0] - e[0], g[0] - e[0]], [f[1] - e[1], g[1] - e[1]]];

    let det = p[0][0] * p[1][1] - p[0][1] * p[1][0];
    assert!(det != 0, "Source points are collinear");

    // Pinv = adj / det
    let adj = [[p[1][1], -p[0][1]], [-p[1][0], p[0][0]]];

    // Numerator of M = Q * Pinv
    let n = [
        [
            q[0][0] * adj[0][0] + q[0][1] * adj[1][0],
            q[0][0] * adj[0][1] + q[0][1] * adj[1][1],
        ],
        [
            q[1][0] * adj[0][0] + q[1][1] * adj[1][0],
            q[1][0] * adj[0][1] + q[1][1] * adj[1][1],
        ],
    ];

    // Equivalent to e + M * (point - a)
    let transform = |[x, y]: aoc::Point| {
        let dx = x - a[0];
        let dy = y - a[1];
        let nx = n[0][0] * dx + n[0][1] * dy;
        let ny = n[1][0] * dx + n[1][1] * dy;

        assert!(nx % det == 0 && ny % det == 0, "Not an integer coordinate");

        [e[0] + nx / det, e[1] + ny / det]
    };

    assert_eq!(transform(a), e);
    assert_eq!(transform(b), f);
    assert_eq!(transform(c), g);

    transform(get_coord(&s, 2026)).into()
}

fn parse(lines: &[String]) -> Parsed {
    lines
        .iter()
        .map(|x| {
            let pts = aoc::split_ch(x, '-');
            (pts[0].parse().unwrap(), aoc::things(pts[1]))
        })
        .collect()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}
