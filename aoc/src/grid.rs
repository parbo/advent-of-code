//! Rectangular grids, parsing, transformations, and iteration.

use crate::collections::FxHashMap;
use crate::font::SMALLFONT;
use crate::geometry::{neighbors, plot_line, point_add, Point};
use image::Rgb;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::marker::PhantomData;

pub fn parse_grid<'a, I, J>(lines: I) -> Vec<Vec<char>>
where
    I: IntoIterator<Item = &'a J>,
    J: AsRef<str> + 'a,
{
    lines
        .into_iter()
        .map(|x| AsRef::as_ref(x).chars().collect())
        .collect()
}

pub fn parse_grid_to<'a, I, J, T>(lines: I, f: fn(char) -> T) -> Vec<Vec<T>>
where
    I: IntoIterator<Item = &'a J>,
    J: AsRef<str> + 'a,
{
    lines
        .into_iter()
        .map(|x| AsRef::as_ref(x).chars().map(f).collect())
        .collect()
}

pub fn parse_grid_to_sparse<'a, I, J, T>(lines: I, f: fn(char) -> Option<T>) -> FxHashMap<Point, T>
where
    I: IntoIterator<Item = &'a J>,
    J: AsRef<str> + 'a,
{
    let mut grid = FxHashMap::default();
    for (y, line) in lines.into_iter().enumerate() {
        for (x, c) in AsRef::as_ref(line).chars().enumerate() {
            if let Some(t) = f(c) {
                grid.insert([x as i64, y as i64], t);
            }
        }
    }
    grid
}
pub struct GridIteratorHelper {
    extents: (Point, Point),
    curr: Option<Point>,
}

impl Iterator for GridIteratorHelper {
    type Item = Point;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some([x, y]) = self.curr {
            let c = if x < self.extents.1[0] {
                Some([x + 1, y])
            } else if y < self.extents.1[1] {
                Some([self.extents.0[0], y + 1])
            } else {
                None
            };
            let curr = self.curr;
            self.curr = c;
            curr
        } else {
            None
        }
    }
}

