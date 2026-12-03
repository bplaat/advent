use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))?;
    let (part1, part2) = count_squares(&input);

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    Ok(())
}

fn count_squares(input: &str) -> (usize, usize) {
    let rows: Vec<_> = input.lines().map(str::as_bytes).collect();
    let mut trees = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            if tile == b'#' {
                trees.push((x, y));
            }
        }
    }

    let is_tree = |x: usize, y: usize| rows.get(y).and_then(|row| row.get(x)) == Some(&b'#');
    let mut aligned = 0;
    let mut total = 0;

    for (i, &(x, y)) in trees.iter().enumerate() {
        // Start at the highest corner (leftmost on a tie) and take the rightward edge.
        for &(right_x, right_y) in &trees[i + 1..] {
            let dy = right_y - y;
            if right_x <= x || dy > x {
                continue;
            }

            let dx = right_x - x;
            // Rotating the edge (dx, dy) gives the offset (-dy, dx).
            if is_tree(x - dy, y + dx) && is_tree(right_x - dy, right_y + dx) {
                aligned += usize::from(dy == 0);
                total += 1;
            }
        }
    }

    (aligned, total)
}
