use std::collections::HashMap;

use aoc_framework::parsing::{
    ParseCharGridError, UnexpectedChar, convert_char_with_context, parse_input_lines,
};
use aoc_framework::runner::solution_runner;
use aoc_framework::{DynamicError, DynamicResult, InputParser, PartOne, PartTwo, Solution};
use nalgebra::{Point2, Vector2};

#[solution_runner(
    name = "Day 9: Peaceful Parlor",
    parser = TraceGrid, part_one = Day09Part1, part_two = Day09Part2
)]
impl super::AdventOfCode2026<9> {}

/*
 * Input is a character grid plotting traces:
 *
 * - '#': an obstruction, no traces pass through
 * - '.': a damaged trace; a trace passed through, but is unknown
 * - '|': vertical trace, connects top and bottom
 * - '-': horizontal trace, connects left and right
 * - 'F': trace connects bottom and right
 * - '7': trace connects bottom and left
 * - 'L': trace connects top and right
 * - 'J': trace connects top and left
 *
 * There are no T-shaped junctions of traces.
 */

// input fairly similar to 2023/10

/// A trace with two openings to connect with other traces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    TopBottom,
    LeftRight,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// An enum for the types of cells in the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Obstruction,
    Damaged,
    Trace(Trace),
}

impl From<Trace> for Cell {
    fn from(value: Trace) -> Self {
        Self::Trace(value)
    }
}

impl TryFrom<char> for Cell {
    type Error = UnexpectedChar;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Trace(Trace::TopBottom)),
            '-' => Ok(Self::Trace(Trace::LeftRight)),
            'F' => Ok(Self::Trace(Trace::BottomRight)),
            '7' => Ok(Self::Trace(Trace::BottomLeft)),
            'L' => Ok(Self::Trace(Trace::TopRight)),
            'J' => Ok(Self::Trace(Trace::TopLeft)),
            _ => Err(UnexpectedChar),
        }
    }
}

#[derive(Debug, Clone)]
struct TraceGrid {
    /*width: i32,
    height: i32,*/
    /// Cells in the grid keyed by their position, with origin in the top-left, x right, y down.
    cells: HashMap<Point2<i32>, Cell>,
}

impl InputParser for TraceGrid {
    type Error = DynamicError;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        /*let height =
        i32::try_from(input.lines().count()).map_err(CharGridParseError::LineIndexOverflow)?;*/
        let expected_width = input
            .lines()
            .map(|line| line.chars().count())
            .next()
            .unwrap_or(0);
        /*let width = i32::try_from(expected_width).map_err(CharGridParseError::CharIndexOverflow)?;*/

        let lines: Vec<_> = parse_input_lines(input, |line_index, line| -> DynamicResult<_> {
            let y = i32::try_from(line_index).map_err(ParseCharGridError::LineIndexOverflow)?;

            let line_len = line.chars().count();
            if line_len != expected_width {
                return Err(ParseCharGridError::GridWidthMismatch {
                    expected: expected_width,
                    found: line_len,
                }
                .into());
            }

            let mut pairs = Vec::new();
            for (ch_index, ch) in line.char_indices() {
                let x = i32::try_from(ch_index).map_err(ParseCharGridError::CharIndexOverflow)?;

                let cell: Cell = convert_char_with_context(ch)?;

                let pos = Point2::new(x, y);

                pairs.push((pos, cell));
            }
            Ok(pairs)
        })
        .collect::<Result<_, _>>()?;

        let cells = lines.into_iter().flatten().collect();

        Ok(Self {
            /*width,
            height,*/
            cells,
        })
    }
}

