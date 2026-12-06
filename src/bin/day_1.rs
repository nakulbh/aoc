fn main() {
    println!(
        "{}",
        {
            // Count how many times each number appears in the input file.
            let mut counts = std::collections::HashMap::<i64, usize>::new();
            for line in include_str!("input").lines() {
                if let Ok(number) = line.trim().parse::<i64>() {
                    *counts.entry(number).or_insert(0) += 1;
                }
            }

            // Rank numbers by frequency only (highest count first).
            let mut ranked: Vec<(i64, usize)> = counts.into_iter().collect();
            ranked.sort_by(|a, b| b.1.cmp(&a.1));

            // Multiply the three most occurring numbers (the keys, not the counts).
            ranked
                .into_iter()
                .take(3)
                .map(|(number, _)| i128::from(number))
                .product::<i128>()
        }
    );
}
