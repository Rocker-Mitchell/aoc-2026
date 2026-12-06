use aoc_framework::parsing::{
    InvalidLine, StrParseContextExt, parse_input_lines, parse_string_with_context,
};
use aoc_framework::runner::solution_runner;
use aoc_framework::{DynamicResult, InputParser, PartOne, PartTwo, Solution};
use nalgebra::Point2;
use petgraph::algo::astar;
use petgraph::data::Build;
use petgraph::graphmap::{GraphMap, UnGraphMap};

#[solution_runner(
    name = "Day 6: Obscured Airfield",
    parser = Square, part_one = Day06Part1, part_two = Day06Part2
)]
impl super::AdventOfCode2026<6> {}

/*
 * Input contains lines of an ID number, '-', and a comma separated list of other IDs connecting
 * to the first ID. These connections form a square grid of IDs with orthogonal connections.
 */

#[derive(Debug)]
struct Square(UnGraphMap<u32, ()>);

#[derive(thiserror::Error, Debug)]
enum ParseSquareError {
    #[error("expected a hyphen ('-') to delimit ID from connections")]
    MissingHyphenDelimiter,
}

impl InputParser for Square {
    type Error = InvalidLine;

    fn parse(input: &str) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        let mut graph = GraphMap::new();

        parse_input_lines(input, |_, line| -> DynamicResult<()> {
            let (source_str, connections_list) = line
                .split_once('-')
                .ok_or(ParseSquareError::MissingHyphenDelimiter)?;
            let source = source_str.parse_with_context()?;
            let connections: Vec<_> = connections_list
                .split(',')
                .map(parse_string_with_context)
                .collect::<Result<_, _>>()?;

            for dest in connections {
                graph.update_edge(source, dest, ());
            }

            Ok(())
        })
        .collect::<Result<(), _>>()?;

        Ok(Self(graph))
    }
}

/*
 * In part 1, find and return the ID in the center of the square.
 */

impl Square {
    fn corners(&self) -> [u32; 4] {
        // corners would have only 2 edges, everything else should have 3 or 4
        let candidates: Vec<_> = self
            .0
            .nodes()
            .filter(|&node| self.0.neighbors(node).count() == 2)
            .collect();
        candidates.try_into().unwrap_or_else(|candidates: Vec<_>| {
            panic!(
                "expected 4 corners, got {}: {candidates:?}",
                candidates.len()
            )
        })
    }

    #[inline]
    fn shortest_path(&self, a: u32, b: u32) -> Option<Vec<u32>> {
        astar(&self.0, a, |node| node == b, |_| 1, |_| 0).map(|(_, path)| path)
    }

    fn center(&self) -> u32 {
        let corners = self.corners();

        let corners_path = |a: usize, b: usize| {
            self.shortest_path(corners[a], corners[b])
                .unwrap_or_else(|| {
                    panic!(
                        "no path between corners {a} and {b}: {} -> {}",
                        corners[a], corners[b]
                    )
                })
        };

        // test paths from a common corner
        let test_path_one = corners_path(0, 1);
        let test_path_two = corners_path(0, 2);

        // one path will be a side of the square, and the other is either a perpendicular side
        // or diagonal, the diagonal will be longer than a side;
        // the diagonal corner must pair with the last corner to form a parallel side, otherwise
        // either corner can be paired with the last
        let (path_one, path_two) = if test_path_one.len() > test_path_two.len() {
            (test_path_two, corners_path(1, 3))
        } else {
            (test_path_one, corners_path(2, 3))
        };

        // a path between the centers of the parallel sides will cross the square's center
        let mid_one = path_one[path_one.len() / 2];
        let mid_two = path_two[path_two.len() / 2];

        let mid_path = self.shortest_path(mid_one, mid_two).unwrap_or_else(|| {
            panic!("no path between midpoints of opposite sides: {mid_one} -> {mid_two}")
        });

        mid_path[mid_path.len() / 2]
    }
}

struct Day06Part1;

impl Solution<PartOne> for Day06Part1 {
    type Input = Square;
    type Output = u32;
    type Error = InvalidLine;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(input.center())
    }
}

/*
 * In part 2, three IDs have known (cartesian) coordinates:
 *   1 -> (47,30)
 *   2 -> (29,59)
 *   3 -> (56,35)
 * Orienting the square with this triangulation, find the coordiantes of ID 2026.
 */

// gemini pitches we can make our own coordinate space (u,v) with an origin corner c_0 and
// adjacent corners c_u c_v
// - manhattan distance will match the shortest path length
//   - dist(c_0,x) = u + v
//   - dist(c_u,x) = dist((n-1,0),(u,v)) = |(n-1)-u| + |0-v| = (n-1) - u + v
//   - solve for 2 equations
//     - v = u + d_u - (n-1)
//     - u = d_0 - v = d_0 - u - d_u + (n-1)
//     - u = d_0 - d_u + (n-1) /2
// mapping p (u,v) to q (x,y), affine transformation (similarity transform w/ reflection)
// - q = q1 + (u - u1)e_u + (v - v1)e_v
//   - e_u e_v are step vectors in uv as xy; perpendicular, same length
//   - delta_u12 e_u + delta_v12 e_v = delta_q12
//   - delta_u13 e_u + delta_v13 e_v = delta_q13
//   - solve for 2 equations
//     - e_v = dq12/dv12 - du12/dv12 e_u
//     - e_u = dq13/du13 - dv13/du13 e_v = dq13/du13 - (dv13 * dq12)/(du13 * dv12)
//             + (dv13 * du12)/(du13 * dv12) e_u
//     - e_u = (dq13/du13 - (dv13*dq12)/(du13*dv12)) / (1 - (dv13*du12)/(du13*dv12))
//           = (dq13*dv12 - dv13*dq12) / (du13*dv12 - dv13*du12)

