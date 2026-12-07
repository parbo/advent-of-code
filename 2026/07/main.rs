use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    iter::*,
};

use aoc::{Point, PointDisplay, point_add, point_sub};

#[derive(
    parse_display::Display,
    parse_display::FromStr,
    Debug,
    Clone,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
)]
enum Location {
    #[display("{0} is at {1},{2}")]
    At(String, i64, i64),
    #[display("{0} is {1},{2} from {3}")]
    From(String, i64, i64, String),
    #[display("{0} is between {1} and {2}")]
    Between(String, String, String),
    #[display("{0} is alias for {1}")]
    Alias(String, String),
}

type ParsedItem = Location;
type Parsed = Vec<ParsedItem>;

fn find(
    data: &HashMap<String, BTreeSet<Location>>,
    seen: &mut HashSet<String>,
    needle: &str,
) -> Option<Point> {
    if let Some(nls) = data.get(needle)
        && seen.insert(needle.to_string())
    {
        dbg!(needle, nls);
        for nl in nls {
            if let Some(p) = match nl {
                Location::At(_, x, y) => Some([*x, *y]),
                Location::From(_, x, y, b) => {
                    find(data, seen, b).map(|bloc| [bloc[0] + x, bloc[1] + y])
                }
                Location::Between(_, a, b) => {
                    if let Some(aloc) = find(data, seen, a)
                        && let Some(bloc) = find(data, seen, b)
                    {
                        let minx = bloc[0].min(aloc[0]);
                        let maxx = bloc[0].max(aloc[0]);
                        let miny = bloc[1].min(aloc[1]);
                        let maxy = bloc[1].max(aloc[1]);
                        Some([minx + (maxx - minx) / 2, miny + (maxy - miny) / 2])
                    } else {
                        None
                    }
                }
                Location::Alias(a, b) => find(data, seen, b),
            } {
                return Some(p);
            }
        }
    }
    None
}

fn add_loc(locmap: &mut HashMap<String, BTreeSet<Location>>, a: &str, loc: Location) {
    locmap
        .entry(a.to_string())
        .or_insert_with(BTreeSet::new)
        .insert(loc);
}

fn make_locmap(data: &Parsed) -> HashMap<String, BTreeSet<Location>> {
    let mut locmap = HashMap::new();
    for d in data {
        match d {
            Location::At(a, _, _) => {
                add_loc(&mut locmap, a, d.clone());
            }
            Location::From(a, x, y, b) => {
                add_loc(&mut locmap, a, d.clone());
                add_loc(&mut locmap, b, Location::From(b.clone(), -x, -y, a.clone()));
            }
            Location::Between(a, _, _) => {
                add_loc(&mut locmap, a, d.clone());
            }
            Location::Alias(a, _) => {
                add_loc(&mut locmap, a, d.clone());
            }
        };
    }
    locmap
}

fn get_loc(locs: &BTreeSet<Location>) -> Option<Point> {
    for loc in locs {
        if let Location::At(_, x, y) = loc {
            return Some([*x, *y]);
        }
    }
    None
}

fn remap(loc: &Location, a: &str) -> Location {
    match loc {
        Location::At(_, x, y) => Location::At(a.to_string(), *x, *y),
        Location::From(_, x, y, b) => Location::From(a.to_string(), *x, *y, b.clone()),
        Location::Between(_, b, c) => Location::Between(a.to_string(), b.clone(), c.clone()),
        Location::Alias(_, b) => Location::Alias(a.to_string(), b.clone()),
    }
}

fn remap_all(locs: &BTreeSet<Location>, aliases: &BTreeMap<String, String>) -> BTreeSet<Location> {
    let mut new_locs = BTreeSet::new();
    for loc in locs {
        match loc {
            Location::At(a, x, y) => {}
            Location::From(a, x, y, b) => {
                let mbb = aliases.get(b);
                if let Some(bb) = mbb {
                    new_locs.insert(Location::From(a.to_string(), *x, *y, bb.clone()));
                };
            }
            Location::Between(a, b, c) => {
                let mbb = aliases.get(b);
                let mcc = aliases.get(c);
                match (mbb, mcc) {
                    (Some(bb), Some(cc)) => {
                        new_locs.insert(Location::Between(a.clone(), bb.clone(), cc.clone()));
                    }
                    (Some(bb), None) => {
                        new_locs.insert(Location::Between(a.clone(), bb.clone(), c.clone()));
                    }
                    (None, Some(cc)) => {
                        new_locs.insert(Location::Between(a.clone(), b.clone(), cc.clone()));
                    }
                    (None, None) => {}
                };
            }
            Location::Alias(a, b) => {
                let mbb = aliases.get(b);
                if let Some(bb) = mbb
                    && b != bb
                    && a != bb
                {
                    new_locs.insert(Location::Alias(a.to_string(), bb.clone()));
                };
            }
        }
    }
    new_locs
}

