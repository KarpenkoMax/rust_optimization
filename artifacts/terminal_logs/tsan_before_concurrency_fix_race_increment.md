Command:

```bash
RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu race_increment -- --nocapture
```


```text
running 1 test
/usr/bin/addr2line: ошибка в DWARF: искажённый раздел номеров строк (неверный номер файла)
==================
WARNING: ThreadSanitizer: data race (pid=76942)
  Read of size 8 at ... by thread T3:
    #0 broken_app::concurrency::race_increment::{closure#0} /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:15

  Previous write of size 8 at ... by thread T2:
    #0 broken_app::concurrency::race_increment::{closure#0} /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:15

SUMMARY: ThreadSanitizer: data race /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:15 in broken_app::concurrency::race_increment::{closure#0}
==================
==================
WARNING: ThreadSanitizer: data race (pid=76942)
  Write of size 8 at ... by thread T3:
    #0 broken_app::concurrency::race_increment::{closure#0} /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:15

  Previous write of size 8 at ... by thread T4:
    #0 broken_app::concurrency::race_increment::{closure#0} /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:15

SUMMARY: ThreadSanitizer: data race /home/mkarpenko/repos/rust-projects/rust_optimization/src/concurrency.rs:15 in broken_app::concurrency::race_increment::{closure#0}
==================
test race_increment_is_correct ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.33s

ThreadSanitizer: reported 2 warnings
error: test failed, to rerun pass `--test integration`

Caused by:
  process didn't exit successfully: `.../integration-... race_increment --nocapture` (exit status: 66)
```
