//! Points, vectors, matrices, directions, and coordinate helpers.

use crate::collections::FxHashMap;
use lazy_static::lazy_static;
use std::fmt;
use std::iter::from_fn;

pub type PointBig = vecmath::Vector2<i128>;
pub type Point = vecmath::Vector2<i64>;

/// Formats a [`Point`] as `[x,y]` for both display and debug output.
///
/// `Point` is an array alias, so it cannot implement `Display` directly.
/// Wrap it when printing coordinates or returning them from a puzzle part.
///
/// ```
/// use aoc::PointDisplay;
///
/// assert_eq!(format!("{}", PointDisplay([46, 58])), "[46,58]");
/// assert_eq!(format!("{}", PointDisplay([-2, 0])), "[-2,0]");
///
/// let point: PointDisplay = [46, 58].into();
/// assert_eq!(point.to_string(), "[46,58]");
/// assert_eq!(format!("{point:<30}"), format!("{:<30}", "[46,58]"));
/// assert_eq!(format!("{point:>10}"), "   [46,58]");
/// assert_eq!(format!("{point:*^11}"), "**[46,58]**");
///
/// let points: Vec<PointDisplay> = vec![[1, 2].into(), [3, 4].into()];
/// assert_eq!(format!("{points:?}"), "[[1,2], [3,4]]");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PointDisplay(pub Point);

impl From<Point> for PointDisplay {
    fn from(point: Point) -> Self {
        Self(point)
    }
}

impl fmt::Display for PointDisplay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format!("[{},{}]", self.0[0], self.0[1]))
    }
}

impl fmt::Debug for PointDisplay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

pub type FPoint = vecmath::Vector2<f64>;
pub type Vec3 = vecmath::Vector3<i64>;
pub type FVec3 = vecmath::Vector3<f64>;
pub type Vec4 = vecmath::Vector4<i64>;
pub type FVec4 = vecmath::Vector4<f64>;
pub type Mat4 = vecmath::Matrix4<i64>;
pub type FMat4 = vecmath::Matrix4<f64>;
pub type Mat3 = vecmath::Matrix3<i64>;

pub use vecmath::mat3_id;
pub use vecmath::mat3_inv;
pub use vecmath::mat4_id as mat_identity;
pub use vecmath::mat4_inv as mat_inv;
pub use vecmath::mat4_transposed as mat_transpose;
pub use vecmath::row_mat3_mul;
pub use vecmath::row_mat3_transform_pos2;
pub use vecmath::row_mat3_transform_vec2;
pub use vecmath::row_mat4_mul as mat_mul;
pub use vecmath::row_mat4_transform as mat_transform;
pub use vecmath::vec2_add as point_add;
pub use vecmath::vec2_dot as point_dot;
pub use vecmath::vec2_neg as point_neg;
pub use vecmath::vec2_normalized as point_normalize;
pub use vecmath::vec2_scale as point_mul;
pub use vecmath::vec2_square_len as point_square_length;
pub use vecmath::vec2_sub as point_sub;
pub use vecmath::vec3_add as vec_add;
pub use vecmath::vec3_cross as vec_cross;
pub use vecmath::vec3_dot as vec_dot;
pub use vecmath::vec3_neg as vec_neg;
pub use vecmath::vec3_normalized as vec_normalize;
pub use vecmath::vec3_scale as vec_mul;
pub use vecmath::vec3_square_len as vec_square_length;
pub use vecmath::vec3_sub as vec_sub;
pub use vecmath::vec4_add;
pub use vecmath::vec4_neg;
pub use vecmath::vec4_sub;
pub fn length(v: FVec3) -> f64 {
    vec_square_length(v).sqrt()
}

pub fn cmul(v1: Vec3, v2: Vec3) -> Vec3 {
    let [x1, y1, z1] = v1;
    let [x2, y2, z2] = v2;
    [x1 * x2, y1 * y2, z1 * z2]
}

pub fn cmul2(v1: Point, v2: Point) -> Point {
    let [x1, y1] = v1;
    let [x2, y2] = v2;
    [x1 * x2, y1 * y2]
}

pub fn inside_extent(p: Point, extent: (Point, Point)) -> bool {
    let min_x = extent.0[0];
    let min_y = extent.0[1];
    let max_x = extent.1[0];
    let max_y = extent.1[1];
    p[0] >= min_x && p[0] <= max_x && p[1] >= min_y && p[1] <= max_y
}

