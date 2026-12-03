use std::io;

use anyhow::Result;

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut tree_map: Vec<Vec<bool>> = Vec::new();

    for line in stdin.lines() {
        tree_map.push(line?.chars().map(|x| x == '#').collect());
    }

    let mut square_counter = 0;

    for y in 0..tree_map.len() {
        for x in 0..(tree_map[y].len() - 1) {
            if tree_map[y][x] {
                // for every square check for other trees in row
                let max_dist = std::cmp::min(tree_map.len() - y, tree_map[y].len() - x);
                for d in 1..max_dist {
                    if tree_map[y][x + d] && tree_map[y + d][x] && tree_map[y + d][x + d] {
                        square_counter += 1;
                    }
                }
            }
        }
    }

    println!("Squares {}", square_counter);
    Ok(())
}
