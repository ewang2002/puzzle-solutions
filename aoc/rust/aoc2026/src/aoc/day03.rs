use common::problem::day::{AoCProblem, Solution};
use std::cmp::Ordering;
use std::collections::HashSet;

type Point = (usize, usize);

pub struct Day03 {
    tree_map: HashSet<Point>,
    max_row_idx: usize,
    max_col_idx: usize,
}

impl AoCProblem for Day03 {
    fn prepare(input: String) -> Self {
        let tree_map: HashSet<_> = input
            .lines()
            .map(|line| {
                line.chars()
                    .enumerate()
                    .filter(|(_, c)| *c == '#')
                    .map(|(idx, _)| idx)
                    .collect::<Vec<_>>()
            })
            .enumerate()
            .flat_map(|(ridx, cidx_list)| {
                cidx_list.into_iter().map(|c| (ridx, c)).collect::<Vec<_>>()
            })
            .collect();
        Self {
            max_row_idx: tree_map
                .iter()
                .max_by(|(r1, _), (r2, _)| r1.cmp(r2))
                .unwrap()
                .0,
            max_col_idx: tree_map
                .iter()
                .max_by(|(_, c1), (_, c2)| c1.cmp(c2))
                .unwrap()
                .1,
            tree_map,
        }
    }

    fn part1(&mut self) -> Solution {
        let mut seen: HashSet<(Point, Point, Point, Point)> = HashSet::new();
        let mut squares = 0;
        // classic brute force implementation:
        // basically, given an anchor point (the "top left" corner of the square), keep expanding
        // outwards until we find the other three points that lead to a square, or we go out of
        // bounds.
        for top_left @ (s_ridx, s_cidx) in self.tree_map.iter() {
            let mut step = 1;
            while s_ridx + step <= self.max_row_idx && s_cidx + step <= self.max_col_idx {
                let bottom_left: Point = (s_ridx + step, *s_cidx);
                let top_right: Point = (*s_ridx, s_cidx + step);
                let bottom_right: Point = (s_ridx + step, s_cidx + step);

                if !self.tree_map.contains(&bottom_left)
                    || !self.tree_map.contains(&top_right)
                    || !self.tree_map.contains(&bottom_right)
                {
                    step += 1;
                    continue;
                }

                let candidate_bounds = (*top_left, bottom_left, top_right, bottom_right);
                if seen.contains(&candidate_bounds) {
                    step += 1;
                    continue;
                }

                seen.insert(candidate_bounds);
                squares += 1;
            }
        }
        squares.into()
    }

    fn part2(&mut self) -> Solution {
        // Say we have the following square:
        //
        //    .A...
        //    ....C
        //    .....
        //    B....
        //    ...D.
        //
        // where A = (0, 1), B = (3, 0), C = (1, 4), and D = (4, 3)
        //
        // As long as we have two points, we can figure out what the other points could be.
        //
        // Say we know A = (a1, a2) = (0, 1) and C = (c1, c2) = (1, 4). The vector from
        // A to C is defined by
        //
        //              d = (dX, dY)
        // where:
        //              dX = c1 - a1 = 1 - 0 = 1
        //              dY = c2 - a2 = 4 - 1 = 3
        //
        // We can then rotate the vector 90 degrees clockwise:
        //
        //              (dX, dY) -> (dY, -dX)
        //
        // Which we can use to compute the other points. This gives us:
        //
        //              B = (a1 + dY, a2 - dX) = (0 + 3, 1 - 1) = (3, 0)
        //              D = (c1 + dY, c2 - dX) = (1 + 3, 4 - 1) = (4, 3)

        let mut seen: HashSet<Square> = HashSet::new();
        for p1 @ (a1, a2) in self.tree_map.iter() {
            for p2 @ (c1, c2) in self.tree_map.iter().filter(|p| p1 != *p) {
                let d_a = if let Some(s) = c1.checked_sub(*a1) {
                    s
                } else {
                    continue;
                };

                let d_c = if let Some(s) = c2.checked_sub(*a2) {
                    s
                } else {
                    continue;
                };

                // zero vector won't produce anything useful so skip
                if d_c == 0 && d_a == 0 {
                    continue;
                }

                let b_y = if let Some(y1) = a2.checked_sub(d_a) {
                    y1
                } else {
                    continue;
                };

                let d_y = if let Some(y2) = c2.checked_sub(d_a) {
                    y2
                } else {
                    continue;
                };
                let b: Point = (a1 + d_c, b_y);
                let d: Point = (c1 + d_c, d_y);

                if !self.tree_map.contains(&b) || !self.tree_map.contains(&d) {
                    continue;
                }

                let square = Square::new(*p1, *p2, b, d);
                if seen.contains(&square) {
                    continue;
                }

                seen.insert(square);
            }
        }

        seen.len().into()
    }

    fn day() -> u32 {
        3
    }

    fn year() -> u32 {
        2026
    }
}

#[derive(Copy, Clone, Hash, Eq, PartialEq, Debug)]
struct Square {
    points: [Point; 4],
}

impl Square {
    pub fn new(p1: Point, p2: Point, p3: Point, p4: Point) -> Self {
        let mut pts = [p1, p2, p3, p4];
        pts.sort_by(|(a, b), (c, d)| match a.cmp(c) {
            Ordering::Less => Ordering::Less,
            Ordering::Greater => Ordering::Greater,
            Ordering::Equal => b.cmp(d),
        });

        Self { points: pts }
    }
}
