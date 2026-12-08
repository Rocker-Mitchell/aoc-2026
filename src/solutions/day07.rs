use std::collections::{HashMap, HashSet};

use aoc_framework::parsing::{InvalidLine, StrParseContextExt, parse_input_lines};
use aoc_framework::runner::solution_runner;
use aoc_framework::{DynamicResult, InputParser, PartOne, PartTwo, Solution};
use float_eq::float_eq;
use nalgebra::{DMatrix, DVector, Point2, Vector2};

#[solution_runner(
    name = "Day 7: Lava Flows",
    parser = LocationInstructions, part_one = Day07Part1, part_two = Day07Part2
)]
impl super::AdventOfCode2026<7> {}

/*
 * Input is a list of location instructions in formats:
 *
 * - "X is at 123,456" for exact coordinates
 * - "Y is -2,+8 from X" for relative coordinates
 * - "Z is between X and Y" for placing exactly halfway between other locations
 *
 * Location names are unique and in all caps.
 */

// NB lines are not unique by location; a location can have many instructions bound to it

#[derive(Debug)]
enum Instruction {
    Exact(Point2<i32>),
    Relative { offset: Vector2<i32>, from: String },
    Between(String, String),
}

#[derive(Debug)]
struct LocationInstructions(Vec<(String, Instruction)>);

#[derive(thiserror::Error, Debug)]
enum ParseLocationInstructionsError {
    #[error("expected space after location name")]
    NoSpaceAfterLocationName,

    #[error(
        "unexpected instruction format; expected after location name\
        \" is at n,n\" with \"n\" as unsigned integers,\
        \" is s,s from X\" with \"s\" as signed integers and \"X\" as location,\
        or \" is between X and Y\" with \"X\"/\"Y\" as locations,\
        where locations do not contain spaces"
    )]
    UnexpectedInstructionFormat,
}

impl InputParser for LocationInstructions {
    type Error = InvalidLine;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        parse_input_lines(input, |_, line| -> DynamicResult<_> {
            const SIGN_CHARS: [char; 2] = ['+', '-'];

            let (location, instruction_str) = line
                .trim()
                .split_once(' ')
                .ok_or(ParseLocationInstructionsError::NoSpaceAfterLocationName)?;

            let instruction = match instruction_str {
                exact if let Some(coords) = exact.strip_prefix("is at ") => {
                    let (x_str, y_str) = coords
                        .split_once(',')
                        .ok_or(ParseLocationInstructionsError::UnexpectedInstructionFormat)?;

                    if x_str.starts_with(SIGN_CHARS) {
                        return Err(
                            ParseLocationInstructionsError::UnexpectedInstructionFormat.into()
                        );
                    }
                    let x = x_str.parse_with_context()?;

                    if y_str.starts_with(SIGN_CHARS) {
                        return Err(
                            ParseLocationInstructionsError::UnexpectedInstructionFormat.into()
                        );
                    }
                    let y = y_str.parse_with_context()?;

                    Instruction::Exact(Point2::new(x, y))
                }
                between
                    if let Some(rest) = between.strip_prefix("is between ")
                        && let Some((a, b)) = rest.split_once(" and ") =>
                {
                    if a.contains(' ') || b.contains(' ') {
                        return Err(
                            ParseLocationInstructionsError::UnexpectedInstructionFormat.into()
                        );
                    }

                    Instruction::Between(a.into(), b.into())
                }
                // match "is " after failing more specific "is at " & "is between "
                relative
                    if let Some(rest) = relative.strip_prefix("is ")
                        && let Some((offset, from)) = rest.split_once(" from ") =>
                {
                    let (x_str, y_str) = offset
                        .split_once(',')
                        .ok_or(ParseLocationInstructionsError::UnexpectedInstructionFormat)?;

                    if !x_str.starts_with(SIGN_CHARS) {
                        return Err(
                            ParseLocationInstructionsError::UnexpectedInstructionFormat.into()
                        );
                    }
                    let x = x_str.parse_with_context()?;

                    if !y_str.starts_with(SIGN_CHARS) {
                        return Err(
                            ParseLocationInstructionsError::UnexpectedInstructionFormat.into()
                        );
                    }
                    let y = y_str.parse_with_context()?;

                    if from.contains(' ') {
                        return Err(
                            ParseLocationInstructionsError::UnexpectedInstructionFormat.into()
                        );
                    }

                    Instruction::Relative {
                        offset: Vector2::new(x, y),
                        from: from.into(),
                    }
                }
                _ => return Err(ParseLocationInstructionsError::UnexpectedInstructionFormat.into()),
            };

            Ok((location.into(), instruction))
        })
        .collect::<Result<_, _>>()
        .map(Self)
    }
}

