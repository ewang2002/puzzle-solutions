use common::problem::day::{AoCProblem, Solution};
use std::collections::HashMap;

const WAYPOINT_COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub struct Day02 {
    program: Vec<char>,
}

impl AoCProblem for Day02 {
    fn prepare(input: String) -> Self {
        Self {
            program: input.chars().collect(),
        }
    }

    fn part1(&mut self) -> Solution {
        travel(&self.program).into()
    }

    fn part2(&mut self) -> Solution {
        let waypoints = RepeatingVec::from_slice(&WAYPOINT_COLORS);
        // break up the program into a map such that each color has its own bucket
        let mut map: HashMap<char, usize> = HashMap::new();
        for color in self.program.iter() {
            *map.entry(*color).or_insert(0) += 1;
        }

        // 'r' is always the first
        map.insert('r', map[&'r'] - 1);
        let mut new_program = vec!['r'];

        loop {
            // look for the next guy that's going to get us the biggest distance increase
            let prev = new_program[new_program.len() - 1];
            let mut next: Vec<_> = map
                .iter()
                .filter(|(_k, v)| **v > 0)
                .map(|(k, _v)| {
                    (
                        *k,
                        // Find the biggest distance increase relative to the last color seen
                        waypoints.find_relative(*k, waypoints.find(prev).unwrap() + 1),
                    )
                })
                .collect();
            if next.is_empty() {
                break;
            }
            next.sort_by(|(_, v1), (_, v2)| v2.cmp(v1));
            map.insert(next[0].0, map[&next[0].0] - 1);
            new_program.push(next[0].0);
        }

        travel(&new_program).into()
    }

    fn day() -> u32 {
        2
    }

    fn year() -> u32 {
        2026
    }
}

/// Finds the distance that the robot would travel given the program.
///
/// # Parameters
/// - `program`: The program that the robot should use to determine how to travel.
///
/// # Returns
/// The total distance it would travel.
fn travel(program: &[char]) -> usize {
    let waypoints = RepeatingVec::from_slice(&WAYPOINT_COLORS);
    let mut curr_idx = 0;
    for target in program.iter() {
        curr_idx = waypoints
            // Add 1 so we don't just look at the target char (if the target char happens to
            // live at th same idx in template)
            .find_relative(*target, curr_idx + 1)
            .expect("how did we get here?");
    }

    curr_idx
}

/// Represents a vector that repeats endlessly.
struct RepeatingVec<T> {
    template: Vec<T>,
}

impl<T> RepeatingVec<T>
where
    T: Eq + PartialEq + Clone,
{
    /// Creates a `RepeatingVec` from a slice.
    ///
    /// # Parameters
    /// - `template`: The template in which the `RepeatingVec` will repeat on.
    ///
    /// # Returns
    /// The `RepeatingVec` instance.
    pub fn from_slice(template: &[T]) -> Self {
        RepeatingVec {
            template: template.to_vec(),
        }
    }

    /// Gets the size of this `RepeatingVec`.
    ///
    /// # Returns
    /// The size.
    pub fn size(&self) -> usize {
        self.template.len()
    }

    /// Finds the first instance of the specified target from the beginning. Because this is
    /// looking at the beginning, the returned index -- if the target exists -- will always be
    /// within the range `[0, self.size())` (i.e., no out of bounds issues).
    ///
    /// # Parameters
    /// - `target`: The target to look for.
    ///
    /// # Returns
    /// The index of the first occurrence of this element, if it exists. Otherwise, none.
    ///
    /// The returned index will always be within the bounds of the template (i.e., input slice).
    ///
    /// # Remarks
    /// This is equivalent to calling `find_relative(target, 0)`.
    pub fn find(&self, target: T) -> Option<usize> {
        self.find_relative(target, 0)
    }

    /// Finds the first instance of the specified target starting at the relative index, which can
    /// possibly be out of bounds with respect to the original slice.
    ///
    /// # Parameters
    /// - `target`: The target to look for.
    /// - `rel`: The relative index. This is where the search begins.
    ///
    /// # Returns
    /// The index of the first occurrence of this element (which is at least the index `rel`),
    /// if it exists. Otherwise, none.
    ///
    /// # Examples
    /// Let's say your `RepeatingVec` has template
    /// ```
    /// V = ['a', 'b', 'c', 'd']
    /// ```
    ///
    /// If you call `V.find_relative('b', 0)`, you will get `1`, as `b` can be found at index 1
    /// relative to index 0.
    ///
    /// If you call `V.find_relative('b', 1)`, you will get `1` again, as `b` can be found at
    /// index 1 (1 is at least `rel`).
    ///
    /// If you call `V.find_relative('b', 2)`, you will get `5`, as `b` can be found at index 5
    /// if this vector were to _repeat_ (also, 5 is at least `rel = 2`).
    pub fn find_relative(&self, target: T, rel: usize) -> Option<usize> {
        let mut idx = match self
            .template
            .iter()
            .enumerate()
            .find(|(_, elem)| *elem == &target)
        {
            Some((idx, _)) => idx,
            None => return None,
        };

        // [a, b, c, d]
        // find_relative('a', 1)
        // -> keep adding size to idx until we find first idx > rel

        while idx < rel {
            idx += self.size();
        }

        Some(idx)
    }
}

#[cfg(test)]
mod tests {
    use crate::aoc::day02::RepeatingVec;

    fn fixture() -> RepeatingVec<char> {
        RepeatingVec::from_slice(&['a', 'b', 'c', 'd'])
    }

    #[test]
    fn test_find() {
        let v = fixture();
        assert_eq!(Some(0), v.find('a'));
        assert_eq!(Some(1), v.find('b'));
        assert_eq!(Some(2), v.find('c'));
        assert_eq!(Some(3), v.find('d'));
        assert_eq!(None, v.find('e'));
    }

    #[test]
    fn test_find_rel() {
        let v = fixture();
        assert_eq!(Some(0), v.find_relative('a', 0));
        assert_eq!(Some(4), v.find_relative('a', 1));
        assert_eq!(Some(4), v.find_relative('a', 2));
        assert_eq!(Some(4), v.find_relative('a', 3));
        assert_eq!(Some(4), v.find_relative('a', 4));
        assert_eq!(Some(8), v.find_relative('a', 5));

        assert_eq!(Some(2), v.find_relative('c', 0));
        assert_eq!(Some(2), v.find_relative('c', 1));
        assert_eq!(Some(2), v.find_relative('c', 2));
        assert_eq!(Some(6), v.find_relative('c', 3));
        assert_eq!(Some(6), v.find_relative('c', 4));
        assert_eq!(Some(6), v.find_relative('c', 5));

        assert_eq!(None, v.find_relative('x', 0));
    }
}
