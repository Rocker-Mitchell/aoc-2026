use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use aoc_framework::parsing::{InputScanner, InvalidLine, ParseCharGridError};
use aoc_framework::runner::solution_runner;
use aoc_framework::{InputParser, PartOne, Solution};
use nalgebra::{DMatrix, Point2, Vector2};

#[solution_runner(name = "Day 12: Unfathomable Workshop", part_one = Day12)]
impl super::AdventOfCode2026<12> {}

/*
 * Input is a schematic describing rooms. Each room is described in three sections empty-line
 * separated, with rooms separated with empty lines:
 * 1. `Room "T":` for the room's single character name, case sensitive
 * 2. A square character grid of room names for the room's 'recursive mode' arrangement
 * 3. A square character grid of walls ('#') and empty space ('.') for the room's 'mundane mode'
 *    arrangement
 *
 * Mundane mode has a single opening in the middle of each edge.
 * Character grid dimensions are the same across the schematic, which will be odd-numbered due to
 * the trait of openings in the middle of edges.
 */

/// A room's name.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct RoomName(char);

impl From<char> for RoomName {
    fn from(value: char) -> Self {
        Self(value)
    }
}

/// A room's recursive mode grid.
#[derive(Debug)]
struct RecursiveMode(DMatrix<RoomName>);

impl RecursiveMode {
    /// Construct from a 2D [`Vec`] of [`RoomName`] arranged by rows, with each row expected to be
    /// the same length.
    fn from_rows(rows: Vec<Vec<RoomName>>) -> Self {
        let height = rows.len();
        let width = rows.first().map_or(0, Vec::len);
        Self(DMatrix::from_row_iterator(
            height,
            width,
            rows.into_iter().flatten(),
        ))
    }
}

/// A room's mundane mode grid.
#[derive(Debug)]
struct MundaneMode {
    width: i32,
    height: i32,
    /// The open cells of the mundane grid, indexed with origin in top-right.
    paths: HashSet<Point2<i32>>,
}

impl MundaneMode {
    /// Construct from a 2D [`Vec`] of flags for open space arranged by rows.
    /// It is expected that for the first and last rows and columns: only one open space exists
    /// at the midpoint.
    fn try_from_rows(rows: Vec<Vec<bool>>) -> Result<Self, ParseCharGridError> {
        let width = i32::try_from(rows.iter().map(Vec::len).max().unwrap_or(0))
            .map_err(ParseCharGridError::CharIndexOverflow)?;
        let height = i32::try_from(rows.len()).map_err(ParseCharGridError::LineIndexOverflow)?;

        let mut paths = HashSet::new();
        for (y, row) in rows.into_iter().enumerate() {
            for (x, is_open) in row.into_iter().enumerate() {
                if is_open {
                    let x = i32::try_from(x).map_err(ParseCharGridError::CharIndexOverflow)?;
                    let y = i32::try_from(y).map_err(ParseCharGridError::LineIndexOverflow)?;
                    paths.insert(Point2::new(x, y));
                }
            }
        }
        Ok(Self {
            width,
            height,
            paths,
        })
    }
}

#[derive(Debug)]
struct Schematic(HashMap<RoomName, (RecursiveMode, MundaneMode)>);

#[derive(thiserror::Error, Debug)]
enum ParseSchematicError {
    #[error("expected empty line to separate next section of schematic")]
    ExpectedEmptyLine,

    #[error("expected room name line")]
    ExpectedRoomNameLine,

    #[error("expected room name format")]
    UnexpectedRoomNameFormat,

    #[error("expected room name to be single character: \"{0}\"")]
    RoomNameNotSingleChar(String),

    #[error("duplicate room name already defined: \"{}\"", 0.0)]
    RoomNameDuplicate(RoomName),

    #[error("expected recursive mode char grid after room name")]
    ExpectedRecursiveModeCharGrid,

