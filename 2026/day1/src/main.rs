use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))?;

    let mut counts = HashMap::new();
    for id in input.split_whitespace() {
        *counts.entry(id.parse::<u64>()?).or_insert(0usize) += 1;
    }

    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
    let part1 = product_of_three(&ranked)?;

    ranked.sort_unstable_by_key(|&(id, count)| (count, id));
    let part2 = product_of_three(&ranked)?;

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    Ok(())
}

fn product_of_three(ranked: &[(u64, usize)]) -> Result<u128, &'static str> {
    ranked
        .get(..3)
        .ok_or("Expected at least three distinct IDs")?
        .iter()
        .try_fold(1u128, |product, &(id, _)| {
            product.checked_mul(u128::from(id))
        })
        .ok_or("ID product exceeds u128")
}
