import sys
import re
import subprocess

if __name__ == "__main__":
    assert len(sys.argv) == 2

    day, part = re.findall(r"Day(\d*)/part([12]).rs", sys.argv[1])[0]

    with open(f"inputs/Day{day}.txt", "r") as f:
        _ = subprocess.run(
            ["cargo", "run", "--bin", f"d{day}p{part}"], check=True, stdin=f
        )
