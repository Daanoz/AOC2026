use std::char;

use aoc_core::{aoc_puzzle, Answer, Puzzle, PuzzleSolution};

#[aoc_puzzle(day = 4)]
#[derive(Default)]
pub struct Day;

impl PuzzleSolution for Day {
    fn part1(&self, puzzle: &Puzzle) -> Answer {
        puzzle
            .get_input_lines()
            .into_iter()
            .map(find_shortest_instruction)
            .sum::<usize>()
            .into()
    }

    fn part2(&self, puzzle: &Puzzle) -> Answer {
        find_shortest_instruction(&puzzle.get_input().replace('\n', "")).into()
    }
}

fn find_shortest_instruction(line: &str) -> usize {
    let barcode = &line.chars().collect::<Vec<_>>();
    for i in 1..barcode.len() {
        if let Ok(pattern_len) = check_pattern_length(barcode, i) {
            return pattern_len;
        }
    }
    barcode.len()
}

fn check_pattern_length(line: &[char], pattern_len: usize) -> Result<usize, ()> {
    let mut pattern = vec![None; pattern_len];
    let code_len = line.len();
    // repeat over the pattern length segments of the line
    for r in 0..=(code_len / pattern_len) {
        // loop over char_index within the pattern
        for (ci, pattern_char) in pattern.iter_mut().enumerate() {
            match line.get(r * pattern_len + ci) {
                // Skip any characters
                Some('?') => continue,
                // Set the pattern character if it's not yet set
                Some(c) if pattern_char.is_none() => {
                    *pattern_char = Some(*c);
                }
                // Mismatch with the pattern, failed and increase pattern length
                Some(c) if *pattern_char != Some(*c) => {
                    return Err(());
                }
                // Character matches the pattern, continue checking
                Some(_c) => {
                    continue;
                }
                // Reached the end of the line, return success
                None => return Ok(pattern_len),
            }
        }
    }
    Err(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let puzzle = Puzzle::from(
            r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#,
        );
        let result = Day::default().part1(&puzzle);
        assert_eq!(result, 16.into());
    }

    #[test]
    fn part2() {
        let puzzle = Puzzle::from(
            r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#,
        );
        let result = Day::default().part2(&puzzle);
        assert_eq!(result, 16.into());
    }
}
