use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use aoc_framework::parsing::{InputScanner, InvalidLine, ParseCharGridError};
use aoc_framework::runner::solution_runner;
use aoc_framework::{InputParser, PartOne, PartTwo, Solution};
use nalgebra::{Point2, Vector2};

#[solution_runner(
    name = "Day 10: Icy Expanse",
    parser = InputGrids, part_one = Day10Part1, part_two = Day10Part2
)]
impl super::AdventOfCode2026<10> {}

/*
 * Input contains multiple character grids seperated by empty lines.
 *
 * Each grid involves paths '.', crystals '#', robot starting positions '@', and shelters 'S'.
 * Robots start on paths. Expect a shelter per robot.
 */

// collection of grids also done for 2023/13

#[derive(Debug)]
struct Grid {
    /// Traversable paths in the grid.
    paths: HashSet<Point2<i32>>,
    /// Robot starting locations. Each robot has a counterpart shelter.
    robot_starts: HashSet<Point2<i32>>,
    /// Shelters for robots. Each shelter has a counterpart robot.
    shelters: HashSet<Point2<i32>>,
}

struct InputGrids(Vec<Grid>);

impl InputParser for InputGrids {
    type Error = InvalidLine;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        let mut scanner = InputScanner::new(input);

        let mut grids = Vec::new();

        while scanner.skip_empty().is_some() {
            // process sequence as next grid
            let mut paths = HashSet::new();
            let mut robot_starts = HashSet::new();
            let mut shelters = HashSet::new();

            let mut expected_width_opt = None;
            scanner.collect_sequence(|line_index, line| {
                let y = i32::try_from(line_index).map_err(ParseCharGridError::LineIndexOverflow)?;

                let line_len = line.chars().count();
                if let Some(expected_width) = expected_width_opt {
                    if line_len != expected_width {
                        return Err(ParseCharGridError::GridWidthMismatch {
                            expected: expected_width,
                            found: line_len,
                        });
                    }
                } else {
                    expected_width_opt = Some(line_len);
                }

                for (ch_index, ch) in line.char_indices() {
                    let x =
                        i32::try_from(ch_index).map_err(ParseCharGridError::CharIndexOverflow)?;

                    match ch {
                        '#' => { /* do nothing */ }
                        '.' => {
                            paths.insert(Point2::new(x, y));
                        }
                        '@' => {
                            robot_starts.insert(Point2::new(x, y));
                        }
                        'S' => {
                            shelters.insert(Point2::new(x, y));
                        }
                        _ => return Err(ParseCharGridError::InvalidChar(ch)),
                    }
                }

                Ok(())
            })?;

            // TODO error for robots/shelters size mismatch? empty?

            grids.push(Grid {
                paths,
                robot_starts,
                shelters,
            });
        }

        Ok(Self(grids))
    }
}

/*
 * In part 1, instructions can be sent to individual robots to move one step in grid. Determine
 * the lowest instruction count to move robots into shelters in each grid --- crystals as
 * obstacles, sum per robot, robots can't simultaneously occupy same path or shelter --- then
 * return the product of those lowest counts.
 */

// examples construct isolated pathways with columns of '#' so robots can't reach each other, real
// input appears to do the same; assume no need to treat robots as obstacles or check if shelters
// are already filled

const CARDINALS: [Vector2<i32>; 4] = [
    Vector2::new(1, 0),
    Vector2::new(0, 1),
    Vector2::new(-1, 0),
    Vector2::new(0, -1),
];

fn neighbors(point: Point2<i32>) -> impl Iterator<Item = Point2<i32>> {
    CARDINALS.into_iter().map(move |dir| point + dir)
}

fn is_neighbor(a: Point2<i32>, b: Point2<i32>) -> bool {
    (a - b).abs().sum() == 1
}

