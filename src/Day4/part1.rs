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
                            // AAAA - wrong
                            // reset to the whole given sequence being input
                            for j in sequence.len()..i + 1 {
                                sequence =
                                    line.chars().take(j).map(|c| character_decode(c)).collect();

                                //verify
                                for k in 0..i {}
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

        println!("{:10} => {} {:?}", line, sequence.len(), sequence);
        instruction_counter += sequence.len();
    }

    println!("Total instructions: {}", instruction_counter);
    Ok(())
}

// 3 - yes
// 2 - yes
// 5 - borked
// 4 - yes
// 1 - yes
// 1 - yes
