use std::cmp::Ordering;
use std::iter;

use aoc_framework::parsing::convert_char_with_context;
use aoc_framework::runner::solution_runner;
use aoc_framework::{DynamicError, InputParser, PartOne, PartTwo, Solution};

#[solution_runner(
    name = "Day 2: Fulminating Farmland",
    parser = Program, part_one = Day02Part1, part_two = Day02Part2
)]
impl super::AdventOfCode2026<2> {}

/*
 * Input is a program, represented as a sequence of characters in the set 'roygbv' in one line.
 */

#[derive(Debug, Clone, Copy)]
enum Marker {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(thiserror::Error, Debug)]
enum MarkerFromCharError {
    #[error("unrecognized character")]
    UnrecognizedChar,
}

impl TryFrom<char> for Marker {
    type Error = MarkerFromCharError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(MarkerFromCharError::UnrecognizedChar),
        }
    }
}

struct Program(Vec<Marker>);

#[derive(thiserror::Error, Debug)]
enum ParseProgramError {
    #[error("input is empty")]
    EmptyInput,
}

impl InputParser for Program {
    type Error = DynamicError;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        if let Some(first_line) = input.lines().next().filter(|l| !l.is_empty()) {
            let program = first_line
                .chars()
                .map(convert_char_with_context)
                .collect::<Result<_, _>>()?;
            Ok(Self(program))
        } else {
            Err(ParseProgramError::EmptyInput.into())
        }
    }
}

/*
 * In part 1, the program instructs character markers to move forward to in a repeating sequence
 * of 'roygbv'. Assume all programs start at 'r'. Calculate the distance traveled, or the number
 * of characters iterated from the start.
 */

struct Day02Part1;

/// Map a marker to its offset in the sequence "roygbv".
fn get_offset(marker: Marker) -> u32 {
    match marker {
        Marker::Red => 0,
        Marker::Orange => 1,
        Marker::Yellow => 2,
        Marker::Green => 3,
        Marker::Blue => 4,
        Marker::Violet => 5,
    }
}

/// Get the distance to travel from one marker to another in a repeating sequence of "roygbv".
fn get_distance(from: Marker, to: Marker) -> u32 {
    let from_off = get_offset(from);
    let to_off = get_offset(to);

    match from_off.cmp(&to_off) {
        Ordering::Equal => 6,                       // round trip through sequence
        Ordering::Less => to_off - from_off,        // no wrap around
        Ordering::Greater => 6 - from_off + to_off, // wraps around; dist to end + to-offset
    }
}

/// Get the distance traveled over the repeating sequence "roygbv" by following a program.
/// Implicitly the program starts on a red marker.
fn get_program_distance(program: &Vec<Marker>) -> u32 {
    // prepend Red as the first from marker, then iterate sliding window
    iter::once(&Marker::Red)
        .chain(program)
        .zip(program)
        .map(|(&from, &to)| get_distance(from, to))
        .sum()
}

impl Solution<PartOne> for Day02Part1 {
    type Input = Program;
    type Output = u32;
    type Error = DynamicError;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(get_program_distance(&input.0))
    }
}

/*
 * In part 2, rearrange the input characters to yield the longest distance possible.
 */

struct Day02Part2;

impl Solution<PartTwo> for Day02Part2 {
    type Input = Program;
    type Output = u32;
    type Error = DynamicError;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let mut sorted = input.0.clone();
        sorted.sort_by_key(|m| -> u8 {
            /*
             * NB longest distance between markers would prefer first a matching marker then
             * whatever is closest in backwards order. For the whole program this can be arranged
             * by sorting, first prioritizing Red to match the implicit start marker then working
             * backwards through the sequence.
             */
            match m {
                Marker::Red => 0,
                Marker::Violet => 1,
                Marker::Blue => 2,
                Marker::Green => 3,
                Marker::Yellow => 4,
                Marker::Orange => 5,
            }
        });

        Ok(get_program_distance(&sorted))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_ONE: &str = "obbvb";
    const EXAMPLE_TWO: &str = "roygbv";
    const EXAMPLE_THREE: &str = "vbgyor";
    const EXAMPLE_FOUR: &str = "vvvvvv";

    #[test]
    fn part_one_solves_example_one() -> Result<(), DynamicError> {
        let parsed = Program::parse(EXAMPLE_ONE)?;
        let result = Day02Part1::solve(&parsed)?;
        assert_eq!(result, 16);
        Ok(())
    }

    #[test]
    fn part_one_solves_example_two() -> Result<(), DynamicError> {
        let parsed = Program::parse(EXAMPLE_TWO)?;
        let result = Day02Part1::solve(&parsed)?;
        assert_eq!(result, 11);
        Ok(())
    }

    #[test]
    fn part_one_solves_example_three() -> Result<(), DynamicError> {
        let parsed = Program::parse(EXAMPLE_THREE)?;
        let result = Day02Part1::solve(&parsed)?;
        assert_eq!(result, 30);
        Ok(())
    }

    #[test]
    fn part_one_solves_example_four() -> Result<(), DynamicError> {
        let parsed = Program::parse(EXAMPLE_FOUR)?;
        let result = Day02Part1::solve(&parsed)?;
        assert_eq!(result, 35);
        Ok(())
    }

    const EXAMPLE_FIVE: &str = "rybryb";
    const EXAMPLE_SIX: &str = "vrvbvg";
    const EXAMPLE_SEVEN: &str = "groovyyoyo";
    const EXAMPLE_EIGHT: &str = "roygbvroygbvroygbv";

    #[test]
    fn part_two_solves_example_five() -> Result<(), DynamicError> {
        let parsed = Program::parse(EXAMPLE_FIVE)?;
        let result = Day02Part2::solve(&parsed)?;
        assert_eq!(result, 32);
        Ok(())
    }

    #[test]
    fn part_two_solves_example_six() -> Result<(), DynamicError> {
        let parsed = Program::parse(EXAMPLE_SIX)?;
        let result = Day02Part2::solve(&parsed)?;
        assert_eq!(result, 33);
        Ok(())
    }

    #[test]
    fn part_two_solves_example_seven() -> Result<(), DynamicError> {
        let parsed = Program::parse(EXAMPLE_SEVEN)?;
        let result = Day02Part2::solve(&parsed)?;
        assert_eq!(result, 55);
        Ok(())
    }

    #[test]
    fn part_two_solves_example_eight() -> Result<(), DynamicError> {
        let parsed = Program::parse(EXAMPLE_EIGHT)?;
        let result = Day02Part2::solve(&parsed)?;
        assert_eq!(result, 103);
        Ok(())
    }
}
