use std::fs;
use std::collections::HashSet;
use std::collections::HashMap;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input")?;

    let flat_input = input.chars()
        .filter(|c| *c != '\n')
        .collect::<String>();
    let line_len = input.split('\n').next().unwrap().len();

    let mut antennas: HashMap<char, Vec<usize>> = HashMap::new();    
    let mut antinodes: HashSet<usize> = HashSet::new();

    flat_input.chars()
        .enumerate()
        .filter(|(_, ch)| *ch != '.')
        .for_each(|(idx, ch)| {
            antennas.entry(ch)
                .or_default()
                .iter()
                .map(|idx_prev| (idx_prev, idx, idx - idx_prev))
                .flat_map(|(i1, i2, d)| vec![(i1, i2, i2.checked_sub(2 * d)), (i1, i2, Some(i2 + d))])
                .filter_map(|t| match t {
                    (i1, i2, Some(an)) => Some((i1, i2, an)),
                    _ => None
                })
                .filter(|(_, _, an)| *an < flat_input.len())
                .filter(|(i1, i2, an)| {
                    let i1_line = *i1 / line_len;
                    let i2_line = i2 / line_len;
                    let an_line = an / line_len;
                   (i1_line != i2_line && an_line != i1_line && an_line != i2_line) ||
                   (i1_line == an_line && an_line == i2_line)
                })
                .for_each(|(_, _, an)| { antinodes.insert(an); });

            antennas.entry(ch)
                .or_default()
                .push(idx);
        });

    println!("{}", input);
    for idx in 0..flat_input.len() {
        if idx % line_len == 0 {
            println!();
        }
        if antinodes.contains(&idx) {
            print!("#");
        } else {
            print!(".");
        }
    }
    println!();

    let part_one = antinodes.len();
    println!("Part one: {part_one}");


    Ok(())
}
