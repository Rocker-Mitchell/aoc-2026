use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use aoc_framework::parsing::{StrParseContextExt, parse_string_with_context};
use aoc_framework::runner::solution_runner;
use aoc_framework::{DynamicError, InputParser, PartOne, PartTwo, Solution};

#[solution_runner(
    name = "Day 5: Rhythmic Factory",
    parser = ButtonSet, part_one = Day05Part1, part_two = Day05Part2
)]
impl super::AdventOfCode2026<5> {}

/*
 * Input is buttons available, formatted in one line with space separation, with the following
 * token formats (substituting A and B with digits):
 *
 * - "[A]" for appending A
 * - "[*A]" for multiplying by A
 * - "[/A]" for dividing by A, rounding down
 * - "[A->B]" for replacing instances of A with B
 * - "[oct]" for octal representation
 * - "[bksp]" for removing last digit
 */

#[derive(Debug, PartialEq, Eq, Hash)]
enum Button {
    /// Replace with octal representation's digits.
    Octal,
    /// Remove last digit. If no more digits, yield 0.
    Backspace,
    /// Append digit.
    Append(u8),
    /// Multiply by number.
    Multiply(u8),
    /// Divide by number.
    Divide(u8),
    /// Swap instances of digits
    Swap { from: char, to: char },
}

#[derive(thiserror::Error, Debug)]
enum ButtonParseError {
    #[error("missing square brackets wrapping string")]
    MissingBrackets,

    #[error(
        "unexpected format within brackets, expected \"A\", \"*A\", \"/A\", \"A->B\" with digit\
        substituting A & B, or literals \"oct\", \"bksp\""
    )]
    UnexpectedFormat,

    #[error("expected character in swap to be a valid digit: {0:?}")]
    CharInSwapIsNotDigit(char),
}

impl FromStr for Button {
    type Err = DynamicError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        #[inline]
        fn char_slice(s: &str, start: usize, end: usize) -> &str {
            let mut indices = s.char_indices().map(|(byte_idx, _)| byte_idx);
            let start_byte = indices.nth(start).unwrap_or(s.len());
            let end_byte = if end <= start {
                start_byte
            } else {
                indices.nth(end - start - 1).unwrap_or(s.len())
            };
            &s[start_byte..end_byte]
        }

        if let Some(inner) = s.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            match inner {
                "oct" => Ok(Self::Octal),
                "bksp" => Ok(Self::Backspace),
                app if app.chars().count() == 1 => Ok(Self::Append(app.parse_with_context()?)),
                mul if mul.chars().count() == 2 && mul.starts_with('*') => {
                    Ok(Self::Multiply(char_slice(mul, 1, 2).parse_with_context()?))
                }
                div if div.chars().count() == 2 && div.starts_with('/') => {
                    Ok(Self::Divide(char_slice(div, 1, 2).parse_with_context()?))
                }
                swp if swp.chars().count() == 4
                    && swp.chars().nth(1) == Some('-')
                    && swp.chars().nth(2) == Some('>') =>
                {
                    let from = swp.chars().next().expect("msg");
                    let to = swp.chars().last().expect("msg");
                    if !from.is_ascii_digit() {
                        Err(ButtonParseError::CharInSwapIsNotDigit(from).into())
                    } else if !to.is_ascii_digit() {
                        Err(ButtonParseError::CharInSwapIsNotDigit(to).into())
                    } else {
                        Ok(Self::Swap {
                            from: swp.chars().next().expect("msg"),
                            to: swp.chars().last().expect("msg"),
                        })
                    }
                }
                _ => Err(ButtonParseError::UnexpectedFormat.into()),
            }
        } else {
            Err(ButtonParseError::MissingBrackets.into())
        }
    }
}

struct ButtonSet(HashSet<Button>);

#[derive(thiserror::Error, Debug)]
enum ButtonSetParseError {
    #[error("first line is empty")]
    FirstLineEmpty,
}

impl InputParser for ButtonSet {
    type Error = DynamicError;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        let line = input
            .lines()
            .next()
            .filter(|line| !line.trim().is_empty())
            .ok_or(ButtonSetParseError::FirstLineEmpty)?;

        let set = line
            .split_whitespace()
            .map(parse_string_with_context)
            .collect::<Result<_, _>>()?;
        Ok(Self(set))
    }
}

/*
 * In part 1, determine the unique values possible to generate, starting from 0, with *up to*
 * three button presses. Sum the values as output.
 */

