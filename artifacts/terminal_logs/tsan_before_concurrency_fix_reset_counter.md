Command:

```bash
RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu reset_counter_resets_shared_state -- --nocapture
```


```text
warning: unused import: `std::sync::atomic::AtomicU64`
 --> src/concurrency.rs:1:5
  |
1 | use std::sync::atomic::AtomicU64;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^

running 1 test
/usr/bin/addr2line: ошибка в DWARF: искажённый раздел номеров строк (неверный номер файла)
==================
WARNING: ThreadSanitizer: data race (pid=80473)
  Read of size 8 at ... by thread T3:
    #0 broken_app::concurrency::race_increment::{closure#0} /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:18

  Previous write of size 8 at ... by thread T2:
    #0 broken_app::concurrency::race_increment::{closure#0} /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:18

SUMMARY: ThreadSanitizer: data race /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:18 in broken_app::concurrency::race_increment::{closure#0}
==================
test reset_counter_resets_shared_state ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 10 filtered out; finished in 0.33s

ThreadSanitizer: reported 1 warnings
error: test failed, to rerun pass `--test integration`

Caused by:
  process didn't exit successfully: `.../integration-... reset_counter_resets_shared_state --nocapture` (exit status: 66)
```