pub const NORTH: Point = [0, -1];
pub const UP: Point = NORTH;
pub const NORTH_EAST: Point = [1, -1];
pub const UP_RIGHT: Point = NORTH_EAST;
pub const EAST: Point = [1, 0];
pub const RIGHT: Point = EAST;
pub const SOUTH_EAST: Point = [1, 1];
pub const DOWN_RIGHT: Point = SOUTH_EAST;
pub const SOUTH: Point = [0, 1];
pub const DOWN: Point = SOUTH;
pub const SOUTH_WEST: Point = [-1, 1];
pub const DOWN_LEFT: Point = SOUTH_WEST;
pub const WEST: Point = [-1, 0];
pub const LEFT: Point = WEST;
pub const NORTH_WEST: Point = [-1, -1];
pub const UP_LEFT: Point = NORTH_WEST;

// Hex directions
// https://www.redblobgames.com/grids/hexagons/
pub const HEX_E: Vec3 = [1, -1, 0];
pub const HEX_W: Vec3 = [-1, 1, 0];
pub const HEX_SE: Vec3 = [0, -1, 1];
pub const HEX_SW: Vec3 = [-1, 0, 1];
pub const HEX_NW: Vec3 = [0, 1, -1];
pub const HEX_NE: Vec3 = [1, 0, -1];

pub const HEX_ALT_SE: Vec3 = [1, -1, 0];
pub const HEX_ALT_NW: Vec3 = [-1, 1, 0];
pub const HEX_ALT_S: Vec3 = [0, -1, 1];
pub const HEX_ALT_SW: Vec3 = [-1, 0, 1];
pub const HEX_ALT_N: Vec3 = [0, 1, -1];
pub const HEX_ALT_NE: Vec3 = [1, 0, -1];

pub const DIRECTIONS: [Point; 4] = [NORTH, EAST, SOUTH, WEST];
pub const DIRECTIONS_INCL_DIAGONALS: [Point; 8] = [
    NORTH, NORTH_EAST, EAST, SOUTH_EAST, SOUTH, SOUTH_WEST, WEST, NORTH_WEST,
];
pub const HEX_DIRECTIONS: [Vec3; 6] = [HEX_E, HEX_W, HEX_SW, HEX_SE, HEX_NW, HEX_NE];

pub fn neighbors(p: Point) -> impl Iterator<Item = Point> {
    let mut diter = DIRECTIONS.iter();
    from_fn(move || diter.next().map(|d| point_add(p, *d)))
}

pub fn neighbors_incl_diagonals(p: Point) -> impl Iterator<Item = Point> {
    let mut diter = DIRECTIONS_INCL_DIAGONALS.iter();
    from_fn(move || diter.next().map(|d| point_add(p, *d)))
}

pub fn hex_neighbors(p: Vec3) -> impl Iterator<Item = Vec3> {
    let mut diter = HEX_DIRECTIONS.iter();
    from_fn(move || diter.next().map(|d| vec_add(p, *d)))
}

lazy_static! {
    pub static ref DIRECTION_ROTATE_LEFT: FxHashMap<Point, Point> = {
        let mut map = FxHashMap::default();
        map.insert(NORTH, WEST);
        map.insert(WEST, SOUTH);
        map.insert(SOUTH, EAST);
        map.insert(EAST, NORTH);
        map
    };
}

lazy_static! {
    pub static ref DIRECTION_ROTATE_RIGHT: FxHashMap<Point, Point> = {
        let mut map = FxHashMap::default();
        map.insert(NORTH, EAST);
        map.insert(EAST, SOUTH);
        map.insert(SOUTH, WEST);
        map.insert(WEST, NORTH);
        map
    };
}

lazy_static! {
    pub static ref DIRECTION_OPPOSITE: FxHashMap<Point, Point> = {
        let mut map = FxHashMap::default();
        map.insert(NORTH, SOUTH);
        map.insert(WEST, EAST);
        map.insert(SOUTH, NORTH);
        map.insert(EAST, WEST);
        map
    };
}

