use std::fs;
use std::collections::HashMap;
use std::collections::HashSet;
use multimap::MultiMap;
use std::error::Error;

fn check_page(page: &Vec<i32>, map_set: &HashMap<i32, HashSet<i32>>) -> Option<Vec<i32>> {
        let mut forbidden = HashSet::new();

        for (idx, x) in page.into_iter().enumerate() {
            if forbidden.contains(x) {
                let mut new_page = page.clone();
                for j in 0..idx {
                    let val = page[j];
                    if map_set.contains_key(&val) {
                        let set = map_set.get(&val).unwrap();
                        if set.contains(x) {
                            new_page.swap(j, idx);
                            return Some(new_page);
                        }
                    }
                }
            }
            if map_set.contains_key(&x) {
                let previous = map_set.get(&x)
                                .unwrap();
                forbidden.extend(previous.clone());
            }
        }

        None
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;

    let mut map = MultiMap::new();
    let mut pages = Vec::new();

    for line in input.lines() {
        if line.contains("|") {
            let n: Vec<i32> = line.split("|")
                .map(|s| s.parse::<i32>()
                    .unwrap())
                .collect();

            let (x, y) = (n[0], n[1]);

            map.insert(y, x);
        } else if line.contains(",") {
            let n: Vec<i32> = line.split(",")
                .map(|s| s.parse::<i32>()
                    .unwrap())
                .collect();

            pages.push(n);
        }
    }

    let mut map_set: HashMap<i32, HashSet<i32>> = HashMap::new();
    for (key, values) in map.iter_all() {
        map_set.insert(*key, HashSet::from_iter(values.iter().cloned()));
    }

    let mut part1 = 0;
    
    for page in &pages {
        let mistake = check_page(&page, &map_set);
        if mistake == None {
            let middle_index = page.len() / 2;
            part1 += page[middle_index];
        }
    }

    println!("Part one: {part1}");

    let mut part2 = 0;
    for page in &pages {
        if let Some(new_page) = check_page(&page, &map_set) {
            let mut s = new_page.clone();
            while let Some(x) = check_page(&s, &map_set) {
                s = x.clone();
            }
            dbg!(&s);
            let middle_index = s.len() / 2;
            part2 += s[middle_index];
        }
    }

    println!("Part two: {part2}");
    Ok(())
}
