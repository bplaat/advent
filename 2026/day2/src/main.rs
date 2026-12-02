use std::fs;

const COLORS: &str = "roygbv";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))?;
    let mut counts = [0; COLORS.len()];
    let mut current = 0;
    let mut part1 = 0;

    for instruction in input.trim().chars() {
        let next = COLORS
            .find(instruction)
            .ok_or_else(|| format!("Invalid waypoint color: {instruction}"))?;
        part1 += distance(current, next);
        counts[next] += 1;
        current = next;
    }

    let mut part2 = 0;
    current = 0;

    // The furthest move repeats the current color, then favors colors in reverse order.
    for next in std::iter::once(0).chain((1..COLORS.len()).rev()) {
        let count = counts[next];
        if count > 0 {
            part2 += distance(current, next) + (count - 1) * COLORS.len();
            current = next;
        }
    }

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    Ok(())
}

fn distance(current: usize, next: usize) -> usize {
    (next + COLORS.len() - current - 1) % COLORS.len() + 1
}
