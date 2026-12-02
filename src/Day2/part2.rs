use std::io;

use anyhow::Result;

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut input = String::new();
    stdin.read_line(&mut input)?;

    let mut counters = [0u32; 6];

    for waypoint in input.chars().filter(|x| *x != '\n') {
        let next_pos = match waypoint {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Unknown waypoint"),
        };

        counters[next_pos] += 1;
    }

    let distance = counters.iter().sum::<u32>() * 6u32
        - counters
            .map(|x| if x != 0 { 1 } else { 0 })
            .iter()
            .sum::<u32>();

    println!("Distance: {}", distance);
    Ok(())
}
