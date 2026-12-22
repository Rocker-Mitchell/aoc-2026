use std::collections::{HashMap, HashSet, VecDeque};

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
    /// Cells in the grid keyed by their position, with origin in the top-left, x right, y down.
    cells: HashMap<Point2<i32>, Cell>,
}

impl InputParser for TraceGrid {
    type Error = DynamicError;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        let expected_width = input.lines().next().map_or(0, |line| line.chars().count());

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

        Ok(Self { cells })
    }
}

/*
 * In part 1, determine damaged traces that can only form one valid trace; this can cascade to
 * further determinable traces. Leave damaged traces that can't be determined as-is.
 *
 * There is a formula to calculate the cost to print a trace (rows from top, columns from left):
 *   type cost * (1 + row index + 1_000 * column index)
 * Type costs:
 * - '|' = 2
 * - '-' = 3
 * - 'F' = 5
 * - '7' = 7
 * - 'L' = 11
 * - 'J' = 13
 *
 * Calculate the cost to re-print all known and deterministic traces, ignoring obstructions and
 * damaged traces.
 */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Right,
    Down,
    Left,
    Up,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Right, Self::Down, Self::Left, Self::Up];

    /// Invert the direction.
    fn opposite(self) -> Self {
        match self {
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Up => Self::Down,
        }
    }

    /// Construct a vector offset from the direction, where x right, y down.
    fn into_offset(self) -> Vector2<i32> {
        match self {
            Self::Right => Vector2::x(),
            Self::Down => Vector2::y(),
            Self::Left => -Vector2::x(),
            Self::Up => -Vector2::y(),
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

impl TraceGrid {
    /// Determine the candidate traces availabe at a point.
    ///
    /// This does not check the cell at the point, and it's expected the caller would use the
    /// result to manage [`Damaged`][Cell::Damaged] cells.
    fn candidate_traces(&self, point: Point2<i32>) -> impl Iterator<Item = Trace> {
        Trace::ALL.into_iter().filter(move |&candidate| {
            Direction::ALL.iter().all(|&direction| {
                let neighbor_point = point + direction.into_offset();
                self.cells.get(&neighbor_point).map_or_else(
                    || {
                        // candidate must not connect with edge
                        !candidate.accepts_connection_from(direction)
                    },
                    |neighbor_cell| {
                        if let Cell::Trace(neighbor_trace) = neighbor_cell {
                            // candidate & neighbor both must either connect or not
                            candidate.accepts_connection_from(direction)
                                == neighbor_trace.accepts_connection_from(direction.opposite())
                        } else if candidate.accepts_connection_from(direction) {
                            // candidate cannot connect to obstruction
                            !matches!(neighbor_cell, Cell::Obstruction)
                        } else {
                            // candidate has no issue not connecting to non-trace
                            true
                        }
                    },
                )
            })
        })
    }

    /// Resolve damaged traces into their only valid trace where deterministic.
    fn resolve_deterministic_traces(&mut self) {
        // find damaged cells that can be determined, then apply for next iteration
        loop {
            let determined: Vec<(Point2<i32>, Trace)> = self
                .cells
                .iter()
                .filter_map(|(point, cell)| match cell {
                    Cell::Damaged => {
                        // need to determine exactly one trace candidate
                        let candidates: Vec<Trace> = self.candidate_traces(*point).collect();
                        (candidates.len() == 1).then(|| (*point, candidates[0]))
                    }
                    _ => None,
                })
                .collect();

            if determined.is_empty() {
                break;
            }

            for (point, trace) in determined {
                self.cells.insert(point, trace.into());
            }
        }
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
        let mut clone = input.clone();
        clone.resolve_deterministic_traces();
        // NB solution exceeded u32::MAX, needing larger return type
        Ok(clone.trace_print_cost())
    }
}

/*
 * In part 2, all the damaged traces need to resolve to a single connected circuit. Calculate the
 * print cost of that circuit.
 */

// a friend explained
// - branching with guesses of long sequences of traces to connect component ends will be very
//   unperformant
// - do something like the part 1 deterministic resolution, specifically with one extra constraint
//   to filter candidates: as the candidate connects to neighboring components, make sure that the
//   components are not the same between the neighbors, as that would loop the component and could
//   prematurely cycle; such a component involves a chain of connecting traces, but also the
//   damaged cells that stitch together and terminate points of the chain because those damaged
//   cells are primed to require a connection to the chain for validity.
//   This can resolve up to some remaining damaged cells having no candidates because it would
//   close the ultimate single circuit; falling back to the part 1 candidate logic will close the
//   loop for the final circuit.
//   - will need to handle extending, merging, and creating components as final trace candiates
//     are applied

// some Gemini & Google AI search help to design collection for performant point lookup
#[derive(Debug, Default)]
struct ComponentCollection {
    /// The collection of components, using indexes as identifiers.
    sets: Vec<HashSet<Point2<i32>>>,
    /// A reverse mapping for fast lookup of point to containing component ID.
    reverse_map: HashMap<Point2<i32>, usize>,
}

impl ComponentCollection {
    fn new() -> Self {
        Self::default()
    }

    /// Get an identifier of a component that contains the given point. This identifier can change
    /// as the collection is mutated.
    fn get_component_id(&self, point: Point2<i32>) -> Option<usize> {
        self.reverse_map.get(&point).copied()
    }

    /// Add points as a new component.
    fn add_component<I>(&mut self, points: I)
    where
        I: IntoIterator<Item = Point2<i32>>,
    {
        let mut new_set = HashSet::new();
        let new_id = self.sets.len();

        for p in points {
            if let Some(old_id) = self.reverse_map.insert(p, new_id)
                && old_id != new_id
            {
                self.sets[old_id].remove(&p);
            }
            new_set.insert(p);
        }

        self.sets.push(new_set);
    }

    /// Extend a component by identifier with the given points.
    fn extend_component<I>(&mut self, id: usize, points: I)
    where
        I: IntoIterator<Item = Point2<i32>>,
    {
        for p in points {
            if let Some(old_id) = self.reverse_map.insert(p, id)
                && old_id != id
            {
                self.sets[old_id].remove(&p);
            }
            self.sets[id].insert(p);
        }
    }

    /// Merge two components by identifier into one. This will affect component identifiers after
    /// merging: any identifiers tracked before execution should be discarded.
    fn merge_components(&mut self, into_id: usize, from_id: usize) {
        if into_id == from_id {
            return;
        }

        // O(1) removal via swap
        let moved_set = self.sets.swap_remove(from_id);
        let last_idx = self.sets.len();

        // fix reverse mapping if a set was moved by removal
        if from_id != last_idx {
            for &p in &self.sets[from_id] {
                self.reverse_map.insert(p, from_id);
            }
        }

        // handle 'into' being moved
        let target_id = if into_id == last_idx {
            from_id
        } else {
            into_id
        };

        self.sets[target_id].reserve(moved_set.len());
        for p in moved_set {
            self.reverse_map.insert(p, target_id);
            self.sets[target_id].insert(p);
        }
    }
}

impl TraceGrid {
    fn get_trace(&self, point: Point2<i32>) -> Option<&Trace> {
        self.cells.get(&point).and_then(|cell| match cell {
            Cell::Trace(trace) => Some(trace),
            _ => None,
        })
    }

    /// Collect the connected components in the grid. This involves chains of connected traces and
    /// the [`Damaged`][Cell::Damaged] cells connecting to those chains.
    fn component_collection(&self) -> ComponentCollection {
        let mut components = ComponentCollection::new();

        let mut visited = HashSet::new();
        for point in self.cells.iter().filter_map(|(point, cell)| match cell {
            Cell::Trace(_) => Some(*point),
            _ => None,
        }) {
            if visited.insert(point) {
                let mut set = HashSet::from([point]);

                let mut queue = VecDeque::from([point]);
                while let Some(current_point) = queue.pop_front() {
                    let current_trace = self
                        .get_trace(current_point)
                        .expect("queue should search through trace cells");
                    for dir in current_trace.openings() {
                        let next_point = current_point + dir.into_offset();

                        if let Some(next_trace) = self.get_trace(next_point)
                            && next_trace.accepts_connection_from(dir.opposite())
                            && visited.insert(next_point)
                        {
                            queue.push_back(next_point);
                            set.insert(next_point);
                        } else if self
                            .cells
                            .get(&next_point)
                            .is_some_and(|cell| matches!(cell, Cell::Damaged))
                        {
                            set.insert(next_point);
                        }
                    }
                }

                components.add_component(set);
            }
        }

        components
    }

    fn is_single_connected_circuit(&self) -> bool {
        if self
            .cells
            .values()
            .any(|cell| matches!(cell, Cell::Damaged))
        {
            return false;
        }

        let expected_trace_count = self
            .cells
            .values()
            .filter(|cell| matches!(cell, Cell::Trace(_)))
            .count();
        if expected_trace_count == 0 {
            return false;
        }

        let (start_point, start_trace) = self
            .cells
            .iter()
            .find_map(|(point, cell)| match cell {
                Cell::Trace(trace) => Some((*point, *trace)),
                _ => None,
            })
            .expect("cells should contain at least one trace");
        // pick opening to start traversal & expected end of traversal
        let [start_direction, end_direction] = start_trace.openings();

        let mut visited = HashSet::from([start_point]);
        let mut current_point = start_point + start_direction.into_offset();
        let mut side_entered = start_direction.opposite();
        while current_point != start_point {
            visited.insert(current_point);

            match self.get_trace(current_point) {
                Some(current_trace) => {
                    let next_direction = match current_trace.openings() {
                        [a, b] if a == side_entered => b,
                        [a, b] if b == side_entered => a,
                        _ => return false,
                    };
                    current_point += next_direction.into_offset();
                    side_entered = next_direction.opposite();
                }
                _ => return false,
            }
        }

        if side_entered != end_direction {
            return false;
        }
        if visited.len() != expected_trace_count {
            return false;
        }

        true
    }

    /// Resolve to a circuit where all damaged cells are assigned traces, and the traces form a
    /// single connected circuit (aka one cyclical connected component).
    fn resolve_to_single_connected_circuit(&mut self) {
        let mut components = self.component_collection();

        loop {
            let damaged_points: Vec<Point2<i32>> = self
                .cells
                .iter()
                .filter_map(|(point, cell)| matches!(cell, Cell::Damaged).then_some(*point))
                .collect();
            let mut changed_grid = false;

            for point in damaged_points {
                let mut candidates: Vec<Trace> = self.candidate_traces(point).collect();
                // further filter candidates only if there is more than one
                if candidates.len() > 1 {
                    candidates.retain(|trace| {
                        match trace
                            .openings()
                            .map(|dir| components.get_component_id(point + dir.into_offset()))
                        {
                            // both connections unrelated to components
                            [None, None] => true,
                            // both connections must not connect to same component
                            [a_id, b_id] => a_id != b_id,
                        }
                    });
                }

                if candidates.len() == 1 {
                    let trace = candidates[0];
                    self.cells.insert(point, trace.into());
                    changed_grid = true;

                    // update components from the trace placed
                    match trace.openings().map(|dir| {
                        let neighbor = point + dir.into_offset();
                        (neighbor, components.get_component_id(neighbor))
                    }) {
                        [(_, Some(a_id)), (_, Some(b_id))] => {
                            components.extend_component(a_id, [point]);
                            components.merge_components(a_id, b_id);
                        }
                        [(_, Some(id)), (neighbor, None)] | [(neighbor, None), (_, Some(id))] => {
                            components.extend_component(id, [point, neighbor]);
                        }
                        [(neighbor_a, None), (neighbor_b, None)] => {
                            components.add_component([point, neighbor_a, neighbor_b]);
                        }
                    }
                }
            }

            if !changed_grid {
                break;
            }
        }

        assert!(
            self.is_single_connected_circuit(),
            "failed to resolve to single connected circuit"
        );
    }
}

struct Day09Part2;

impl Solution<PartTwo> for Day09Part2 {
    type Input = TraceGrid;
    type Output = u64;
    type Error = <TraceGrid as InputParser>::Error;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let mut clone = input.clone();
        clone.resolve_to_single_connected_circuit();
        Ok(clone.trace_print_cost())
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
    fn single_circuit_grid_is_single_connected_circuit()
    -> Result<(), <TraceGrid as InputParser>::Error> {
        let grid = TraceGrid::parse(
            r"F--7
|F7|
||||
LJLJ
",
        )?;
        assert!(grid.is_single_connected_circuit());
        Ok(())
    }

    #[test]
    fn open_circuit_grid_is_not_single_connected_circuit()
    -> Result<(), <TraceGrid as InputParser>::Error> {
        let grid = TraceGrid::parse(
            r"F--7
|F7|
||||
LJ-J
",
        )?;
        assert!(!grid.is_single_connected_circuit());
        Ok(())
    }

    #[test]
    fn disjoint_loops_grid_is_not_single_connected_circuit()
    -> Result<(), <TraceGrid as InputParser>::Error> {
        let grid = TraceGrid::parse(
            r"F7F7
||||
||||
LJLJ
",
        )?;
        assert!(!grid.is_single_connected_circuit());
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
