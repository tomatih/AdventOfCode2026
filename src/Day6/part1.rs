use std::{
    collections::{HashMap, HashSet},
    io,
};

use anyhow::Result;

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in stdin.lines() {
        let line = line?;
        let parts: Vec<_> = line.split('-').collect();
        let base: u32 = parts[0].parse()?;

        if !connections.contains_key(&base) {
            connections.insert(base, HashSet::new());
        }

        for target in parts[1].split(',') {
            let target: u32 = target.parse()?;

            if !connections.contains_key(&target) {
                connections.insert(target, HashSet::new());
            }

            if let Some(val) = connections.get_mut(&base) {
                val.insert(target);
            };

            if let Some(val) = connections.get_mut(&target) {
                val.insert(base);
            };
        }
    }

    let distance = (connections.iter().filter(|(_, c)| c.len() == 3).count() / 4 + 2) / 2;

    let mut corner = connections
        .iter()
        .filter(|(_, c)| c.len() == 2)
        .map(|(v, _)| v)
        .next()
        .unwrap();
    let mut neighbours: Vec<_> = connections[corner].iter().collect();

    for _ in 0..distance {
        // there should always only be 1 shared that isn't the current corner
        corner = connections[neighbours[0]]
            .intersection(&connections[neighbours[1]])
            .filter(|v| *v != corner)
            .next()
            .unwrap();

        // get the other set on neighbours
        neighbours = connections[corner]
            .iter()
            .filter(|v| !neighbours.contains(v))
            .collect();
    }

    println!("Center id {}", corner);
    Ok(())
}