fn is_alias_to_self(loc: &Location) -> bool {
    match loc {
        Location::Alias(a, b) => a == b,
        _ => false,
    }
}

fn find1(locmap: &HashMap<String, BTreeSet<Location>>) -> PointDisplay {
    let mut seen = HashSet::new();
    find(&locmap, &mut seen, "SHOVEL").unwrap().into()
}

fn find2(locmap: &HashMap<String, BTreeSet<Location>>) -> PointDisplay {
    let mut lm = locmap.clone();
    dbg!(lm.len(), lm.iter().filter_map(|x| get_loc(x.1)).count());
    let mut tot = 0;
    for (k, locs) in &lm {
        tot += locs.len();
    }
    dbg!(tot);
    let mut loops = 0;
    loop {
        let mut new_lm = HashMap::new();
        let mut new_aliases = BTreeMap::new();
        for (k, locs) in lm.iter() {
            assert!(
                locs.iter()
                    .filter(|x| matches!(x, Location::At(_, _, _)))
                    .count()
                    <= 1,
                "{:?}",
                locs
            );
            if let Some(loc) = get_loc(locs) {
                // Replace with known location
                new_lm
                    .entry(k.clone())
                    .or_insert_with(BTreeSet::new)
                    .insert(Location::At(k.clone(), loc[0], loc[1]));
            } else {
                for loc in locs {
                    // Keep known fact
                    new_lm
                        .entry(k.clone())
                        .or_insert_with(BTreeSet::new)
                        .insert(loc.clone());
                    match loc {
                        Location::Alias(a, b) => {
                            let aloc = lm.get(a);
                            let bloc = lm.get(b);
                            if let Some(al) = aloc {
                                println!("alias: {:?} -> {} at {:?}", loc, b, al);
                                new_lm
                                    .entry(b.clone())
                                    .or_insert_with(BTreeSet::new)
                                    .extend(
                                        al.iter()
                                            .map(|x| remap(x, b))
                                            .filter(|x| !is_alias_to_self(x)),
                                    );
                            }
                            if let Some(bl) = bloc {
                                println!("alias: {:?} -> {} at {:?}", loc, a, bl);
                                new_lm
                                    .entry(a.clone())
                                    .or_insert_with(BTreeSet::new)
                                    .extend(
                                        bl.iter()
                                            .map(|x| remap(x, a))
                                            .filter(|x| !is_alias_to_self(x)),
                                    );
                            }
                        }
                        Location::From(a, x, y, b) => {
                            let ma = lm.get(a).and_then(get_loc);
                            let mb = lm.get(b).and_then(get_loc);
                            if let Some(pa) = ma {
                                let pb = [pa[0] - *x, pa[1] - *y];
                                println!("from: {:?} {} -> {} at {:?}", pa, loc, b, pb);
                                new_lm
                                    .entry(b.clone())
                                    .or_insert_with(BTreeSet::new)
                                    .insert(Location::At(b.clone(), pb[0], pb[1]));
                            }
                            if let Some(pb) = mb {
                                let pa = [pb[0] + *x, pb[1] + *y];
                                println!("from rev: {:?} {} -> {} at {:?}", pb, loc, a, pa);
                                new_lm
                                    .entry(a.clone())
                                    .or_insert_with(BTreeSet::new)
                                    .insert(Location::At(a.clone(), pa[0], pa[1]));
                            }
                            // Search for other From with same coords
                            for loc2 in locs {
                                if loc == loc2 {
                                    continue;
                                }
                                if let Location::From(aa, xx, yy, bb) = loc2 {
                                    if a == aa && x == xx && y == yy && b != bb {
                                        new_lm
                                            .entry(b.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(b.clone(), bb.clone()));
                                        new_lm
                                            .entry(bb.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(bb.clone(), b.clone()));
                                    }
                                    if b == bb && x == xx && y == yy {
                                        new_lm
                                            .entry(a.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(a.clone(), aa.clone()));
                                        new_lm
                                            .entry(aa.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(aa.clone(), a.clone()));
                                        new_aliases.insert(a.clone(), aa.clone());
                                        new_aliases.insert(aa.clone(), a.clone());
                                    }
                                }
                            }
                        }
                        Location::Between(a, b, c) => {
                            let ma = lm.get(a).and_then(get_loc);
                            let mb = lm.get(b).and_then(get_loc);
                            let mc = lm.get(c).and_then(get_loc);
                            if let Some(pb) = mb
                                && let Some(pc) = mc
                            {
                                let minx = pc[0].min(pb[0]);
                                let maxx = pc[0].max(pb[0]);
                                let miny = pc[1].min(pb[1]);
                                let maxy = pc[1].max(pb[1]);
                                let pa = [minx + (maxx - minx) / 2, miny + (maxy - miny) / 2];
                                println!("between: {:?} -> {} at {:?}", loc, a, pa);
                                new_lm
                                    .entry(a.clone())
                                    .or_insert_with(BTreeSet::new)
                                    .insert(Location::At(a.clone(), pa[0], pa[1]));
                            } else if let Some(pa) = ma
                                && let Some(pb) = mb
                            {
                                let d = point_sub(pa, pb);
                                let pc = point_add(point_add(pb, d), d);
                                println!("between: {:?} -> {} at {:?}", loc, c, pc);
                                new_lm
                                    .entry(c.clone())
                                    .or_insert_with(BTreeSet::new)
                                    .insert(Location::At(c.clone(), pc[0], pc[1]));
                            } else if let Some(pa) = ma
                                && let Some(pc) = mc
                            {
                                let d = point_sub(pa, pc);
                                let pb = point_add(point_add(pc, d), d);
                                println!("between: {:?} -> {} at {:?}", loc, b, pb);
                                new_lm
                                    .entry(b.clone())
                                    .or_insert_with(BTreeSet::new)
                                    .insert(Location::At(b.clone(), pb[0], pb[1]));
                            }
                            // Search for other Between with same ends
                            for loc2 in locs {
                                if loc == loc2 {
                                    continue;
                                }
                                if let Location::Between(aa, bb, cc) = loc2 {
                                    if a == aa && c == cc && b != bb {
                                        new_lm
                                            .entry(b.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(b.clone(), bb.clone()));
                                        new_lm
                                            .entry(bb.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(bb.clone(), b.clone()));
                                        new_aliases.insert(b.clone(), bb.clone());
                                        new_aliases.insert(bb.clone(), b.clone());
                                    } else if a == aa && b == bb && c != cc {
                                        new_lm
                                            .entry(c.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(c.clone(), cc.clone()));
                                        new_lm
                                            .entry(cc.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(cc.clone(), c.clone()));
                                        new_aliases.insert(c.clone(), cc.clone());
                                        new_aliases.insert(cc.clone(), c.clone());
                                    } else if b == bb && c == cc && a != aa {
                                        new_lm
                                            .entry(a.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(a.clone(), aa.clone()));
                                        new_lm
                                            .entry(aa.clone())
                                            .or_insert_with(BTreeSet::new)
                                            .insert(Location::Alias(aa.clone(), a.clone()));
                                        new_aliases.insert(a.clone(), aa.clone());
                                        new_aliases.insert(aa.clone(), a.clone());
                                    }
                                }
                            }
                        }
                        _ => panic!(), // should be found in the first if
                    }
                }
            }
        }
        new_aliases.retain(|a, b| a != b);
        for (k, locs) in &mut new_lm {
            let remapped = remap_all(locs, &new_aliases);
            if !remapped.is_empty() {
                dbg!(&locs, &remapped);
                locs.extend(remapped);
            }
        }
        dbg!(
            loops,
            new_lm.len(),
            new_lm.iter().filter_map(|x| get_loc(x.1)).count()
        );
        loops += 1;
        let mut tot = 0;
        for (k, locs) in &new_lm {
            tot += locs.len();
            //            dbg!(k, locs);
        }
        dbg!(tot);
        if lm == new_lm {
            break;
        }
        lm = new_lm;
    }

    println!("================================================================");
    println!("================================================================");
    println!("================================================================");
    println!("================================================================");
    println!("================================================================");

    // dbg!(
    //     &lm.iter()
    //         .filter(|x| get_loc(x.1).is_none())
    //         .collect::<HashMap<_, _>>()
    // );
    // dbg!(&lm);
    let mut seen = HashSet::new();
    find(&lm, &mut seen, "X").unwrap().into()
}

fn part1(data: &Parsed) -> PointDisplay {
    let locmap = make_locmap(data);
    find1(&locmap)
}

fn part2(data: &Parsed) -> PointDisplay {
    let locmap = make_locmap(data);
    find2(&locmap)
}

fn parse(lines: &[String]) -> Parsed {
    lines.iter().map(|x| x.parse().unwrap()).collect()
}

fn main() {
    aoc::run_main(parse, part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<String> {
        vec![
            "A is at 10606,13707".into(),
            "B is +17,-161 from A".into(),
            "C is -91,+60 from D".into(),
            "E is at 10379,13888".into(),
            "G is +0,-0 from H".into(),
            "SHOVEL is between F and C".into(),
            "F is at 9960,13817".into(),
            "D is between E and B".into(),
        ]
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(&example())), aoc::PointDisplay([10185, 13797]));
    }
}
