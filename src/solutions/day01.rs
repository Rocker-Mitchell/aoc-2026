use aoc_framework::parsing::{InvalidLine, StrParseContextExt, parse_input_lines};
use aoc_framework::runner::solution_runner;
use aoc_framework::{InputParser, PartOne, PartTwo, Solution};

#[solution_runner(
    name = "Day 1: Dusty Shed", parser = ContainerIdList, part_one = Day01, part_two = Day01
)]
impl super::AdventOfCode2026<1> {}

/*
 * Input is a list of type IDs for containers, formatted as numbers.
 */

struct ContainerIdList(Vec<u32>);

impl InputParser for ContainerIdList {
    type Error = InvalidLine;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        // expect lines of numbers
        let values = parse_input_lines(input, |_, line| line.parse_with_context())
            .collect::<Result<_, _>>()?;
        Ok(Self(values))
    }
}

/*
 * In part 1, find the 3 most common IDs and return their product.
 */

struct Day01;

/// Create a frequency table, counting occurences of IDs, and mapping ID to index in the table.
fn get_freq_table(input: &ContainerIdList) -> Vec<u32> {
    // NB real input appears to limit itself to 3 digit numbers, so none >= 1000;
    // let's count frequencies mapping IDs to vector indexes
    let max_id: usize = input
        .0
        .iter()
        .max()
        .copied()
        .unwrap_or(0)
        .try_into()
        .expect("usize should be 32-bit or greater");
    let mut freq_table = vec![0; max_id + 1];

    for &id in &input.0 {
        let idx: usize = id.try_into().expect("usize should be 32-bit or greater");
        freq_table[idx] += 1;
    }

    freq_table
}

impl Solution<PartOne> for Day01 {
    type Input = ContainerIdList;
    type Output = usize;
    type Error = InvalidLine;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let freq_table = get_freq_table(input);

        // track top 3 in a list; scanning start to end, insert if count is larger, and pop last if
        // list size exceeds 3
        let mut highest_counts = Vec::with_capacity(4);
        for (idx, count) in freq_table.into_iter().enumerate() {
            // ignore 0 counts
            if count > 0 {
                if let Some(ins_idx) = highest_counts.iter().position(|(_, c)| *c < count) {
                    // found count to insert ahead of
                    highest_counts.insert(ins_idx, (idx, count));

                    // keep size limit of 3
                    if highest_counts.len() > 3 {
                        highest_counts.pop();
                    }
                } else if highest_counts.len() < 3 {
                    // append count
                    // - can be the first count tracked
                    // - if failed to find count to insert ahead of & size under limit of 3,
                    //   should append
                    highest_counts.push((idx, count));
                }
            }
        }

        Ok(highest_counts.into_iter().map(|(idx, _)| idx).product())
    }
}

/*
 * In part 2, find the 3 least common IDs and return their product.
 */

impl Solution<PartTwo> for Day01 {
    type Input = ContainerIdList;
    type Output = usize;
    type Error = InvalidLine;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let freq_table = get_freq_table(input);

        // track bottom 3 in list; scanning start to end, insert if count is smaller, and pop if
        // list size exceeds 3
        let mut lowest_counts = Vec::with_capacity(4);
        for (idx, count) in freq_table.into_iter().enumerate() {
            // ignore 0 counts
            if count > 0 {
                if let Some(ins_idx) = lowest_counts.iter().position(|(_, c)| *c > count) {
                    lowest_counts.insert(ins_idx, (idx, count));

                    // keep size limit of 3
                    if lowest_counts.len() > 3 {
                        lowest_counts.pop();
                    }
                } else if lowest_counts.len() < 3 {
                    lowest_counts.push((idx, count));
                }
            }
        }

        Ok(lowest_counts.into_iter().map(|(idx, _)| idx).product())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part_one_solves_example() -> Result<(), InvalidLine> {
        let parsed = ContainerIdList::parse(EXAMPLE_INPUT)?;
        let result = <Day01 as Solution<PartOne>>::solve(&parsed)?;
        assert_eq!(result, 186_276);
        Ok(())
    }

    #[test]
    fn part_two_solves_example() -> Result<(), InvalidLine> {
        let parsed = ContainerIdList::parse(EXAMPLE_INPUT)?;
        let result = <Day01 as Solution<PartTwo>>::solve(&parsed)?;
        assert_eq!(result, 193_050);
        Ok(())
    }
}
