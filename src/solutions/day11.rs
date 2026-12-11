use aoc_framework::parsing::{InvalidLine, parse_input_lines, parse_string_with_context};
use aoc_framework::runner::solution_runner;
use aoc_framework::{DynamicResult, InputParser, PartOne, PartTwo, Solution};

// Sprawling Warehouse
#[solution_runner(
    name = "Day 11: Sprawling Warehouse",
    parser = Program, part_one = Day11Part1, part_two = Day11Part2
)]
impl super::AdventOfCode2026<11> {}

/*
 * Input is a list of program instructions for calculating with an accumulator.
 *
 * There are two base instruction formats:
 * - "acc = acc + X" to add X to the accumulator
 * - "acc = X - acc" to subtract the accumulator from X before storing
 *
 * Any instruction can optionally append a condition to meet before executing:
 * - " if acc < Y"
 * - " if acc > Y"
 *
 * Values in instructions are signed integers (100, -8, etc.).
 */

// NB integers were too large for i32, using larger type

/// An operation in an instruction.
#[derive(Debug)]
enum Operation {
    /// acc + X
    Add(i64),
    /// X - acc; take note of the order
    Sub(i64),
}

/// A condition of an instruction.
#[derive(Debug)]
enum Condition {
    /// acc < Y
    Lesser(i64),
    /// acc > Y
    Greater(i64),
}

/// An instruction to apply to an accumulator.
#[derive(Debug)]
struct Instruction {
    opr: Operation,
    cnd: Option<Condition>,
}

struct Program(Vec<Instruction>);

#[derive(thiserror::Error, Debug)]
enum ParseProgramError {
    #[error("unexpected string format for an instruction")]
    UnexpectedInstructionFormat,
}

impl InputParser for Program {
    type Error = InvalidLine;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        parse_input_lines(input, |_, line| -> DynamicResult<_> {
            let mut cnd_part_opt = None;
            let opr = match line {
                add if let Some(rest) = add.strip_prefix("acc = acc + ") => {
                    let value = if let Some((opr_value, cnd_part)) = rest.split_once(" if acc ") {
                        cnd_part_opt = Some(cnd_part);
                        opr_value
                    } else {
                        rest
                    };
                    Operation::Add(parse_string_with_context(value)?)
                }
                sub if let Some(rest) = sub.strip_prefix("acc = ")
                    && let Some((opr_value, rest)) = rest.split_once(" - acc") =>
                {
                    if let Some(cnd_part) = rest.strip_prefix(" if acc ") {
                        cnd_part_opt = Some(cnd_part);
                    }
                    Operation::Sub(parse_string_with_context(opr_value)?)
                }
                _ => return Err(ParseProgramError::UnexpectedInstructionFormat.into()),
            };

            let cnd = match cnd_part_opt {
                Some(less) if let Some(value) = less.strip_prefix("< ") => {
                    Some(Condition::Lesser(parse_string_with_context(value)?))
                }
                Some(more) if let Some(value) = more.strip_prefix("> ") => {
                    Some(Condition::Greater(parse_string_with_context(value)?))
                }
                None => None,
                Some(_) => return Err(ParseProgramError::UnexpectedInstructionFormat.into()),
            };

            Ok(Instruction { opr, cnd })
        })
        .collect::<Result<_, _>>()
        .map(Self)
    }
}

/*
 * In part 1, initialize the accumulator to 2026 and return the result of the program.
 */

impl Operation {
    /// Mutate the accumulator with this operation.
    fn apply(&self, acc: &mut i64) {
        match self {
            Self::Add(value) => {
                *acc += *value;
            }
            Self::Sub(value) => {
                *acc = *value - *acc;
            }
        }
    }
}

impl Condition {
    /// Check the accumulator satisfies this condition.
    fn filter(&self, acc: i64) -> bool {
        match self {
            Self::Lesser(value) => acc < *value,
            Self::Greater(value) => acc > *value,
        }
    }
}

impl Instruction {
    /// Mutate the accumulator by this instruction.
    ///
    /// If there is a condition and it fails before modifying the accumulator, no change is made.
    fn execute(&self, acc: &mut i64) {
        if self.cnd.as_ref().is_none_or(|cnd| cnd.filter(*acc)) {
            self.opr.apply(acc);
        }
    }
}

struct Day11Part1;

impl Solution<PartOne> for Day11Part1 {
    type Input = Program;
    type Output = i64;
    type Error = <Program as InputParser>::Error;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let mut acc = 2026;
        for instruction in &input.0 {
            instruction.execute(&mut acc);
        }
        Ok(acc)
    }
}

/*
 * In part 2, determine all initial accumulator values that will result in 2026, and return the
 * count.
 */

