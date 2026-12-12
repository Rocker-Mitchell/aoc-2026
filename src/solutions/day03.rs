use std::collections::HashSet;

use aoc_framework::parsing::{ParseCharGridError, parse_input_lines};
use aoc_framework::runner::solution_runner;
use aoc_framework::{DynamicError, InputParser, PartOne, PartTwo, Solution};
use nalgebra::{Point2, Vector2};

#[solution_runner(
    name = "Day 3: Foggy Forest", parser = Forest, part_one = Day03Part1, part_two = Day03Part2
)]
impl super::AdventOfCode2026<3> {}

/*
 * Input is a character grid representing trees with `#` and empty space with `.`.
 */

/// A grid of trees in a forest.
#[derive(Debug)]
struct Forest {
    width: i32,
    height: i32,
    trees: HashSet<Point2<i32>>,
}

impl InputParser for Forest {
    type Error = DynamicError;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        let height =
            i32::try_from(input.lines().count()).map_err(ParseCharGridError::LineIndexOverflow)?;
        let expected_width = input.lines().next().map_or(0, |line| line.chars().count());
        let width = i32::try_from(expected_width).map_err(ParseCharGridError::CharIndexOverflow)?;

        let mut trees = HashSet::new();

        parse_input_lines(input, |line_index, line| {
            let char_count = line.chars().count();
            if char_count != expected_width {
                return Err(ParseCharGridError::GridWidthMismatch {
                    expected: expected_width,
                    found: char_count,
                });
            }

            let y = i32::try_from(line_index).expect("validated conversion earlier for height");

            for (ch_idx, ch) in line.char_indices() {
                let x = i32::try_from(ch_idx).expect("validated conversion earlier for width");

                match ch {
                    '.' => {} // ignore
                    '#' => {
                        // NB I'm not figuring out flat-mapping w/ Result either in or outside
                        // line parsing, so collecting points per line into variable
                        trees.insert(Point2::new(x, y));
                    }
                    _ => return Err(ParseCharGridError::InvalidChar(ch)),
                }
            }
            Ok(())
        })
        .collect::<Result<(), _>>()?;

        Ok(Self {
            width,
            height,
            trees,
        })
    }
}

/*
 * In part 1, count grid-aligned squares (emphasis: equal length sides with corners at different
 * positions) formed by trees at the corners within the input.
 */

impl Forest {
    fn contains_tree_at(&self, point: Point2<i32>) -> bool {
        self.trees.contains(&point)
    }
}

struct Day03Part1;

impl Solution<PartOne> for Day03Part1 {
    type Input = Forest;
    type Output = usize;
    type Error = DynamicError;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(input
            .trees
            .iter()
            .filter(|tree| {
                // don't iterate trees on max edges (right and bottom)
                tree.x < input.width - 1 && tree.y < input.height - 1
            })
            .map(|tree| {
                // check squares from smallest to largest avaiable size, using tree as top-left
                // corner
                let max_sq_len = (input.width - tree.x).min(input.height - tree.y);
                (1..=max_sq_len)
                    .filter(|&sq_len| {
                        // require other three corners of square have trees
                        let left = Vector2::new(sq_len, 0);
                        let down = Vector2::new(0, sq_len);
                        input.contains_tree_at(tree + left)
                            && input.contains_tree_at(tree + down)
                            && input.contains_tree_at(tree + left + down)
                    })
                    .count()
            })
            .sum())
    }
}

/*
 * In part 2, count grid-aligned squares *and* rotated squares.
 */

pub trait Vector2Ext {
    fn rotate_90_cw(self) -> Self;
}

impl Vector2Ext for Vector2<i32> {
    #[inline]
    fn rotate_90_cw(self) -> Self {
        Self::new(-self.y, self.x)
    }
}

struct Day03Part2;