/*
 * In part 1, determine damaged traces that can only form one valid trace; this can cascade to
 * further determinable traces. Leave damaged traces that can't be determined as-is.
 * There is a formula to calculate the cost to print a trace (rows from top, columns from left):
 *   type cost * (1 + row index + 1_000 * column index)
 * Type costs:
 * - '|' = 2
 * - '-' = 3
 * - 'F' = 5
 * - '7' = 7
 * - 'L' = 11
 * - 'J' = 13
 * Calculate the cost to re-print all known and deterministic traces, ignoring obstructions and
 * damaged traces.
 */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Right, Self::Down, Self::Left, Self::Up];

    fn into_opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    /// Construct a vector offset from the direction, where x right, y down.
    fn into_offset(self) -> Vector2<i32> {
        match self {
            Self::Right => Vector2::new(1, 0),
            Self::Down => Vector2::new(0, 1),
            Self::Left => Vector2::new(-1, 0),
            Self::Up => Vector2::new(0, -1),
        }
    }
}

impl Trace {
    const ALL: [Self; 6] = [
        Self::TopBottom,
        Self::LeftRight,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    /// The directions of the two openings from this trace.
    fn openings(self) -> [Direction; 2] {
        match self {
            Self::TopBottom => [Direction::Up, Direction::Down],
            Self::LeftRight => [Direction::Left, Direction::Right],
            Self::TopLeft => [Direction::Up, Direction::Left],
            Self::TopRight => [Direction::Up, Direction::Right],
            Self::BottomLeft => [Direction::Down, Direction::Left],
            Self::BottomRight => [Direction::Down, Direction::Right],
        }
    }

    /// Whether this trace accepts a connection from one of its sides.
    fn accepts_connection_from(self, side: Direction) -> bool {
        self.openings().contains(&side)
    }
}

/// Evaluate if this trace is compatible with a neighbor on a side.
///
/// # Arguments
/// - `trace`: the trace to evaluate.
/// - `side`: the side of `trace` the neighbor is located.
/// - `neighbor`: the neighboring cell in the grid. [`None`] if the neighbor is outside the grid.
fn trace_is_compatible_with_neighbor(
    trace: Trace,
    side: Direction,
    neighbor: Option<&Cell>,
) -> bool {
    neighbor.map_or_else(
        || {
            // trace must not connect with edge
            !trace.accepts_connection_from(side)
        },
        |n| {
            if let Cell::Trace(n_trace) = n {
                // trace & neighbor both must either connect or not connect
                trace.accepts_connection_from(side)
                    == n_trace.accepts_connection_from(side.into_opposite())
            } else if trace.accepts_connection_from(side) {
                // trace cannot connect to obstruction
                *n != Cell::Obstruction
            } else {
                // trace has no issue not connecting to non-trace
                true
            }
        },
    )
}

impl TraceGrid {
    /// Resolve damaged traces into their only valid trace where deterministic, applied in a clone
    /// of self.
    fn to_deterministic_grid(&self) -> Self {
        let mut new_self = self.clone();

        // iteratively find damaged cells that can be determined, then apply to new_self for next
        // iteration
        loop {
            let determined: Vec<(Point2<i32>, Trace)> = new_self
                .cells
                .iter()
                .filter_map(|(pos, cell)| match cell {
                    Cell::Damaged => {
                        // need to find exactly one trace candidate
                        // - gemini considers testing each Trace variant is trivial
                        let candidates: Vec<&Trace> = Trace::ALL
                            .iter()
                            .filter(|&candidate_trace| {
                                Direction::ALL.iter().all(|direction| {
                                    let neighbor_pos = pos + direction.into_offset();
                                    let neighbor_opt = new_self.cells.get(&neighbor_pos);
                                    trace_is_compatible_with_neighbor(
                                        *candidate_trace,
                                        *direction,
                                        neighbor_opt,
                                    )
                                })
                            })
                            .collect();

                        (candidates.len() == 1).then(|| (*pos, *candidates[0]))
                    }
                    _ => None,
                })
                .collect();

            if determined.is_empty() {
                break;
            }

            for (pos, trace) in determined {
                new_self.cells.insert(pos, trace.into());
            }
        }

        new_self
    }