impl Square {
    #[inline]
    fn manhattan_dist(&self, a: u32, b: u32) -> Option<i32> {
        // as an orthogonal grid, the sortest path traces a manhattan distance
        astar(&self.0, a, |node| node == b, |_| 1, |_| 0).map(|(dist, _)| dist)
    }

    /// Determine the xy-coordinates of a target node when given coordinates of the triangulation
    /// nodes 1, 2, and 3.
    ///
    /// # Arguments
    /// - `triangulation`: xy-coordinates of the nodes 1, 2, and 3 in order.
    /// - `target`: the node to find the xy-coordinates of.
    #[expect(
        clippy::similar_names,
        reason = "complex coordinate math leads to variable naming patterns"
    )]
    fn target_coords(&self, triangulation: [Point2<i32>; 3], target: u32) -> Point2<i32> {
        let corners = self.corners();

        let corners_dist = |a: usize, b: usize| {
            self.manhattan_dist(corners[a], corners[b])
                .unwrap_or_else(|| {
                    panic!(
                        "no path between corners {a} and {b}: {} -> {}",
                        corners[a], corners[b]
                    )
                })
        };

        // pick corners for the origin & u-axis, and track length of side
        let c_origin = corners[0];
        let (c_u, side_len) = {
            let dist_one = corners_dist(0, 1);
            let dist_two = corners_dist(0, 2);

            // avoid the longer distance of the opposite corner, returning an adjacent corner
            if dist_one > dist_two {
                (corners[2], dist_two)
            } else {
                (corners[1], dist_one)
            }
        };

        let uv_coord = |node: u32| {
            let dist_origin = self
                .manhattan_dist(c_origin, node)
                .unwrap_or_else(|| panic!("no path from origin ({c_origin}) to node {node}"));
            let dist_u = self
                .manhattan_dist(c_u, node)
                .unwrap_or_else(|| panic!("no path from corner u ({c_u}) to node {node}"));

            // from solving equations:
            //   dist(c_origin, p) = u + v
            //   dist(c_u, p) = |side_len - u| + |0 - v|
            //     u and v are in range of [0,side_len] -> dist_u = side_len - u + v
            let u = side_len.midpoint(dist_origin - dist_u); // (dist_origin - dist_u + side_len) / 2
            let v = dist_origin - u;
            Point2::new(u, v)
        };

        // get IDs 1,2,3 in uv-space
        let p1 = uv_coord(1);
        let p2 = uv_coord(2);
        let p3 = uv_coord(3);

        // calc deltas between uv points
        let du_12 = p2.x - p1.x;
        let dv_12 = p2.y - p1.y;
        let du_13 = p3.x - p1.x;
        let dv_13 = p3.y - p1.y;

        // calc deltas from triangulation's xy-space
        let dq_12 = triangulation[1] - triangulation[0];
        let dq_13 = triangulation[2] - triangulation[0];

        // calc step vectors
        let denom = du_13 * dv_12 - dv_13 * du_12;
        let e_u = (dv_12 * dq_13 - dv_13 * dq_12) / denom;
        let e_v = (du_13 * dq_12 - du_12 * dq_13) / denom;

        // get target's uv
        let tp = uv_coord(target);

        // apply affine transform(?)
        triangulation[0] + (tp.x - p1.x) * e_u + (tp.y - p1.y) * e_v
    }
}

struct Day06Part2;

impl Solution<PartTwo> for Day06Part2 {
    type Input = Square;
    type Output = String;
    type Error = InvalidLine;

    fn solve(input: &Self::Input) -> Result<Self::Output, Self::Error> {
        let target = input.target_coords(
            [
                Point2::new(47, 30),
                Point2::new(29, 59),
                Point2::new(56, 35),
            ],
            2026,
        );
        Ok(format!("{},{}", target.x, target.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part_one_solves_example() -> Result<(), InvalidLine> {
        let parsed = Square::parse(EXAMPLE_INPUT)?;
        let result = Day06Part1::solve(&parsed)?;
        assert_eq!(result, 6);
        Ok(())
    }

    #[test]
    fn code_for_part_two_solves_example() -> Result<(), InvalidLine> {
        let square = Square::parse(EXAMPLE_INPUT)?;
        let coord = square.target_coords(
            [
                Point2::new(11, 20),
                Point2::new(10, 22),
                Point2::new(12, 20),
            ],
            7,
        );
        assert_eq!(coord, Point2::new(12, 22));
        Ok(())
    }
}
