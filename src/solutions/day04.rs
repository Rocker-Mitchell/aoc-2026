use std::str::FromStr;

use aoc_framework::parsing::{
    InvalidLine, StrParseContextExt, TryFromCharContextError, UnexpectedChar,
    convert_char_with_context, parse_input_lines,
};
use aoc_framework::runner::solution_runner;
use aoc_framework::{InputParser, PartOne, PartTwo, Solution};

#[solution_runner(name = "Day 4: Perilous Pier", part_one = Day04Part1, part_two = Day04Part2)]
impl super::AdventOfCode2026<4> {}

/*
 * Input is a line-separated list of barcodes formatted as a sequence of characters that are
 * either colors ('roygbv') or an illegible value ('?').
 */

/// A bar in a barcode.
///
/// A bar that is unreadable is represented with [`Illegible`][Bar::Illegible].
#[derive(Debug, Clone, Copy, PartialEq)]
enum Bar {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Illegible,
}

impl TryFrom<char> for Bar {
    type Error = UnexpectedChar;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Illegible),
            _ => Err(UnexpectedChar),
        }
    }
}

/// A barcode formed of a sequence of [`Bar`].
struct Barcode(Vec<Bar>);

impl FromStr for Barcode {
    type Err = TryFromCharContextError<<Bar as TryFrom<char>>::Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.chars()
            .map(convert_char_with_context)
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

struct BarcodeList(Vec<Barcode>);

impl InputParser for BarcodeList {
    type Error = InvalidLine;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        parse_input_lines(input, |_, line| line.parse_with_context())
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

/*
 * In part 1, print instructions to reproduce a barcode can repeat up to the length of the barcode.
 * Illegible codes can be subsituted with any legible code. Find the shortest print instruction
 * lengths per barcode and return the sum.
 */

fn is_valid_instruction_length(barcode: &Barcode, length: usize) -> bool {
    // check each index of the instructions
    for i in 0..length {
        // track the value expected at this index
        let mut tracked = barcode.0[i];

        // compare with the period of indexes after i
        for j in (i + length..barcode.0.len()).step_by(length) {
            if tracked == Bar::Illegible && barcode.0[j] != Bar::Illegible {
                // legible candidate found
                tracked = barcode.0[j];
            } else if tracked != Bar::Illegible
                && barcode.0[j] != Bar::Illegible
                && tracked != barcode.0[j]
            {
                // mismatch of candidate values for instructions
                return false;
            }
        }
    }

    true
}

fn shortest_instruction_length(barcode: &Barcode) -> usize {
    // try lengths below the barcode length
    for length in 1..barcode.0.len() {
        if is_valid_instruction_length(barcode, length) {
            return length;
        }
    }

    // fall back to barcode length
    barcode.0.len()
}

struct Day04Part1;

impl Solution<PartOne> for Day04Part1 {
    type Input = str;
    type Output = usize;
    type Error = <BarcodeList as InputParser>::Error;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        BarcodeList::parse(input).map(|list| list.0.iter().map(shortest_instruction_length).sum())
    }
}

/*
 * In part 2, treat the input as one large barcode, stripping newlines out. Find the shortest print
 * instruction length of this one barcode.
 */

struct Day04Part2;

impl Solution<PartTwo> for Day04Part2 {
    type Input = str;
    type Output = usize;
    type Error = <Barcode as FromStr>::Err;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        input
            .lines()
            .collect::<String>()
            .parse()
            .map(|barcode| shortest_instruction_length(&barcode))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT_ONE: &str = r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    fn part_one_solves_example_one() -> Result<(), <Day04Part1 as Solution<PartOne>>::Error> {
        let result = Day04Part1::solve(EXAMPLE_INPUT_ONE)?;
        assert_eq!(result, 16);
        Ok(())
    }

    const EXAMPLE_INPUT_TWO: &str = r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn part_two_solves_example_two() -> Result<(), <Day04Part2 as Solution<PartTwo>>::Error> {
        let result = Day04Part2::solve(EXAMPLE_INPUT_TWO)?;
        assert_eq!(result, 16);
        Ok(())
    }
}
