use std::fs;
use std::path::Path;
use std::error::Error;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Block {
    Free,
    Taken {
        id: usize
    },
}

fn part_one<P>(file_path: P) -> Result<usize, Box<dyn Error>> 
where P: AsRef<Path> {
    let input = fs::read_to_string(file_path)?;

    let mut file_map: Vec<Block> = vec![];
    for (idx, blocks) in input.chars().enumerate() {
        if !blocks.is_digit(10) {
            break;
        }
        let block_count = blocks.to_digit(10).expect("char not a digit");
        if idx % 2 == 0 {
            let id = idx / 2;
            for _ in 0..block_count {
                file_map.push(Block::Taken { id });
            }
        } else {
            for _ in 0..block_count {
                file_map.push(Block::Free);
            }
        }
    }

    let mut r = file_map.len() - 1;
    let mut new_file_map = vec![Block::Free; file_map.len()];

    for l in 0..new_file_map.len() {
        while l < r && file_map[r] == Block::Free {
            r -= 1;
        }
        match file_map[l] {
            Block::Free => {
                new_file_map[l] = file_map[r];
                file_map[r] = Block::Free;
                r -= 1;
            },
            Block::Taken { .. } => {
                new_file_map[l] = file_map[l];
                file_map[l] = Block::Free;
            }
        }
    }

    let mut result = 0;
    for (idx, block) in new_file_map.into_iter().enumerate() {
        match block {
            Block::Taken { id } => result += idx * id,
            _ => {},
        }
    }

    Ok(result)
}

#[derive(Clone, PartialEq, Hash, Eq, Debug, PartialOrd, Ord)]
enum FileMap {
    Empty { size: usize },
    File { id: usize, size: usize },
}

fn part_two<P>(file_path: P) -> Result<usize, Box<dyn Error>> 
where P: AsRef<Path> {
    let input = fs::read_to_string(file_path)?;

    let mut file_map: Vec<FileMap> = vec![];
    for (idx, blocks) in input.chars().enumerate() {
        if !blocks.is_digit(10) {
            break;
        }
        let size = blocks.to_digit(10).expect("char not a digit");
        if size == 0 {
            continue;
        }
        if idx % 2 == 0 {
            let id = idx / 2;
            file_map.push(FileMap::File { id, size: size as usize });
        } else {
            file_map.push(FileMap::Empty { size: size as usize });
        }
    }

    let mut new_file_map = file_map.clone();

    for r in (0..new_file_map.len()).rev() {
        match new_file_map[r] {
            FileMap::File { id: _, size: file_size } => {
                for l in 0..r {
                    match new_file_map[l] {
                        FileMap::Empty { size } if size >= file_size  => {
                            let mut v = vec![new_file_map[r].clone()];
                            let u = vec![FileMap::Empty { size: file_size }];
                            let mut d = 0;
                            if size > file_size {
                                v.push(FileMap::Empty { size: size - file_size });
                                d += 1;
                            }
                            let _: Vec<FileMap> = new_file_map
                                .splice(l..=l, v)
                                .collect();
                            if d == 1 {
                                match new_file_map[l + 1] {
                                    FileMap::Empty { size: s1 } => {
                                        match new_file_map[l + 2] {
                                            FileMap::Empty { size: s2 } => {
                                            let _: Vec<FileMap> = new_file_map
                                                .splice(l+1..=l+2, vec![FileMap::Empty { size: s1 + s2 }])
                                                .collect();
                                            },
                                            _ => {}
                                        }
                                    },
                                    _ => {}
                                }
                            }
                            let _: Vec<FileMap> = new_file_map
                                .splice(r+d..=r+d, u)
                                .collect();

                            break;
                        },
                        _ => {},
                    }
                }
            }
            _ => {},
        }
    }

    let mut idx = 0;
    let mut result = 0;
    for block in new_file_map.into_iter() {
        match block {
            FileMap::File { id, size } => {
                for s in 0..size {
                    result += (idx + s) * id;
                }
                idx += size;
            }
            FileMap::Empty { size } => idx += size,
        }
    }

    Ok(result)
}

fn main() -> Result<(), Box<dyn Error>> {
    let file_name = "input";

    let part_one = part_one(file_name)?;
    println!("Part one: {part_one}");

    let part_two = part_two(file_name)?;
    println!("Part two: {part_two}");

    Ok(())
}
