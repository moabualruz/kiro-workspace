pub mod token {
    const CHARS_PER_TOKEN: f64 = 4.0;

    pub fn estimate(input: &str) -> i64 {
        let length = input.len() as f64;
        (length / CHARS_PER_TOKEN).round().max(0.0) as i64
    }
}
