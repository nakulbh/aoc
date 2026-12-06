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

            let mut ranked: Vec<(i64, usize)> = counts.into_iter().collect();

            // Rank by frequency descending (highest count first).
            ranked.sort_by(|a, b| b.1.cmp(&a.1));
            // Three most occurring numbers (the keys, not the counts).
            let most: Vec<i64> = ranked.iter().take(3).map(|(number, _)| *number).collect();

            // Rank by frequency ascending (lowest count first).
            ranked.sort_by(|a, b| a.1.cmp(&b.1));
            // Three least occurring numbers (the keys, not the counts).
            let least: Vec<i64> = ranked.iter().take(3).map(|(number, _)| *number).collect();
            let most_product: i128 = most.iter().copied().map(i128::from).product();
            let least_product: i128 = least.iter().copied().map(i128::from).product();

            format!("{most_product}\n{least_product}")
        }
    );
}
