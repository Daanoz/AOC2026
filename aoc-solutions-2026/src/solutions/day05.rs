use std::{collections::VecDeque, str::FromStr};

use aoc_core::{aoc_puzzle, Answer, Puzzle, PuzzleSolution};
use std::collections::HashSet;
#[aoc_puzzle(day = 5)]
#[derive(Default)]
pub struct Day;

impl PuzzleSolution for Day {
    fn part1(&self, puzzle: &Puzzle) -> Answer {
        let mw: Microwave = puzzle.get_input().parse().expect("Invalid microwave input");
        mw.press_n_times(3).into()
    }

    fn part2(&self, puzzle: &Puzzle) -> Answer {
        let mw: Microwave = puzzle.get_input().parse().expect("Invalid microwave input");
        mw.press_with_max(9999).into()    
    }
}
        
#[derive(Debug, Clone, PartialEq, Eq)]
struct Microwave {
    current: usize,
    buttons: Vec<Button>,
}

impl Microwave {
    fn press_n_times(&self, n: usize) -> usize {
        let mut finalset = HashSet::from([0]);
        let mut set = HashSet::from([0]);
        for _ in 0..n {
            set = set.into_iter().flat_map(|v| self.press_all_buttons(v)).collect();
            finalset.extend(set.clone());
        }
        finalset.into_iter().sum()
    }

    fn press_all_buttons(&self, value: usize) -> HashSet<usize> {
        let mut set = HashSet::new();
        for button in &self.buttons {
            set.insert(button.apply(value));
        }
        set
    }

    fn press_with_max(&self, max: usize) -> usize {
        let mut finalset = HashSet::from([0]);
        let mut check_queue = VecDeque::from([0]);
        while let Some(item) = check_queue.pop_front() {
            for next in self.press_all_buttons(item) {
                if !finalset.contains(&next) && next <= max {
                    finalset.insert(next);
                    check_queue.push_back(next);
                }
            }
        }
        finalset.into_iter().sum()
    }
}



impl FromStr for Microwave {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let buttons = s
            .split_whitespace()
            .map(|token| token.parse::<Button>())
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Microwave { current: 0, buttons })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(op) = s.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            match &op[0..1] {
                "*" => {
                    if let Ok(num) = op[1..].parse::<usize>() {
                        return Ok(Button::Multiply(num));
                    }
                },
                "/" => {
                    if let Ok(num) = op[1..].parse::<usize>() {
                        return Ok(Button::Divide(num));
                    }
                },
                "o" => return Ok(Button::Oct),
                "b" => return Ok(Button::Backspace),
                other => {
                    if let Some((from, to)) = op.split_once("->") {
                        if let (Ok(from), Ok(to)) = (from.parse::<usize>(), to.parse::<usize>()) {
                            return Ok(Button::Replace(from, to));
                        }
                    } else {
                        if let Ok(num) = other.parse::<usize>() {
                            return Ok(Button::Append(num));
                        }
                    }
                }
            }
        }
        Err(format!("Invalid button: {}", s))
    }
}

impl Button {
    fn apply(&self, value: usize) -> usize {
        match self {
            Button::Append(num) => (value * 10) + num,
            Button::Multiply(num) => value * num,
            Button::Divide(num) => value / num,
            Button::Replace(from, to) => {
                let current_str = value.to_string();
                let replaced = current_str.replace(&from.to_string(), &to.to_string());
                replaced.parse().unwrap_or(value)
            }
            Button::Oct => {
                let current_str = format!("{:o}", value);
                current_str.parse().unwrap_or(value)
            }
            Button::Backspace => {
                let current_str = value.to_string();
                let truncated = &current_str[..current_str.len().saturating_sub(1)];
                truncated.parse().unwrap_or(value)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_puzzle() -> Puzzle {
        Puzzle::from(r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#)
    }

    #[test]
    fn part1() {
        let result = Day::default().part1(&get_puzzle());
        assert_eq!(result, 4268.into());
    }

    #[test]
    fn part2() {
        let result = Day::default().part2(&get_puzzle());
        assert_eq!(result, 35332647.into());
    }
}