//! Console, curses, and bitmap rendering for rectangular and hex grids.

use crate::collections::FxHashMap;
use crate::font::SMALLFONT;
use crate::geometry::{cube_to_oddr, Point};
use crate::grid::Grid;
use crate::hexgrid::HexGrid;
use image::{Rgb, RgbImage};
use std::{
    marker::PhantomData,
    path::{Path, PathBuf},
};

pub trait GridDrawer<G, T>
where
    G: Grid<T>,
    T: PartialEq + Copy,
{
    fn draw(&mut self, area: &G);
}

pub struct NopGridDrawer {}

impl<G, T> GridDrawer<G, T> for NopGridDrawer
where
    G: Grid<T>,
    T: PartialEq + Copy,
{
    fn draw(&mut self, _: &G) {}
}

pub struct PrintGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    to_ch: F,
    phantom: PhantomData<T>,
}

impl<F, T> PrintGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    pub fn new(to_ch: F) -> PrintGridDrawer<F, T> {
        PrintGridDrawer {
            to_ch,
            phantom: PhantomData,
        }
    }

    fn to_char(&self, col: T) -> char {
        (self.to_ch)(col)
    }
}

impl<F, G, T> GridDrawer<G, T> for PrintGridDrawer<F, T>
where
    F: Fn(T) -> char,
    G: Grid<T>,
    T: PartialEq + Copy,
{
    fn draw(&mut self, area: &G) {
        let ([min_x, min_y], [max_x, max_y]) = area.extents();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let ch = if let Some(x) = area.get_value([x, y]) {
                    self.to_char(x)
                } else {
                    '.'
                };
                print!("{}", ch);
            }
            println!();
        }
    }
}

pub struct CursesGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    window: pancurses::Window,
    to_ch: F,
    phantom: PhantomData<T>,
}

impl<F, T> CursesGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    pub fn new(to_ch: F) -> CursesGridDrawer<F, T> {
        let window = pancurses::initscr();
        pancurses::nl();
        pancurses::noecho();
        pancurses::curs_set(0);
        window.keypad(true);
        window.scrollok(true);
        window.nodelay(true);
        CursesGridDrawer {
            window,
            to_ch,
            phantom: PhantomData,
        }
    }

    fn to_char(&self, col: T) -> char {
        (self.to_ch)(col)
    }
}

impl<F, T> Drop for CursesGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    fn drop(&mut self) {
        pancurses::endwin();
    }
}

impl<F, G, T> GridDrawer<G, T> for CursesGridDrawer<F, T>
where
    F: Fn(T) -> char,
    G: Grid<T>,
    T: PartialEq + Copy,
{
    fn draw(&mut self, area: &G) {
        self.window.clear();
        let ([min_x, _], [min_y, _]) = area.extents();
        for p in area.points() {
            let ch = if let Some(x) = area.get_value(p) {
                self.to_char(x)
            } else {
                ' '
            };
            self.window
                .mvaddch((p[1] - min_y) as i32, (p[0] - min_x) as i32, ch);
        }
        if let Some(pancurses::Input::Character(c)) = self.window.getch() {
            if c == 'q' {
                pancurses::endwin();
                std::process::exit(0);
            }
        }
        self.window.refresh();
    }
}

pub struct BitmapSpriteGridDrawer<F, G, T>
where
    F: Fn(T) -> Vec<[u8; 3]>,
    G: Grid<T>,
    T: PartialEq + Copy,
{
    sprite_dimension: (i64, i64),
    to_sprite: F,
    basename: String,
    frame: usize,
    rect: Option<(Point, Point)>,
    bg: [u8; 3],
    unset: Option<T>,
    image: Option<RgbImage>,
    phantom: PhantomData<T>,
    phantom_g: PhantomData<G>,
}