    fn trace_print_cost(&self) -> u64 {
        self.cells
            .iter()
            .filter_map(|(pos, cell)| {
                if let Cell::Trace(trace) = cell {
                    let base = match trace {
                        Trace::TopBottom => 2,
                        Trace::LeftRight => 3,
                        Trace::BottomRight => 5,
                        Trace::BottomLeft => 7,
                        Trace::TopRight => 11,
                        Trace::TopLeft => 13,
                    };
                    let row =
                        u64::try_from(pos.y).expect("grid should map positions in positive space");
                    let col =
                        u64::try_from(pos.x).expect("grid should map positions in positive space");
                    let factor = 1 + row + 1000 * col;
                    Some(base * factor)
                } else {
                    None
                }
            })
            .sum()
    }
}

struct Day09Part1;

impl Solution<PartOne> for Day09Part1 {
    type Input = TraceGrid;
    type Output = u64;
    type Error = <TraceGrid as InputParser>::Error;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let deterministic = input.to_deterministic_grid();
        // NB solution exceeded u32::MAX, needing larger return type
        Ok(deterministic.trace_print_cost())
    }
}

/*
 * In part 2, the damaged traces need to resolve to a single connected circuit. Calculate the print
 * cost of that circuit.
 */

// spotting premature cycle
// - following known trace leads back to start, but not all traces visited
// - if two ends of the same chain close, w/ other traces outside
// - connecting to a trace, should follow it to an opening to a damaged trace; can continue search there
// following start trace to determine trace coverage should be validator, outside search steps
// - apply on finished candidate/search, not partial state
// - every trace has its openings to reciprocating neighbor traces
// - count difference of visited vs all Trace + Damaged
// search w/ recursion; mutating graph, tracking undo stack, needing position & incoming direction,
//   iterating candidate traces to test
// - expect all Damaged replaced for a grid candidate

struct Day09Part2;

impl Solution<PartTwo> for Day09Part2 {
    type Input = TraceGrid;
    type Output = u64;
    type Error = <TraceGrid as InputParser>::Error;

    fn solve(_input: &Self::Input) -> Result<Self::Output, Self::Error> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_ONE: &str = r"...#..
......
F...F.
L..7..
......
...#..
";

    const EXAMPLE_TWO: &str = r"F-7
|#|
L-J
";

    const EXAMPLE_THREE: &str = r"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn part_one_solves_example_one() -> Result<(), <TraceGrid as InputParser>::Error> {
        let parsed = TraceGrid::parse(EXAMPLE_ONE)?;
        let result = Day09Part1::solve(&parsed)?;
        assert_eq!(result, 290_521);
        Ok(())
    }

    #[test]
    fn part_one_solves_example_two() -> Result<(), <TraceGrid as InputParser>::Error> {
        let parsed = TraceGrid::parse(EXAMPLE_TWO)?;
        let result = Day09Part1::solve(&parsed)?;
        assert_eq!(result, 50_104);
        Ok(())
    }

    #[test]
    fn part_one_solves_example_three() -> Result<(), <TraceGrid as InputParser>::Error> {
        let parsed = TraceGrid::parse(EXAMPLE_THREE)?;
        let result = Day09Part1::solve(&parsed)?;
        assert_eq!(result, 1_853_455);
        Ok(())
    }

    #[test]
    fn part_two_solves_example_one() -> Result<(), <TraceGrid as InputParser>::Error> {
        let parsed = TraceGrid::parse(EXAMPLE_ONE)?;
        let result = Day09Part2::solve(&parsed)?;
        assert_eq!(result, 662_985);
        Ok(())
    }

    #[test]
    fn part_two_solves_example_three() -> Result<(), <TraceGrid as InputParser>::Error> {
        let parsed = TraceGrid::parse(EXAMPLE_THREE)?;
        let result = Day09Part2::solve(&parsed)?;
        assert_eq!(result, 2_663_193);
        Ok(())
    }
}
