use std::{
    cmp::min,
    collections::HashMap,
    io::{self, Read},
};

use anyhow::{Error, Result};

#[derive(Clone)]
struct Point {
    x: i32,
    y: i32,
}

enum Unresolved {
    Relative(Point, String),
    Half(String, String),
}

fn main() -> Result<()> {
    let mut stdin = io::stdin();
    let mut input_text = String::new();
    stdin.read_to_string(&mut input_text)?;

    let shovel_string = String::from("SHOVEL");

    let mut resolved: HashMap<String, Point> = HashMap::new();

    let position_pattern = regex::Regex::new(r"(\w+) is at (\d+),(\d+)")?;
    for (_, [name, x, y]) in position_pattern
        .captures_iter(&input_text)
        .map(|c| c.extract())
    {
        resolved.insert(
            name.to_string(),
            Point {
                x: x.parse()?,
                y: y.parse()?,
            },
        );
    }
    
    // very lucky early exit
    if resolved.contains_key(&shovel_string) {
        let shovel_pos = &resolved[&shovel_string];
        println!("Shovel pos: {},{}", shovel_pos.x, shovel_pos.y);
        return Ok(());
    }

    let mut unresolved: HashMap<String, Vec<Unresolved>> = HashMap::new();
    let mut recently_added: Vec<String> = Vec::new();

    let relative_pattern = regex::Regex::new(r"(\w+) is ([\+-]\d+),([\+-]\d+) from (\w+)")?;
    for (_, [name, dx, dy, target]) in relative_pattern
        .captures_iter(&input_text)
        .map(|c| c.extract())
    {
        if resolved.contains_key(target) {
            let target = &resolved[target];
            let x = target.x + dx.parse::<i32>()?;
            let y = target.y + dy.parse::<i32>()?;
            resolved.insert(name.to_string(), Point { x, y });
            recently_added.push(name.to_string());
        } else {
            if !unresolved.contains_key(target) {
                unresolved.insert(target.to_string(), Vec::new());
            }

            unresolved
                .get_mut(target)
                .unwrap()
                .push(Unresolved::Relative(
                    Point {
                        x: dx.parse()?,
                        y: dy.parse()?,
                    },
                    name.to_string(),
                ));
        }
        // lucky early exit
        if resolved.contains_key(&shovel_string) {
            let shovel_pos = &resolved[&shovel_string];
            println!("Shovel pos: {},{}", shovel_pos.x, shovel_pos.y);
            return Ok(());
        }
    }

    let half_pattern = regex::Regex::new(r"(\w+) is between (\w+) and (\w+)")?;
    for (_, [name, anchor_1, anchor_2]) in
        half_pattern.captures_iter(&input_text).map(|c| c.extract())
    {
        if resolved.contains_key(anchor_1) && resolved.contains_key(anchor_2) {
            let anchor_1 = resolved[anchor_1].clone();
            let anchor_2 = resolved[anchor_2].clone();

            let x = min(anchor_1.x, anchor_2.x) + (anchor_1.x - anchor_2.x).abs() / 2;
            let y = min(anchor_1.y, anchor_2.y) + (anchor_1.y - anchor_2.y).abs() / 2;

            resolved.insert(name.to_string(), Point { x, y });
            recently_added.push(name.to_string());
        } else {
            if !resolved.contains_key(anchor_1) {
                if !unresolved.contains_key(anchor_1) {
                    unresolved.insert(anchor_1.to_string(), Vec::new());
                }

                unresolved
                    .get_mut(anchor_1)
                    .unwrap()
                    .push(Unresolved::Half(anchor_2.to_string(), name.to_string()));
            }

            if !resolved.contains_key(anchor_2) {
                if !unresolved.contains_key(anchor_2) {
                    unresolved.insert(anchor_2.to_string(), Vec::new());
                }

                unresolved
                    .get_mut(anchor_2)
                    .unwrap()
                    .push(Unresolved::Half(anchor_1.to_string(), name.to_string()));
            }
        }

        // lucky early exit
        if resolved.contains_key(&shovel_string) {
            let shovel_pos = &resolved[&shovel_string];
            println!("Shovel pos: {},{}", shovel_pos.x, shovel_pos.y);
            return Ok(());
        }
    }

    while recently_added.len() > 0 {
        let target = recently_added.pop().unwrap();
        let target_pos = resolved[&target].clone();

        if unresolved.contains_key(&target) {
            for to_add in unresolved[&target].iter() {
                match to_add {
                    Unresolved::Relative(delta, label) => {
                        resolved.insert(
                            label.clone(),
                            Point {
                                x: target_pos.x + delta.x,
                                y: target_pos.y + delta.y,
                            },
                        );
                        recently_added.push(label.clone());
                    }
                    Unresolved::Half(other, label) => {
                        if !resolved.contains_key(label) && resolved.contains_key(other) {
                            let other_pos = resolved[other].clone();
                            let new_x = min(other_pos.x, target_pos.x)
                                + (other_pos.x - target_pos.x).abs() / 2;
                            let new_y = min(other_pos.y, target_pos.y)
                                + (other_pos.y - target_pos.y).abs() / 2;
                            resolved.insert(label.clone(), Point { x: new_x, y: new_y });
                            recently_added.push(label.clone());
                        }
                    }
                }
            }
        }

        // lucky early exit
        if resolved.contains_key(&shovel_string) {
            let shovel_pos = &resolved[&shovel_string];
            println!("Shovel pos: {},{}", shovel_pos.x, shovel_pos.y);
            return Ok(());
        }
    }

    Err(Error::msg("SHOVEL never resolved"))
}
