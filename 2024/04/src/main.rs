use std::fs;
use std::error::Error;

type Line = Vec<u8>;
type Text = Vec<Line>;

fn main() -> Result<(), Box<dyn Error>>{
    let mut file = fs::read_to_string("sample")?;


    let mut text: Text = Vec::new();

    for (index, line) in file.lines().enumerate() {
        text.push(Vec::new());
        for ch in line.as_bytes() {
            text[index].push(*ch);
        }
    }

    for line in &text {
        dbg!(line);
    }

    Ok(())
}
