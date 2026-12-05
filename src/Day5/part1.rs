use regex::Regex;
use std::{
    collections::HashSet,
    io::{self, Read},
};

use anyhow::Result;

fn main() -> Result<()> {
    // Patterns
    let append_pattern = Regex::new(r"\[(\d+)\]")?;
    let mult_pattern = Regex::new(r"\[\*(\d+)\]")?;
    let div_pattern = Regex::new(r"\[/(\d+)\]")?;
    let replace_pattern = Regex::new(r"\[(\d+)->(\d+)\]")?;
    let octal_pattern = Regex::new(r"\[oct\]")?;
    let backspace_pattern = Regex::new(r"\[bksp\]")?;

    let mut stdin = io::stdin();
    let mut text = String::new();
    stdin.read_to_string(&mut text)?;

    let appends: Vec<char> = append_pattern
        .captures_iter(&text)
        .map(|x| x.extract())
        .map(|(_, [val])| val.parse().unwrap())
        .collect();
    let mults: Vec<u32> = mult_pattern
        .captures_iter(&text)
        .map(|x| x.extract())
        .map(|(_, [val])| val.parse().unwrap())
        .collect();
    let divs: Vec<u32> = div_pattern
        .captures_iter(&text)
        .map(|x| x.extract())
        .map(|(_, [val])| val.parse().unwrap())
        .collect();
    let replacers: Vec<(char, &str)> = replace_pattern
        .captures_iter(&text)
        .map(|x| x.extract())
        .map(|(_, [from, to])| (from.parse().unwrap(), to))
        .collect();
    let oct_present = octal_pattern.is_match(&text);
    let backspace_present = backspace_pattern.is_match(&text);


    let mut options: HashSet<u32> = HashSet::new();

    let mut set_1: HashSet<String> = HashSet::new();
    let mut set_2: HashSet<String> = HashSet::new();

    set_1.insert(String::new());

    for i in 0..3 {
        let (read_set, write_set) = if i % 2 == 0 {
            (&set_1, &mut set_2)
        } else {
            (&set_2, &mut set_1)
        };
        write_set.clear();

        for time in read_set.iter() {
            // from appends (always valid)
            for append in &appends {
                let mut time_clone = time.clone();
                time_clone.push(*append);
                write_set.insert(time_clone);
            }

            // math operations requiring at least a digit
            if time.len() > 0 {
                let val: u32 = time.parse()?;

                for mult in &mults {
                    let new_val = val * mult;
                    write_set.insert(new_val.to_string());
                }

                for div in &divs {
                    let new_val = val / div;
                    write_set.insert(new_val.to_string());
                }

                if oct_present {
                    write_set.insert(format!("{val:o}"));
                }
            }

            // backpace
            if time.len() > 1 && backspace_present {
                let mut time_clone = time.clone();
                time_clone.pop();
                write_set.insert(time_clone);
            }

            // replacer logic
            for (from, to) in &replacers {
                let from = *from;
                if time.contains(from) {
                    write_set.insert(time.replace(from, to));
                }
                // special case for replacing zero on empty string
                if from == '0' && time.len() == 0 {
                    write_set.insert(to.to_string());
                }
            }
        }

        // add all to memory
        for guess in write_set.iter() {
            options.insert(guess.parse().unwrap());
        }
    }

    println!("Sum of all times: {}", options.iter().sum::<u32>());
    Ok(())
}