    #[error("expected mundane mode char grid after recursive mode")]
    ExpectedMundaneModeCharGrid,

    #[error("expected character grid to have odd-numbered width, found {0}")]
    CharGridWidthNotOdd(usize),
}

impl Schematic {
    /// Iterate scanner to attempt to consume next in sequence & parse line into a [`RoomName`].
    fn consume_room_name(scanner: &mut InputScanner) -> Result<RoomName, InvalidLine> {
        scanner
            .next_in_sequence(|_, line| {
                line.strip_prefix("Room \"")
                    .and_then(|rest| rest.strip_suffix("\":"))
                    .map_or(
                        Err(ParseSchematicError::UnexpectedRoomNameFormat),
                        |name_str| {
                            if name_str.is_empty() {
                                Err(ParseSchematicError::RoomNameNotSingleChar(name_str.into()))
                            } else {
                                let mut name_iter = name_str.chars();
                                let name_char = name_iter.next().expect("name should be non-empty");
                                if name_iter.count() > 0 {
                                    Err(ParseSchematicError::RoomNameNotSingleChar(name_str.into()))
                                } else {
                                    Ok(name_char.into())
                                }
                            }
                        },
                    )
            })
            .and_then(|opt| {
                opt.map_or_else(
                    || {
                        let line_idx = scanner.last_line_index_consumed().unwrap_or(0);
                        Err(InvalidLine::new(
                            ParseSchematicError::ExpectedRoomNameLine,
                            line_idx,
                        ))
                    },
                    Ok,
                )
            })
    }

    /// Iterate scanner to consume & parse non-empty lines into a [`RecursiveMode`].
    fn collect_recursive_grid(
        scanner: &mut InputScanner,
        expected_width: usize,
    ) -> Result<RecursiveMode, InvalidLine> {
        let rows = scanner.collect_sequence(|_, line| {
            let row: Vec<_> = line.chars().map(RoomName::from).collect();

            let row_len = row.len();
            if row_len != expected_width {
                return Err(ParseCharGridError::GridWidthMismatch {
                    expected: expected_width,
                    found: row_len,
                });
            }

            Ok(row)
        })?;

        // require square dimensions
        let height = rows.len();
        if height != expected_width {
            let end_line_idx = scanner.last_line_index_consumed().unwrap_or(0);
            return Err(InvalidLine::new(
                ParseCharGridError::GridHeightMismatch {
                    expected: expected_width,
                    found: height,
                },
                end_line_idx,
            ));
        }

        Ok(RecursiveMode::from_rows(rows))
    }

    /// Iterate scanner to consume & parse non-empty lines into a [`MundaneMode`].
    fn collect_mundane_grid(
        scanner: &mut InputScanner,
        expected_width: usize,
    ) -> Result<MundaneMode, InvalidLine> {
        let rows = scanner.collect_sequence(|_, line| {
            let row: Vec<_> = line
                .chars()
                .map(|ch| match ch {
                    '#' => Ok(false),
                    '.' => Ok(true),
                    _ => Err(ParseCharGridError::InvalidChar(ch)),
                })
                .collect::<Result<_, _>>()?;

            let row_len = row.len();
            if row_len != expected_width {
                return Err(ParseCharGridError::GridWidthMismatch {
                    expected: expected_width,
                    found: row_len,
                });
            }

            Ok(row)
        })?;

        // require square dimensions
        let height = rows.len();
        if height != expected_width {
            let end_line_idx = scanner.last_line_index_consumed().unwrap_or(0);
            return Err(InvalidLine::new(
                ParseCharGridError::GridHeightMismatch {
                    expected: expected_width,
                    found: height,
                },
                end_line_idx,
            ));
        }

        MundaneMode::try_from_rows(rows).map_err(|e| {
            let end_line_idx = scanner.last_line_index_consumed().unwrap_or(0);
            InvalidLine::new(e, end_line_idx)
        })
    }
}

