use std::{collections::VecDeque, iter::*};

use aoc::{DIRECTION_OPPOSITE, DIRECTIONS, EAST, Grid, NORTH, Point, SOUTH, WEST, point_add};

type ParsedItem = Vec<char>;
type Parsed = Vec<ParsedItem>;

fn connectable(c: char, dir: Point) -> bool {
    match dir {
        NORTH => ['|', '7', 'F'].contains(&c),
        EAST => ['-', '7', 'J'].contains(&c),
        SOUTH => ['|', 'L', 'J'].contains(&c),
        WEST => ['-', 'F', 'L'].contains(&c),
        _ => panic!(),
    }
}

fn cost(data: &Parsed) -> i64 {
    let mut tot = 0;
    for p in data.points() {
        let c = match data.get_value(p) {
            Some('#') => 0,
            Some('.') => 0,
            Some('|') => 2,
            Some('-') => 3,
            Some('F') => 5,
            Some('7') => 7,
            Some('L') => 11,
            Some('J') => 13,
            _ => panic!(),
        };
        tot += c * (1 + p[1] + 1000 * p[0]);
    }
    tot
}

fn propagate(data: &mut Parsed, starts: impl IntoIterator<Item = Point>) -> Option<()> {
    let mut pending = starts.into_iter().collect::<VecDeque<_>>();
    while let Some(p) = pending.pop_front() {
        let Some(current) = data.get_value(p) else {
            continue;
        };
        match current {
            '.' => {
                let forced = {
                    let mut candidates = ['F', 'J', 'L', '7', '|', '-']
                        .into_iter()
                        .filter(|&c| allowed(data, c, p));
                    let first = candidates.next()?;
                    candidates.next().is_none().then_some(first)
                };
                if let Some(c) = forced {
                    data.set_value(p, c);
                    // Only neighbors can gain constraints from this placement.
                    pending.extend(DIRECTIONS.map(|dir| point_add(p, dir)));
                }
            }
            '#' => {}
            c if !allowed(data, c, p) => return None,
            _ => {}
        }
    }
    Some(())
}

fn deduce(data: &Parsed) -> Option<Parsed> {
    let mut g = data.clone();
    let points = g.points();
    propagate(&mut g, points)?;
    Some(g)
}

// Use every edge that could still connect two cells, respecting fixed pipes.
// A spanning loop requires this graph to be connected and have no bridges.
// These are necessary conditions, not a guarantee of a valid completion.
fn can_form_single_loop(data: &Parsed) -> bool {
    let width = data.first().map_or(0, Vec::len);
    let height = data.len();
    let total = data.iter().flatten().filter(|&&c| c != '#').count();
    let Some(root) = data.points().find(|&p| data.get_value(p) != Some('#')) else {
        return true;
    };
    let root = root[1] as usize * width + root[0] as usize;
    let mut discovered = vec![0usize; width * height];
    let mut low = discovered.clone();
    let mut count = 1;
    // Iterative Tarjan traversal: low[v] is the earliest discovered vertex
    // reachable from v's DFS subtree without retracing its parent edge.
    discovered[root] = 1;
    low[root] = 1;
    let mut stack = vec![(root, usize::MAX, 0usize)];
    while let Some(&(v, parent, direction)) = stack.last() {
        if direction == 4 {
            stack.pop();
            if parent != usize::MAX {
                // This is the only possible connection between two regions.
                // A single cycle cannot cover both sides of such a bridge.
                if low[v] > discovered[parent] {
                    return false;
                }
                low[parent] = low[parent].min(low[v]);
            }
            continue;
        }
        stack.last_mut().unwrap().2 += 1;
        let p = [(v % width) as i64, (v / width) as i64];
        let dir = DIRECTIONS[direction];
        let c = data[p[1] as usize][p[0] as usize];
        if c != '.' && !connectable(c, [-dir[0], -dir[1]]) {
            continue;
        }
        let q = point_add(p, dir);
        let Some(nc) = data.get_value(q) else {
            continue;
        };
        if nc == '#' || (nc != '.' && !connectable(nc, dir)) {
            continue;
        }
        let u = q[1] as usize * width + q[0] as usize;
        if u == parent {
            continue;
        }
        if discovered[u] == 0 {
            count += 1;
            discovered[u] = count;
            low[u] = count;
            stack.push((u, v, 0));
        } else {
            low[v] = low[v].min(discovered[u]);
        }
    }
    count == total
}

