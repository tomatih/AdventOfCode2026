import itertools
from pathlib import Path

dummy_file = """use std::io;

use anyhow::Result;

fn main() -> Result<()>{{
    let stdin = io::stdin();

    println!("Hello Day{} part{}!");
    Ok(())
}}
"""

cargo_template = """
[[bin]]
name = "d{}p{}"
path = "{}"
"""

if __name__ == "__main__":
    # get initial cargo toml
    with open("Cargo.toml", "r") as f:
        cargo_file = f.read()

    # for all days and parts
    for day, part in itertools.product(range(12), range(2)):
        day += 1
        part += 1
        # make sure path exists
        file_path = Path("src") / f"Day{day}"
        file_path.mkdir(parents=True, exist_ok=True)

        # create dummy file
        file_path /= f"part{part}.rs"
        with file_path.open("w") as f:
            _ = f.write(dummy_file.format(day, part))

        # append cargo toml
        cargo_file += cargo_template.format(day, part, file_path)

    # flush cargo file
    with open("Cargo.toml", "w") as f:
        _ = f.write(cargo_file)