// These can be converted to movies with:
// ffmpeg -i "basename_%06d.png" -filter_complex "[0:v] palettegen" basename_palette.png
// ffmpeg -framerate 25 -i "basename_%06d.png" -i basename_palette.png -filter_complex "[0:v][1:v] paletteuse" basename.gif
// You can change the start number with the -start_number input option.
impl<F, G, T> BitmapSpriteGridDrawer<F, G, T>
where
    F: Fn(T) -> Vec<[u8; 3]>,
    G: Grid<T>,
    T: PartialEq + Copy,
{
    pub fn new(
        sprite_dimension: (i64, i64),
        to_sprite: F,
        basename: &str,
    ) -> BitmapSpriteGridDrawer<F, G, T> {
        // TODO: error handling
        let path = Path::new(basename);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("could not create folder");
        }
        BitmapSpriteGridDrawer {
            sprite_dimension,
            to_sprite,
            frame: 0,
            basename: basename.into(),
            rect: None,
            bg: [255, 255, 255],
            unset: None,
            image: None,
            phantom: PhantomData,
            phantom_g: PhantomData,
        }
    }

    pub fn set_rect(&mut self, r: (Point, Point)) {
        self.rect = Some(r);
    }

    pub fn set_bg(&mut self, bg: [u8; 3]) {
        self.bg = bg;
    }

    pub fn set_unset(&mut self, unset: T) {
        self.unset = Some(unset);
    }

    pub fn save_image(&self) {
        let path = Path::new(&self.basename);
        let filename = if let Some(parent) = path.parent() {
            parent.join(format!(
                "{}_{:06}.png",
                path.file_name().unwrap().to_str().unwrap(),
                self.frame
            ))
        } else {
            PathBuf::from(&format!("{}_{}.png", self.basename, self.frame))
        };
        println!("saving to {:?}", filename);
        if let Some(image) = &self.image {
            image.save(filename).unwrap();
        }
    }

    pub fn draw_grid(&mut self, area: &G) {
        self.frame += 1;
        let ([mut min_x, mut min_y], [mut max_x, mut max_y]) = area.extents();
        // "clip" to rect
        if let Some(([cmin_x, cmin_y], [cmax_x, cmax_y])) = self.rect {
            min_x = cmin_x;
            min_y = cmin_y;
            max_x = cmax_x;
            max_y = cmax_y;
        }
        let width = max_x - min_x + 1;
        let height = max_y - min_y + 1;
        let pixelw = width * self.sprite_dimension.0;
        let pixelh = height * self.sprite_dimension.1;
        let mut buffer = vec![255; (3 * pixelw * pixelh) as usize];
        buffer.chunks_mut(3).for_each(|c| {
            c[0] = self.bg[0];
            c[1] = self.bg[1];
            c[2] = self.bg[2]
        });
        let mut image = RgbImage::from_raw(pixelw as u32, pixelh as u32, buffer).unwrap();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let val = if let Some(v) = area.get_value([x, y]) {
                    Some(v)
                } else {
                    self.unset
                };
                if let Some(value) = val {
                    let sprite = self.to_sprite(value);
                    let mut yy = (y - min_y) * self.sprite_dimension.1;
                    let mut xx = (x - min_x) * self.sprite_dimension.0;
                    let xxx = xx;
                    for col in &sprite {
                        let rgb = Rgb(*col);
                        image.put_pixel(xx as u32, yy as u32, rgb);
                        xx += 1;
                        if xx - xxx >= self.sprite_dimension.0 {
                            xx = (x - min_x) * self.sprite_dimension.0;
                            yy += 1
                        }
                    }
                }
            }
        }
        self.image = Some(image);
    }

    pub fn put_pixel(&mut self, p: Point, rgb: [u8; 3]) {
        if let Some(ref mut image) = self.image {
            let x = p[0] as u32;
            let y = p[1] as u32;
            if x < image.width() && y < image.height() {
                image.put_pixel(x, y, Rgb(rgb));
            }
        }
    }

    fn to_sprite(&self, value: T) -> Vec<[u8; 3]> {
        (self.to_sprite)(value)
    }
}

impl<F, G, T> GridDrawer<G, T> for BitmapSpriteGridDrawer<F, G, T>
where
    F: Fn(T) -> Vec<[u8; 3]>,
    G: Grid<T>,
    T: PartialEq + Copy,
{
    fn draw(&mut self, area: &G) {
        self.draw_grid(area);
        self.save_image();
    }
}

