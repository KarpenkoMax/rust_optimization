Command:

```bash
cargo +nightly miri test detects_use_after_free -- --ignored --nocapture
```


```text
test detects_use_after_free ... error: Undefined Behavior: memory access failed: alloc41102 has been freed, so this pointer is dangling
  --> src/lib.rs:74:15
   |
74 |         val + *raw
   |               ^^^^ Undefined Behavior occurred here
   |
   = help: this indicates a bug in the program: it performed an invalid operation, and caused Undefined Behavior
   = help: see https://doc.rust-lang.org/nightly/reference/behavior-considered-undefined.html for further information
help: alloc41102 was allocated here:
  --> src/lib.rs:68:13
   |
68 |     let b = Box::new(42_i32);
help: alloc41102 was deallocated here:
  --> src/lib.rs:73:9
   |
73 |         drop(Box::from_raw(raw));
   = note: this is on thread `detects_use_aft`
   = note: stack backtrace:
           0: broken_app::use_after_free
               at src/lib.rs:74:15: 74:19
           1: detects_use_after_free
               at tests/integration.rs:42:22: 42:38
           2: detects_use_after_free::{closure#0}
               at tests/integration.rs:41:28: 41:28

note: some details are omitted, run with `MIRIFLAGS=-Zmiri-backtrace=full` for a verbose backtrace

error: aborting due to 1 previous error

error: test failed, to rerun pass `--test integration`
```
