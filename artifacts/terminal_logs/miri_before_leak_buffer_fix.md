Command:

```bash
cargo +nightly miri test
```

```text
   Compiling broken-app v0.1.0 (/home/mkarpenko/repos/rust-projects/rust_optimization)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
     Running unittests src/lib.rs (target/miri/x86_64-unknown-linux-gnu/debug/deps/broken_app-8710f211e5fc635a)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running unittests src/bin/demo.rs (target/miri/x86_64-unknown-linux-gnu/debug/deps/demo-877f2d04eadb8ffe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/integration.rs (target/miri/x86_64-unknown-linux-gnu/debug/deps/integration-2e7be9085bf6b1f8)

running 8 tests
test averages_only_positive ... ok
test counts_non_zero_bytes ... ok
test dedup_preserves_uniques ... ok
test detects_use_after_free ... ok
test fib_small_numbers ... ok
test normalize_collapses_internal_whitespace ... ok
test normalize_simple ... ok
test sums_even_numbers ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.94s

error: memory leaked: alloc44583 (Rust heap, size: 5, align: 1), allocated here:
   --> /home/mkarpenko/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:465:41
    |
465 |             AllocInit::Uninitialized => alloc.allocate(layout),
    |                                         ^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: stack backtrace:
            0: alloc::raw_vec::RawVecInner::try_allocate_in
                at .../alloc/src/raw_vec/mod.rs:465:41: 465:63
            1: alloc::raw_vec::RawVecInner::with_capacity_in
                at .../alloc/src/raw_vec/mod.rs:434:15: 434:92
            2: alloc::raw_vec::RawVec::<u8>::with_capacity_in
                at .../alloc/src/raw_vec/mod.rs:177:20: 177:77
            3: std::vec::Vec::<u8>::with_capacity_in
                at .../alloc/src/vec/mod.rs:969:20: 969:61
            4: <u8 as std::slice::<impl [T]>::to_vec_in::ConvertVec>::to_vec::<std::alloc::Global>
                at .../alloc/src/slice.rs:448:29: 448:62
            5: std::slice::<impl [u8]>::to_vec_in::<std::alloc::Global>
                at .../alloc/src/slice.rs:400:16: 400:38
            6: std::slice::<impl [u8]>::to_vec
                at .../alloc/src/slice.rs:376:9: 376:31
            7: broken_app::leak_buffer
                at src/lib.rs:24:17: 24:31
            8: counts_non_zero_bytes
                at tests/integration.rs:13:16: 13:34
            9: counts_non_zero_bytes::{closure#0}
                at tests/integration.rs:11:27: 11:27

note: some details are omitted, run with `MIRIFLAGS=-Zmiri-backtrace=full` for a verbose backtrace

note: set `MIRIFLAGS=-Zmiri-ignore-leaks` to disable this check

error: aborting due to 1 previous error

error: test failed, to rerun pass `--test integration`

Caused by:
  process didn't exit successfully: `/home/mkarpenko/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo-miri runner .../target/miri/.../integration-...` (exit status: 1)
note: test exited abnormally; to see the full output pass --no-capture to the harness.
```
