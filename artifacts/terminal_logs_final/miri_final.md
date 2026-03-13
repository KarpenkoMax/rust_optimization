Command:

```bash
cargo +nightly miri test
```

```text
Compiling broken-app v0.1.0 (/home/mkarpenko/repos/rust-projects/rust_optimization)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.10s
     Running unittests src/lib.rs (target/miri/x86_64-unknown-linux-gnu/debug/deps/broken_app-278cc9ac7f7cd46d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running unittests src/bin/demo.rs (target/miri/x86_64-unknown-linux-gnu/debug/deps/demo-b779158de902388b)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/integration.rs (target/miri/x86_64-unknown-linux-gnu/debug/deps/integration-2638644b9d37d372)

running 11 tests
test averages_only_positive ... ok
test counts_non_zero_bytes ... ok
test dedup_preserves_uniques ... ok
test detects_use_after_free ... ok
test fib_small_numbers ... ok
test normalize_collapses_internal_whitespace ... ok
test normalize_simple ... ok
test race_increment_is_correct ... ignored, run manually; uses shared global counter and is primarily intended for TSan checks
test read_after_sleep_observes_counter_value ... ignored, run manually; uses shared global counter and is primarily intended for TSan checks
test reset_counter_resets_shared_state ... ignored, run manually; uses shared global counter and is primarily intended for TSan checks
test sums_even_numbers ... ok

test result: ok. 8 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 1.24s

   Doc-tests broken_app

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
