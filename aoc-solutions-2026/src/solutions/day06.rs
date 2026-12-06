use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use aoc_core::{aoc_puzzle, tools::Grid, Answer, Puzzle, PuzzleSolution};

#[aoc_puzzle(day = 6)]
#[derive(Default)]
pub struct Day;

impl PuzzleSolution for Day {
    fn part1(&self, puzzle: &Puzzle) -> Answer {
        let als: AirfieldLightingSystem = puzzle.get_input().parse().expect("Failed to parse ALS");
        let grid = build_grid(als);
        grid.get((grid.width() / 2) as isize, (grid.height() / 2) as isize)
            .expect("center light not found")
            .into()
    }

    fn part2(&self, puzzle: &Puzzle) -> Answer {
        self.part2_with(puzzle, &[
            (1, 47, 30),
            (2, 29, 59),
            (3, 56, 35)
        ], 2026)
    }
}

impl Day {
    fn part2_with(&self, puzzle: &Puzzle, predefined: &[(u32, isize, isize)], find_light: u32) -> Answer {
        let als: AirfieldLightingSystem = puzzle.get_input().parse().expect("Failed to parse ALS");
        let mut grid = build_grid(als);
        'outer: for a in 0..2 {
            'rotate: for _ in 0..4 {
                // Reposition grid
                let mut moved_grid = grid.clone();
                let coord_1 = moved_grid.find_coord(1).expect("1 not found");
                let moved_by = (predefined[0].1 - coord_1.0, predefined[0].2 -coord_1.1);
                moved_grid.move_by(moved_by.0, moved_by.1);

                for &(id, x, y) in predefined {
                    if moved_grid.get(x, y) != Some(&id) {
                        // Not found, rotate
                        grid.rotate_cw();
                        continue 'rotate;
                    }
                }
                // All predefined lights are in place
                grid = moved_grid;
                break 'outer;
            }
            if a == 1 {
                panic!("Failed to position grid correctly");
            }
            // not found in 4 directions, transpose and try again
            grid.transpose();
        }

        let coord = grid.find_coord(find_light).expect("light not found");
        format!("{},{}", coord.0, coord.1).into()
    }
}


fn build_grid(mut als: AirfieldLightingSystem) -> Grid<u32, isize> {
    let mut grid = Grid::default();
    let mut current_coord = Coord(0, 0);
    let mut dir = Dir::new();
    let mut next: HashSet<u32>;
    {
        let first_corner = als
            .lights
            .values_mut()
            .find(|l| l.connections.len() == 2)
            .expect("corner");
        first_corner.coord = Some(current_coord.clone());
        grid.insert(current_coord.0, current_coord.1, first_corner.id);
        current_coord.update(&dir);
        next = first_corner.connections.clone();
    }
    // build border lights
    while let Some(next_light) = als.lights.values_mut().find(|l| l.is_border_next_to(&next)) {
        next_light.coord = Some(current_coord.clone());
        grid.insert(current_coord.0, current_coord.1, next_light.id);
        if next_light.connections.len() == 2 {
            dir.rotate();
        }
        current_coord.update(&dir);
        next = next_light.connections.clone();
    }
    // build inner lights
    current_coord = Coord(1, 1);
    dir = Dir::new();
    next = grid
        .cardinal_neighbors_values(current_coord.0, current_coord.1)
        .copied()
        .collect();
    while let Some(next_light) = als.lights.values_mut().find(|l| l.has_all(&next)) {
        next_light.coord = Some(current_coord.clone());
        grid.insert(current_coord.0, current_coord.1, next_light.id);
        current_coord.update(&dir);
        if grid.get(current_coord.0, current_coord.1).is_some() {
            current_coord.revert(&dir);
            dir.rotate();
            current_coord.update(&dir);
        }
        next = grid
            .cardinal_neighbors_values(current_coord.0, current_coord.1)
            .copied()
            .collect();
    }
    grid
}

#[derive(Debug, Clone)]
struct Dir(isize, isize);

impl Dir {
    fn new() -> Self {
        Self(1, 0)
    }

    fn rotate(&mut self) {
        let Dir(x, y) = *self;
        match (x, y) {
            (1, 0) => *self = Dir(0, 1),
            (0, 1) => *self = Dir(-1, 0),
            (-1, 0) => *self = Dir(0, -1),
            (0, -1) => *self = Dir(1, 0),
            _ => panic!("Invalid direction"),
        }
    }
}

#[derive(Debug, Clone)]
struct Coord(isize, isize);

impl From<(isize, isize)> for Coord {
    fn from(value: (isize, isize)) -> Self {
        Self(value.0, value.1)
    }
}

impl Coord {
    fn update(&mut self, Dir(x, y): &Dir) {
        self.0 += x;
        self.1 += y;
    }
    fn revert(&mut self, Dir(x, y): &Dir) {
        self.0 -= x;
        self.1 -= y;
    }
}

#[derive(Debug)]
struct AirfieldLightingSystem {
    lights: HashMap<u32, Light>,
}

impl FromStr for AirfieldLightingSystem {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut als = AirfieldLightingSystem {
            lights: HashMap::new(),
        };
        let mut connection_list = HashMap::new();
        for line in s.trim().split('\n') {
            let (id_str, connections_str) = line.split_once('-').ok_or(())?;
            let id: u32 = id_str.parse().map_err(|_| ())?;
            als.lights.entry(id).or_insert_with(|| Light::new(id));
            let connections = connections_str
                .split(',')
                .map(|s| s.parse::<u32>())
                .collect::<Result<Vec<u32>, _>>()
                .map_err(|_| ())?;
            for connection in &connections {
                connection_list
                    .entry(*connection)
                    .or_insert_with(HashSet::new)
                    .insert(id);
                als.lights
                    .entry(*connection)
                    .or_insert_with(|| Light::new(*connection));
            }
            connection_list
                .entry(id)
                .or_insert_with(HashSet::new)
                .extend(connections);
        }
        for (id, connections) in connection_list {
            als.lights.get_mut(&id).expect("light").connections = connections;
        }
        Ok(als)
    }
}

#[derive(Debug, Clone)]
struct Light {
    id: u32,
    connections: HashSet<u32>,
    coord: Option<Coord>,
}

impl Light {
    fn new(id: u32) -> Self {
        Self {
            id,
            connections: HashSet::new(),
            coord: None,
        }
    }

    fn is_border_next_to(&self, border: &HashSet<u32>) -> bool {
        self.coord.is_none() && border.contains(&self.id) && self.connections.len() < 4
    }

    fn has_all(&self, ids: &HashSet<u32>) -> bool {
        self.coord.is_none() && ids.is_subset(&self.connections)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_puzzle() -> Puzzle {
        Puzzle::from(
            r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#,
        )
    }

    #[test]
    fn part1() {
        let result = Day::default().part1(&get_puzzle());
        assert_eq!(result, 6.into());
    }

    #[test]
    fn part2() {
        let result = Day::default().part2_with(&get_puzzle(), &[
            (1, 11, 20),
            (2, 10, 22),
            (3, 12, 20)
        ], 7);
        assert_eq!(result, "12,22".into());
    }
}
