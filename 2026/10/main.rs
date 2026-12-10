use aoc::{DIRECTIONS, Grid, Point, point_add};

type ParsedItem = Vec<Vec<char>>;
type Parsed = Vec<ParsedItem>;

fn split_grid(g: &ParsedItem) -> Vec<ParsedItem> {
    let (min, max) = g.extents();
    let splits = (min[0]..=max[0])
        .filter(|x| (min[1]..=max[1]).all(|y| g.get_value([*x, y]) == Some('#')))
        .collect::<Vec<i64>>();
    let mut gs = vec![];
    for w in splits.windows(2) {
        let start = w[0];
        let end = w[1];
        let mut gg = vec![vec!['#'; (end + 1 - start) as usize]; g.len()];
        gg.blit_rect([0, 0], g, [start, 0], [end, g.len() as i64]);
        gs.push(gg);
    }
    gs
}

fn solve(gg: &ParsedItem) -> i64 {
    let start = gg.points().find(|p| gg.get_value(*p) == Some('@')).unwrap();
    let goal = gg.points().find(|p| gg.get_value(*p) == Some('S')).unwrap();
    let (_cost, path) =
        aoc::astar_grid(gg, |_p, v| *v != '#', |_, _, _, _| Some(1), start, goal).unwrap();
    (path.len() - 1) as i64
}

fn part1(data: &Parsed) -> i64 {
    data.iter()
        .map(|g| split_grid(g).iter().map(solve).sum::<i64>())
        .product()
}

fn broadcast(grid: &ParsedItem) -> i64 {
    let rooms = split_grid(grid);
    let (robots, shelters): (Vec<_>, Vec<_>) = rooms
        .iter()
        .map(|room| {
            (
                room.points()
                    .find(|p| room.get_value(*p) == Some('@'))
                    .unwrap(),
                room.points()
                    .find(|p| room.get_value(*p) == Some('S'))
                    .unwrap(),
            )
        })
        .unzip();
    let distances = rooms
        .iter()
        .zip(&shelters)
        .map(|(room, &shelter)| room.distance_field(shelter, |_, &c| c != '#'))
        .collect::<Vec<_>>();
    assert!(
        robots
            .iter()
            .zip(&distances)
            .all(|(r, field)| field.contains_key(r)),
        "A robot cannot reach its shelter"
    );
    // Each field accounts for walls. Robots move simultaneously, so the
    // largest individual distance is a lower bound on broadcasts remaining.
    let score = |rs: &[Point]| {
        rs.iter()
            .zip(&distances)
            .map(|(r, field)| field[r])
            .max()
            .unwrap()
    };
    let (cost, _) = aoc::astar(
        robots,
        |rs| *rs == shelters,
        |rs| {
            DIRECTIONS.map(|d| {
                let new_robots = rs
                    .iter()
                    .zip(&distances)
                    .map(|(p, field)| {
                        let np = point_add(*p, d);
                        if field.contains_key(&np) { np } else { *p }
                    })
                    .collect::<Vec<_>>();
                (new_robots, 1i64)
            })
        },
        |rs| score(rs),
    )
    .expect("No broadcast sequence reaches all shelters");
    cost
}

fn part2(data: &Parsed) -> i64 {
    data.iter().map(broadcast).product()
}

fn parse(lines: &[String]) -> Parsed {
    aoc::split_by_empty_line(lines)
        .iter()
        .map(aoc::parse_grid)
        .collect()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<String> {
        let s = include_str!("example.txt");
        s.lines().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), 48384);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(&example())), 21 * 16 * 34);
    }

    #[test]
    fn test_broadcast_examples() {
        let lengths = parse(&example()).iter().map(broadcast).collect::<Vec<_>>();
        assert_eq!(lengths, [21, 16, 34]);
    }
}
