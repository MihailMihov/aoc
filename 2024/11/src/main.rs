use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::sync::{Arc, Mutex};

use nom::bytes::complete::tag;
use nom::character::complete::u128;
use nom::multi::separated_list1;
use nom::IResult;

use rayon::prelude::*;

use num::bigint::BigUint;
use num::traits::{Zero, One};

// We'll parse the initial stones as u128, then convert them to BigUint:
fn parse(input: &str) -> IResult<&str, Vec<u128>> {
    separated_list1(tag(" "), u128)(input)
}

struct StoneCounter {
    cache: Mutex<HashMap<(BigUint, u32), BigUint>>,
}

impl StoneCounter {
    fn new() -> Self {
        StoneCounter {
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn count_stones(&self, stone: &BigUint, splits: u32) -> BigUint {
        {
            let cache = self.cache.lock().unwrap();
            if let Some(result) = cache.get(&(stone.clone(), splits)) {
                return result.clone();
            }
        }

        let result = if splits == 0 {
            BigUint::one()
        } else if stone.is_zero() {
            self.count_stones(&BigUint::one(), splits - 1)
        } else {
            let s = stone.to_str_radix(10);
            let digits = s.len();

            if digits % 2 == 0 {
                let half = digits / 2;
                let (left_str, right_str) = s.split_at(half);
                let left_stone = BigUint::parse_bytes(left_str.as_bytes(), 10).unwrap();
                let right_stone = BigUint::parse_bytes(right_str.as_bytes(), 10).unwrap();

                let left = self.count_stones(&left_stone, splits - 1);
                let right = self.count_stones(&right_stone, splits - 1);
                &left + &right
            } else {
                let multiplied = stone * 2024u32;
                self.count_stones(&multiplied, splits - 1)
            }
        };

        {
            let mut cache = self.cache.lock().unwrap();
            cache.insert((stone.clone(), splits), result.clone());
        }
        result
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;
    let (_, stones_u128) = parse(&input).map_err(|err| format!("Couldn't parse file: {}", err))?;

    let stones: Vec<BigUint> = stones_u128.into_iter().map(|x| BigUint::from(x)).collect();

    let counter = Arc::new(StoneCounter::new());
    let max_blinks = 5000;

    let results: HashMap<u32, BigUint> = (1..=max_blinks)
        .into_par_iter()
        .map(|blinks| {
            let sum = stones.par_iter()
                .map(|stone| counter.count_stones(stone, blinks))
                .reduce(|| BigUint::zero(), |a, b| a + b);
            (blinks, sum)
        })
        .collect();

    println!("{} blinks: {}", max_blinks, results[&max_blinks]);
    Ok(())
}
