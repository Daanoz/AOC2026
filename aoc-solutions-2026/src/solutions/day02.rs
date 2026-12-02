use std::{collections::{BTreeMap}, hash::Hash, str::FromStr};

use aoc_core::{aoc_puzzle, Answer, Puzzle, PuzzleSolution};

#[aoc_puzzle(day = 2)]
#[derive(Default)]
pub struct Day;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl FromStr for Color {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(Color::Red),
            "o" => Ok(Color::Orange),
            "y" => Ok(Color::Yellow),
            "g" => Ok(Color::Green),
            "b" => Ok(Color::Blue),
            "v" => Ok(Color::Violet),
            c => Err(format!("Cannot convert '{}' to Color", c)),
        }
    }
}

impl Color {
    const COUNT: usize = 6;

    fn distance(self, other: Color) -> usize {
        if self < other {
            (other as isize - self as isize) as usize
        } else {
            (Self::COUNT as isize - self as isize) as usize + other as usize
        }
    }
}

impl Day {
    fn find_distance(program: impl Iterator<Item = Color>) -> usize {
        program.fold((0, Color::Red), |(len, cur), color| (len + cur.distance(color), color)).0
    }
}

impl PuzzleSolution for Day {
    fn part1(&self, puzzle: &Puzzle) -> Answer {
        Self::find_distance(
            puzzle
                .get_input()
                .trim()
                .chars()
                .map(|c| c.to_string().parse::<Color>().expect("Color"))
        ).into()
    }

    fn part2(&self, puzzle: &Puzzle) -> Answer {
        let mut program = puzzle
            .get_input()
            .trim()
            .chars()
            .map(|c| c.to_string().parse::<Color>().expect("Color"))
            .fold(BTreeMap::new(), |mut map: BTreeMap<Color, usize>, color| {
                *map.entry(color).or_default() += 1;
                map
            });

        let mut current: Color = Color::Red;
        let mut length: usize = 0;
        loop {
            let next = program.keys().fold((0, None), |(max_dist, next_color), &color| {
                let dist = current.distance(color);
                if dist > max_dist {
                    (dist, Some(color))
                } else {
                    (max_dist, next_color)
                }
            }).1.expect("next color");
            let distance_to_first = current.distance(next);
            let distance_all_same_color_waypoints = (program.remove(&next).expect("Color not found") - 1) * Color::COUNT;
            length += distance_to_first + distance_all_same_color_waypoints;
            current = next;
            if program.is_empty() {
                break;
            }
        }

        length.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(Day::default().part1(&Puzzle::from("obbvb")), 16.into());
        assert_eq!(Day::default().part1(&Puzzle::from("roygbv")), 11.into());
        assert_eq!(Day::default().part1(&Puzzle::from("vbgyor")), 30.into());
        assert_eq!(Day::default().part1(&Puzzle::from("vvvvvv")), 35.into());
    }

    #[test]
    fn part2() {
        assert_eq!(Day::default().part2(&Puzzle::from("rybryb")), 32.into());
        assert_eq!(Day::default().part2(&Puzzle::from("vrvbvg")), 33.into());
        assert_eq!(Day::default().part2(&Puzzle::from("groovyyoyo")), 55.into());
        assert_eq!(Day::default().part2(&Puzzle::from("roygbvroygbvroygbv")), 103.into());
    }
}
