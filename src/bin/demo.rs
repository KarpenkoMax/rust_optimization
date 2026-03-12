use broken_app::{algo, average_positive, leak_buffer, normalize, sum_even};

fn main() {
    let nums = [-5, 5, 15];
    println!("avg positive: {}", (average_positive(&nums)));

    let nums = [1, 2, 3, 4];
    println!("sum_even: {}", sum_even(&nums));

    let data = [1_u8, 0, 2, 3];
    println!("non-zero bytes: {}", leak_buffer(&data));

    let text = " Hello World ";
    println!("normalize: {}", normalize(text));

    let fib = algo::slow_fib(38);
    println!("fib(38): {}", fib);

    let dedup_data: Vec<u64> = (0..10_000).flat_map(|n| [n, n]).collect();
    let uniq = algo::slow_dedup(&dedup_data);
    println!("dedup: {:?}", uniq);
}
