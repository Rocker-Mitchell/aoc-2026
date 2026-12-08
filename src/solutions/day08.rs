use aoc_framework::parsing::{InvalidLine, StrParseContextExt};
use aoc_framework::runner::solution_runner;
use aoc_framework::{InputParser, PartOne, PartTwo, Solution};

#[solution_runner(
    name = "Day 8: Word Pass", parser = Params, part_one = Day08Part1, part_two = Day08Part2
)]
impl super::AdventOfCode2026<8> {}

/*
 * Input is parameters to generate a password, formatted as lines with param, ": ", and value.
 * The params, in order:
 * - "Seed": a string of letters
 * - "Password start": an integer for the password's starting letter position
 * - "Password length": an integer for the password's letter length
 */

#[derive(Debug)]
struct Params {
    /// The seed text for generation, non-empty.
    seed: String,
    /// The (inclusive) character to start sampling password from, 1-based, non-zero.
    start_one_based: usize,
    /// The character length of the password, non-zero.
    length: usize,
}

#[derive(thiserror::Error, Debug)]
enum ParseParamsError {
    #[error("expected seed to be described with \"Seed: value\"")]
    ExpectedSeed,

    #[error("seed value was empty")]
    EmptySeed,

    #[error("expected password start to be described with \"Password start: value\"")]
    ExpectedPasswordStart,

    #[error("password start was 0 when expected non-zero")]
    ZeroPasswordStart,

    #[error("expected password length to be described with \"Password length: value\"")]
    ExpectedPasswordLength,

    #[error("password length was 0 when expected non-zero")]
    ZeroPasswordLength,
}

impl InputParser for Params {
    type Error = InvalidLine;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        let mut lines = input.lines();

        let seed_line = lines.next();
        let seed_str = seed_line
            .and_then(|l| l.strip_prefix("Seed: "))
            .ok_or_else(|| InvalidLine::new(ParseParamsError::ExpectedSeed, 0))?;
        let seed = seed_str.trim().to_string();
        if seed.is_empty() {
            return Err(InvalidLine::new(ParseParamsError::EmptySeed, 0));
        }

        let start_line = lines.next();
        let start_str = start_line
            .and_then(|l| l.strip_prefix("Password start: "))
            .ok_or_else(|| InvalidLine::new(ParseParamsError::ExpectedPasswordStart, 1))?;
        let start = start_str
            .parse_with_context()
            .map_err(|e| InvalidLine::new(e, 1))?;
        if start == 0 {
            return Err(InvalidLine::new(ParseParamsError::ZeroPasswordStart, 1));
        }

        let length_line = lines.next();
        let length_str = length_line
            .and_then(|l| l.strip_prefix("Password length: "))
            .ok_or_else(|| InvalidLine::new(ParseParamsError::ExpectedPasswordLength, 2))?;
        let length = length_str
            .parse_with_context()
            .map_err(|e| InvalidLine::new(e, 2))?;
        if length == 0 {
            return Err(InvalidLine::new(ParseParamsError::ZeroPasswordLength, 2));
        }

        Ok(Self {
            seed,
            start_one_based: start,
            length,
        })
    }
}

/*
 * In part 1, generate the password. This involves extending the seed until it is long enough to
 * sample with the start & length. Seed extension follows a loop where N starts at 1:
 * - find the N letters starting at the Nth letter (1-based)
 * - reverse the found letters
 * - append to string
 */

fn naive_generate_password(params: &Params) -> String {
    let target_len = params.start_one_based - 1 + params.length;
    let mut letters: Vec<char> = Vec::with_capacity(target_len);
    letters.extend(params.seed.chars());

    let mut n = 1;
    let mut stack = Vec::new();
    while letters.len() < target_len {
        // walk letters and push to stack
        assert!(
            letters.len() >= 2 * n - 1,
            "letters not long enough to extend in step {n}: len = {}",
            letters.len()
        );
        let mut walk = letters.iter().skip(n - 1).copied();
        for _ in 0..n {
            stack.push(walk.next().expect("asserted len >= 2n-1"));
        }

        // pop stack to the end of letters, achieving reverse order
        while let Some(c) = stack.pop() {
            letters.push(c);
        }

        n += 1;
    }

    letters
        .into_iter()
        .skip(params.start_one_based - 1)
        .take(params.length)
        .collect()
}

struct Day08Part1;

impl Solution<PartOne> for Day08Part1 {
    type Input = Params;
    type Output = String;
    type Error = <Params as InputParser>::Error;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(naive_generate_password(input))
    }
}

/*
 * In part 2, the password start must be incremented 100_000_000_000_000 and the password generated
 * with such.
 */

impl Params {
    /// Convert self into the form used for part 2.
    fn to_part_two(&self) -> Self {
        Self {
            seed: self.seed.clone(),
            start_one_based: self.start_one_based + 100_000_000_000_000,
            length: self.length,
        }
    }
}

// gemini shared an approach that for index k it can be calculated to source from a char in seed

/// Determine the index in `seed` that would provide the char at index `k` in the generated seed
/// sequence.
///
/// For `k < seed_len`, the seed index matches `k`.
fn seed_idx(mut k: usize, seed_len: usize) -> usize {
    while k >= seed_len {
        let target = k - seed_len;

        // determine the step n that produces k
        // - sum(n) = n*(n+1) / 2
        // - sum(n-1) <= k-S < sum(n)
        // - n^2 + n - 2(k-S) > 0; n_root = ( -1 + sqrt(1+8(k-S)) )/2; n = floor(n_root) + 1
        let n = ((1 + 8 * target).isqrt() - 1) / 2 + 1;

        // k is offset within range of step n
        // - 0 <= offset = k - (S + sum(n-1)) < n
        let offset = target - ((n - 1) * n) / 2;

        // offset sampled from k', in reverse range [n-1,2n-2]
        // - k' = (2n-2) - offset
        k = 2 * n - 2 - offset;
    }

    k
}

fn efficient_generate_password(params: &Params) -> String {
    let seed_chars: Vec<_> = params.seed.chars().collect();
    let seed_len = seed_chars.len();

    (params.start_one_based - 1..params.start_one_based - 1 + params.length)
        .map(|k| {
            let seed_idx = seed_idx(k, seed_len);
            assert!(
                seed_idx < seed_len,
                "seed index {seed_idx} out of range of seed len {seed_len}"
            );
            seed_chars[seed_idx]
        })
        .collect()
}

struct Day08Part2;

impl Solution<PartTwo> for Day08Part2 {
    type Input = Params;
    type Output = String;
    type Error = <Params as InputParser>::Error;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let part_2 = input.to_part_two();
        Ok(efficient_generate_password(&part_2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r"Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn part_one_solves_example() -> Result<(), <Params as InputParser>::Error> {
        let parsed = Params::parse(EXAMPLE_INPUT)?;
        let result = Day08Part1::solve(&parsed)?;
        assert_eq!(result, "dceacbed");
        Ok(())
    }

    #[test]
    fn part_two_solves_example() -> Result<(), <Params as InputParser>::Error> {
        let parsed = Params::parse(EXAMPLE_INPUT)?;
        let result = Day08Part2::solve(&parsed)?;
        assert_eq!(result, "edebcaac");
        Ok(())
    }
}