pub trait Grid<T>
where
    T: PartialEq + Copy,
{
    fn get_value(&self, pos: Point) -> Option<T>;
    fn set_value(&mut self, pos: Point, value: T);
    fn extents(&self) -> (Point, Point);
    fn points(&self) -> GridIteratorHelper {
        let extents = self.extents();
        GridIteratorHelper {
            extents,
            curr: Some(extents.0),
        }
    }

    /// Computes shortest four-directional step counts from `start`.
    ///
    /// The returned sparse field contains only reachable, passable cells.
    /// The start has distance zero; a missing or blocked start yields an empty
    /// field. Each move costs one step. Missing cells cannot be traversed,
    /// so this works with both dense grids and sparse maps.
    ///
    /// Build a field from a goal to obtain distances *to* it, provided movement
    /// is symmetric. The passability predicate describes cells, not directed
    /// edges or weighted movement.
    ///
    /// ```
    /// use aoc::{parse_grid, Grid};
    ///
    /// let grid = parse_grid(&["...", "##.", "..."]);
    /// let distances = grid.distance_field([0, 0], |_, &c| c != '#');
    /// assert_eq!(distances[&[0, 0]], 0);
    /// assert_eq!(distances[&[0, 2]], 6); // Must walk around the wall.
    /// assert!(!distances.contains_key(&[0, 1]));
    /// ```
    fn distance_field(
        &self,
        start: Point,
        passable: impl FnMut(&Point, &T) -> bool,
    ) -> FxHashMap<Point, i64>
    where
        Self: Sized,
    {
        self.distance_field_multi([start], passable)
    }

    /// Computes shortest step counts from the nearest passable source.
    ///
    /// Like [`Grid::distance_field`], but all valid sources start at distance
    /// zero. Duplicate, missing, and blocked sources are ignored. An empty
    /// source set yields an empty field.
    ///
    /// ```
    /// use aoc::{parse_grid, Grid};
    ///
    /// let grid = parse_grid(&["....."]);
    /// let distances = grid.distance_field_multi([[0, 0], [4, 0]], |_, _| true);
    /// assert_eq!(distances[&[1, 0]], 1);
    /// assert_eq!(distances[&[2, 0]], 2);
    /// assert_eq!(distances[&[3, 0]], 1);
    /// ```
    fn distance_field_multi(
        &self,
        starts: impl IntoIterator<Item = Point>,
        mut passable: impl FnMut(&Point, &T) -> bool,
    ) -> FxHashMap<Point, i64>
    where
        Self: Sized,
    {
        let mut distances = FxHashMap::default();
        let mut todo = VecDeque::new();
        for start in starts {
            if distances.contains_key(&start) {
                continue;
            }
            if let Some(value) = self.get_value(start) {
                if passable(&start, &value) {
                    distances.insert(start, 0);
                    todo.push_back(start);
                }
            }
        }
        while let Some(current) = todo.pop_front() {
            let distance = distances[&current] + 1;
            for next in neighbors(current) {
                if distances.contains_key(&next) {
                    continue;
                }
                if let Some(value) = self.get_value(next) {
                    if passable(&next, &value) {
                        distances.insert(next, distance);
                        todo.push_back(next);
                    }
                }
            }
        }
        distances
    }

    fn flip_horizontal(&mut self);
    fn flip_vertical(&mut self);
    fn transpose(&mut self);
    fn rotate_90_cw(&mut self) {
        self.transpose();
        self.flip_horizontal();
    }
    fn rotate_180_cw(&mut self) {
        self.flip_vertical();
        self.flip_horizontal();
    }
    fn rotate_270_cw(&mut self) {
        self.transpose();
        self.flip_vertical();
    }
    fn fill(&mut self, pos: Point, value: T) {
        let ([min_x, min_y], [max_x, max_y]) = self.extents();
        if let Some(old) = self.get_value(pos) {
            if value != old {
                let mut todo = vec![];
                todo.push(pos);
                while let Some(p) = todo.pop() {
                    if let Some(curr) = self.get_value(p) {
                        if curr == old {
                            self.set_value(p, value);
                            if p[0] > min_x {
                                todo.push([p[0] - 1, p[1]]);
                            }
                            if p[0] < max_x {
                                todo.push([p[0] + 1, p[1]]);
                            }
                            if p[1] > min_y {
                                todo.push([p[0], p[1] - 1]);
                            }
                            if p[1] < max_y {
                                todo.push([p[0], p[1] + 1]);
                            }
                        }
                    }
                }
            }
        }
    }
    fn line(&mut self, a: Point, b: Point, value: T) {
        let line = plot_line(a, b);
        for p in line {
            self.set_value(p, value);
        }
    }
    fn blit(&mut self, pos: Point, g: &dyn Grid<T>) {
        let (start, end) = g.extents();
        self.blit_rect(pos, g, start, end);
    }
    fn blit_rect(&mut self, pos: Point, g: &dyn Grid<T>, start: Point, end: Point) {
        let ([min_x, min_y], [max_x, max_y]) = g.extents();
        let min_xx = min_x.max(start[0]);
        let min_yy = min_y.max(start[1]);
        let max_xx = max_x.min(end[0]);
        let max_yy = max_y.min(end[1]);
        for (dy, yy) in (min_yy..=max_yy).enumerate() {
            for (dx, xx) in (min_xx..=max_xx).enumerate() {
                let [xxx, yyy] = point_add(pos, [dx as i64, dy as i64]);
                if let Some(v) = g.get_value([xx, yy]) {
                    self.set_value([xxx, yyy], v);
                }
            }
        }
    }
    fn text_ch(&mut self, c: char, pos: Point, value: T) {
        let mut tmp = [0u8; 4];
        let s = c.encode_utf8(&mut tmp);
        self.text(s, pos, value);
    }

    fn text(&mut self, a: &str, mut pos: Point, value: T) {
        let (w, h) = SMALLFONT.glyph_size();
        for c in a.chars() {
            if let Some(glyph) = SMALLFONT.glyph(c as u32) {
                for y in 0..h {
                    for x in 0..w {
                        let byte = y + (x / 8);
                        let bit = 7 - (x % 8);
                        if (glyph[byte as usize] & (1 << bit)) == 0 {
                            // Do nothing
                        } else {
                            self.set_value(point_add(pos, [x as i64, y as i64]), value);
                        }
                    }
                }
            }
            pos[0] += w as i64;
        }
    }
}

pub trait GridConvert<G, T, U>
where
    Self: Grid<T> + Clone + Sized,
    T: PartialEq + Copy,
    U: PartialEq + Copy,
{
    fn blit_rect_convert(
        &mut self,
        pos: Point,
        g: &dyn Grid<U>,
        start: Point,
        end: Point,
        convert: fn(U) -> T,
    );
}

