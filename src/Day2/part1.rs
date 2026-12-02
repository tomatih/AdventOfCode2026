use std::io;

use anyhow::Result;

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut input = String::new();
    stdin.read_line(&mut input)?;

    let mut current_pos = 0;
    let mut distance_traveled = 0;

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

        distance_traveled += next_pos - current_pos;
        if next_pos <= current_pos {
            distance_traveled += 6;
        }

        current_pos = next_pos;
    }

    println!("Distance: {}", distance_traveled);

    Ok(())
}