/// Finds if there is a shortest path length from `start` to any point in `goals` by traversing
/// paths in `pathway`, with `start`/`goals` as neighbors to `pathway`.
fn bfs_boundary_to_boundary(
    pathway: &HashSet<Point2<i32>>,
    start: Point2<i32>,
    goals: &HashSet<Point2<i32>>,
) -> Option<u32> {
    // edge case of start being next to a goal
    if goals.iter().any(|&g| is_neighbor(start, g)) {
        return Some(1);
    }

    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    // init with neighbors around start
    for entry in neighbors(start) {
        if pathway.contains(&entry) && !visited.contains(&entry) {
            visited.insert(entry);
            queue.push_back((entry, 1));
        }
    }

    // traverse pathway
    while let Some((current, len)) = queue.pop_front() {
        // find if a goal is in reach
        if goals.iter().any(|&g| is_neighbor(current, g)) {
            return Some(len + 1);
        }

        for next in neighbors(current) {
            if pathway.contains(&next) && !visited.contains(&next) {
                visited.insert(next);
                queue.push_back((next, len + 1));
            }
        }
    }

    // failed to traverse to a goal
    None
}

impl Grid {
    fn min_separate_instruction_count(&self) -> u32 {
        self.robot_starts
            .iter()
            .map(|&robot| {
                bfs_boundary_to_boundary(&self.paths, robot, &self.shelters)
                    .expect("robots should have pathways to shelters")
            })
            .sum()
    }
}

struct Day10Part1;

impl Solution<PartOne> for Day10Part1 {
    type Input = InputGrids;
    type Output = u64;
    type Error = <InputGrids as InputParser>::Error;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        // NB real input's answer yielded product larger than u32; casting to larger type
        Ok(input
            .0
            .iter()
            .map(|grid| -> u64 { grid.min_separate_instruction_count().into() })
            .product())
    }
}

/*
 * In part 2, instructions are now sent in broadcast mode: all robots move per instruction
 * simultaneously, a robot does nothing if it is obstructed. The lowest instruction count per grid
 * now involves ending robots on shelters simultaneously, as robots can move out of shelters
 * during broadcast.
 */

// gemini pitched BFS over joint states of the robots

// reached performance limit from 12 robots
// - interpret the representation of a robot's personal space/pocket as a lookup table (point, dir)
//   - track "shelter reachability" too
//   - can precompute per robot
// - the longest dfs path among robots sets a lower bound for the broadcast length
//   - shorter robot paths will have slack
// - can precompute dist_to_shelter lookup via part 1, have max() as heuristic
//   - rewrite bfs as I made it assume pathway excludes start/goal
//   - backwards, shelter to points, tracking that point's distance from S
//     - output map of point to its dist
//   - robots.map(dist_map[pos]).max_or(0) for the furthest distance a robot has still
// - BinaryHeap as the (A*) queue
//   - f = g + h; g is cost so far, h is remaining cost
//     - pick smallest f first, other.f.cmp(self.f)
//     - tie breaking for larger g/smaller h pushes deeper on candidates first, self.g.cmp(other.g)
//     - further tie breaking to consider

fn reverse_bfs_distances(
    pathway: &HashSet<Point2<i32>>,
    goals: &HashSet<Point2<i32>>,
) -> HashMap<Point2<i32>, u32> {
    let mut queue = VecDeque::new();
    let mut distances = HashMap::new();

    // init all shelters
    for &point in goals {
        distances.insert(point, 0);
        queue.push_back(point);
    }

    while let Some(current) = queue.pop_front() {
        for next in neighbors(current) {
            if pathway.contains(&next) && !distances.contains_key(&next) {
                distances.insert(next, distances[&current] + 1);
                queue.push_back(next);
            }
        }
    }

    distances
}

/// The joint state for the related joint state BFS.
#[derive(Debug, Clone, PartialEq, Eq)]
struct State {
    points: Vec<Point2<i32>>,
    dist_traveled: u32,
    dist_to_goal: u32, // aka heuristic
}