impl Solution<PartTwo> for Day03Part2 {
    type Input = Forest;
    type Output = usize;
    type Error = DynamicError;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(input
            .trees
            .iter()
            .filter(|tree| tree.x < input.width - 1 && tree.y < input.height - 1)
            .map(|tree| {
                // Handle the tree as the topmost-leftmost corner of a square. Other trees can be
                // a clockwise next neighbor if their x is greater and their y is greater/equal
                // (anything else could be overcounted).
                input
                    .trees
                    .iter()
                    .filter(|next| next.x > tree.x && next.y >= tree.y)
                    .filter(|&next| {
                        // get the step vector for tree to reach next, rotate 90 clockwise, and
                        // require the other corners of the square have trees
                        let step = next - tree;
                        let rot_step = step.rotate_90_cw();
                        input.contains_tree_at(tree + rot_step)
                            && input.contains_tree_at(next + rot_step)
                    })
                    .count()
            })
            .sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_solves_one_square_examples() -> Result<(), DynamicError> {
        let parsed = Forest::parse(
            "#...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 1);

        let parsed = Forest::parse(
            ".#..#\n\
            .....\n\
            .....\n\
            .#..#\n\
            .....\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 1);

        let parsed = Forest::parse(
            ".....\n\
            .....\n\
            .##..\n\
            .##..\n\
            .....\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 1);

        let parsed = Forest::parse(
            "#.###\n\
            .##.#\n\
            ##.##\n\
            .#.#.\n\
            .##.#\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 1);

        Ok(())
    }

    #[test]
    fn part_one_solves_two_squares_examples() -> Result<(), DynamicError> {
        let parsed = Forest::parse(
            "#..#\n\
            .##.\n\
            .##.\n\
            #..#\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 2);

        let parsed = Forest::parse(
            "#...#\n\
            .....\n\
            ..#.#\n\
            .....\n\
            #.#.#\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 2);

        let parsed = Forest::parse(
            "#...#..\n\
            .......\n\
            ..#...#\n\
            .......\n\
            #...#..\n\
            .......\n\
            ..#...#\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 2);

        let parsed = Forest::parse(
            ".##..\n\
            .##.#\n\
            .....\n\
            #.##.\n\
            ..##.\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 2);

        Ok(())
    }

    #[test]
    fn part_one_solves_five_squares_example() -> Result<(), DynamicError> {
        let parsed = Forest::parse(
            "#.#.#\n\
            .....\n\
            #.#.#\n\
            .....\n\
            #.#.#\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 5);
        Ok(())
    }

    #[test]
    fn part_one_solves_dense_forest_example() -> Result<(), DynamicError> {
        let parsed = Forest::parse(
            "#####\n\
            #####\n\
            #####\n\
            #####\n\
            #####\n",
        )?;
        let result = Day03Part1::solve(&parsed)?;
        assert_eq!(result, 30);
        Ok(())
    }

    #[test]
    fn part_two_solves_rotated_square_examples() -> Result<(), DynamicError> {
        let parsed = Forest::parse(
            "#...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#\n",
        )?;
        let result = Day03Part2::solve(&parsed)?;
        assert_eq!(result, 1);

        let parsed = Forest::parse(
            ".#...\n\
            ....#\n\
            .....\n\
            #....\n\
            ...#.\n",
        )?;
        let result = Day03Part2::solve(&parsed)?;
        assert_eq!(result, 1);

        let parsed = Forest::parse(
            "..#..\n\
            .....\n\
            #...#\n\
            .....\n\
            ..#..\n",
        )?;
        let result = Day03Part2::solve(&parsed)?;
        assert_eq!(result, 1);

        let parsed = Forest::parse(
            "....#..\n\
            .......\n\
            #......\n\
            .......\n\
            ......#\n\
            .......\n\
            ..#....\n",
        )?;
        let result = Day03Part2::solve(&parsed)?;
        assert_eq!(result, 1);

        Ok(())
    }

    #[test]
    fn part_two_solves_six_squares_examples() -> Result<(), DynamicError> {
        let parsed = Forest::parse(
            "#..#..#\n\
            .......\n\
            .......\n\
            #..#..#\n\
            .......\n\
            .......\n\
            #..#..#\n",
        )?;
        let result = Day03Part2::solve(&parsed)?;
        assert_eq!(result, 6);

        let parsed = Forest::parse(
            "..#....\n\
            ....#..\n\
            .#....#\n\
            ...#...\n\
            #....#.\n\
            ..#....\n\
            ....#..\n",
        )?;
        let result = Day03Part2::solve(&parsed)?;
        assert_eq!(result, 6);

        Ok(())
    }

    #[test]
    fn part_two_solves_five_squares_example() -> Result<(), DynamicError> {
        let parsed = Forest::parse(
            "#.###\n\
            .##.#\n\
            ##.##\n\
            .#.#.\n\
            .##.#\n",
        )?;
        let result = Day03Part2::solve(&parsed)?;
        assert_eq!(result, 5);
        Ok(())
    }

    #[test]
    fn part_two_solves_dense_forest_example() -> Result<(), DynamicError> {
        let parsed = Forest::parse(
            "#######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n",
        )?;
        let result = Day03Part2::solve(&parsed)?;
        assert_eq!(result, 196);
        Ok(())
    }
}
