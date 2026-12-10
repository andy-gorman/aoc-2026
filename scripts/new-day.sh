#!/usr/bin/env bash
# Scaffold a new puzzle day. Usage: scripts/new-day.sh <day>
set -euo pipefail

if [[ $# -ne 1 || ! $1 =~ ^[0-9]{1,2}$ ]] || (( 10#$1 < 1 || 10#$1 > 25 )); then
    echo "usage: $0 <day 1-25>" >&2
    exit 1
fi

cd "$(dirname "$0")/.."

day=$((10#$1))
mod=$(printf 'day%02d' "$day")

for f in "src/$mod.rs" "tests/$mod.rs"; do
    if [[ -e $f ]]; then
        echo "$f already exists, nothing changed" >&2
        exit 1
    fi
done

cat > "src/$mod.rs" <<EOF
pub fn part1(_input: &str) -> usize {
    0
}

pub fn part2(_input: &str) -> usize {
    0
}
EOF

cat > "tests/$mod.rs" <<EOF
use aoc2026::$mod::{part1, part2};

const EXAMPLE: &str = "";

#[test]
#[ignore = "fill in example input and expected answer"]
fn part1_example() {
    assert_eq!(part1(EXAMPLE), 0);
}

#[test]
#[ignore = "fill in example input and expected answer"]
fn part2_example() {
    assert_eq!(part2(EXAMPLE), 0);
}
EOF

# Add the module after the last `pub mod` line in lib.rs.
awk -v line="pub mod $mod;" '
    { lines[NR] = $0 }
    /^pub mod day/ { last = NR }
    END { for (i = 1; i <= NR; i++) { print lines[i]; if (i == last) print line } }
' src/lib.rs > src/lib.rs.tmp && mv src/lib.rs.tmp src/lib.rs

# Add the match arm just above the catch-all in main.rs.
awk -v arm="        $day => run!($mod)," '
    /^        _ => \{$/ { print arm }
    { print }
' src/main.rs > src/main.rs.tmp && mv src/main.rs.tmp src/main.rs

mkdir -p inputs
touch "inputs/$mod.txt"

if ! grep -q "^pub mod $mod;" src/lib.rs || ! grep -q "run!($mod)" src/main.rs; then
    echo "could not register $mod; check src/lib.rs and src/main.rs" >&2
    exit 1
fi

echo "created src/$mod.rs, tests/$mod.rs and inputs/$mod.txt"
