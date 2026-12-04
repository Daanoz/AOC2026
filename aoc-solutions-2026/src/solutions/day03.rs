use std::{fmt::Display, str::FromStr};

use aoc_core::{aoc_puzzle, tools::Grid, Answer, Puzzle, PuzzleSolution};
use rayon::iter::{ParallelBridge, ParallelIterator};

#[aoc_puzzle(day = 3)]
#[derive(Default)]
pub struct Day;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Cell {
    Tree,
    Ground,
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cell::Tree => write!(f, "#"),
            Cell::Ground => write!(f, "."),
        }
    }
}

impl FromStr for Cell {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "#" => Ok(Cell::Tree),
            "." => Ok(Cell::Ground),
            _ => Err(()),
        }
    }
}

impl PuzzleSolution for Day {
    fn part1(&self, puzzle: &Puzzle) -> Answer {
        let grid: Grid<Cell> = puzzle.get_input().parse().expect("Valid grid");
        let squares = grid
            .iter()
            .par_bridge()
            .filter(|(_, cell)| *cell == &Cell::Tree)
            .map(|((x, y), _)| {
                let mut count = 0;
                // Go along diagonal line
                let steps = (grid.width() - x).min(grid.height() - y);
                for i in 1..steps {
                    if grid.get(x + i, y + i) == Some(&Cell::Tree) {
                        // There is a diagonal tree at this step, check other corners
                        if grid.get(x + i, *y) == Some(&Cell::Tree)
                            && grid.get(*x, y + i) == Some(&Cell::Tree)
                        {
                            count += 1;
                        }
                    }
                }
                count
            })
            .sum::<usize>();
        squares.into()
    }

    fn part2(&self, puzzle: &Puzzle) -> Answer {
        let grid: Grid<Cell> = puzzle.get_input().parse().expect("Valid grid");
        let squares = grid
            .iter()
            .par_bridge()
            .filter(|(_, cell)| *cell == &Cell::Tree)
            .map(|((x, y), _)| {
                let mut count = 0;
                let top_left = (*x, *y);
                // Figure out maximum number of steps to check
                let steps = (grid.width() - top_left.0).max(grid.height() - top_left.1);
                for x2 in 1..steps {
                    for y2 in 0..steps {
                        let top_right = (top_left.0 + x2, top_left.1 + y2);
                        let bottom_left = match top_left.0.checked_sub(y2) {
                            Some(x) => (x, top_left.1 + x2),
                            None => continue,
                        };
                        let bottom_right = (top_right.0 - y2, top_right.1 + x2);
                        if grid.get(top_right.0, top_right.1) == Some(&Cell::Tree)
                            && grid.get(bottom_left.0, bottom_left.1) == Some(&Cell::Tree)
                            && grid.get(bottom_right.0, bottom_right.1) == Some(&Cell::Tree)
                        {
                            count += 1;
                        }
                    }
                }
                count
            })
            .sum::<usize>();
        squares.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_puzzle(input: &str) -> Puzzle {
        Puzzle::from(input)
    }

    #[test]
    fn part1() {
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r"#...#
.....
.....
.....
#...#"
            )),
            1.into()
        );
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r".#..#
.....
.....
.#..#
....."
            )),
            1.into()
        );
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r".....
.....
.##..
.##..
....."
            )),
            1.into()
        );
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r"#.###
.##.#
##.##
.#.#.
.##.#"
            )),
            1.into()
        );
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r"#..#
.##.
.##.
#..#"
            )),
            2.into()
        );
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r"#...#
.....
..#.#
.....
#.#.#"
            )),
            2.into()
        );
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            )),
            2.into()
        );
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r".##..
.##.#
.....
#.##.
..##."
            )),
            2.into()
        );
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r"#.#.#
.....
#.#.#
.....
#.#.#"
            )),
            5.into()
        );
        assert_eq!(
            Day::default().part1(&get_puzzle(
                r"#####
#####
#####
#####
#####"
            )),
            30.into()
        );
    }

    #[test]
    fn part2() {
        assert_eq!(
            Day::default().part2(&get_puzzle(
                r"#...#
.....
.....
.....
#...#"
            )),
            1.into()
        );
        assert_eq!(
            Day::default().part2(&get_puzzle(
                r".#...
....#
.....
#....
...#."
            )),
            1.into()
        );
        assert_eq!(
            Day::default().part2(&get_puzzle(
                r"..#..
.....
#...#
.....
..#.."
            )),
            1.into()
        );
        assert_eq!(
            Day::default().part2(&get_puzzle(
                r"....#..
.......
#......
.......
......#
.......
..#...."
            )),
            1.into()
        );
        assert_eq!(
            Day::default().part2(&get_puzzle(
                r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            )),
            6.into()
        );
        assert_eq!(
            Day::default().part2(&get_puzzle(
                r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            )),
            6.into()
        );
        assert_eq!(
            Day::default().part2(&get_puzzle(
                r"#.###
.##.#
##.##
.#.#.
.##.#"
            )),
            5.into()
        );
        assert_eq!(
            Day::default().part2(&get_puzzle(
                r"#######
#######
#######
#######
#######
#######
#######"
            )),
            196.into()
        );
    }
}
