use std::collections::HashMap;

use aoc_core::{aoc_puzzle, Answer, Puzzle, PuzzleSolution};

#[aoc_puzzle(day = 1)]
#[derive(Default)]
pub struct Day;

impl PuzzleSolution for Day {
    fn part1(&self, puzzle: &Puzzle) -> Answer {
        puzzle
            .get_input_lines()
            .into_iter()
            .map(|line| line.parse::<u32>().expect("u32"))
            .fold(HashMap::new(), |mut map: HashMap<u32, u32>, value| {
                *map.entry(value).or_default() += 1;
                map
            })
            .into_iter()
            .fold((vec![], 0), |(mut top3, lowest), (value, count)| {
                if top3.len() >= 3 && count < lowest {
                    return (top3, lowest);
                }
                top3.push((value, count));
                top3.sort_by_key(|(_, c)| *c);
                if top3.len() > 3 {
                    top3.remove(0);
                }
                let lowest = top3[0].1;
                (top3, lowest)
            })
            .0
            .into_iter()
            .map(|(value, _)| value)
            .product::<u32>()
            .into()
    }

    fn part2(&self, puzzle: &Puzzle) -> Answer {
        puzzle
            .get_input_lines()
            .into_iter()
            .map(|line| line.parse::<u32>().expect("u32"))
            .fold(HashMap::new(), |mut map: HashMap<u32, u32>, value| {
                *map.entry(value).or_default() += 1;
                map
            })
            .into_iter()
            .fold((vec![], 0), |(mut top3, highest), (value, count)| {
                if top3.len() >= 3 && count > highest {
                    return (top3, highest);
                }
                top3.push((value, count));
                top3.sort_by_key(|(_, c)| *c);
                if top3.len() > 3 {
                    top3.pop();
                }
                let highest = top3[top3.len() - 1].1;
                (top3, highest)
            })
            .0
            .into_iter()
            .map(|(value, _)| value)
            .product::<u32>()
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_puzzle() -> Puzzle {
        Puzzle::from(
            r#"57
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
76"#,
        )
    }

    #[test]
    fn part1() {
        let result = Day::default().part1(&get_puzzle());
        assert_eq!(result, 186276.into());
    }

    #[test]
    fn part2() {
        let result = Day::default().part2(&get_puzzle());
        assert_eq!(result, 193050.into());
    }
}