/*
 * In part 1, determine the coordinates of "SHOVEL". Expect many instructions to be irrelevant to
 * the position of "SHOVEL".
 */

// It appears dependencies relevant to shovel didn't have multiple instructions per location; can
// collect to map for instruction lookup

#[derive(thiserror::Error, Debug)]
enum TopoError {
    #[error("cycle detected when visiting {0:?}")]
    CycleDetected(String),

    #[error("location instructions is missing dependency: {0:?}")]
    MissingNode(String),
}

/// Recursively perform depth-first search, calculating a topological sort post-order (aka
/// leaves to root).
fn dfs_post<'a>(
    graph: &'a HashMap<&'a str, &'a Instruction>,
    node: &'a str,
    visiting: &mut HashSet<&'a str>,
    visited: &mut HashSet<&'a str>,
    order: &mut Vec<&'a str>,
) -> Result<(), TopoError> {
    if visited.contains(node) {
        return Ok(());
    }
    if !visiting.insert(node) {
        return Err(TopoError::CycleDetected(node.into()));
    }

    let instruction = graph.get(node).ok_or(TopoError::MissingNode(node.into()))?;

    let deps: &[&str] = match instruction {
        Instruction::Exact(_) => &[],
        Instruction::Relative { offset: _, from } => &[from],
        Instruction::Between(a, b) => &[a, b],
    };
    for &d in deps {
        dfs_post(graph, d, visiting, visited, order)?;
    }

    visiting.remove(node);
    visited.insert(node);
    order.push(node);

    Ok(())
}

/// Get the topological sorted list of dependencies of root in backwards order (root as last).
fn dependency_sort_back<'a>(
    graph: &'a HashMap<&'a str, &'a Instruction>,
    root: &'a str,
) -> Result<Vec<&'a str>, TopoError> {
    let mut order = Vec::new();
    let mut visited = HashSet::new();
    let mut visiting = HashSet::new();

    dfs_post(graph, root, &mut visiting, &mut visited, &mut order)?;
    Ok(order)
}

impl LocationInstructions {
    /// Format the location instructions into a graph of locations that depend on instructions.
    /// Duplicate locations will only have one of their instructions tracked.
    fn graph(&self) -> HashMap<&str, &Instruction> {
        self.0
            .iter()
            .map(|(node, instruction)| (node.as_str(), instruction))
            .collect()
    }

    /// Find the position of a location.
    fn find_position(&self, location: &str) -> Result<Point2<i32>, TopoError> {
        let graph = self.graph();
        let order = dependency_sort_back(&graph, location)?;
        let mut positions = HashMap::new();

        for dep in order {
            let instruction = graph
                .get(dep)
                .expect("order should be subset of all locations");

            let pos = match instruction {
                Instruction::Exact(pos) => *pos,
                Instruction::Relative { offset, from } => {
                    let pos_from = positions
                        .get(from.as_str())
                        .expect("position should already be calculated");
                    pos_from + offset
                }
                Instruction::Between(a, b) => {
                    let pos_a = positions
                        .get(a.as_str())
                        .expect("position should already be calculated");
                    let pos_b = positions
                        .get(b.as_str())
                        .expect("position should already be calculated");
                    pos_a + (pos_b - pos_a) / 2
                }
            };

            if let Some(old) = positions.insert(dep, pos) {
                panic!("tracking position {pos} for location {dep:?} when it already was {old}");
            }
        }

        Ok(positions[location])
    }
}

struct Day07Part1;

impl Solution<PartOne> for Day07Part1 {
    type Input = LocationInstructions;
    type Output = String;
    type Error = TopoError;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        input
            .find_position("SHOVEL")
            .map(|pos| format!("{},{}", pos.x, pos.y))
    }
}

/*
 * In part 2, determine the coordinates of "X".
 */

// there was no line binding an instruction to "X", but it was a dependency for another location
// - that location was bound with two instructions, both were between formats
// - both between instructions share a common dependency that's not "X"
// - satisfying both instructions would mean "X" must match the uncommon dependency
//   - couldn't solve that uncommon dependency with part 1 code
//
// gemini observes instructions can format like equations, and I effectively need to solve
// constraints across equations
// - gemini walked me through implementing gaussian elimination

