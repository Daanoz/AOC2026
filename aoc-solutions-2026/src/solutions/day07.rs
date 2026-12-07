use aoc_core::{aoc_puzzle, Answer, Puzzle, PuzzleSolution};
use std::{collections::HashMap, str::FromStr};

#[aoc_puzzle(day = 7)]
#[derive(Default)]
pub struct Day;

impl PuzzleSolution for Day {
    fn part1(&self, puzzle: &Puzzle) -> Answer {
        let instructions: HashMap<String, Instruction> = puzzle
            .get_input_lines()
            .into_iter()
            .map(|line| line.parse().expect("Instruction"))
            .map(|i: Instruction| (i.location.clone(), i))
            .collect();

        let location =
            find_location_of("SHOVEL", &instructions).expect("Shovel location not found");
        format!("{},{}", location.0, location.1).into()
    }

    fn part2(&self, puzzle: &Puzzle) -> Answer {
        self.part2_for("X", puzzle)
    }
}

impl Day {
    fn part2_for(&self, location: &str, puzzle: &Puzzle) -> Answer {
        let instructions: Vec<Instruction> = puzzle
            .get_input_lines()
            .into_iter()
            .map(|line| line.parse().expect("Instruction"))
            .collect();

        let mut locations = HashMap::new();
        let solver = DualSolver::default();
        for instruction in &instructions {
            instruction.append_constrains(&solver, &mut locations);
        }

        let x: &RealPair = locations.get(location).expect(location);
        let (x_val, y_val) = solver.solve(x);

        format!("{},{}", x_val, y_val).into()
    }
}

fn find_location_of(
    target: &str,
    instructions: &HashMap<String, Instruction>,
) -> Result<(i32, i32), String> {
    let instruction = instructions
        .get(target)
        .ok_or(format!("Instruction for {} not found", target))?;
    Ok(match &instruction.query {
        Query::At(x, y) => (*x, *y),
        Query::From(dx, dy, source) => {
            let (sx, sy) = find_location_of(source, instructions)?;
            (sx + dx, sy + dy)
        }
        Query::Between(first, second) => {
            let (x1, y1) = find_location_of(first, instructions)?;
            let (x2, y2) = find_location_of(second, instructions)?;
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    })
}

struct DualSolver {
    solver_x: z3::Solver,
    solver_y: z3::Solver,
}

impl Default for DualSolver {
    fn default() -> Self {
        Self {
            solver_x: z3::Solver::new(),
            solver_y: z3::Solver::new(),
        }
    }
}

impl DualSolver {
    pub fn assert(&self, condition_x: &z3::ast::Bool, condition_y: &z3::ast::Bool) {
        self.solver_x.assert(condition_x);
        self.solver_y.assert(condition_y);
    }
    pub fn solve(&self, var: &RealPair) -> (i32, i32) {
        let x = self.solver_x.check_and_get_model(var.x.clone(), true);
        let y = self.solver_y.check_and_get_model(var.y.clone(), true);
        (
            x.expect("Solution for x")
                .as_rational()
                .expect("Rational x")
                .0 as i32,
            y.expect("Solution for y")
                .as_rational()
                .expect("Rational y")
                .0 as i32,
        )
    }
}

struct RealPair {
    x: z3::ast::Real,
    y: z3::ast::Real,
}

impl RealPair {
    pub fn new(name: &str) -> Self {
        Self {
            x: z3::ast::Real::fresh_const(name),
            y: z3::ast::Real::fresh_const(name),
        }
    }
}

struct Instruction {
    location: String,
    query: Query,
}

impl Instruction {
    fn append_constrains(&self, solver: &DualSolver, locations: &mut HashMap<String, RealPair>) {
        Self::define_real(&self.location, locations);
        match &self.query {
            Query::At(x, y) => {
                let location = locations.get(&self.location).expect("location");
                solver.assert(
                    &location.x.eq(Self::real(*x)),
                    &location.y.eq(Self::real(*y)),
                );
            }
            Query::From(dx, dy, source) => {
                Self::define_real(source, locations);
                let location = locations.get(&self.location).expect("location");
                let source = locations.get(source).expect("source");
                solver.assert(
                    &location.x.eq(&source.x + Self::real(*dx)),
                    &location.y.eq(&source.y + Self::real(*dy)),
                );
            }
            Query::Between(first, second) => {
                Self::define_real(first, locations);
                Self::define_real(second, locations);
                let location = locations.get(&self.location).expect("location");
                let first = locations.get(first).expect("first");
                let second = locations.get(second).expect("second");
                solver.assert(
                    &(&first.x + &second.x).eq(Self::real(2) * &location.x),
                    &(&first.y + &second.y).eq(Self::real(2) * &location.y),
                );
            }
        }
    }

    fn define_real(name: &str, targets: &mut HashMap<String, RealPair>) {
        targets
            .entry(name.to_string())
            .or_insert_with(|| RealPair::new(name));
    }

    fn real(v: i32) -> z3::ast::Real {
        z3::ast::Real::from_rational(v as i64, 1)
    }
}

enum Query {
    At(i32, i32),
    From(i32, i32, String),
    Between(String, String),
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (target, rest) = s.trim().split_once(" is ").ok_or(())?;
        if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords.split_once(',').ok_or(())?;
            let x = x.parse::<i32>().map_err(|_| ())?;
            let y = y.parse::<i32>().map_err(|_| ())?;
            return Ok(Instruction {
                location: target.to_string(),
                query: Query::At(x, y),
            });
        } else if let Some(rest) = rest.strip_prefix("between ") {
            let (first, rest) = rest.split_once(" and ").ok_or(())?;
            let second = rest;
            return Ok(Instruction {
                location: target.to_string(),
                query: Query::Between(first.to_string(), second.to_string()),
            });
        } else if let Some((coords, source)) = rest.split_once(" from ") {
            let (dx, dy) = coords.split_once(',').ok_or(())?;
            let dx = dx.parse::<i32>().map_err(|_| ())?;
            let dy = dy.parse::<i32>().map_err(|_| ())?;
            return Ok(Instruction {
                location: target.to_string(),
                query: Query::From(dx, dy, source.to_string()),
            });
        }
        panic!("Invalid instruction format: {s}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_puzzle() -> Puzzle {
        Puzzle::from(
            r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#,
        )
    }

    #[test]
    fn part1() {
        let result = Day::default().part1(&get_puzzle());
        assert_eq!(result, "10185,13797".into());
    }

    #[test]
    fn part2() {
        let result = Day::default().part2_for("SHOVEL", &get_puzzle());
        assert_eq!(result, "10185,13797".into());
    }
}