lazy_static! {
    pub static ref DIRECTION_MAP: FxHashMap<&'static str, Point> = {
        let mut map = FxHashMap::default();
        map.insert("U", NORTH);
        map.insert("u", NORTH);
        map.insert("D", SOUTH);
        map.insert("d", SOUTH);
        map.insert("R", EAST);
        map.insert("r", EAST);
        map.insert("L", WEST);
        map.insert("l", WEST);
        map.insert("N", NORTH);
        map.insert("n", NORTH);
        map.insert("S", SOUTH);
        map.insert("s", SOUTH);
        map.insert("E", EAST);
        map.insert("e", EAST);
        map.insert("W", WEST);
        map.insert("w", WEST);
        map.insert("NW", NORTH_WEST);
        map.insert("nw", NORTH_WEST);
        map.insert("SW", SOUTH_WEST);
        map.insert("sw", SOUTH_WEST);
        map.insert("NE", NORTH_WEST);
        map.insert("ne", NORTH_WEST);
        map.insert("SE", SOUTH_EAST);
        map.insert("se", SOUTH_EAST);
        map.insert("0", EAST);
        map.insert("1", SOUTH);
        map.insert("2", WEST);
        map.insert("3", NORTH);
        map
    };
}

lazy_static! {
    pub static ref HEX_DIRECTION_MAP: FxHashMap<&'static str, Vec3> = {
        let mut map = FxHashMap::default();
        map.insert("E", HEX_E);
        map.insert("e", HEX_E);
        map.insert("W", HEX_W);
        map.insert("w", HEX_W);
        map.insert("NW", HEX_NW);
        map.insert("nw", HEX_NW);
        map.insert("SW", HEX_SW);
        map.insert("sw", HEX_SW);
        map.insert("NE", HEX_NW);
        map.insert("ne", HEX_NW);
        map.insert("SE", HEX_SE);
        map.insert("se", HEX_SE);
        map
    };
}

lazy_static! {
    pub static ref HEX_ALT_DIRECTION_MAP: FxHashMap<&'static str, Vec3> = {
        let mut map = FxHashMap::default();
        map.insert("N", HEX_ALT_N);
        map.insert("n", HEX_ALT_N);
        map.insert("S", HEX_ALT_S);
        map.insert("s", HEX_ALT_S);
        map.insert("NW", HEX_ALT_NW);
        map.insert("nw", HEX_ALT_NW);
        map.insert("SW", HEX_ALT_SW);
        map.insert("sw", HEX_ALT_SW);
        map.insert("NE", HEX_ALT_NE);
        map.insert("ne", HEX_ALT_NE);
        map.insert("SE", HEX_ALT_SE);
        map.insert("se", HEX_ALT_SE);
        map
    };
}
pub fn manhattan(n: Point, goal: Point) -> i64 {
    (goal[0] - n[0]).abs() + (goal[1] - n[1]).abs()
}

pub fn manhattan_vec3(n: Vec3, goal: Vec3) -> i64 {
    (goal[0] - n[0]).abs() + (goal[1] - n[1]).abs() + (goal[2] - n[2]).abs()
}

pub fn manhattan_vec4(n: Vec4, goal: Vec4) -> i64 {
    (goal[0] - n[0]).abs()
        + (goal[1] - n[1]).abs()
        + (goal[2] - n[2]).abs()
        + (goal[3] - n[3]).abs()
}

pub fn manhattan_hex_cube(n: Vec3, goal: Vec3) -> i64 {
    ((goal[0] - n[0]).abs() + (goal[1] - n[1]).abs() + (goal[2] - n[2]).abs()) / 2
}
// https://en.wikipedia.org/wiki/Bresenham%27s_line_algorithm
pub fn plot_line(a: Point, b: Point) -> Vec<Point> {
    let [mut x0, mut y0] = a;
    let [x1, y1] = b;
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy; /* error value e_xy */
    let mut out = vec![];
    loop {
        out.push([x0, y0]);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        /* e_xy+e_x > 0 */
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        /* e_xy+e_y < 0 */
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
    out
}
pub fn axial_to_cube(axial: Point) -> Vec3 {
    let x = axial[0];
    let z = axial[1];
    let y = -x - z;
    [x, y, z]
}

pub fn cube_to_axial(cube: Vec3) -> Point {
    let q = cube[0];
    let r = cube[2];
    [q, r]
}

pub fn cube_to_oddr(cube: Vec3) -> Point {
    let col = cube[0] + (cube[2] - (cube[2].rem_euclid(2))) / 2;
    let row = cube[2];
    [col, row]
}

pub fn oddr_to_cube(oddr: Point) -> Vec3 {
    let x = oddr[0] - (oddr[1] - (oddr[1].rem_euclid(2))) / 2;
    let z = oddr[1];
    let y = -x - z;
    [x, y, z]
}