impl LocationInstructions {
    fn gaussian_elimination_for_x(&self) -> Point2<f64> {
        const EPSILON: f64 = 1e-9;

        let location_idx_map: HashMap<_, _> = self
            .0
            .iter()
            .flat_map(|(location, instruction)| match instruction {
                Instruction::Exact(_) => Vec::from([location.as_str()]),
                Instruction::Relative { offset: _, from } => {
                    Vec::from([location.as_str(), from.as_str()])
                }
                Instruction::Between(a, b) => {
                    Vec::from([location.as_str(), a.as_str(), b.as_str()])
                }
            })
            .collect::<HashSet<_>>()
            .into_iter()
            .enumerate()
            .map(|(idx, location)| (location, idx))
            .collect();

        // setup coefficient matrix & right-hand sides of axes
        let nrows = self.0.len();
        let ncols = location_idx_map.len();
        let mut matrix_a: DMatrix<f64> = DMatrix::from_element(nrows, ncols, 0.0);
        let mut vector_b_x: DVector<f64> = DVector::from_element(nrows, 0.0);
        let mut vector_b_y: DVector<f64> = DVector::from_element(nrows, 0.0);

        for row in 0..nrows {
            let (location, instruction) = &self.0[row];
            let loc_col = location_idx_map[location.as_str()];
            match instruction {
                Instruction::Exact(pos) => {
                    // equation: location = pos
                    matrix_a[(row, loc_col)] = 1.0;
                    vector_b_x[row] = pos.x.into();
                    vector_b_y[row] = pos.y.into();
                }
                Instruction::Relative { offset, from } => {
                    // equation: location - from = offset
                    matrix_a[(row, loc_col)] = 1.0;
                    let from_col = location_idx_map[from.as_str()];
                    matrix_a[(row, from_col)] = -1.0;
                    vector_b_x[row] = offset.x.into();
                    vector_b_y[row] = offset.y.into();
                }
                Instruction::Between(a, b) => {
                    // equation: 2*location - a - b = 0
                    matrix_a[(row, loc_col)] = 2.0;
                    let a_col = location_idx_map[a.as_str()];
                    matrix_a[(row, a_col)] = -1.0;
                    let b_col = location_idx_map[b.as_str()];
                    matrix_a[(row, b_col)] += -1.0; // add in case a == b
                }
            }
        }

        // row reduction
        let mut pivot_row = 0;
        for col in 0..ncols {
            if pivot_row >= nrows {
                break;
            }

            let (best_row, largest) = (pivot_row..nrows)
                .map(|row| (row, matrix_a[(row, col)].abs()))
                .max_by(|(_, a), (_, b)| a.total_cmp(b))
                .expect("range should not be empty");
            if largest < EPSILON {
                continue;
            }
            if best_row != pivot_row {
                matrix_a.swap_rows(pivot_row, best_row);
                vector_b_x.swap_rows(pivot_row, best_row);
                vector_b_y.swap_rows(pivot_row, best_row);
            }

            let scale = 1.0 / matrix_a[(pivot_row, col)];
            matrix_a.row_mut(pivot_row).scale_mut(scale);
            vector_b_x[pivot_row] *= scale;
            vector_b_y[pivot_row] *= scale;

            let pivot_coeff: Vec<_> = matrix_a.row(pivot_row).iter().copied().collect();
            let pivot_rhs_x = vector_b_x[pivot_row];
            let pivot_rhs_y = vector_b_y[pivot_row];

            // reverse row echelon form
            for r in (0..nrows).filter(|&r| r != pivot_row) {
                let factor = matrix_a[(r, col)];
                if factor.abs() < EPSILON {
                    continue;
                }

                for (pivot_col, &pivot_val) in pivot_coeff.iter().enumerate() {
                    matrix_a[(r, pivot_col)] = factor.mul_add(-pivot_val, matrix_a[(r, pivot_col)]);
                }
                vector_b_x[r] = factor.mul_add(-pivot_rhs_x, vector_b_x[r]);
                vector_b_y[r] = factor.mul_add(-pivot_rhs_y, vector_b_y[r]);
            }

            pivot_row += 1;
        }

        // extracting "X"
        let x_col = location_idx_map["X"];
        for row in 0..nrows {
            if float_eq!(matrix_a[(row, x_col)], 1.0, abs <= EPSILON)
                && (0..ncols)
                    .filter(|&col| col != x_col)
                    .all(|col| float_eq!(matrix_a[(row, col)], 0.0, abs <= EPSILON))
            {
                return Point2::new(vector_b_x[row], vector_b_y[row]);
            }
        }

        panic!("\"X\" not determined after gaussian elimination");
    }
}

struct Day07Part2;

impl Solution<PartTwo> for Day07Part2 {
    type Input = LocationInstructions;
    type Output = String;
    type Error = TopoError;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let fp_pos = input.gaussian_elimination_for_x();
        Ok(format!("{},{}", fp_pos.x.round(), fp_pos.y.round()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn part_one_solves_example() -> DynamicResult<()> {
        let parsed = LocationInstructions::parse(EXAMPLE_INPUT)?;
        let result = Day07Part1::solve(&parsed)?;
        assert_eq!(result, "10185,13797");
        Ok(())
    }
}
