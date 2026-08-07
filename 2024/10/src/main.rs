use std::{collections::HashSet, error::Error, fs};

#[derive(Debug)]
struct Map {
    topo: Vec<Vec<u8>>,
    peaks: HashSet<(usize, usize)>,
}

impl From<&str> for Map {
    fn from(input: &str) -> Self {
        let mut topo = vec![];
        let mut peaks = HashSet::new();

        for (y, line) in input.lines().enumerate() {
            let mut row = vec![];
            for (x, ch) in line.chars().enumerate() {
                let height = ch.to_digit(10).unwrap() as u8;
                row.push(height);
                if height == 9 {
                    peaks.insert((x, y));
                }
            }
            topo.push(row);
        }

        Self {
            topo,
            peaks,
        }
    }
}

impl Map {
    fn start_descent(&self, x: usize, y: usize, height: u8) -> usize {
        if height == 0 {
            if self.topo[y][x] == 0 {
                return 1
            }
            return 0
        }
        let mut result = 0;
        
        if y > 0 && self.topo[y - 1][x] == height - 1 {
            result += self.start_descent(x, y - 1, height - 1);
        }
        if x > 0 && self.topo[y][x - 1] == height - 1 {
            result += self.start_descent(x - 1, y, height - 1);
        }
        if y < self.topo.len() - 1 && self.topo[y + 1][x] == height - 1 {
            result += self.start_descent(x, y + 1, height - 1);
        }
        if x < self.topo[0].len() - 1 && self.topo[y][x + 1] == height - 1 {
            result += self.start_descent(x + 1, y, height - 1);
        }

        result
    }
    fn start_descent_distinct(&self, x: usize, y: usize) -> usize {
        let mut starts = HashSet::new();
        
        if y > 0 && self.topo[y - 1][x] == 8 {
            starts.extend(self.descend_distinct(x, y - 1, 8));
        }
        if x > 0 && self.topo[y][x - 1] == 8 {
            starts.extend(self.descend_distinct(x - 1, y, 8));
        }
        if y < self.topo.len() - 1 && self.topo[y + 1][x] == 8 {
            starts.extend(self.descend_distinct(x, y + 1, 8));
        }
        if x < self.topo[0].len() - 1 && self.topo[y][x + 1] == 8 {
            starts.extend(self.descend_distinct(x + 1, y, 8));
        }

        starts.len()
    }

    fn descend_distinct(&self, x: usize, y: usize, height: u8) -> HashSet<(usize, usize)> {
        if height == 0 {
            if self.topo[y][x] == 0 {
                return [(y, x)].into()
            } else {
                return [].into()
            }
        }

        let mut result = HashSet::new();
        
        if y > 0 && self.topo[y - 1][x] == height - 1 {
            result.extend(self.descend_distinct(x, y - 1, height - 1));
        }
        if x > 0 && self.topo[y][x - 1] == height - 1 {
            result.extend(self.descend_distinct(x - 1, y, height - 1));
        }
        if y < self.topo.len() - 1 && self.topo[y + 1][x] == height - 1 {
            result.extend(self.descend_distinct(x, y + 1, height - 1));
        }
        if x < self.topo[0].len() - 1 && self.topo[y][x + 1] == height - 1 {
            result.extend(self.descend_distinct(x + 1, y, height - 1));
        }

        result
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;

    let map = Map::from(input.as_ref());

    let mut part_one = 0;
    for peak in &map.peaks {
        let new = map.start_descent_distinct(peak.0, peak.1);
        part_one += new;
    }
    println!("Part one: {part_one}");

    let mut part_two = 0;
    for peak in &map.peaks {
        let new = map.start_descent(peak.0, peak.1, 9);
        part_two += new;
    }
    println!("Part two: {part_two}");

    Ok(())
}