impl InputParser for Schematic {
    type Error = InvalidLine;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        let mut scanner = InputScanner::new(input);

        let mut schematic = HashMap::new();

        // track width expected of all char grids
        let mut expected_width_opt = None;

        while scanner.skip_empty().is_some() {
            let name = Self::consume_room_name(&mut scanner)?;
            if schematic.contains_key(&name) {
                return Err(InvalidLine::new(
                    ParseSchematicError::RoomNameDuplicate(name),
                    scanner
                        .last_line_index_consumed()
                        .expect("last index should exist after parsing name"),
                ));
            }

            // require next line is empty
            if let Some(line_idx) = scanner
                .next_in_sequence(|line_idx, _| Ok::<usize, ParseSchematicError>(line_idx))?
            {
                return Err(InvalidLine::new(
                    ParseSchematicError::ExpectedEmptyLine,
                    line_idx,
                ));
            }

            // skip to start of recursive grid; also determine expected width of grids
            let expected_width = scanner.skip_empty().map_or_else(
                || {
                    Err(InvalidLine::new(
                        ParseSchematicError::ExpectedRecursiveModeCharGrid,
                        scanner
                            .last_line_index_consumed()
                            .expect("last index should exist after earlier section parsing"),
                    ))
                },
                |(line_idx, line)| {
                    if let Some(width) = expected_width_opt {
                        Ok(width)
                    } else {
                        // treat first line of first grid encountered as defining expected width
                        let line_len = line.len();
                        if line_len % 2 == 0 {
                            return Err(InvalidLine::new(
                                ParseSchematicError::CharGridWidthNotOdd(line_len),
                                line_idx,
                            ));
                        }
                        Ok(*expected_width_opt.insert(line_len))
                    }
                },
            )?;

            let recursive_mode = Self::collect_recursive_grid(&mut scanner, expected_width)?;

            // skip to start of mundane grid
            if scanner.skip_empty().is_none() {
                return Err(InvalidLine::new(
                    ParseSchematicError::ExpectedMundaneModeCharGrid,
                    scanner
                        .last_line_index_consumed()
                        .expect("last index should exist after earlier section parsing"),
                ));
            }

            let mundane_mode = Self::collect_mundane_grid(&mut scanner, expected_width)?;

            // collect as room
            schematic.insert(name, (recursive_mode, mundane_mode));
        }

        Ok(Self(schematic))
    }
}

/*
 * In part 1, the full map involves expanding recursive rooms from mundane rooms, then recursively
 * expanding those rooms eight times from their prior expansions.
 *
 * Find the minimum steps (orthagonally) required to travel room 'T' after the expansions, from an
 * empty space along the left edge to one on the right.
 */

// friend tipped about observation from example: the expansion of recursive from mundane has the
// shortest path's entry only go from middle of left edge to middle of right, despite many entries
// available; was valid to assume with recursive expansions & real input

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
enum Edge {
    Top,
    Right,
    Bottom,
    Left,
}

impl Edge {
    const ALL: [Self; 4] = [Self::Top, Self::Right, Self::Bottom, Self::Left];

    fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Right => Self::Left,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
        }
    }
}

#[derive(Debug)]
struct RoomEdgeDistances {
    /// Mapping ordered pair of edges to the distance between.
    distances: HashMap<[Edge; 2], usize>,
}

impl RoomEdgeDistances {
    /// Construct an ordered pair of edges as a key.
    fn edges_key(a: Edge, b: Edge) -> [Edge; 2] {
        let mut key = [a, b];
        key.sort_unstable();
        key
    }

    /// Get the distance between edges, or `None` if there is no connecting path.
    fn get_distance(&self, a: Edge, b: Edge) -> Option<usize> {
        if a == b {
            return Some(0);
        }
        let key = Self::edges_key(a, b);
        self.distances.get(&key).copied()
    }
}

