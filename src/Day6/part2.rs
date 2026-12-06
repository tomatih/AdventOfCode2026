use std::{
    collections::{HashMap, HashSet},
    io,
};

use anyhow::Result;

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut connections: HashMap<u32, Vec<u32>> = HashMap::new();

    for line in stdin.lines() {
        let line = line?;
        let parts: Vec<_> = line.split('-').collect();
        let base: u32 = parts[0].parse()?;

        if !connections.contains_key(&base) {
            connections.insert(base, Vec::new());
        }

        for target in parts[1].split(',') {
            let target: u32 = target.parse()?;

            if !connections.contains_key(&target) {
                connections.insert(target, Vec::new());
            }

            if let Some(val) = connections.get_mut(&base) {
                val.push(target);
            };

            if let Some(val) = connections.get_mut(&target) {
                val.push(base);
            };
        }
    }

    // config
    const START_POINT: u32 = 7;

    // for search
    let mut visited: HashSet<u32> = HashSet::new();
    visited.insert(7);
    let mut current_border = connections[&START_POINT].clone();

    // distances for triangulation
    let mut distances: [Option<u32>; 3] = [None, None, None];

    // search
    let mut distance = 1;
    loop {
        let mut new_border: Vec<u32> = Vec::new();

        for pos in current_border.iter() {
            let pos = *pos;
            // if encountered a known node
            if pos > 0 && pos < 4 {
                distances[(pos - 1) as usize] = Some(distance);
            }

            // mark as visited
            visited.insert(pos);

            // add to new border
            for child in connections[&pos].iter().filter(|v| !visited.contains(v)) {
                new_border.push(*child);
            }
        }

        // for next iter
        current_border = new_border;
        distance += 1;

        // found all distances
        if distances.iter().all(|v| v.is_some()) {
            break;
        }
    }

    // triangulate position
    // OH I have cartesian distance instead of eucledian distance ...

    println!("Distances: {:?}", distances);
    Ok(())
}