fn glyph_to_sprite<F: Fn(T) -> (char, [u8; 3]), T: PartialEq + Copy>(
    to_glyph: &F,
    x: T,
) -> Vec<[u8; 3]> {
    let (c, col) = to_glyph(x);
    let mut v = vec![];
    let g = SMALLFONT.glyph(c as u32).unwrap();
    for y in 0..SMALLFONT.glyph_size().1 {
        for x in 0..SMALLFONT.glyph_size().0 {
            let byte = y + (x / 8);
            let bit = 7 - (x % 8);
            if (g[byte as usize] & (1 << bit)) == 0 {
                v.push([0x0, 0x0, 0x0]);
            } else {
                v.push(col);
            }
        }
    }
    v
}

pub fn make_bitmap_text_grid_drawer<
    K: Fn(T) -> (char, [u8; 3]),
    G: Grid<T>,
    T: PartialEq + Copy,
>(
    to_glyph: K,
    basename: &str,
) -> BitmapSpriteGridDrawer<impl Fn(T) -> Vec<[u8; 3]>, G, T> {
    BitmapSpriteGridDrawer::new(
        (
            SMALLFONT.glyph_size().0 as i64,
            SMALLFONT.glyph_size().1 as i64,
        ),
        move |x| glyph_to_sprite(&to_glyph, x),
        basename,
    )
}

pub struct BitmapGridDrawer<F, G, T>
where
    F: Fn(T) -> [u8; 3],
    G: Grid<T>,
    T: PartialEq + Copy,
{
    to_color: F,
    basename: String,
    frame: usize,
    rect: Option<(Point, Point)>,
    bg: [u8; 3],
    image: Option<RgbImage>,
    phantom: PhantomData<T>,
    phantom_g: PhantomData<G>,
}

// These can be converted to movies with:
// ffmpeg -i "basename_%06d.png" -filter_complex "[0:v] palettegen" basename_palette.png
// ffmpeg -framerate 25 -i "basename_%06d.png" -i basename_palette.png -filter_complex "[0:v][1:v] paletteuse" basename.gif
// You can change the start number with the -start_number input option.
impl<F, G, T> BitmapGridDrawer<F, G, T>
where
    F: Fn(T) -> [u8; 3],
    G: Grid<T>,
    T: PartialEq + Copy,
{
    pub fn new(to_color: F, basename: &str) -> BitmapGridDrawer<F, G, T> {
        // TODO: error handling
        let path = Path::new(basename);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("could not create folder");
        }
        BitmapGridDrawer {
            to_color,
            frame: 0,
            basename: basename.into(),
            rect: None,
            bg: [255, 255, 255],
            image: None,
            phantom: PhantomData,
            phantom_g: PhantomData,
        }
    }

    pub fn set_rect(&mut self, r: (Point, Point)) {
        self.rect = Some(r);
    }

    pub fn set_bg(&mut self, bg: [u8; 3]) {
        self.bg = bg;
    }

    pub fn save_image(&self) {
        let path = Path::new(&self.basename);
        let filename = if let Some(parent) = path.parent() {
            parent.join(format!(
                "{}_{:06}.png",
                path.file_name().unwrap().to_str().unwrap(),
                self.frame
            ))
        } else {
            PathBuf::from(&format!("{}_{}.png", self.basename, self.frame))
        };
        if let Some(image) = &self.image {
            image.save(filename).unwrap();
        }
    }

    pub fn draw_grid(&mut self, area: &G) {
        self.frame += 1;
        let ([mut min_x, mut min_y], [mut max_x, mut max_y]) = area.extents();
        // "clip" to rect
        if let Some(([cmin_x, cmin_y], [cmax_x, cmax_y])) = self.rect {
            min_x = cmin_x;
            min_y = cmin_y;
            max_x = cmax_x;
            max_y = cmax_y;
        }
        let width = max_x - min_x + 1;
        let height = max_y - min_y + 1;
        // Default bg is white
        let mut image = RgbImage::from_pixel(width as u32, height as u32, image::Rgb(self.bg));
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if let Some(value) = area.get_value([x, y]) {
                    let color = self.to_color(value);
                    let yy = y - min_y;
                    let xx = x - min_x;
                    let rgb = Rgb(color);
                    image.put_pixel(xx as u32, yy as u32, rgb);
                }
            }
        }
        self.image = Some(image);
    }

    pub fn put_pixel(&mut self, p: Point, rgb: [u8; 3]) {
        if let Some(ref mut image) = self.image {
            let x = p[0] as u32;
            let y = p[1] as u32;
            if x < image.width() && y < image.height() {
                image.put_pixel(x, y, Rgb(rgb));
            }
        }
    }

    fn to_color(&self, value: T) -> [u8; 3] {
        (self.to_color)(value)
    }
}

