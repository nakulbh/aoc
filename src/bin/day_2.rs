fn main() {
    println!("{}", {
        let mut current_position: usize = 0;
        let mut total_distance: usize = 0;

        for instruction in include_str!("input").trim().chars() {
            // Convert instruction into its numeric position (r=0, o=1, y=2, g=3, b=4, v=5).
            let numeric_position = match "roygbv".find(instruction) {
                Some(position) => position,
                None => continue,
            };

            let current_color = current_position % 6;
            let mut step = (numeric_position + 6 - current_color) % 6;
            if step == 0 {
                step = 6;
            }
            current_position += step;
            total_distance += step;
        }

        total_distance
    });
}
