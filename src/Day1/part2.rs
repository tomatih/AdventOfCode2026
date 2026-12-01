use std::io;

use anyhow::Result;

fn main() -> Result<()> {
    let stdin = io::stdin();

    const MAX_ID: usize = 1000;

    let mut id_counts = [0u32; MAX_ID];

    for line in stdin.lines() {
        let line = line?;

        let uid: usize = line.parse()?;

        id_counts[uid] += 1;
    }

    let mut sorted: Vec<_> = id_counts.iter().enumerate().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    let solution = sorted
        .iter()
        .filter(|x| *x.1 != 0)
        .take(3)
        .fold(1, |acc, i| acc * i.0);

    println!("Solution: {}", solution);

    Ok(())
}
