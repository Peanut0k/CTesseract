use std::time::{Duration, Instant};

use ct_parser::parse;
use ct_semantics::check;
use ct_source::FileId;

fn sample() -> String {
    let mut source = String::from(
        "fn benchmark() -> i32 {\n let mut x: i32 = 0\n while x < 100 { x = x + 1 }\n if x == 100 { return x } else { return 0 }\n}\n",
    );
    for index in 0..20 {
        source.push_str(&format!(
            "fn generated_{index}(i32 value) -> i32 {{\n let mut result: i32 = value\n result = result + {index}\n return result\n}}\n"
        ));
    }
    source
}

fn median(samples: &mut [Duration]) -> Duration {
    samples.sort_unstable();
    let middle = samples.len() / 2;
    if samples.len() % 2 == 0 {
        (samples[middle - 1] + samples[middle]) / 2
    } else {
        samples[middle]
    }
}

fn run(name: &str, iterations: usize, mut benchmark: impl FnMut()) {
    let mut samples = Vec::with_capacity(5);
    for _ in 0..5 {
        let started = Instant::now();
        for _ in 0..iterations {
            benchmark();
        }
        samples.push(started.elapsed());
    }
    println!(
        "{name}: median {:?} across {iterations} iterations",
        median(&mut samples)
    );
}

fn main() {
    let iterations = std::env::args()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .unwrap_or(100);
    let source = sample();

    run("lexer", iterations, || {
        let _ = ct_lexer::lex(FileId(0), &source);
    });
    run("parser", iterations, || {
        let _ = parse(FileId(0), &source);
    });
    run("frontend", iterations, || {
        let parsed = parse(FileId(0), &source);
        if parsed.diagnostics.is_empty() {
            let _ = check(&parsed.program);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_returns_middle_duration() {
        let mut samples = [
            Duration::from_millis(1),
            Duration::from_millis(3),
            Duration::from_millis(2),
        ];
        assert_eq!(median(&mut samples), Duration::from_millis(2));
    }
}