impl<G, T, U> GridConvert<G, T, U> for G
where
    G: Grid<T> + Clone + Sized,
    T: PartialEq + Copy,
    U: PartialEq + Copy,
{
    // pos is position to blit to, start/end is the rect to copy from grid
    fn blit_rect_convert(
        &mut self,
        pos: Point,
        g: &dyn Grid<U>,
        start: Point,
        end: Point,
        convert: fn(U) -> T,
    ) {
        let ([min_x, min_y], [max_x, max_y]) = g.extents();
        let min_xx = min_x.max(start[0]);
        let min_yy = min_y.max(start[1]);
        let max_xx = max_x.min(end[0]);
        let max_yy = max_y.min(end[1]);
        for (dy, yy) in (min_yy..=max_yy).enumerate() {
            for (dx, xx) in (min_xx..=max_xx).enumerate() {
                let [xxx, yyy] = point_add(pos, [dx as i64, dy as i64]);
                if let Some(v) = g.get_value([xx, yy]) {
                    self.set_value([xxx, yyy], convert(v));
                }
            }
        }
    }
}

pub struct GridFlipIteratorHelper<G, T>
where
    G: Grid<T> + Clone,
    T: PartialEq + Copy,
{
    rot: usize,
    flip: bool,
    phantom: PhantomData<T>,
    grid: G,
}

impl<G, T> Iterator for GridFlipIteratorHelper<G, T>
where
    G: Grid<T> + Clone,
    T: PartialEq + Copy,
{
    type Item = G;

    fn next(&mut self) -> Option<Self::Item> {
        if self.rot > 3 {
            return None;
        }
        let mut g = self.grid.clone();
        match self.rot {
            0 => {}
            1 => g.rotate_90_cw(),
            2 => g.rotate_180_cw(),
            3 => g.rotate_270_cw(),
            _ => panic!(),
        }
        if self.flip {
            g.flip_horizontal();
        }
        if !self.flip {
            self.flip = true;
        } else {
            self.flip = false;
            self.rot += 1;
        }
        Some(g)
    }
}

pub trait GridTranspose<G, T>
where
    Self: Grid<T> + Clone + Sized,
    T: PartialEq + Copy,
{
    // Note: consumes self
    fn into_transpositions(self) -> GridFlipIteratorHelper<Self, T>;
    fn transpositions(&self) -> GridFlipIteratorHelper<Self, T>;
}

impl<G, T> GridTranspose<G, T> for G
where
    G: Grid<T> + Clone + Sized,
    T: PartialEq + Copy,
{
    fn into_transpositions(self) -> GridFlipIteratorHelper<Self, T> {
        let grid = self;
        GridFlipIteratorHelper {
            rot: 0,
            flip: false,
            phantom: PhantomData,
            grid,
        }
    }
    fn transpositions(&self) -> GridFlipIteratorHelper<Self, T> {
        let grid = self.clone();
        GridFlipIteratorHelper {
            rot: 0,
            flip: false,
            phantom: PhantomData,
            grid,
        }
    }
}

