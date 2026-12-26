use std::cmp::{max, min};
use std::fmt::{Display, Formatter};
use common::problem::day::{AoCProblem, Solution};

pub struct Day09 {
    red_tiles: Vec<(usize, usize)>,
}

impl AoCProblem for Day09 {
    fn prepare(input: String) -> Self {
        Self {
            red_tiles: input.lines()
                .map(|l| l.split_once(',').unwrap())
                .map(|(l, r)| (l.parse().unwrap(), r.parse().unwrap()))
                .collect(),
        }
    }

    fn part1(&mut self) -> Solution {
        let mut max_area = 0;
        for p1 in self.red_tiles.iter() {
            for p2 in self.red_tiles.iter().filter(|p2| p1 != *p2) {
                max_area = max(max_area, Rect::new(*p1, *p2).area());
            }
        }

        max_area.into()
    }

    fn part2(&mut self) -> Solution {
        let mut permitted_areas: Vec<Rect> = vec![];
        // go through each point that we have
        let mut idx = 0;
        loop {

        }

        let mut max_area = 0;
        for p1 @ (col1, row1) in self.red_tiles.iter() {
            for p2 @ (col2, row2) in self.red_tiles.iter().filter(|p2| p1 != *p2) {
                // we need to figure out what the other two corners are and determine if those
                // corners are outside the "allowed" area
                let width = max(col1, col2) - min(col1, col2) + 1;
                let height = max(row1, row2) - min(row1, row2) + 1;
                max_area = max(max_area, width * height);
            }
        }

        max_area.into()
    }

    fn day() -> u32 {
        9
    }

    fn year() -> u32 {
        2025
    }
}

pub struct Rect {
    tl_corner: (usize, usize),
    tr_corner: (usize, usize),
    bl_corner: (usize, usize),
    br_corner: (usize, usize),
}

impl Rect {
    pub fn area(&self) -> usize {
        let (tl_c, tl_r) = self.tl_corner;
        let (br_c, br_r) = self.br_corner;
        (br_r - tl_r + 1) * (br_c - tl_c + 1)
    }

    pub fn contains(&self, pt @ (c, r): &(usize, usize)) -> bool {
        let (tl_c, tl_r) = self.tl_corner;
        let (br_c, br_r) = self.br_corner;
        tl_c <= *c && *c <= br_c && tl_r <= *r && *r <= br_r
    }

    pub fn new(corner1 @ (col1, row1): (usize, usize), corner2 @ (col2, row2): (usize, usize)) -> Rect {
        let next_corner = (col1, row2);
        let other_corner = (col2, row1);

        // Sort by rows: the top corners will have the smaller of the two rows
        let mut corners = vec![corner1, corner2, next_corner, other_corner];
        corners.sort_by(|(_, r1), (_, r2)| r1.cmp(r2));

        let top_corners = &corners[..2];
        let bottom_corners = &corners[2..];

        // Then, compare the columns: the left corners will have the smaller of the two columns
        let (tl, tr) = if top_corners[0].0 <= top_corners[1].0 {
            (top_corners[0], top_corners[1])
        } else {
            (top_corners[1], top_corners[0])
        };

        let (bl, br) = if bottom_corners[0].0 <= bottom_corners[1].0 {
            (bottom_corners[0], bottom_corners[1])
        } else {
            (bottom_corners[1], bottom_corners[0])
        };

        Self {
            tr_corner: tr,
            tl_corner: tl,
            br_corner: br,
            bl_corner: bl,
        }
    }
}

impl Display for Rect {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "TL={:?}, TR={:?}, BL={:?}, BR={:?}", self.tl_corner, self.tr_corner, self.bl_corner, self.br_corner)
    }
}