fn neighbors(point: Point2<i32>) -> impl Iterator<Item = Point2<i32>> {
    const CARDINALS: [Vector2<i32>; 4] = [
        Vector2::new(1, 0),
        Vector2::new(0, 1),
        Vector2::new(-1, 0),
        Vector2::new(0, -1),
    ];
    CARDINALS.into_iter().map(move |dir| point + dir)
}

impl MundaneMode {
    /// Get the point in the paths that an edge enters.
    fn edge_point(&self, edge: Edge) -> Point2<i32> {
        match edge {
            Edge::Top => Point2::new(self.width / 2, 0),
            Edge::Right => Point2::new(self.width - 1, self.height / 2),
            Edge::Bottom => Point2::new(self.width / 2, self.height - 1),
            Edge::Left => Point2::new(0, self.height / 2),
        }
    }

    fn edge_distances(&self, from: Edge) -> HashMap<Edge, usize> {
        let start = self.edge_point(from);
        let end_points: HashMap<_, _> = Edge::ALL
            .into_iter()
            .filter(|&e| e != from)
            .map(|e| (self.edge_point(e), e))
            .collect();

        let mut found_edges = HashMap::new();

        // BFS
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        visited.insert(start);
        queue.push_back((start, 0));

        while let Some((current, dist)) = queue.pop_front() {
            // track distance to found ends
            if let Some(&edge) = end_points.get(&current) {
                found_edges.insert(edge, dist);
            }

            for next in neighbors(current) {
                if self.paths.contains(&next) && !visited.contains(&next) {
                    visited.insert(next);
                    queue.push_back((next, dist + 1));
                }
            }
        }

        found_edges
    }
}

impl RoomEdgeDistances {
    fn from_mundane(mundane_mode: &MundaneMode) -> Self {
        let mut distances = HashMap::new();

        // collects 3 pairs
        let from_top = mundane_mode.edge_distances(Edge::Top);
        distances.extend(
            from_top
                .into_iter()
                .map(|(to, dist)| (Self::edges_key(Edge::Top, to), dist)),
        );

        // collects 2 new pairs, redundant top-right
        let from_right = mundane_mode.edge_distances(Edge::Right);
        distances.extend(
            from_right
                .into_iter()
                .filter(|&(to, _)| to != Edge::Top)
                .map(|(to, dist)| (Self::edges_key(Edge::Right, to), dist)),
        );

        // collects 1 new pair, bottom-left
        let from_bottom = mundane_mode.edge_distances(Edge::Bottom);
        distances.extend(
            from_bottom
                .into_iter()
                .filter(|&(to, _)| to != Edge::Top && to != Edge::Right)
                .map(|(to, dist)| (Self::edges_key(Edge::Bottom, to), dist)),
        );

        Self { distances }
    }
}

impl RecursiveMode {
    /// Get the matrix index that an edge enters.
    fn edge_index(&self, edge: Edge) -> (usize, usize) {
        match edge {
            Edge::Top => (0, self.0.ncols() / 2),
            Edge::Right => (self.0.nrows() / 2, self.0.ncols() - 1),
            Edge::Bottom => (self.0.nrows() - 1, self.0.ncols() / 2),
            Edge::Left => (self.0.nrows() / 2, 0),
        }
    }

