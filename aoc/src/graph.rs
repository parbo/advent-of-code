//! Graph construction and pathfinding on graphs and grids.

use crate::collections::{FxHashMap, FxHashSet};
use crate::geometry::{
    manhattan, neighbors, point_add, Point, DIRECTIONS, DIRECTIONS_INCL_DIAGONALS,
};
use crate::grid::Grid;
pub use petgraph::algo;
pub use petgraph::graph::{DiGraph, Graph, UnGraph};
pub use petgraph::graphmap::{DiGraphMap, GraphMap, UnGraphMap};
pub use petgraph::{visit, Directed, Direction::Outgoing};
use std::{cmp::Reverse, collections::BinaryHeap};

pub fn grid_to_undirected_graph<T>(
    grid: &dyn Grid<T>,
    is_node: fn(&Point, &T) -> bool,
    get_edge_cost: fn(&Point, &T, &Point, &T) -> Option<i64>,
    directions: usize,
) -> UnGraphMap<Point, i64>
where
    T: PartialEq + Copy,
{
    let directions = match directions {
        4 => DIRECTIONS.to_vec(),
        8 => DIRECTIONS_INCL_DIAGONALS.to_vec(),
        _ => panic!(),
    };

    let mut graph = UnGraphMap::new();
    let (min, max) = grid.extents();

    for y in min[1]..=max[1] {
        for x in min[0]..=max[0] {
            let p: Point = [x, y];
            if let Some(c) = grid.get_value(p) {
                if is_node(&p, &c) {
                    let gp = graph.add_node(p);
                    for d in &directions {
                        let np = point_add(p, *d);
                        if np[0] >= min[0] && np[0] <= max[0] && np[1] >= min[1] && np[1] <= max[1]
                        {
                            if let Some(nc) = grid.get_value(np) {
                                if is_node(&np, &nc) {
                                    if let Some(e) = get_edge_cost(&p, &c, &np, &nc) {
                                        let gnp = graph.add_node(np);
                                        // Make sure it's an undirected graph
                                        if let Some(ew) = graph.edge_weight(gp, gnp) {
                                            assert_eq!(e, *ew);
                                        }
                                        graph.add_edge(gp, gnp, e);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    graph
}

pub fn grid_to_directed_graph<T>(
    grid: &dyn Grid<T>,
    is_node: fn(&Point, &T) -> bool,
    get_edge_cost: fn(&Point, &T, &Point, &T) -> Option<i64>,
    directions: usize,
) -> DiGraphMap<Point, i64>
where
    T: PartialEq + Copy,
{
    let directions = match directions {
        4 => DIRECTIONS.to_vec(),
        8 => DIRECTIONS_INCL_DIAGONALS.to_vec(),
        _ => panic!(),
    };

    let mut graph = DiGraphMap::new();
    let (min, max) = grid.extents();

    for y in min[1]..=max[1] {
        for x in min[0]..=max[0] {
            let p: Point = [x, y];
            if let Some(c) = grid.get_value(p) {
                if is_node(&p, &c) {
                    let gp = graph.add_node(p);
                    for d in &directions {
                        let np = point_add(p, *d);
                        if np[0] >= min[0] && np[0] <= max[0] && np[1] >= min[1] && np[1] <= max[1]
                        {
                            if let Some(nc) = grid.get_value(np) {
                                if is_node(&np, &nc) {
                                    if let Some(e) = get_edge_cost(&p, &c, &np, &nc) {
                                        let gnp = graph.add_node(np);
                                        graph.add_edge(gp, gnp, e);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    graph
}

pub fn astar_graph<T: petgraph::EdgeType>(
    graph: &GraphMap<Point, i64, T>,
    start: Point,
    goal: Point,
) -> Option<(i64, Vec<Point>)> {
    petgraph::algo::astar(
        &graph,
        start,
        |finish| finish == goal,                             // is finish
        |(_n1, _n2, e)| *e,                                  // true cost
        |n| (goal[0] - n[0]).abs() + (goal[1] - n[1]).abs(), // estimated cost: manhattan distance}
    )
}
pub fn astar_grid<T>(
    grid: &dyn Grid<T>,
    is_node: fn(&Point, &T) -> bool,
    get_edge_cost: fn(&Point, &T, &Point, &T) -> Option<i64>,
    start: Point,
    goal: Point,
) -> Option<(i64, Vec<Point>)>
where
    T: PartialEq + Copy,
{
    let mut frontier = BinaryHeap::new();
    let mut came_from = FxHashMap::default();
    let mut gscore = FxHashMap::default();
    let mut fscore = FxHashMap::default();
    gscore.insert(start, 0);
    fscore.insert(start, manhattan(start, goal));
    frontier.push(Reverse((manhattan(start, goal), start)));
    while let Some(Reverse((_est, current))) = frontier.pop() {
        if current == goal {
            let mut path = vec![goal];
            let mut curr = goal;
            while curr != start {
                curr = came_from[&curr];
                path.push(curr)
            }
            return Some((gscore.get_value(goal).unwrap(), path));
        }
        let g = *gscore.entry(current).or_insert(i64::MAX);
        let curr_val = grid.get_value(current).unwrap();
        for nb in neighbors(current) {
            if let Some(value) = grid.get_value(nb) {
                if is_node(&nb, &value) {
                    if let Some(edge_cost) = get_edge_cost(&current, &curr_val, &nb, &value) {
                        let new_g = g + edge_cost;
                        let nb_g = gscore.entry(nb).or_insert(i64::MAX);
                        if new_g < *nb_g {
                            came_from.insert(nb, current);
                            *nb_g = new_g;
                            let new_f = new_g + manhattan(goal, nb);
                            *fscore.entry(nb).or_insert(i64::MAX) = new_f;
                            frontier.push(Reverse((new_f, nb)));
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn dijkstra_grid<T>(
    grid: &dyn Grid<T>,
    is_node: fn(&Point, &T) -> bool,
    get_edge_cost: fn(&Point, &T, &Point, &T) -> Option<i64>,
    start: Point,
    goal: Point,
) -> Option<(i64, Vec<Point>)>
where
    T: PartialEq + Copy,
{
    let mut frontier = BinaryHeap::new();
    let mut visited: FxHashSet<Point> = FxHashSet::default();
    let mut came_from = FxHashMap::default();
    frontier.push(Reverse((0, start)));
    while let Some(Reverse((score, current))) = frontier.pop() {
        if visited.contains(&current) {
            continue;
        }
        if current == goal {
            let mut path = vec![goal];
            let mut curr = goal;
            while curr != start {
                curr = came_from[&curr];
                path.push(curr)
            }
            return Some((score, path.into_iter().rev().collect()));
        }
        let curr_val = grid.get_value(current).unwrap();
        for nb in neighbors(current) {
            if visited.contains(&nb) {
                continue;
            }
            if let Some(value) = grid.get_value(nb) {
                if is_node(&nb, &value) {
                    if let Some(edge_cost) = get_edge_cost(&current, &curr_val, &nb, &value) {
                        let new_score = score + edge_cost;
                        came_from.insert(nb, current);
                        frontier.push(Reverse((new_score, nb)));
                    }
                }
            }
        }
        visited.insert(current);
    }
    None
}
