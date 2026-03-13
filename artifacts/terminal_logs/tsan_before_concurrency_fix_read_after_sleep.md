Command:

```bash
RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu read_after_sleep_observes_counter_value -- --nocapture
```


```text
running 1 test
/usr/bin/addr2line: ошибка в DWARF: искажённый раздел номеров строк (неверный номер файла)
==================
WARNING: ThreadSanitizer: data race
  ...
SUMMARY: ThreadSanitizer: data race /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:18 in broken_app::concurrency::race_increment::{closure#0}
==================
==================
WARNING: ThreadSanitizer: data race
  Write of size 8 at ... by thread T5:
    #0 broken_app::concurrency::race_increment::{closure#0} /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:18

  Previous write of size 8 at ... by thread T4:
    #0 broken_app::concurrency::race_increment::{closure#0} /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:18

SUMMARY: ThreadSanitizer: data race /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:18 in broken_app::concurrency::race_increment::{closure#0}
==================

thread 'read_after_sleep_observes_counter_value' panicked at tests/integration.rs:66:5:
assertion `left == right` failed
  left: 75
 right: 100
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test read_after_sleep_observes_counter_value ... FAILED

failures:

failures:
    read_after_sleep_observes_counter_value

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 10 filtered out; finished in 0.33s

ThreadSanitizer: reported 2 warnings
error: test failed, to rerun pass `--test integration`

Caused by:
  process didn't exit successfully: `.../integration-... read_after_sleep_observes_counter_value --nocapture` (exit status: 66)
```
