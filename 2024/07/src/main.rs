use std::{error::Error, fs};
use nom::multi::separated_list1;
use nom::bytes::complete::tag;
use nom::character::complete::i128;
use nom::sequence::terminated;
use nom::IResult;
use rayon::prelude::*;

#[derive(Debug, Clone)]
struct Equation {
    target: i128,
    operands: Vec<i128>
}

fn parse_equation(input: &str) -> IResult<&str, Equation> {
    let (input, target) = terminated(i128, tag(": "))(input)?;
    let (input, operands) = separated_list1(tag(" "), i128)(input)?;

    Ok((input, Equation { target, operands }))
}

fn parse_file(input: &str) -> IResult<&str, Vec<Equation>> {
    separated_list1(
        tag("\n"),
        parse_equation
    )(input)
}

fn concat(lhs: i128, rhs: i128) -> i128 {
    let mut rhs_copy = rhs;
    let mut power_of_ten = 1;

    while rhs_copy >= 10 {
        rhs_copy /= 10;
        power_of_ten *= 10;
    }

    lhs * (power_of_ten * 10) + rhs
}

fn check_equation_one(target: i128, acc: i128, operands: &[i128]) -> bool {
    if acc > target {
        return false;
    }

    if operands.is_empty() {
        return target == acc;
    }

    if check_equation_one(target, acc + operands[0], &operands[1..]) {
        return true;
    }
    if check_equation_one(target, acc * operands[0], &operands[1..]) {
        return true;
    }

    false
}

fn check_equation_two(target: i128, acc: i128, operands: &[i128]) -> bool {
    if acc > target {
        return false;
    }

    if operands.len() == 0 {
        return target == acc;
    }

    if check_equation_two(target, acc + operands[0], &operands[1..]) {
        return true;
    }
    if check_equation_two(target, acc * operands[0], &operands[1..]) {
        return true;
    }
    if check_equation_two(target, concat(acc, operands[0]), &operands[1..]) {
        return true;
    }

    false
}

fn main() -> Result<(), Box<dyn Error>> {
    let file = fs::read_to_string("input")?;

    let (input, equations) = match parse_file(&file) {
        Ok((input, equations)) => (input, equations),
        Err(err) => panic!("couldn't parse file: {}", err)
    };

    let part_one = equations.par_iter()
                    .filter(|eq| check_equation_one(eq.target, 0, &eq.operands))
                    .map(|eq| eq.target)
                    .sum::<i128>();

    println!("Part one: {part_one}");

    let part_two = equations.par_iter()
                    .filter(|eq| check_equation_two(eq.target, 0, &eq.operands))
                    .map(|eq| eq.target)
                    .sum::<i128>();

    println!("Part two: {part_two}");

    Ok(())
}
