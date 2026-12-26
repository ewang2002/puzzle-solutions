use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashSet};
use common::problem::day::{AoCProblem, Solution};

type Pos = (isize, isize, isize);

pub struct Day08 {
    box_positions: Vec<Pos>,
}

impl AoCProblem for Day08 {
    fn prepare(input: String) -> Self {
        Self {
            box_positions: input.lines()
                .map(|l| l.split(',').map(|n| n.parse().unwrap()).collect::<Vec<_>>())
                .map(|l| (l[0], l[1], l[2]))
                .collect()
        }
    }

    // 3420 = too low
    fn part1(&mut self) -> Solution {
        let compute_distance = |(x1, y1, z1): &Pos, (x2, y2, z2): &Pos| -> f64 {
            (((x1 - x2).pow(2) + (y1 - y2).pow(2) + (z1 - z2).pow(2)) as f64).sqrt()
        };

        let mut pair_dist_heap: BinaryHeap<Reverse<PairWeight>> = BinaryHeap::new();
        let mut seen_pairs: HashSet<(Pos, Pos)> = HashSet::new();
        for p1 in self.box_positions.iter() {
            for p2 in self.box_positions.iter() {
                if seen_pairs.contains(&(*p1, *p2)) {
                    continue;
                }

                if p1 == p2 {
                    continue;
                }

                pair_dist_heap.push(Reverse(PairWeight { p1: *p1, p2: *p2, dist: compute_distance(p1, p2) }));
                seen_pairs.insert((*p1, *p2));
                seen_pairs.insert((*p2, *p1));
            }
        }

        // Connect the first 1000 pairs of boxes that are closest together
        let mut pairs_considered = 0;
        let mut groups: Vec<HashSet<Pos>> = vec![];
        while pairs_considered < 10 {
            let Reverse(p) = pair_dist_heap.pop().unwrap();
            let target_group_idx = groups.iter()
                .enumerate()
                .find(|(_, g)| g.contains(&p.p1) || g.contains(&p.p2))
                .map(|(i, _)| i);

            if let Some(idx) = target_group_idx {
                groups[idx].insert(p.p1);
                groups[idx].insert(p.p2);
            } else {
                groups.push(HashSet::from_iter([p.p1, p.p2]));
            }

            pairs_considered += 1;
        }

        groups.sort_by(|a, b| b.len().cmp(&a.len()));
        println!("{groups:?}");
        println!("({}) {:?}", groups.len(), groups.iter().map(|l| l.len()).collect::<Vec<_>>());
        (groups[0].len() * groups[1].len() * groups[2].len()).into()
    }

    fn part2(&mut self) -> Solution {
        0.into()
    }

    fn day() -> u32 {
        8
    }

    fn year() -> u32 {
        2025
    }
}

#[derive(Debug)]
struct PairWeight {
    p1: Pos,
    p2: Pos,
    dist: f64,
}

impl Eq for PairWeight {}
impl PartialEq<Self> for PairWeight {
    fn eq(&self, other: &Self) -> bool {
        self.p1 == other.p1 && self.p2 == other.p2 && self.dist == other.dist
    }
}
impl PartialOrd<Self> for PairWeight {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.dist.partial_cmp(&other.dist)
    }
}
impl Ord for PairWeight {
    fn cmp(&self, other: &Self) -> Ordering {
        self.dist.total_cmp(&other.dist)
    }
}