    fn edge_distances(
        &self,
        from: Edge,
        rooms_edge_distances: &HashMap<RoomName, RoomEdgeDistances>,
    ) -> HashMap<Edge, usize> {
        let start = self.edge_index(from);
        let end_indexes: HashMap<_, _> = Edge::ALL
            .into_iter()
            .filter(|&e| e != from)
            .map(|e| (self.edge_index(e), e))
            .collect();

        let mut found_edges = HashMap::new();

        // Dijkstra's, as guided by gemini
        let mut best = HashMap::new();
        let mut queue = BinaryHeap::new();
        queue.push((Reverse(0), start, from));

        while let Some((cost, current, entry_edge)) = queue.pop() {
            // NB eager insertion in best needs equal costs calculated; only skip larger costs
            if best
                .get(&(current, entry_edge))
                .is_some_and(|&best_cost| best_cost < cost.0)
            {
                continue;
            }

            // track distance to found ends
            if let Some(&exit_edge) = end_indexes.get(&current)
                && let Some(exit_dist) =
                    rooms_edge_distances[&self.0[current]].get_distance(entry_edge, exit_edge)
            {
                // we can enter this cell from 3 edges; track best cost + dist to exit edge
                let final_dist = cost.0 + exit_dist;
                found_edges
                    .entry(exit_edge)
                    .and_modify(|d| {
                        if final_dist < *d {
                            *d = final_dist;
                        }
                    })
                    .or_insert(final_dist);
            }

            let neighbors = [
                current
                    .0
                    .checked_sub(1)
                    .map(|r| (Edge::Top, (r, current.1))),
                (current.1 < self.0.ncols() - 1).then(|| (Edge::Right, (current.0, current.1 + 1))),
                (current.0 < self.0.nrows() - 1)
                    .then(|| (Edge::Bottom, (current.0 + 1, current.1))),
                current
                    .1
                    .checked_sub(1)
                    .map(|c| (Edge::Left, (current.0, c))),
            ];

            // cost formula adds distance to get through room + 1 step into next room
            for (next_cost, next, next_entry_edge) in
                neighbors
                    .into_iter()
                    .flatten()
                    .filter_map(|(exit_edge, next)| {
                        rooms_edge_distances[&self.0[current]]
                            .get_distance(entry_edge, exit_edge)
                            .map(|dist| (cost.0 + dist + 1, next, exit_edge.opposite()))
                    })
            {
                if best
                    .get(&(next, next_entry_edge))
                    .is_none_or(|&best_cost| best_cost > next_cost)
                {
                    best.insert((next, next_entry_edge), next_cost);
                    queue.push((Reverse(next_cost), next, next_entry_edge));
                }
            }
        }

        found_edges
    }
}

impl RoomEdgeDistances {
    /// Expand a recursive mode with a map of rooms to their edge distances.
    fn from_recursive_expansion(
        recursive_mode: &RecursiveMode,
        rooms_edge_distances: &HashMap<RoomName, Self>,
    ) -> Self {
        let mut distances = HashMap::new();

        // collects 3 pairs
        let from_top = recursive_mode.edge_distances(Edge::Top, rooms_edge_distances);
        distances.extend(
            from_top
                .into_iter()
                .map(|(to, dist)| (Self::edges_key(Edge::Top, to), dist)),
        );

        // collects 2 new pairs, redundant top-right
        let from_right = recursive_mode.edge_distances(Edge::Right, rooms_edge_distances);
        distances.extend(
            from_right
                .into_iter()
                .filter(|&(to, _)| to != Edge::Top)
                .map(|(to, dist)| (Self::edges_key(Edge::Right, to), dist)),
        );

        // collects 1 new pair, bottom-left
        let from_bottom = recursive_mode.edge_distances(Edge::Bottom, rooms_edge_distances);
        distances.extend(
            from_bottom
                .into_iter()
                .filter(|&(to, _)| to != Edge::Top && to != Edge::Right)
                .map(|(to, dist)| (Self::edges_key(Edge::Bottom, to), dist)),
        );

        Self { distances }
    }
}

impl Schematic {
    fn get_mundane_rooms_edge_distances(&self) -> HashMap<RoomName, RoomEdgeDistances> {
        self.0
            .iter()
            .map(|(name, (_, mundane_mode))| (*name, RoomEdgeDistances::from_mundane(mundane_mode)))
            .collect()
    }

