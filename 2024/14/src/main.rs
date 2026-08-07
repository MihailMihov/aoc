use std::collections::HashSet;
use std::{collections::HashMap, error::Error, fmt::Display, fs, ops::AddAssign};
use std::ops::RemAssign;

use nom::{bytes::complete::tag, character::complete::line_ending, multi::separated_list1, sequence::{preceded, separated_pair}, IResult};
use nom::character::complete::i64;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Copy)]
struct Vec2 {
    x: i64,
    y: i64,
}

impl RemAssign<Vec2> for Vec2 {
    fn rem_assign(&mut self, rhs: Vec2) {
        self.x = self.x.rem_euclid(rhs.x);
        self.y = self.y.rem_euclid(rhs.y);
    }
}

impl Vec2 {
    fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    fn up(&self) -> Vec2 {
        Vec2 { x: self.x, y: self.y + 1 }
    }

    fn down(&self) -> Vec2 {
        Vec2 { x: self.x, y: self.y - 1 }
    }

    fn left(&self) -> Vec2 {
        Vec2 { x: self.x - 1, y: self.y }
    }

    fn right(&self) -> Vec2 {
        Vec2 { x: self.x + 1, y: self.y }
    }
}

impl From<Vec2> for (i64, i64) {
    fn from(value: Vec2) -> Self {
        (value.x, value.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct Guard {
    pos: Vec2,
    velocity: Vec2,
}

impl Guard {
    fn new(pos: Vec2, velocity: Vec2) -> Self {
        Self { pos, velocity }
    }
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
struct Grid {
    size: Vec2,
    guards: Vec<Guard>
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut chars: Vec<Vec<char>> = vec![vec![' '; self.size.x as usize]; self.size.y as usize];

        for guard in &self.guards {
            chars[guard.pos.y as usize][guard.pos.x as usize] = '*';
        }

        let output = chars.iter()
            .map(|l| l.iter().collect::<String>() + "\n")
            .collect::<String>();

        write!(f, "{}", output)
    }
}

impl Grid {
    fn new(guards: Vec<Guard>, size: Vec2) -> Self {
        Self { guards, size }
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum Quadrant {
    First,
    Second,
    Third,
    Fourth,
}

fn parse_position(input: &str) -> IResult<&str, Vec2> {
    let (input, (x, y)) = preceded(
        tag("p="),
        separated_pair(
            i64,
            tag(","),
            i64
        )
    )(input)?;

    Ok((input, Vec2 { x, y }))
}

fn parse_velocity(input: &str) -> IResult<&str, Vec2> {
    let (input, (x, y)) = preceded(
        tag("v="),
        separated_pair(
            i64,
            tag(","),
            i64
        )
    )(input)?;

    Ok((input, Vec2 { x, y }))
}

fn parse_guard(input: &str) -> IResult<&str, Guard> {
    let (input, (position, velocity)) = separated_pair(
        parse_position,
        tag(" "), 
        parse_velocity
    )(input)?;

    Ok((input, Guard::new(position, velocity)))
}

fn parse_guards(input: &str) -> IResult<&str, Vec<Guard>> {
    separated_list1(line_ending, parse_guard)(input)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;
    let grid_size = Vec2::new(101, 103);
    let (_, guards) = parse_guards(&input)
                                .expect("failed to parse input file");
    let grid = Grid::new(guards, grid_size);

    println!("Step 0:\n{}", grid);

    let part_one = solve_pt1(grid.clone());
    println!("Part one: {part_one}");

    Ok(())
}

fn solve_pt1(mut grid: Grid) -> u64 {
    let mut lens: HashMap<usize, u64> = HashMap::new();
    for i in 0..10_500 {
        let mut show = true;
        let mut occupied = HashSet::new();
        for guard in &mut grid.guards {
            guard.pos += guard.velocity;
            guard.pos %= grid.size;
            occupied.insert(guard.pos);
        }
        //for pos in &occupied {
        //    if !occupied.contains(&pos.up()) && !occupied.contains(&pos.down()) &&
        //       !occupied.contains(&pos.left()) && !occupied.contains(&pos.right()) &&
        //       !occupied.contains(&pos.up().left()) && !occupied.contains(&pos.up().right()) &&
        //       !occupied.contains(&pos.down().left()) && !occupied.contains(&pos.down().right())
        //    {
        //        show = false;
        //        break;
        //    }
        //}
        if occupied.len() == 500 {
            println!("Step {i}:\n{}", grid);
        }
        *lens.entry(occupied.len())
            .or_default() += 1;
    }
    dbg!(lens);

    let mut quadrants: HashMap<Quadrant, u64> = HashMap::new();
    let x_split = (grid.size.x / 2) as i64;
    let y_split = (grid.size.y / 2) as i64;
    for guard in &grid.guards {
        let (x, y) = guard.pos.into();

        if x < x_split && y < y_split {
            *quadrants.entry(Quadrant::Second)
                        .or_default() += 1;
        } else if x > x_split && y < y_split {
            *quadrants.entry(Quadrant::First)
                        .or_default() += 1;
        } else if x > x_split && y > y_split {
            *quadrants.entry(Quadrant::Fourth)
                        .or_default() += 1;
        } else if x < x_split && y > y_split {
            *quadrants.entry(Quadrant::Third)
                        .or_default() += 1;
        }
    }

    quadrants.into_values().product()
}