fn part1(data: &Parsed) -> i64 {
    let g = deduce(data).expect("Input contains contradictory pipe constraints");
    cost(&g)
}

fn walk(data: &Parsed, start: Point, p: Point, dir: Point, d: i64) -> Option<(i64, Point)> {
    if let Some(v) = data.get_value(p) {
        if start == p {
            if connectable(v, dir) {
                Some((d, p))
            } else {
                None
            }
        } else if let Some(nd) = match (v, dir) {
            ('.', _) => None,
            ('#', _) => return None,
            ('F', NORTH) => Some(EAST),
            ('F', WEST) => Some(SOUTH),
            ('J', EAST) => Some(NORTH),
            ('J', SOUTH) => Some(WEST),
            ('L', WEST) => Some(NORTH),
            ('L', SOUTH) => Some(EAST),
            ('7', EAST) => Some(SOUTH),
            ('7', NORTH) => Some(WEST),
            ('|', SOUTH) => Some(SOUTH),
            ('|', NORTH) => Some(NORTH),
            ('-', EAST) => Some(EAST),
            ('-', WEST) => Some(WEST),
            _ => None,
        } {
            walk(data, start, point_add(p, nd), nd, d + 1)
        } else {
            Some((d, p))
        }
    } else {
        None
    }
}

fn allowed(data: &Parsed, c: char, p: Point) -> bool {
    let ok = |v: char, dir: Point| connectable(v, dir);
    DIRECTIONS.iter().all(|dir| {
        let pp = point_add(p, *dir);
        let opp = *DIRECTION_OPPOSITE.get(dir).unwrap();
        if let Some(v) = data.get_value(pp) {
            if v == '.' {
                true
            } else {
                (ok(v, *dir) && ok(c, opp)) || (!ok(v, *dir) && !ok(c, opp))
            }
        } else {
            !ok(c, opp)
        }
    })
}

fn path_len(data: &Parsed, c: char, p: Point) -> Option<(i64, Point)> {
    match c {
        '|' | 'J' | 'L' => walk(data, p, point_add(p, NORTH), NORTH, 1),
        'F' | '-' => walk(data, p, point_add(p, EAST), EAST, 1),
        '7' => walk(data, p, point_add(p, SOUTH), SOUTH, 1),
        _ => panic!(),
    }
}

fn part2(data: &Parsed) -> i64 {
    let g = deduce(data).expect("Input contains contradictory pipe constraints");
    assert!(
        can_form_single_loop(&g),
        "Input cannot form one loop covering every pipe cell"
    );
    let Some(start) = g.points().find(|&p| g.get_value(p) == Some('.')) else {
        return cost(&g);
    };
    let mut todo = vec![(g, start)];
    while let Some((current, p)) = todo.pop() {
        for c in ['F', 'J', 'L', '7', '|', '-'] {
            if !allowed(&current, c, p) {
                continue;
            }
            let mut next = current.clone();
            next.set_value(p, c);
            let affected = once(p).chain(DIRECTIONS.map(|dir| point_add(p, dir)));
            if propagate(&mut next, affected).is_none() || !can_form_single_loop(&next) {
                continue;
            }
            if next.points().all(|p| next.get_value(p) != Some('.')) {
                return cost(&next);
            }
            if let Some((_, endpoint)) = path_len(&next, c, p)
                && next.get_value(endpoint) == Some('.')
            {
                todo.push((next, endpoint));
            }
        }
    }
    panic!("No single loop covers every pipe cell");
}