impl<F, G, T> GridDrawer<G, T> for BitmapGridDrawer<F, G, T>
where
    F: Fn(T) -> [u8; 3],
    G: Grid<T>,
    T: PartialEq + Copy,
{
    fn draw(&mut self, area: &G) {
        self.draw_grid(area);
        self.save_image();
    }
}

// Bresenham
pub trait HexGridDrawer<G, T>
where
    G: HexGrid<T>,
    T: PartialEq + Copy + Default,
{
    fn draw(&mut self, area: &G);
    // Convert to offset coordinate based sparse grid for printing
    fn convert(&self, g: &G) -> FxHashMap<Point, T> {
        let mut gg: FxHashMap<Point, T> = FxHashMap::default();
        // Convert coords
        for p in g.points() {
            if let Some(v) = g.get_value(p) {
                gg.set_value(cube_to_oddr(p), v);
            }
        }
        gg
    }
}

pub struct NopHexGridDrawer {}

impl<G, T> HexGridDrawer<G, T> for NopHexGridDrawer
where
    G: HexGrid<T>,
    T: PartialEq + Copy + Default,
{
    fn draw(&mut self, _: &G) {}
}

pub struct PrintHexGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    to_ch: F,
    phantom: PhantomData<T>,
}

impl<F, T> PrintHexGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    pub fn new(to_ch: F) -> PrintHexGridDrawer<F, T> {
        PrintHexGridDrawer {
            to_ch,
            phantom: PhantomData,
        }
    }

    fn to_char(&self, col: T) -> char {
        let ch = (self.to_ch)(col);
        if ch == char::default() {
            ' '
        } else {
            ch
        }
    }
}

impl<F, G, T> HexGridDrawer<G, T> for PrintHexGridDrawer<F, T>
where
    F: Fn(T) -> char,
    G: HexGrid<T>,
    T: PartialEq + Copy + Default,
{
    fn draw(&mut self, area: &G) {
        let g = self.convert(area);
        let ([min_x, min_y], [max_x, max_y]) = g.extents();
        if min_y.rem_euclid(2) == 0 {
            print!(" ");
            for _ in min_x..=max_x {
                print!("/ \\ ");
            }
            println!("/");
        }
        for y in min_y..=max_y {
            if y.rem_euclid(2) != 0 {
                print!(" ");
                for _ in min_x..=max_x {
                    print!("\\ / ");
                }
                print!("\\");
                println!();
            }
            if y.rem_euclid(2) != 0 {
                print!("  ");
            }
            for x in min_x..=max_x {
                let p = [x, y];
                let d = T::default();
                let c = g.get(&p).unwrap_or(&d);
                print!("| {} ", self.to_char(*c));
            }
            print!("|");
            if y.rem_euclid(2) != 0 {
                println!();
                print!(" ");
                for _ in min_x..=max_x {
                    print!("/ \\ ");
                }
                print!("/");
            }
            println!();
        }
    }
}

pub struct CursesHexGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    window: pancurses::Window,
    to_ch: F,
    phantom: PhantomData<T>,
    w: i32,
    h: i32,
}

impl<F, T> CursesHexGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    pub fn new(to_ch: F) -> CursesHexGridDrawer<F, T> {
        let window = pancurses::initscr();
        pancurses::nl();
        pancurses::noecho();
        pancurses::curs_set(0);
        window.keypad(true);
        window.scrollok(true);
        window.nodelay(true);
        CursesHexGridDrawer {
            window,
            to_ch,
            phantom: PhantomData,
            w: 0,
            h: 0,
        }
    }

    fn to_char(&self, col: T) -> char {
        let ch = (self.to_ch)(col);
        if ch == char::default() {
            ' '
        } else {
            ch
        }
    }

    fn put(&self, x: i32, y: i32, c: char) {
        if x >= 0 && x < self.w && y >= 0 && y < self.h && c != ' ' {
            self.window.mvaddch(y, x, c);
        }
    }
    fn put_str(&self, x: i32, y: i32, s: &str) {
        for (ii, c) in s.chars().enumerate() {
            let i = ii as i32;
            self.put(x + i, y, c);
        }
    }
}

