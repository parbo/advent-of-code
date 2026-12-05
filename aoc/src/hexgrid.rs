//! Hexagonal grids, transformations, and iteration.

use crate::collections::FxHashMap;
use crate::geometry::{
    axial_to_cube, cube_to_axial, cube_to_oddr, oddr_to_cube, vec_add, vec_sub, Point, Vec3,
};
use std::collections::HashMap;

// Iterates in axial coordinates
pub struct HexGridIteratorHelper {
    extents: (Point, Point),
    curr: Option<Point>,
}

impl Iterator for HexGridIteratorHelper {
    type Item = Vec3;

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
            curr.map(axial_to_cube)
        } else {
            None
        }
    }
}

pub trait HexGrid<T>
where
    T: PartialEq + Copy,
{
    fn get_value(&self, pos: Vec3) -> Option<T>;
    fn set_value(&mut self, pos: Vec3, value: T);
    // Extents in axial coordinates
    fn axial_extents(&self) -> (Point, Point);
    // Extents in oddr coordinates
    fn oddr_extents(&self) -> (Point, Point);
    fn points(&self) -> HexGridIteratorHelper {
        let extents = self.axial_extents();
        HexGridIteratorHelper {
            extents,
            curr: Some(extents.0),
        }
    }
    fn flip_horizontal(&mut self);
    fn flip_vertical(&mut self);
    fn flip_x(&mut self);
    fn flip_y(&mut self);
    fn flip_z(&mut self);
    fn rotate_60_cw(&mut self);
    fn rotate_120_cw(&mut self);
    fn rotate_180_cw(&mut self);
    fn rotate_240_cw(&mut self);
    fn rotate_300_cw(&mut self);
}