fn parse(lines: &[String]) -> Parsed {
    aoc::parse_grid(lines)
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_grid(rows: &[&str]) -> Parsed {
        parse(&rows.iter().map(|row| row.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn test_single_loop_rejects_a_closed_component_with_unknown_cells_outside() {
        let grid = small_grid(&["F7..", "LJ..", "....", "...."]);
        assert!(!can_form_single_loop(&grid));
    }

    #[test]
    fn test_single_loop_rejects_multiple_completed_loops() {
        let grid = small_grid(&["F7F7", "LJLJ"]);
        assert!(!can_form_single_loop(&grid));
    }

    #[test]
    fn test_single_loop_allows_open_paths_and_one_complete_loop() {
        let open = small_grid(&["F..7", "...|", "..||", "LJLJ"]);
        assert!(can_form_single_loop(&open));
        let complete = small_grid(&["F-7", "|#|", "L-J"]);
        assert!(can_form_single_loop(&complete));
        assert_eq!(part2(&complete), cost(&complete));
    }

    #[test]
    fn test_single_loop_rejects_connected_regions_joined_by_a_bridge() {
        // Both rooms are reachable, but a loop would have to cross the
        // connecting corridor twice to visit both of them.
        let grid = small_grid(&["..##..", "......", "..##.."]);
        assert!(!can_form_single_loop(&grid));
    }

    #[test]
    fn test_incremental_propagation_matches_full_deduction() {
        let base = small_grid(&["F..7", "...|", "..||", "LJLJ"]);
        assert_eq!(deduce(&base), Some(base.clone()));
        for p in base.points() {
            if base.get_value(p) != Some('.') {
                continue;
            }
            for c in ['F', 'J', 'L', '7', '|', '-'] {
                if !allowed(&base, c, p) {
                    continue;
                }
                let mut guessed = base.clone();
                guessed.set_value(p, c);
                let expected = deduce(&guessed);
                let mut actual = guessed;
                let affected = once(p).chain(DIRECTIONS.map(|dir| point_add(p, dir)));
                let result = propagate(&mut actual, affected).map(|()| actual);
                assert_eq!(result, expected, "{c} at {p:?}");
            }
        }
    }

    #[test]
    fn test_deduce_fills_forced_tiles_until_stable() {
        let grid = small_grid(&["...", ".#.", "..."]);
        let expected = small_grid(&["F-7", "|#|", "L-J"]);
        assert_eq!(deduce(&grid), Some(expected.clone()));
        assert_eq!(deduce(&expected), Some(expected));
        assert_eq!(grid, small_grid(&["...", ".#.", "..."]));
    }

    #[test]
    fn test_deduce_leaves_ambiguous_tiles_unknown() {
        let grid = small_grid(&["F..7", "...|", "..||", "LJLJ"]);
        assert_eq!(deduce(&grid), Some(grid));
    }

    #[test]
    fn test_deduce_rejects_a_contradiction_after_an_allowed_guess() {
        let mut grid = small_grid(&["F..7", "...|", "..||", "LJLJ"]);
        assert_eq!(deduce(&grid), Some(grid.clone()));
        assert!(allowed(&grid, 'L', [1, 1]));
        grid.set_value([1, 1], 'L');
        assert_eq!(deduce(&grid), None);
    }

    #[test]
    fn test_deduce_rejects_an_unknown_tile_with_no_candidates() {
        let grid = small_grid(&["###", "#.#", "###"]);
        assert_eq!(deduce(&grid), None);
    }

    #[test]
    fn test_deduce_rejects_conflicting_fixed_tiles() {
        let grid = small_grid(&["F-7", "|#|", "L-L"]);
        assert_eq!(deduce(&grid), None);
    }

    #[test]
    fn test_allowed_respects_boundaries_with_unknown_neighbors() {
        let grid = small_grid(&["...", "...", "..."]);
        let cases = [
            ([0, 0], "F"),
            ([1, 0], "F7-"),
            ([2, 0], "7"),
            ([0, 1], "FL|"),
            ([1, 1], "F7LJ|-"),
            ([2, 1], "7J|"),
            ([0, 2], "L"),
            ([1, 2], "LJ-"),
            ([2, 2], "J"),
        ];
        for (p, candidates) in cases {
            for c in ['F', '7', 'L', 'J', '|', '-'] {
                assert_eq!(allowed(&grid, c, p), candidates.contains(c), "{c} at {p:?}");
            }
        }
    }

    #[test]
    fn test_allowed_rejects_connections_into_walls() {
        for (wall, candidates) in [
            ([1, 0], "F7-"),
            ([2, 1], "7J|"),
            ([1, 2], "LJ-"),
            ([0, 1], "FL|"),
        ] {
            let mut grid = small_grid(&["...", "...", "..."]);
            grid.set_value(wall, '#');
            for c in ['F', '7', 'L', 'J', '|', '-'] {
                assert_eq!(
                    allowed(&grid, c, [1, 1]),
                    candidates.contains(c),
                    "{c}, wall at {wall:?}"
                );
            }
        }
    }

    #[test]
    fn test_allowed_requires_mutual_connections_on_a_completed_loop() {
        let grid = small_grid(&["F-7", "|#|", "L-J"]);
        for p in grid.points() {
            let existing = grid.get_value(p).unwrap();
            if existing == '#' {
                continue;
            }
            for c in ['F', '7', 'L', 'J', '|', '-'] {
                assert_eq!(
                    allowed(&grid, c, p),
                    c == existing,
                    "{c} at {p:?}, existing {existing}"
                );
            }
        }
    }

    #[test]
    fn test_walk_stops_at_an_unknown_tile_after_turning() {
        let grid = small_grid(&["F-7", "##|", "..J"]);
        assert_eq!(walk(&grid, [0, 0], [1, 0], EAST, 1), Some((5, [1, 2])));
    }

    #[test]
    fn test_walk_counts_a_closed_loop_from_every_tile_in_both_directions() {
        let grid = small_grid(&["F-7", "|#|", "L-J"]);
        let cases = [
            ([0, 0], [EAST, SOUTH]),
            ([1, 0], [EAST, WEST]),
            ([2, 0], [WEST, SOUTH]),
            ([0, 1], [NORTH, SOUTH]),
            ([2, 1], [NORTH, SOUTH]),
            ([0, 2], [NORTH, EAST]),
            ([1, 2], [WEST, EAST]),
            ([2, 2], [NORTH, WEST]),
        ];
        for (start, directions) in cases {
            for dir in directions {
                assert_eq!(
                    walk(&grid, start, point_add(start, dir), dir, 1),
                    Some((8, start)),
                    "start {start:?}, direction {dir:?}"
                );
            }
        }
    }

    #[test]
    fn test_walk_path_len_counts_the_same_loop_from_every_tile() {
        let grid = small_grid(&["F-7", "|#|", "L-J"]);
        for p in grid.points() {
            let c = grid.get_value(p).unwrap();
            if c != '#' {
                assert_eq!(path_len(&grid, c, p), Some((8, p)), "start {p:?}, tile {c}");
            }
        }
    }

    fn example() -> Vec<String> {
        vec![
            "...#..".into(),
            "......".into(),
            "F...F.".into(),
            "L..7..".into(),
            "......".into(),
            "...#..".into(),
        ]
    }

    fn example2() -> Vec<String> {
        vec![
            "..........".into(),
            ".|.F..|...".into(),
            "..|....-..".into(),
            "...L.F-..J".into(),
            "L...#...-.".into(),
            ".....-...|".into(),
            "..7#L..|..".into(),
            "|.........".into(),
            "..||..-.-.".into(),
            "..........".into(),
        ]
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), 290521);
    }

    #[test]
    fn test_lgpart1() {
        assert_eq!(part1(&parse(&example2())), 1853455);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(&example())), 662985);
    }

    #[test]
    fn test_lgpart2() {
        assert_eq!(part2(&parse(&example2())), 2663193);
    }
}