impl<F, T> Drop for CursesHexGridDrawer<F, T>
where
    F: Fn(T) -> char,
{
    fn drop(&mut self) {
        pancurses::endwin();
    }
}

impl<F, G, T> HexGridDrawer<G, T> for CursesHexGridDrawer<F, T>
where
    F: Fn(T) -> char,
    G: HexGrid<T>,
    T: PartialEq + Copy + Default,
{
    fn draw(&mut self, area: &G) {
        self.window.clear();
        let grid = self.convert(area);
        let ([min_x, min_y], [max_x, max_y]) = grid.extents();
        self.w = self.window.get_max_x();
        self.h = self.window.get_max_y();
        let ww = (4 * (max_x - min_x + 1) + 3) as i32;
        let hh = (2 * (max_y - min_y + 1)) as i32;
        let xoffs = (self.w - ww) / 2;
        let yoffs = (self.h - hh) / 2;
        let mut xx = xoffs;
        let mut yy = yoffs;
        if min_y.rem_euclid(2) == 0 {
            self.put(xx, yy, ' ');
            xx += 1;
            for _ in min_x..=max_x {
                self.put_str(xx, yy, "/ \\ ");
                xx += 4;
            }
            self.put(xx, yy, '/');
        }
        xx = xoffs;
        yy += 1;
        for y in min_y..=max_y {
            if y.rem_euclid(2) != 0 {
                self.put(xx, yy, ' ');
                xx += 1;
                for _ in min_x..=max_x {
                    self.put_str(xx, yy, "\\ / ");
                    xx += 4;
                }
                self.put(xx, yy, '\\');
                xx = xoffs;
                yy += 1;
            }
            if y.rem_euclid(2) != 0 {
                self.put_str(xx, yy, "  ");
                xx += 2;
            }
            for x in min_x..=max_x {
                let p = [x, y];
                let d = T::default();
                let c = grid.get(&p).unwrap_or(&d);
                let s = format!("| {} ", self.to_char(*c));
                self.put_str(xx, yy, &s);
                xx += s.len() as i32;
            }
            self.put(xx, yy, '|');
            // xx += 1;
            if y.rem_euclid(2) != 0 {
                xx = xoffs;
                yy += 1;
                self.put(xx, yy, ' ');
                xx += 1;
                for _ in min_x..=max_x {
                    self.put_str(xx, yy, "/ \\ ");
                    xx += 4;
                }
                self.put(xx, yy, '/');
                // xx += 1;
            }
            xx = xoffs;
            yy += 1;
            if yy > self.h {
                break;
            }
        }
        if let Some(pancurses::Input::Character(c)) = self.window.getch() {
            if c == 'q' {
                pancurses::endwin();
                std::process::exit(0);
            }
        }
        self.window.refresh();
    }
}

pub struct BitmapHexGridDrawer<F, G, T>
where
    F: Fn(T) -> [u8; 3],
    G: HexGrid<T>,
    T: PartialEq + Copy,
{
    to_color: F,
    basename: String,
    frame: usize,
    image: Option<RgbImage>,
    hexagon: Vec<Vec<[u8; 3]>>,
    phantom: PhantomData<T>,
    phantom_g: PhantomData<G>,
}