// gemini informs reversing instructions with how they can branch from the conditions
// - enough conditionals can lead to branching over millions of values; brute iteration not
//   performant
// - should evaluate intervals split by conditions

/// Interval of integers, inclusive.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Interval {
    start: i64,
    end: i64,
}

impl Interval {
    /// Try to create an interval. `None` if it would be empty.
    fn try_new(start: i64, end: i64) -> Option<Self> {
        (start <= end).then_some(Self { start, end })
    }

    /// The size of the interval.
    fn len(&self) -> u64 {
        (i128::from(self.end) - i128::from(self.start) + 1)
            .try_into()
            .expect("size should be positive and bound in u64")
    }

    /// Clip this interval to pass the condition.
    /// `None` if the result is an empty interval.
    fn clip_passing(&self, cnd: &Condition) -> Option<Self> {
        match cnd {
            Condition::Lesser(value) => {
                let hi_bound = self.end.min(value.saturating_sub(1));
                Self::try_new(self.start, hi_bound)
            }
            Condition::Greater(value) => {
                let lo_bound = self.start.max(value.saturating_add(1));
                Self::try_new(lo_bound, self.end)
            }
        }
    }

    /// Clip this interval to fail the condition.
    /// `None` if the result is an empty interval.
    fn clip_failing(&self, cnd: &Condition) -> Option<Self> {
        match cnd {
            Condition::Lesser(value) => {
                let lo_bound = self.start.max(*value);
                Self::try_new(lo_bound, self.end)
            }
            Condition::Greater(value) => {
                let hi_bound = self.end.min(*value);
                Self::try_new(self.start, hi_bound)
            }
        }
    }
}

/// Merge intervals that overlap or are adjacent.
fn normalize_intervals(mut iv_vec: Vec<Interval>) -> Vec<Interval> {
    iv_vec.sort();
    let mut sorted_iter = iv_vec.into_iter();
    sorted_iter.next().map_or_else(Vec::new, |mut current| {
        let mut out = Vec::new();
        for next in sorted_iter {
            // check overlap or adjacency
            if next.start.saturating_sub(1) <= current.end {
                // merge with current
                current.end = current.end.max(next.end);
            } else {
                // push current out, setup next interval of current
                out.push(current);
                current = next;
            }
        }
        // push last interval out
        out.push(current);
        out
    })
}

impl Operation {
    /// Reverse this operation over an interval.
    fn reverse_over_interval(&self, iv: &Interval) -> Interval {
        match self {
            // a2 = a1 + x -> a1 = a2 - x
            // shift bounds by -value
            Self::Add(value) => Interval {
                start: iv.start - *value,
                end: iv.end - *value,
            },
            // a2 = x - a1 -> a1 = -(a2 - x) = x - a2
            // (value - end) won't be larger than (value - start), so order flips
            Self::Sub(value) => Interval {
                start: value - iv.end,
                end: value - iv.start,
            },
        }
    }
}

impl Instruction {
    /// Reverse this instruction over an interval, generating a normalized group of intervals.
    fn reverse_over_interval(&self, acc_iv: &Interval) -> Vec<Interval> {
        self.cnd.as_ref().map_or_else(
            || vec![self.opr.reverse_over_interval(acc_iv)],
            |cnd| {
                // the range that fails the condition would source from the current state
                let skipped = acc_iv.clip_failing(cnd);
                // the range that passes the condition would source from the reversed state
                let ran = self.opr.reverse_over_interval(acc_iv).clip_passing(cnd);
                // collect and normalize both intervals
                let branches = [skipped, ran].into_iter().flatten().collect();
                normalize_intervals(branches)
            },
        )
    }
}

struct Day11Part2;

impl Solution<PartTwo> for Day11Part2 {
    type Input = Program;
    type Output = u64;
    type Error = <Program as InputParser>::Error;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let mut iv_vec =
            vec![Interval::try_new(2026, 2026).expect("should be non-empty init range")];
        for instruction in input.0.iter().rev() {
            iv_vec = normalize_intervals(
                iv_vec
                    .into_iter()
                    .flat_map(|iv| instruction.reverse_over_interval(&iv))
                    .collect(),
            );
        }
        Ok(iv_vec.iter().map(Interval::len).sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn part_one_solves_example() -> DynamicResult<()> {
        let parsed = Program::parse(EXAMPLE_INPUT)?;
        let result = Day11Part1::solve(&parsed)?;
        assert_eq!(result, 3545);
        Ok(())
    }

    #[test]
    fn part_two_solves_example() -> DynamicResult<()> {
        let parsed = Program::parse(EXAMPLE_INPUT)?;
        let result = Day11Part2::solve(&parsed)?;
        assert_eq!(result, 40);
        Ok(())
    }
}