impl<S: ::std::hash::BuildHasher, T> Grid<T> for HashMap<Point, T, S>
where
    T: Clone + Copy + Default + PartialEq,
{
    fn get_value(&self, pos: Point) -> Option<T> {
        self.get(&pos).copied()
    }
    fn set_value(&mut self, pos: Point, value: T) {
        *self.entry(pos).or_insert(value) = value;
    }
    fn extents(&self) -> (Point, Point) {
        let min_x = self.keys().map(|p| p[0]).min().unwrap_or(0);
        let min_y = self.keys().map(|p| p[1]).min().unwrap_or(0);
        let max_x = self.keys().map(|p| p[0]).max().unwrap_or(0);
        let max_y = self.keys().map(|p| p[1]).max().unwrap_or(0);
        ([min_x, min_y], [max_x, max_y])
    }
    fn flip_horizontal(&mut self) {
        let ([min_x, _min_y], [max_x, _max_y]) = self.extents();
        let mut new_grid = FxHashMap::default();
        for ([x, y], v) in self.iter() {
            let new_x = max_x - (x - min_x);
            new_grid.insert([new_x, *y], *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn flip_vertical(&mut self) {
        let ([_min_x, min_y], [_max_x, max_y]) = self.extents();
        let mut new_grid = FxHashMap::default();
        for ([x, y], v) in self.iter() {
            let new_y = max_y - (y - min_y);
            new_grid.insert([*x, new_y], *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn transpose(&mut self) {
        let mut new_grid = FxHashMap::default();
        for ([x, y], v) in self.iter() {
            new_grid.insert([*y, *x], *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
}

impl<T> Grid<T> for BTreeMap<Point, T>
where
    T: Clone + Copy + Default + PartialEq,
{
    fn get_value(&self, pos: Point) -> Option<T> {
        self.get(&pos).copied()
    }
    fn set_value(&mut self, pos: Point, value: T) {
        *self.entry(pos).or_insert(value) = value;
    }
    fn extents(&self) -> (Point, Point) {
        let min_x = self.keys().map(|p| p[0]).min().unwrap_or(0);
        let min_y = self.keys().map(|p| p[1]).min().unwrap_or(0);
        let max_x = self.keys().map(|p| p[0]).max().unwrap_or(0);
        let max_y = self.keys().map(|p| p[1]).max().unwrap_or(0);
        ([min_x, min_y], [max_x, max_y])
    }
    fn flip_horizontal(&mut self) {
        let ([min_x, _min_y], [max_x, _max_y]) = self.extents();
        let mut new_grid = FxHashMap::default();
        for ([x, y], v) in self.iter() {
            let new_x = max_x - (x - min_x);
            new_grid.insert([new_x, *y], *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn flip_vertical(&mut self) {
        let ([_min_x, min_y], [_max_x, max_y]) = self.extents();
        let mut new_grid = FxHashMap::default();
        for ([x, y], v) in self.iter() {
            let new_y = max_y - (y - min_y);
            new_grid.insert([*x, new_y], *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn transpose(&mut self) {
        let mut new_grid = FxHashMap::default();
        for ([x, y], v) in self.iter() {
            new_grid.insert([*y, *x], *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
}

impl<T> Grid<T> for Vec<Vec<T>>
where
    T: Clone + Copy + Default + PartialEq,
{
    fn get_value(&self, pos: Point) -> Option<T> {
        let [x, y] = pos;
        if let Some(line) = self.get(y as usize) {
            if let Some(c) = line.get(x as usize) {
                return Some(*c);
            }
        }
        None
    }
    fn set_value(&mut self, pos: Point, value: T) {
        let [x, y] = pos;
        if let Some(line) = self.get_mut(y as usize) {
            if let Some(c) = line.get_mut(x as usize) {
                *c = value;
            }
        }
    }
    fn extents(&self) -> (Point, Point) {
        if !self.is_empty() && !self[0].is_empty() {
            return (
                [0, 0],
                [(self[0].len() - 1) as i64, (self.len() - 1) as i64],
            );
        }
        ([0, 0], [0, 0])
    }
    fn flip_horizontal(&mut self) {
        let ([min_x, min_y], [max_x, max_y]) = self.extents();
        let mut new_vec = self.clone();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let v = self[y as usize][x as usize];
                let new_x = max_x - (x - min_x);
                new_vec[y as usize][new_x as usize] = v;
            }
        }
        *self = new_vec;
    }
    fn flip_vertical(&mut self) {
        let ([min_x, min_y], [max_x, max_y]) = self.extents();
        let mut new_vec = self.clone();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let v = self[y as usize][x as usize];
                let new_y = max_y - (y - min_y);
                new_vec[new_y as usize][x as usize] = v;
            }
        }
        *self = new_vec;
    }
    fn transpose(&mut self) {
        let ([min_x, min_y], [max_x, max_y]) = self.extents();
        let width = (max_x - min_x + 1) as usize;
        let height = (max_y - min_y + 1) as usize;
        // Make a vec with the transposed dimensions
        let mut new_vec = Vec::with_capacity(width);
        for _ in min_x..=max_x {
            let mut row = Vec::with_capacity(height);
            row.resize_with(height, Default::default);
            new_vec.push(row);
        }
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let v = self[y as usize][x as usize];
                new_vec[x as usize][y as usize] = v;
            }
        }
        *self = new_vec;
    }
}

impl Grid<[u8; 3]> for image::RgbImage {
    fn get_value(&self, pos: Point) -> Option<[u8; 3]> {
        let x = pos[0] as u32;
        let y = pos[1] as u32;
        // This is [min, max[
        let (min_x, min_y) = (0, 0);
        let (max_x, max_y) = self.dimensions();
        if x >= min_x && x < max_x && y >= min_y && y < max_y {
            let Rgb(rgb) = self.get_pixel(x, y);
            Some(*rgb)
        } else {
            None
        }
    }
    fn set_value(&mut self, pos: Point, value: [u8; 3]) {
        let x = pos[0] as u32;
        let y = pos[1] as u32;
        // This is [min, max[
        let (min_x, min_y) = (0, 0);
        let (max_x, max_y) = self.dimensions();
        if x >= min_x && x < max_x && y >= min_y && y < max_y {
            self.put_pixel(x, y, Rgb(value));
        }
    }
    fn extents(&self) -> (Point, Point) {
        // This is [min, max[
        let (min_x, min_y) = (0, 0);
        let (max_x, max_y) = self.dimensions();
        (
            [min_x as i64, min_y as i64],
            [max_x as i64 - 1, max_y as i64 - 1],
        )
    }
    fn flip_horizontal(&mut self) {
        image::imageops::flip_horizontal_in_place(self);
    }
    fn flip_vertical(&mut self) {
        image::imageops::flip_vertical_in_place(self);
    }
    fn rotate_90_cw(&mut self) {
        let new = image::imageops::rotate90(self);
        *self = new;
    }
    fn rotate_180_cw(&mut self) {
        image::imageops::rotate180_in_place(self);
    }
    fn rotate_270_cw(&mut self) {
        let new = image::imageops::rotate270(self);
        *self = new;
    }
    fn transpose(&mut self) {
        self.rotate_270_cw();
        self.flip_horizontal()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_fields_follow_corridors_and_exclude_unreachable_cells() {
        let grid = parse_grid(&["...#.", "##.#.", "...#."]);
        let distances = grid.distance_field([0, 0], |_, &c| c != '#');
        assert_eq!(distances.len(), 7);
        assert_eq!(distances[&[0, 2]], 6);
        assert!(!distances.contains_key(&[0, 1]));
        assert!(!distances.contains_key(&[4, 0]));
        assert!(!distances.contains_key(&[-1, 0]));
    }

    #[test]
    fn distance_fields_support_sparse_grids_and_negative_coordinates() {
        let grid =
            FxHashMap::from_iter([([-2, 1], '.'), ([-1, 1], '.'), ([0, 1], '.'), ([2, 1], '.')]);
        let distances = grid.distance_field([-2, 1], |_, _| true);
        assert_eq!(
            distances,
            FxHashMap::from_iter([([-2, 1], 0), ([-1, 1], 1), ([0, 1], 2)])
        );
    }

    #[test]
    fn distance_fields_use_the_nearest_source() {
        let grid = parse_grid(&["....."]);
        let distances = grid.distance_field_multi([[0, 0], [4, 0], [0, 0]], |_, _| true);
        let row: Vec<_> = (0..5).map(|x| distances[&[x, 0]]).collect();
        assert_eq!(row, [0, 1, 2, 1, 0]);
    }

    #[test]
    fn distance_fields_ignore_invalid_sources() {
        let grid = parse_grid(&["#.."]);
        assert!(grid.distance_field([0, 0], |_, &c| c != '#').is_empty());
        assert!(grid.distance_field([-1, 0], |_, _| true).is_empty());
        assert!(grid.distance_field_multi([], |_, _| true).is_empty());
        let distances = grid.distance_field_multi([[0, 0], [-1, 0], [1, 0]], |_, &c| c != '#');
        assert_eq!(distances.len(), 2);
        assert_eq!(distances[&[1, 0]], 0);
        assert_eq!(distances[&[2, 0]], 1);
    }

    #[test]
    fn test_flip() {
        // Vecs
        let orig_g: Vec<Vec<char>> = vec!["####".chars().collect(), "#   ".chars().collect()];
        let mut g = orig_g.clone();
        let expected: Vec<Vec<char>> = vec!["#   ".chars().collect(), "####".chars().collect()];
        g.flip_vertical();
        assert_eq!(g, expected);
        let mut g = orig_g;
        let expected: Vec<Vec<char>> = vec!["####".chars().collect(), "   #".chars().collect()];
        g.flip_horizontal();
        assert_eq!(g, expected);
        // Hashmaps
        let orig_g: HashMap<Point, char> = vec![
            ([-1, 0], '#'),
            ([0, 0], '#'),
            ([1, 0], '#'),
            ([2, 0], '#'),
            ([-1, 1], '#'),
        ]
        .into_iter()
        .collect();
        let mut g = orig_g.clone();
        let expected: HashMap<Point, char> = vec![
            ([-1, 1], '#'),
            ([0, 1], '#'),
            ([1, 1], '#'),
            ([2, 1], '#'),
            ([-1, 0], '#'),
        ]
        .into_iter()
        .collect();
        g.flip_vertical();
        assert_eq!(g, expected);
        let mut g = orig_g;
        let expected: HashMap<Point, char> = vec![
            ([-1, 0], '#'),
            ([0, 0], '#'),
            ([1, 0], '#'),
            ([2, 0], '#'),
            ([2, 1], '#'),
        ]
        .into_iter()
        .collect();
        g.flip_horizontal();
        assert_eq!(g, expected);
    }
}