impl Button {
    /// Apply the button's action to a value.
    fn apply(&self, value: u32) -> u32 {
        match self {
            Self::Octal => format!("{value:o}")
                .parse()
                .expect("octal digits should always parse as integer"),
            Self::Backspace => value / 10,
            Self::Append(a) => value * 10 + u32::from(*a),
            Self::Multiply(m) => value * u32::from(*m),
            Self::Divide(d) => value / u32::from(*d),
            Self::Swap { from, to } => {
                let mut buf = [0; 4];
                format!("{value}")
                    .replace(*from, to.encode_utf8(&mut buf))
                    .parse()
                    .expect("swapped digits should always parse as integer")
            }
        }
    }
}

fn unique_value_sum_within_3_presses(buttons: &ButtonSet) -> u32 {
    let mut current = HashSet::from([0]);
    let mut memo: HashMap<u32, HashSet<u32>> = HashMap::new();

    for _ in 0..3 {
        // separate calc & memo read to responsibly borrow
        for &value in &current {
            memo.entry(value)
                .or_insert_with(|| buttons.0.iter().map(|b| b.apply(value)).collect());
        }
        current = current
            .into_iter()
            .flat_map(|value| memo.get(&value).expect("value was just inserted into map"))
            .copied()
            .collect();
    }

    let found = current
        .into_iter()
        .chain(memo.keys().copied())
        .collect::<HashSet<_>>();
    found.into_iter().sum()
}

struct Day05Part1;

impl Solution<PartOne> for Day05Part1 {
    type Input = ButtonSet;
    type Output = u32;
    type Error = DynamicError;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(unique_value_sum_within_3_presses(input))
    }
}

/*
 * In part 2, allow any number of button presses and instead limit the values as a 4 digit
 * display: any button press that yields a value larger than 4 digits will instead do nothing.
 * Determine the unique values and sum as output.
 */

impl Button {
    fn apply_with_4_digit_limit(&self, value: u32) -> Option<u32> {
        let result = self.apply(value);
        (result < 10_000).then_some(result)
    }
}

// gemini guided me on "frontier expansion and saturation"

fn unique_value_sum_4_digits_limit(buttons: &ButtonSet) -> u32 {
    // do similar steps
    // - taking newly discovered values to press buttons, filter for more new values
    // - state space 0..=9999
    // - if no new values, no more to find

    let mut current: HashSet<u32> = HashSet::from([0]);
    let mut visited: HashSet<u32> = HashSet::with_capacity(10000);

    while !current.is_empty() {
        // track current values as visited
        visited.extend(current.iter());

        // get new values from current, filter out visited, set up for next loop
        current = current
            .into_iter()
            .flat_map(|value| {
                buttons
                    .0
                    .iter()
                    .filter_map(|b| b.apply_with_4_digit_limit(value))
                    .collect::<Vec<_>>()
            })
            .filter(|value| !visited.contains(value))
            .collect();
    }

    visited.into_iter().sum()
}

struct Day05Part2;

impl Solution<PartTwo> for Day05Part2 {
    type Input = ButtonSet;
    type Output = u32;
    type Error = DynamicError;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(unique_value_sum_4_digits_limit(input))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_applies_append() {
        let app = Button::Append(3);
        assert_eq!(app.apply(0), 3);
        assert_eq!(app.apply(3), 33);
    }

    #[test]
    fn button_applies_multiply() {
        let mul = Button::Multiply(7);
        assert_eq!(mul.apply(0), 0);
        assert_eq!(mul.apply(123), 861);
    }

    #[test]
    fn button_applies_divide() {
        let div = Button::Divide(7);
        assert_eq!(div.apply(118), 16);
        assert_eq!(div.apply(16), 2);
    }

    #[test]
    fn button_applies_swap() {
        let swp = Button::Swap { from: '1', to: '8' };
        assert_eq!(swp.apply(101), 808);

        let swp = Button::Swap { from: '0', to: '8' };
        assert_eq!(swp.apply(0), 8);
    }

    #[test]
    fn button_applies_octal() {
        let oct = Button::Octal;
        assert_eq!(oct.apply(123), 173);
        assert_eq!(oct.apply(173), 255);
    }

    #[test]
    fn button_applies_backspace() {
        let bsp = Button::Backspace;
        assert_eq!(bsp.apply(26), 2);
        assert_eq!(bsp.apply(2), 0);
        assert_eq!(bsp.apply(0), 0);
    }

    const EXAMPLE_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    #[test]
    fn part_one_solves_example() -> Result<(), DynamicError> {
        let parsed = ButtonSet::parse(EXAMPLE_INPUT)?;
        let result = Day05Part1::solve(&parsed)?;
        assert_eq!(result, 4268);
        Ok(())
    }

    #[test]
    fn part_two_solves_example() -> Result<(), DynamicError> {
        let parsed = ButtonSet::parse(EXAMPLE_INPUT)?;
        let result = Day05Part2::solve(&parsed)?;
        assert_eq!(result, 35_332_647);
        Ok(())
    }
}
