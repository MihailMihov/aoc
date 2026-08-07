use std::{cmp, error::Error, fs, ops::{Add, Mul}};

use nom::{character::complete::{i64, line_ending}, multi::separated_list1, sequence::{preceded, separated_pair}, IResult};
use nom::bytes::complete::{tag, take_until};

use rayon::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Vec2 {
    x: i64,
    y: i64,
}

impl Mul<i64> for Vec2 {
    type Output = Self;

    fn mul(self, rhs: i64) -> Self {
        Self { x: self.x * rhs, y: self.y * rhs }
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Game {
    a: Vec2,
    b: Vec2,
    prize: Vec2,
}

fn parse_button(input: &str) -> IResult<&str, Vec2> {
    let (input, _) = take_until("X")(input)?;
    let (input, (x, y)) = separated_pair(
        preceded(tag("X"), i64),
        tag(", "),
        preceded(tag("Y"), i64),
    )(input)?;

    Ok((input, Vec2 { x, y }))
}

fn parse_prize(input: &str) -> IResult<&str, Vec2> {
    let (input, _) = take_until("X")(input)?;
    let (input, (x, y)) = separated_pair(
        preceded(tag("X="), i64),
        tag(", "),
        preceded(tag("Y="), i64),
    )(input)?;

    Ok((input, Vec2 { x, y }))
}

fn parse_game(input: &str) -> IResult<&str, Game> {
    let (input, a) = parse_button(input)?;
    let (input, b) = parse_button(input)?;
    let (input, prize) = parse_prize(input)?;

    Ok((input, Game { a, b, prize }))
}

fn parse_file(input: &str) -> IResult<&str, Vec<Game>> {
    separated_list1(line_ending, parse_game)(input)
}

fn solve_pt1(game: &Game) -> i64 {
    let mut min = i64::MAX;

    let a = game.a;
    let b = game.b;
    let prize = game.prize;

    for a_press in 0..=100 {
        for b_press in 0..=100 {
            let pos = (a * a_press) + (b * b_press);
            if pos == prize {
                min = cmp::min(min, a_press * 3 + b_press);
            }
        }
    }

    if min == i64::MAX {
        return 0
    } else {
        return min
    }
}

fn gcd(a: i64, b: i64) -> (i64, i64) {
    if b == 0 {
        (a, 0)
    }

    gcd(b, a % b)
}

fn solve_pt2(game: &Game) -> Option<i64> {
    let mut solution: i64 = i64::MAX;

    let a = game.a;
    let b = game.b;
    let p = game.prize;

    let x_gcd = gcd(a.x, b.x);
    let y_gcd = gcd(a.y, b.y);

    if p.x % x_gcd == 0 && p.y % y_gcd == 0 {
        println!("solvable");
        print("x1: {} y1: {}", p.x / x_gcd
    }
    
    if solution == i64::MAX {
        None
    } else {
        Some(solution)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;

    let (_, games) = parse_file(&input)
                    .expect("parsing file failed");

    let part_one: i64 = games.par_iter()
                             .map(|g| solve_pt1(&g))
                             .sum();
    println!("Part one: {part_one}");

    let part_two: i64 = games.par_iter()
                             .map(|g| Game {
                                 a: g.a,
                                 b: g.b,
                                 prize: g.prize + Vec2 { x: 10_000_000_000_000, y: 10_000_000_000_000 }
                             })
                             .filter_map(|g| solve_pt2(&g))
                             .sum();
    println!("Part two: {part_two}");

    Ok(())
}
