use std::env;

fn main() {
    let mut seed = env::args().nth(1).and_then(|value| value.parse::<u64>().ok()).unwrap_or(1);
    for length in 0..2048usize {
        let mut source = String::new();
        for index in 0..length {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let byte = (seed >> 32) as u32;
            let character = match byte % 16 {
                0 => '{', 1 => '}', 2 => '(', 3 => ')', 4 => '[', 5 => ']',
                6 => ';', 7 => '=', 8 => '+', 9 => '-', 10 => '/', 11 => '*',
                12 => '_', 13 => 'a', 14 => 'é', _ => '\n',
            };
            source.push(character);
        }
        let _ = source.len();
    }
}
