use common::problem::day::{AoCProblem, Solution};
use std::collections::HashMap;

pub struct Day01 {
    nums: Vec<usize>,
}

impl AoCProblem for Day01 {
    fn prepare(input: String) -> Self {
        Self {
            nums: input.lines().map(|n| n.parse().unwrap()).collect(),
        }
    }

    fn part1(&mut self) -> Solution {
        let finalized = sort_by_occurrences(&self.nums);
        (finalized[0] * finalized[1] * finalized[2]).into()
    }

    fn part2(&mut self) -> Solution {
        let f = sort_by_occurrences(&self.nums);
        (f[f.len() - 1] * f[f.len() - 2] * f[f.len() - 3]).into()
    }

    fn day() -> u32 {
        1
    }

    fn year() -> u32 {
        2026
    }
}

/// Sorts the given list of numbers by how often they occur in the given slice, from greatest
/// to smallest.
///
/// # Parameters
/// - `nums`: The slice of numbers.
///
/// # Returns
/// All unique numbers in the slice, sorted from greatest to smallest.
fn sort_by_occurrences(nums: &[usize]) -> Vec<usize> {
    let mut counter: HashMap<usize, usize> = HashMap::new();
    for num in nums {
        *counter.entry(*num).or_insert(0) += 1;
    }

    // get top three values
    let mut finalized_entries: Vec<_> = counter.iter().collect();
    finalized_entries.sort_by(|(_, b1), (_, b2)| b2.cmp(b1));
    finalized_entries.iter().map(|v| *v.0).collect()
}
