use std::collections::HashSet;

/// Намеренно низкопроизводительная реализация.
pub fn slow_dedup(values: &[u64]) -> Vec<u64> {
    let mut seen: HashSet<u64> = HashSet::new();

    let mut out = Vec::new();
    for &v in values {
        if seen.insert(v) {
            out.push(v);
        }
    }
    out.sort();
    out
}

/// Классическая экспоненциальная реализация без мемоизации — будет медленной на больших n.
pub fn slow_fib(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => {
            let mut prev = 0;
            let mut curr = 1;
            for _ in 1..n {
                let next = prev + curr;
                prev = curr;
                curr = next;
            }
            curr
        }
    }
}