impl State {
    fn f_score(&self) -> u32 {
        // f = g + h
        self.dist_traveled + self.dist_to_goal
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // smallest f first
        other.f_score().cmp(&self.f_score())
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Generate a step broadcast in a direction across a collection of points representing robots.
///
/// If a robot will step onto the pathway, it moves. Otherwise it stays at its point.
fn broadcast_step(
    state: &[Point2<i32>],
    dir: Vector2<i32>,
    pathway: &HashSet<Point2<i32>>,
) -> Vec<Point2<i32>> {
    state
        .iter()
        .map(|&point| {
            let step = point + dir;
            if pathway.contains(&step) { step } else { point }
        })
        .collect()
}

fn state_neighbors(
    state: &[Point2<i32>],
    pathway: &HashSet<Point2<i32>>,
) -> impl Iterator<Item = Vec<Point2<i32>>> {
    CARDINALS
        .into_iter()
        .map(move |dir| broadcast_step(state, dir, pathway))
}

/// Finds if there is a shortest amount of broadcast steps for the sequence of `starts` to overlap
/// points in `goals` at the same time. Expects points in `starts`/`goals` are also in `pathway`.
fn bfs_joint_state(
    pathway: &HashSet<Point2<i32>>,
    starts: &[Point2<i32>],
    goals: &HashSet<Point2<i32>>,
) -> Option<u32> {
    // TODO use reverse bfs for distances to goals/shelters
    let distances_to_goals = reverse_bfs_distances(pathway, goals);
    // queue is (robots positions, dist from start, heuristic)
    // - heuristic is dist traveled + max dist to goal of a robot
    let mut queue: BinaryHeap<State> = BinaryHeap::new();
    let mut visited: HashSet<Vec<Point2<i32>>> = HashSet::new();

    // init from start
    visited.insert(starts.into());
    queue.push(State {
        points: starts.into(),
        dist_traveled: 0,
        dist_to_goal: starts
            .iter()
            .map(|point| distances_to_goals[point])
            .max()
            .unwrap_or(u32::MAX),
    });

    //let mut count = 0;
    while let Some(State {
        points,
        dist_traveled,
        dist_to_goal: _,
    }) = queue.pop()
    {
        /*count += 1;
        if count > 0 && count % 250_000 == 0 {
            println!("visited size: {}", visited.len());
        }*/

        if points.iter().all(|point| goals.contains(point)) {
            return Some(dist_traveled);
        }

        for next in state_neighbors(&points, pathway) {
            if !visited.contains(&next) {
                visited.insert(next.clone());
                queue.push(State {
                    points: next.clone(),
                    dist_traveled: dist_traveled + 1,
                    dist_to_goal: next
                        .iter()
                        .map(|point| distances_to_goals[point])
                        .max()
                        .unwrap_or(u32::MAX),
                });
            }
        }
    }

    None
}

impl Grid {
    fn min_broadcast_instruction_count(&self) -> u32 {
        // need robots & shelters as part of pathway
        let pathway = self
            .paths
            .iter()
            .chain(self.robot_starts.iter())
            .chain(self.shelters.iter())
            .copied()
            .collect();
        let mut starts: Vec<_> = self.robot_starts.iter().copied().collect();
        // sorting for consistency between runtimes
        starts.sort_by(|a, b| a.x.cmp(&b.x).then(a.y.cmp(&b.y)));
        //println!("starting a grid ({} robots)...", self.robot_starts.len());
        let result = bfs_joint_state(&pathway, &starts, &self.shelters)
            .expect("robots should have pathways to shelters");
        //println!("finished grid calc with {result}");
        result
    }
}

struct Day10Part2;

impl Solution<PartTwo> for Day10Part2 {
    type Input = InputGrids;
    type Output = u64;
    type Error = <InputGrids as InputParser>::Error;

    #[expect(
        unused_variables,
        unreachable_code,
        reason = "todo panic bypassing code to bugfix"
    )]
    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        // WRONG got a number too high
        todo!("getting result too large");
        Ok(input
            .0
            .iter()
            .map(|grid| -> u64 { grid.min_broadcast_instruction_count().into() })
            .product())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn part_one_solves_example() -> Result<(), <InputGrids as InputParser>::Error> {
        let parsed = InputGrids::parse(EXAMPLE_INPUT)?;
        let result = Day10Part1::solve(&parsed)?;
        assert_eq!(result, 48384);
        Ok(())
    }

    #[test]
    fn min_broadcast_counts_for_example() -> Result<(), <InputGrids as InputParser>::Error> {
        let parsed = InputGrids::parse(EXAMPLE_INPUT)?;
        assert_eq!(parsed.0[0].min_broadcast_instruction_count(), 21);
        assert_eq!(parsed.0[1].min_broadcast_instruction_count(), 16);
        assert_eq!(parsed.0[2].min_broadcast_instruction_count(), 34);
        Ok(())
    }

    #[test]
    fn part_two_solves_example() -> Result<(), <InputGrids as InputParser>::Error> {
        let parsed = InputGrids::parse(EXAMPLE_INPUT)?;
        let result = Day10Part2::solve(&parsed)?;
        assert_eq!(result, 21 * 16 * 34);
        Ok(())
    }
}
