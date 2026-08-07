use std::fs;
use std::ops::Sub;
use std::ops::SubAssign;
use std::ops::Add;
use std::ops::AddAssign;
use std::collections::HashSet;
use std::collections::HashMap;
use std::error::Error;

#[derive(Debug, Clone, Copy)]
struct Grid {
    height: usize,
    width: usize,
}

impl Grid {
    fn in_bounds(&self, pos: Vec2) -> bool {
        (0 <= pos.x) && (pos.x < self.height as i64) &&
        (0 <= pos.y) && (pos.y < self.width as i64)
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Vec2 {
    x: i64,
    y: i64,
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;

    let mut antennas: HashMap<char, Vec<Vec2>> = HashMap::new();    
    let mut antinodes: HashSet<Vec2> = HashSet::new();

    let rows = input.lines().count();
    let cols = input.lines().next().unwrap().len();
    let grid = Grid { height: rows, width: cols };

    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '.' {
                continue;
            }

            let current_pos = Vec2 { x: x as i64, y: y as i64 };

            let antinodes_new = antennas.entry(ch)
                .or_default()
                .iter()
                .flat_map(|prev_pos| {
                    let d = current_pos - *prev_pos;
                    let mut harmonious: HashSet<Vec2> = HashSet::new();

                    let mut v = *prev_pos;
                    loop {
                        v -= d;
                        if !grid.in_bounds(v) {
                            break;
                        }
                    }
                    
                    loop {
                        v += d;
                        if !grid.in_bounds(v) {
                            break;
                        }
                        harmonious.insert(v);
                    }

                    harmonious
                })
                .filter(|p| grid.in_bounds(*p))
                .collect::<HashSet<Vec2>>();
            antinodes.extend(antinodes_new);

            antennas.entry(ch)
                .or_default()
                .push(current_pos);
        }
    }

    let part_two = antinodes.len();
    println!("Part two: {part_two}");

    Ok(())
}