impl<S: ::std::hash::BuildHasher, T> HexGrid<T> for HashMap<Vec3, T, S>
where
    T: Clone + Copy + Default + PartialEq,
{
    fn get_value(&self, pos: Vec3) -> Option<T> {
        self.get(&pos).copied()
    }
    fn set_value(&mut self, pos: Vec3, value: T) {
        *self.entry(pos).or_insert(value) = value;
    }
    fn axial_extents(&self) -> (Point, Point) {
        let min_q = self.keys().map(|p| cube_to_axial(*p)[0]).min().unwrap_or(0);
        let min_r = self.keys().map(|p| cube_to_axial(*p)[1]).min().unwrap_or(0);
        let max_q = self.keys().map(|p| cube_to_axial(*p)[0]).max().unwrap_or(0);
        let max_r = self.keys().map(|p| cube_to_axial(*p)[1]).max().unwrap_or(0);
        ([min_q, min_r], [max_q, max_r])
    }
    fn oddr_extents(&self) -> (Point, Point) {
        let min_x = self.keys().map(|p| cube_to_oddr(*p)[0]).min().unwrap_or(0);
        let min_y = self.keys().map(|p| cube_to_oddr(*p)[1]).min().unwrap_or(0);
        let max_x = self.keys().map(|p| cube_to_oddr(*p)[0]).max().unwrap_or(0);
        let max_y = self.keys().map(|p| cube_to_oddr(*p)[1]).max().unwrap_or(0);
        ([min_x, min_y], [max_x, max_y])
    }
    fn flip_horizontal(&mut self) {
        let ([min_x, _min_y], [max_x, _max_y]) = self.oddr_extents();
        let mut new_grid = FxHashMap::default();
        for (p, v) in self.iter() {
            let p = cube_to_oddr(*p);
            let new_x = max_x - (p[0] - min_x);
            let p = oddr_to_cube([new_x, p[1]]);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn flip_vertical(&mut self) {
        let ([_min_x, min_y], [_max_x, max_y]) = self.oddr_extents();
        let mut new_grid = FxHashMap::default();
        for (p, v) in self.iter() {
            let p = cube_to_oddr(*p);
            let new_y = max_y - (p[1] - min_y);
            let p = oddr_to_cube([p[0], new_y]);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn flip_x(&mut self) {
        let ([min_x, min_y], [max_x, max_y]) = self.oddr_extents();
        let mid_x = (max_x - min_x + 1) / 2;
        let mid_y = (max_y - min_y + 1) / 2;
        let pivot = oddr_to_cube([mid_x, mid_y]);
        let mut new_grid = FxHashMap::default();
        for ([x, y, z], v) in self.iter() {
            let p = vec_sub([*x, *y, *z], pivot);
            let p = vec_add([p[0], p[2], p[1]], pivot);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn flip_y(&mut self) {
        let mut new_grid = FxHashMap::default();
        let ([min_x, min_y], [max_x, max_y]) = self.oddr_extents();
        let mid_x = (max_x - min_x + 1) / 2;
        let mid_y = (max_y - min_y + 1) / 2;
        let pivot = oddr_to_cube([mid_x, mid_y]);
        for ([x, y, z], v) in self.iter() {
            let p = vec_sub([*x, *y, *z], pivot);
            let p = vec_add([p[2], p[1], p[0]], pivot);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn flip_z(&mut self) {
        let mut new_grid = FxHashMap::default();
        let ([min_x, min_y], [max_x, max_y]) = self.oddr_extents();
        let mid_x = (max_x - min_x + 1) / 2;
        let mid_y = (max_y - min_y + 1) / 2;
        let pivot = oddr_to_cube([mid_x, mid_y]);
        for ([x, y, z], v) in self.iter() {
            let p = vec_sub([*x, *y, *z], pivot);
            let p = vec_add([p[1], p[0], p[2]], pivot);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn rotate_60_cw(&mut self) {
        let mut new_grid = FxHashMap::default();
        let ([min_x, min_y], [max_x, max_y]) = self.oddr_extents();
        let mid_x = (max_x - min_x + 1) / 2;
        let mid_y = (max_y - min_y + 1) / 2;
        let pivot = oddr_to_cube([mid_x, mid_y]);
        for ([x, y, z], v) in self.iter() {
            let p = vec_sub([*x, *y, *z], pivot);
            let p = vec_add([-p[2], -p[0], -p[1]], pivot);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn rotate_120_cw(&mut self) {
        let mut new_grid = FxHashMap::default();
        let ([min_x, min_y], [max_x, max_y]) = self.oddr_extents();
        let mid_x = (max_x - min_x + 1) / 2;
        let mid_y = (max_y - min_y + 1) / 2;
        let pivot = oddr_to_cube([mid_x, mid_y]);
        for ([x, y, z], v) in self.iter() {
            let p = vec_sub([*x, *y, *z], pivot);
            let p = vec_add([p[1], p[2], p[0]], pivot);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn rotate_180_cw(&mut self) {
        let mut new_grid = FxHashMap::default();
        let ([min_x, min_y], [max_x, max_y]) = self.oddr_extents();
        let mid_x = (max_x - min_x + 1) / 2;
        let mid_y = (max_y - min_y + 1) / 2;
        let pivot = oddr_to_cube([mid_x, mid_y]);
        for ([x, y, z], v) in self.iter() {
            let p = vec_sub([*x, *y, *z], pivot);
            let p = vec_add([-p[0], -p[1], -p[2]], pivot);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn rotate_240_cw(&mut self) {
        let mut new_grid = FxHashMap::default();
        let ([min_x, min_y], [max_x, max_y]) = self.oddr_extents();
        let mid_x = (max_x - min_x + 1) / 2;
        let mid_y = (max_y - min_y + 1) / 2;
        let pivot = oddr_to_cube([mid_x, mid_y]);
        for ([x, y, z], v) in self.iter() {
            let p = vec_sub([*x, *y, *z], pivot);
            let p = vec_add([p[2], p[0], p[1]], pivot);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
    fn rotate_300_cw(&mut self) {
        let mut new_grid = FxHashMap::default();
        let ([min_x, min_y], [max_x, max_y]) = self.oddr_extents();
        let mid_x = (max_x - min_x + 1) / 2;
        let mid_y = (max_y - min_y + 1) / 2;
        let pivot = oddr_to_cube([mid_x, mid_y]);
        for ([x, y, z], v) in self.iter() {
            let p = vec_sub([*x, *y, *z], pivot);
            let p = vec_add([-p[1], -p[2], -p[0]], pivot);
            new_grid.insert(p, *v);
        }
        self.clear();
        for (k, v) in new_grid {
            self.insert(k, v);
        }
    }
}