    fn get_recursive_expanded_rooms_edge_distances(
        &self,
        rooms_edge_distances: &HashMap<RoomName, RoomEdgeDistances>,
    ) -> HashMap<RoomName, RoomEdgeDistances> {
        self.0
            .iter()
            .map(|(name, (recursive_mode, _))| {
                (
                    *name,
                    RoomEdgeDistances::from_recursive_expansion(
                        recursive_mode,
                        rooms_edge_distances,
                    ),
                )
            })
            .collect()
    }
}

struct Day12;

impl Solution<PartOne> for Day12 {
    type Input = str;
    type Output = usize;
    type Error = <Schematic as InputParser>::Error;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let schematic = Schematic::parse(input)?;

        let mut rooms_edge_distances = schematic.get_mundane_rooms_edge_distances();
        // later expansions build on prior ones iteratively
        // NB the first iteration isn't one of the 'real' recursive expansions as it sources from
        //   mundane form
        for _ in 0..8 {
            rooms_edge_distances =
                schematic.get_recursive_expanded_rooms_edge_distances(&rooms_edge_distances);
        }
        // do final recursive expansion on room 'T' as it's the final room relevant to the solution
        // - only need to evaluate path left to right
        let target_room_from_left = schematic.0[&RoomName('T')]
            .0
            .edge_distances(Edge::Left, &rooms_edge_distances);
        Ok(target_room_from_left
            .get(&Edge::Right)
            .copied()
            .expect("recursive expansions should have valid path"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[test]
    fn room_edge_distances_builds_from_fully_connected_mundane_room_from_example()
    -> Result<(), InvalidLine> {
        let schematic = Schematic::parse(EXAMPLE_INPUT)?;
        let edge_distances = RoomEdgeDistances::from_mundane(&schematic.0[&RoomName('T')].1);
        assert_eq!(
            edge_distances.get_distance(Edge::Left, Edge::Right),
            Some(6),
            "distance between left and right"
        );
        assert_eq!(
            edge_distances.get_distance(Edge::Left, Edge::Bottom),
            Some(4),
            "distance between left and bottom"
        );
        assert_eq!(
            edge_distances.get_distance(Edge::Left, Edge::Top),
            Some(8),
            "distance between left and top"
        );
        assert_eq!(
            edge_distances.get_distance(Edge::Right, Edge::Top),
            Some(4),
            "distance between right and top"
        );
        Ok(())
    }

    #[test]
    fn room_edge_distances_builds_from_separated_mundane_room_from_example()
    -> Result<(), InvalidLine> {
        let schematic = Schematic::parse(EXAMPLE_INPUT)?;
        let edge_distances = RoomEdgeDistances::from_mundane(&schematic.0[&RoomName('t')].1);
        assert_eq!(
            edge_distances.get_distance(Edge::Left, Edge::Right),
            None,
            "distance between left and right"
        );
        assert_eq!(
            edge_distances.get_distance(Edge::Left, Edge::Bottom),
            Some(4),
            "distance between left and bottom"
        );
        assert_eq!(
            edge_distances.get_distance(Edge::Left, Edge::Top),
            None,
            "distance between left and top"
        );
        Ok(())
    }

    #[test]
    fn room_edge_distances_has_shortest_distance_of_single_recursive_expansion_from_example()
    -> Result<(), InvalidLine> {
        let schematic = Schematic::parse(EXAMPLE_INPUT)?;
        let mundane_rooms = schematic.get_mundane_rooms_edge_distances();
        let edge_distances = RoomEdgeDistances::from_recursive_expansion(
            &schematic.0[&RoomName('T')].0,
            &mundane_rooms,
        );
        assert_eq!(
            edge_distances.get_distance(Edge::Left, Edge::Right),
            Some(40)
        );
        Ok(())
    }

    #[test]
    fn part_one_solves_example() -> Result<(), InvalidLine> {
        let result = Day12::solve(EXAMPLE_INPUT)?;
        assert_eq!(result, 19_472_200);
        Ok(())
    }
}
