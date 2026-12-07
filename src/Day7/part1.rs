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

    println!("Resolved so far");
    for (label, point) in resolved.iter() {
        println!("{} - ({},{})", label, point.x, point.y);
    }

    // very lucky early exit
    if resolved.contains_key(&shovel_string) {
        let shovel_pos = &resolved[&shovel_string];
        println!("Shovel pos: {},{}", shovel_pos.x, shovel_pos.y);
        return Ok(());
    }

    let mut unresolved: HashMap<String, Vec<Unresolved>> = HashMap::new();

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

            if unresolved.contains_key(name) {
                for to_insert in unresolved[name] {
                    match to_insert {
                        Unresolved::Relative(delta_point, new_name) => {
                            if !resolved.contains_key(&new_name) {
                                resolved.insert(
                                    new_name,
                                    Point {
                                        x: x + delta_point.x,
                                        y: y + delta_point.y,
                                    },
                                );
                            }
                        }
                        _ => panic!(""),
                    }
                }
            }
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

    println!("Resolved so far");
    for (label, point) in resolved.iter() {
        println!("{} - ({},{})", label, point.x, point.y);
    }

    let half_pattern = regex::Regex::new(r"(\w+) is between (\w+) and (\w+)")?;
    for (_, [name, anchor_1, anchor_2]) in
        half_pattern.captures_iter(&input_text).map(|c| c.extract())
    {
        if resolved.contains_key(anchor_1) && resolved.contains_key(anchor_2) {
            let anchor_1 = resolved[anchor_1].clone();
            let anchor_2 = resolved[anchor_2].clone();

            let x = min(anchor_1.x, anchor_2.x) + (anchor_1.x - anchor_2.x).abs();
            let y = min(anchor_1.y, anchor_2.y) + (anchor_1.y - anchor_2.y).abs();

            resolved.insert(name.to_string(), Point { x, y });

            if unresolved.contains_key(name) {
                let to_insert = &unresolved[name];
                match to_insert {
                    Unresolved::Relative(delta_point, new_name) => {
                        resolved.insert(
                            new_name.to_string(),
                            Point {
                                x: x + delta_point.x,
                                y: y + delta_point.y,
                            },
                        );
                    }
                    Unresolved::Half(other_anchor, new_name) => {
                        if resolved.contains_key(other_anchor) {
                            let other_anchor = &resolved[other_anchor];
                            let new_x = min(other_anchor.x, x) + (other_anchor.x - x).abs();
                            let new_y = min(other_anchor.y, y) + (other_anchor.y - y).abs();
                            resolved.insert(new_name.to_string(), Point { x: new_x, y: new_y });
                            unresolved.remove(name);
                        }
                    }
                }
            }
        } else {
            if !resolved.contains_key(anchor_1) {
                unresolved.insert(
                    anchor_1.to_string(),
                    Unresolved::Half(anchor_2.to_string(), name.to_string()),
                );
            }

            if !resolved.contains_key(anchor_2) {
                unresolved.insert(
                    anchor_2.to_string(),
                    Unresolved::Half(anchor_1.to_string(), name.to_string()),
                );
            }
        }

        // lucky early exit
        if resolved.contains_key(&shovel_string) {
            let shovel_pos = &resolved[&shovel_string];
            println!("Shovel pos: {},{}", shovel_pos.x, shovel_pos.y);
            return Ok(());
        }
    }

    println!("Resolved so far");
    for (label, point) in resolved.iter() {
        println!("{} - ({},{})", label, point.x, point.y);
    }

    Err(Error::msg("SHOVEL never resolved"))
}
