//! Utilities shared by the Advent of Code solutions.
//!
//! Helpers are grouped by purpose in public modules. Their public items are
//! also re-exported here for convenient imports and compatibility with existing
//! solutions (for example, both `aoc::grid::Grid` and `aoc::Grid` work).
//!
//! - [`geometry`]: coordinates, vectors, directions, and distances.
//! - [`grid`] and [`hexgrid`]: grid storage, iteration, and transformations.
//! - [`graph`]: graph construction and pathfinding.
//! - [`search`]: A* and Dijkstra search over arbitrary states.
//! - [`drawing`] and [`font`]: grid rendering and bitmap fonts.
//! - [`parsing`] and [`input`]: text parsing, puzzle input, and the puzzle runner.
//! - [`math`], [`linear`], and [`mod@digits`]: numeric helpers, linear equations, and base conversion.
//! - [`collections`], [`bits`], and [`asciiset`]: collection and bit utilities.
//!
//! ```
//! use aoc::{grid::Grid, parsing::parse_point};
//!
//! let grid = aoc::parse_grid(&["ab", "cd"]);
//! assert_eq!(grid.get_value(parse_point("1,0").unwrap()), Some('b'));
//! ```

pub use itertools::Itertools;
pub use memoize::memoize;

pub mod asciiset;
pub mod bits;
pub mod collections;
pub mod digits;
pub mod drawing;
pub mod font;
pub mod geometry;
pub mod graph;
pub mod grid;
pub mod hexgrid;
pub mod input;
pub mod linear;
pub mod math;
pub mod parsing;
pub mod search;

pub use asciiset::*;
pub use bits::*;
pub use collections::*;
pub use digits::*;
pub use drawing::*;
pub use font::*;
pub use geometry::*;
pub use graph::*;
pub use grid::*;
pub use hexgrid::*;
pub use input::*;
pub use linear::*;
pub use math::*;
pub use parsing::*;
pub use search::*;
