use std::fs;
use std::error::Error;

use rayon::prelude::*;

type Field<CellTy> = [[CellTy; 130]; 130];

#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq)]
struct Pos {
    x: i64,
    y: i64
}

impl Pos {
    pub fn in_bounds(&self, h: usize, w: usize) -> bool {
        return 0 <= self.x && self.x < h as i64 &&
            0 <= self.y && self.y < w as i64;
    }
}

#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right
}

impl Direction {
    pub fn to_idx(&self) -> usize {
        match self {
            Direction::Up => 0,
            Direction::Right => 1,
            Direction::Down => 2,
            Direction::Left => 3
        }
    }
}

#[derive(Clone, Debug)]
struct Guard {
    pos: Pos,
    direction: Direction
}

impl Guard {
    pub fn looking_at(&self) -> Pos {
        return match self.direction {
            Direction::Up => Pos {x: self.pos.x - 1, y: self.pos.y},
            Direction::Right => Pos {x: self.pos.x, y: self.pos.y + 1},
            Direction::Down => Pos {x: self.pos.x + 1, y: self.pos.y},
            Direction::Left => Pos {x: self.pos.x, y: self.pos.y - 1}
        }
    }

    pub fn move_forward(&mut self) -> (Pos, Direction) {
        self.pos = self.looking_at();

        (self.pos, self.direction)
    }

    pub fn rotate(&mut self) {
        self.direction = match self.direction {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum Cell {
    Empty,
    Barrier
}

fn simulate(field: &Field<Cell>, guard: &Guard) -> Option<([[bool; 130]; 130], usize)> {
    let mut guard = guard.clone();
    let height: usize = field.len().try_into().unwrap();
    let width: usize = field.last()
        .expect("no last row")
        .len()
        .try_into()
        .unwrap();

    let mut visited: [[bool; 130]; 130] = [[false; 130]; 130];
    let mut was: [[[bool; 4]; 130]; 130] = [[[false; 4]; 130]; 130];

    while guard.pos.in_bounds(height, width) {
        visited[guard.pos.x as usize][guard.pos.y as usize] = true;

        let looking_at = guard.looking_at();

        if !looking_at.in_bounds(height, width) {
            break;
        }

        match field[looking_at.x as usize][looking_at.y as usize] {
            Cell::Empty => {
                guard.move_forward();
                if was[looking_at.x as usize][looking_at.y as usize][guard.direction.to_idx()] {
                    return None;
                }
                was[looking_at.x as usize][looking_at.y as usize][guard.direction.to_idx()] = true;
            },
            Cell::Barrier => {
                guard.rotate();
            }
        }
    }

    let visited_count = visited.iter()
        .flat_map(|row| row.iter())
        .filter(|&&cell| cell)
        .count();

    Some((visited, visited_count))

}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;

    let mut field: Field<Cell> = [[Cell::Empty; 130]; 130];
    let mut guard: Option<Guard> = None;

    for (ri, line) in input.lines().enumerate() {
        for (ci, ch) in line.chars().enumerate() {
            if ch == '#' {
                field[ri][ci] = Cell::Barrier;
            } else if ch == '^' {
                guard = Some(
                    Guard {
                        pos: Pos { x: ri as i64, y: ci as i64 },
                        direction: Direction::Up
                    }
                );
            }
        }
    }

    let guard = guard.expect("no guard in input");
    let (visited, part_one) = simulate(&field, &guard)
                    .expect("part one shouldn't have cycles");
    println!("Part one: {part_one}");

    let part_two = visited.par_iter().enumerate().map(|(i, row)| {
        row.par_iter().enumerate().filter_map(|(j, &was_visited)| {
            if was_visited {
                let mut field_copy = field.clone();
                field_copy[i][j] = Cell::Barrier;

                simulate(&field_copy, &guard).is_none().then(|| 1)
            } else {
                None
            }
        }).sum::<usize>()
    }).sum::<usize>();
    println!("Part two: {part_two}");

    Ok(())
}
