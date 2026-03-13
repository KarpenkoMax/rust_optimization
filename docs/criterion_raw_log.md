# Criterion Raw Log

Сырой вывод `cargo bench --bench criterion`.

```text
sum_even_broken         time:   [7.2371 µs 7.2425 µs 7.2495 µs]
                        change: [+0.3483% +0.4666% +0.5753%] (p = 0.00 < 0.05)
                        Change within noise threshold.

normalize_broken        time:   [131.58 ns 131.76 ns 131.94 ns]
                        change: [-25.900% -25.514% -25.106%] (p = 0.00 < 0.05)
                        Performance has improved.

average_positive_broken time:   [28.950 µs 29.021 µs 29.102 µs]
                        change: [-35.596% -35.438% -35.276%] (p = 0.00 < 0.05)
                        Performance has improved.

slow_fib_broken         time:   [183.97 ps 184.05 ps 184.14 ps]
                        change: [-100.000% -100.000% -100.000%] (p = 0.00 < 0.05)
                        Performance has improved.

slow_fib/slow_fib_35_broken
                        time:   [184.87 ps 184.98 ps 185.09 ps]
                        change: [-100.000% -100.000% -100.000%] (p = 0.00 < 0.05)
                        Performance has improved.

slow_fib/slow_fib_38_broken
                        time:   [184.19 ps 184.35 ps 184.51 ps]
                        change: [-100.000% -100.000% -100.000%] (p = 0.00 < 0.05)
                        Performance has improved.

slow_dedup_broken       time:   [117.77 µs 117.95 µs 118.16 µs]
                        change: [-98.344% -98.340% -98.337%] (p = 0.00 < 0.05)
                        Performance has improved.

slow_dedup_10k_broken   time:   [237.22 µs 237.39 µs 237.59 µs]
                        change: [-99.161% -99.159% -99.158%] (p = 0.00 < 0.05)
                        Performance has improved.
```