// These can be converted to movies with:
// ffmpeg -i "basename_%06d.png" -filter_complex "[0:v] palettegen" basename_palette.png
// ffmpeg -framerate 25 -i "basename_%06d.png" -i basename_palette.png -filter_complex "[0:v][1:v] paletteuse" basename.gif
// You can change the start number with the -start_number input option.
impl<F, G, T> BitmapHexGridDrawer<F, G, T>
where
    F: Fn(T) -> [u8; 3],
    G: HexGrid<T>,
    T: PartialEq + Copy + Default,
{
    pub fn new(to_color: F, basename: &str) -> BitmapHexGridDrawer<F, G, T> {
        // TODO: error handling
        let path = Path::new(basename);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("could not create folder");
        }
        // Make a hexagon
        let mut hex = vec![vec![[255, 255, 255]; 7]; 10];
        hex.set_value([3, 0], [180, 180, 180]);
        hex.set_value([2, 1], [180, 180, 180]);
        hex.set_value([4, 1], [180, 180, 180]);
        hex.set_value([1, 1], [180, 180, 180]);
        hex.set_value([5, 1], [180, 180, 180]);
        hex.set_value([0, 2], [180, 180, 180]);
        hex.set_value([6, 2], [180, 180, 180]);
        hex.set_value([0, 3], [180, 180, 180]);
        hex.set_value([6, 3], [180, 180, 180]);
        hex.set_value([0, 4], [180, 180, 180]);
        hex.set_value([6, 4], [180, 180, 180]);
        hex.set_value([0, 5], [180, 180, 180]);
        hex.set_value([6, 5], [180, 180, 180]);
        hex.set_value([1, 6], [180, 180, 180]);
        hex.set_value([5, 6], [180, 180, 180]);
        hex.set_value([2, 6], [180, 180, 180]);
        hex.set_value([4, 6], [180, 180, 180]);
        hex.set_value([3, 7], [180, 180, 180]);
        BitmapHexGridDrawer {
            to_color,
            frame: 0,
            basename: basename.into(),
            image: None,
            hexagon: hex,
            phantom: PhantomData,
            phantom_g: PhantomData,
        }
    }

    pub fn save_image(&self) {
        let path = Path::new(&self.basename);
        let filename = if let Some(parent) = path.parent() {
            parent.join(format!(
                "{}_{:06}.png",
                path.file_name().unwrap().to_str().unwrap(),
                self.frame
            ))
        } else {
            PathBuf::from(&format!("{}_{}.png", self.basename, self.frame))
        };
        if let Some(image) = &self.image {
            image.save(filename).unwrap();
        }
    }

    pub fn draw_grid(&mut self, area: &G) {
        self.frame += 1;
        let g = self.convert(area);
        let ([min_x, min_y], [max_x, max_y]) = g.extents();
        let width = max_x - min_x + 1;
        let height = max_y - min_y + 1;
        let pixelw = (width + 1) * 6;
        let pixelh = (height + 1) * 5;
        let buffer = vec![255; (3 * pixelw * pixelh) as usize];
        let mut image = RgbImage::from_raw(pixelw as u32, pixelh as u32, buffer).unwrap();
        for y in min_y..=max_y {
            let (xoffs, yoffs) = if y.rem_euclid(2) != 0 { (3, 0) } else { (0, 0) };
            for x in min_x..=max_x {
                image.blit(
                    [(x - min_x) * 6 + xoffs, (y - min_y) * 5 + yoffs],
                    &self.hexagon,
                );
            }
        }
        // fill them in
        for y in min_y..=max_y {
            let (xoffs, yoffs) = if y.rem_euclid(2) != 0 { (3, 0) } else { (0, 0) };
            for x in min_x..=max_x {
                let p = [x, y];
                if let Some(c) = g.get(&p) {
                    image.fill(
                        [(x - min_x) * 6 + xoffs + 3, (y - min_y) * 5 + yoffs + 3],
                        (self.to_color)(*c),
                    );
                }
            }
        }
        self.image = Some(image);
    }

    pub fn put_pixel(&mut self, p: Point, rgb: [u8; 3]) {
        if let Some(ref mut image) = self.image {
            let x = p[0] as u32;
            let y = p[1] as u32;
            if x < image.width() && y < image.height() {
                image.put_pixel(x, y, Rgb(rgb));
            }
        }
    }
}

impl<F, G, T> HexGridDrawer<G, T> for BitmapHexGridDrawer<F, G, T>
where
    F: Fn(T) -> [u8; 3],
    G: HexGrid<T>,
    T: PartialEq + Copy + Default,
{
    fn draw(&mut self, area: &G) {
        self.draw_grid(area);
        self.save_image();
    }
}
