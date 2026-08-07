use std::collections::HashMap;
use std::{error::Error, fs};

use nom::character::complete::u128;
use nom::bytes::complete::tag;
use nom::multi::separated_list1; 
use nom::IResult;

fn count_stones(stone: u128, splits: u32, cache: &mut HashMap<(u128, u32), u128>) -> u128 {
    if splits == 0 {
        return 1;
    }

    if stone == 0 {
        if !cache.contains_key(&(1, splits - 1)) {
            let result = count_stones(1, splits - 1, cache);
            cache.insert((1, splits - 1), result);
        }
        return *cache.get(&(1, splits - 1)).unwrap();
    } else {
        let digits = stone.ilog10() + 1;

        if digits % 2 == 0 {
            let left_stone = stone / 10_u128.pow(digits / 2);
            if !cache.contains_key(&(left_stone, splits - 1)) {
                let result = count_stones(left_stone, splits - 1, cache);
                cache.insert((left_stone, splits - 1), result);
            }
            let left = *cache.get(&(left_stone, splits - 1)).unwrap();

            let right_stone = stone % 10_u128.pow(digits / 2);
            if !cache.contains_key(&(right_stone, splits - 1)) {
                let result = count_stones(right_stone, splits - 1, cache);
                cache.insert((right_stone, splits - 1), result);
            }
            let right = *cache.get(&(right_stone, splits - 1)).unwrap();

            return left + right;
        } else {
            if !cache.contains_key(&(stone * 2024, splits - 1)) {
                let result = count_stones(stone * 2024, splits - 1, cache);
                cache.insert((stone * 2024, splits - 1), result);
            }
            return *cache.get(&(stone * 2024, splits - 1)).unwrap();
        }
    }
}

fn parse(input: &str) -> IResult<&str, Vec<u128>> {
    separated_list1(
        tag(" "),
        u128
    )(input)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;

    let (_, stones) = match parse(&input) {
        Ok((input, equations)) => (input, equations),
        Err(err) => panic!("couldn't parse file: {}", err)
    };

    let mut cache: HashMap<(u128, u32), u128> = HashMap::new();
    let mut results: HashMap<u32, u128> = HashMap::new();
    let max_blinks = 208;
    for blinks in 1..=max_blinks {
        results.insert(blinks, stones.iter()
                                    .map(|stone| count_stones(*stone, blinks, &mut cache))
                                    .sum::<u128>());
    }
    
    println!("{} blinks: {}", max_blinks, results.get(&max_blinks).unwrap());

    Ok(())
}
