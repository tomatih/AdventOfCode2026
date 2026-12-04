use std::io;

use anyhow::Result;

fn character_decode(c: char) -> Option<u32> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        '?' => None,
        _ => panic!("Unknown waypoint"),
    }
}

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut sequence: Vec<Option<u32>> = Vec::new();
    let mut instruction_counter = 0;
    for line in stdin.lines() {
        let line = line?;
        sequence.clear();

        for (i, c) in line.char_indices() {
            let new_char = character_decode(c);

            // need at lest 1 instruction (and prevent modulo err)
            if i == 0 {
                sequence.push(new_char);
            }
            //check if the character matches the current sequence
            // wildcard would match anyway
            else if let Some(new_char_val) = new_char {
                let sequence_i = i % sequence.len();
                let guess = sequence[sequence_i];

                // if guess isn't wildcard
                if let Some(guess_val) = guess {
                    // prediction mismatch
                    if guess_val != new_char_val {
                        // can safely append
                        if i == sequence.len() {
                            sequence.push(new_char);
                        } else {
                            // reset to the whole given sequence being input
                            for attempt_len in sequence.len()..=i + 1 {
                                sequence = line
                                    .chars()
                                    .take(attempt_len)
                                    .map(|c| character_decode(c))
                                    .collect();

                                //verify if shorter expansion can be used
                                let mut ok = true;
                                for k in 0..=i {
                                    let seq_k = k % sequence.iter().len();
                                    let s_item = sequence[seq_k];
                                    let l_item = character_decode(line.chars().nth(k).unwrap());

                                    // if line item is wildcard can't invalidate
                                    if let Some(l_item_v) = l_item {
                                        if let Some(s_item_v) = s_item {
                                            if s_item_v != l_item_v {
                                                ok = false;
                                            }
                                        } else {
                                            sequence[seq_k] = l_item;
                                        }
                                    }
                                }
                                if ok {
                                    break;
                                }
                            }
                        }
                    }
                }
                // wildcard needs to be locked down to this character
                // this should be safe as it would mean nothing before locked it down
                else {
                    sequence[sequence_i] = new_char;
                }
            }
        }
        instruction_counter += sequence.len();
    }

    println!("Total instructions: {}", instruction_counter);
    Ok(())
}
