# rust_optimization

Учебный проект по исправлению `broken-app`, проверке корректности и оптимизации горячих участков Rust-кода.

Исправления unsafe кода были сделаны в минималистичном виде (цель избавиться от unsafe не ставилась)

## Что находится в репозитории

- `broken-app` с исправлениями и оптимизациями: текущий репозиторий, история коммитов сохранена
- `reference-app`: эталон для сверки поведения в каталоге [reference-app](reference-app)
- основной рабочий лог: [docs/DEBUGGING_NOTES.md](docs/DEBUGGING_NOTES.md) - там описаны шаги и приведены картинки по flamegraph

## Артефакты к сдаче

### Reference app

- каталог: [reference-app](reference-app)

### Логи и отчеты прогонов

Финальные логи:

- `cargo test`: [artifacts/terminal_logs_final/cargo_test_final.md](artifacts/terminal_logs_final/cargo_test_final.md)
- `cargo +nightly miri test`: [artifacts/terminal_logs_final/miri_final.md](artifacts/terminal_logs_final/miri_final.md)
- `valgrind --leak-check=full --show-leak-kinds=all --trace-children=yes cargo test --tests` (шумный): [artifacts/terminal_logs_final/valgrind_final.md](artifacts/terminal_logs_final/valgrind_final.md)
- `valgrind --leak-check=full --show-leak-kinds=all ./target/debug/demo`: [artifacts/terminal_logs_final/valgrind_demo_final.md](artifacts/terminal_logs_final/valgrind_demo_final.md)
- `ASan`: [artifacts/terminal_logs_final/asan_detects_use_after_free_final.md](artifacts/terminal_logs_final/asan_detects_use_after_free_final.md)
- `TSan race_increment`: [artifacts/terminal_logs_final/tsan_race_increment_final.md](artifacts/terminal_logs_final/tsan_race_increment_final.md)
- `TSan reset_counter`: [artifacts/terminal_logs_final/tsan_reset_counter_final.md](artifacts/terminal_logs_final/tsan_reset_counter_final.md)
- `TSan read_after_sleep`: [artifacts/terminal_logs_final/tsan_read_after_sleep_final.md](artifacts/terminal_logs_final/tsan_read_after_sleep_final.md)

Логи по истории работы:

- каталог: [artifacts/terminal_logs](artifacts/terminal_logs)

### Бенчмарки до/после

Criterion и связанные артефакты:

- baseline raw data: [artifacts/criterion_raw_before](artifacts/criterion_raw_before)
- optimized raw data + HTML report: [artifacts/criterion_after_optimization](artifacts/criterion_after_optimization)
- HTML-отчет после оптимизации: [artifacts/criterion_after_optimization/report/index.html](artifacts/criterion_after_optimization/report/index.html)
- raw console output Criterion: [docs/criterion_raw_log.md](docs/criterion_raw_log.md)

### Профилирование и flamegraph

Baseline flamegraph:

- `slow_fib`: [docs/assets/initial_slow_fib.svg](docs/assets/initial_slow_fib.svg)
- `slow_dedup`: [docs/assets/initial_slow_dedup.svg](docs/assets/initial_slow_dedup.svg)
- `full demo`: [docs/assets/initial_full_demo.svg](docs/assets/initial_full_demo.svg)

Flamegraph после оптимизации:

- `slow_fib`: [docs/assets/flamegraph_fib.svg](docs/assets/flamegraph_fib.svg)
- `slow_dedup`: [docs/assets/flamegraph_dedup.svg](docs/assets/flamegraph_dedup.svg)
- `full demo`: [docs/assets/flamegraph_full_demo.svg](docs/assets/flamegraph_full_demo.svg)

Узкие места и интерпретация flamegraph описаны в [docs/DEBUGGING_NOTES.md](docs/DEBUGGING_NOTES.md).

## Полезные команды

Базовые проверки:

```bash
cargo check
cargo test
cargo +nightly miri test
valgrind --leak-check=full --show-leak-kinds=all --trace-children=yes cargo test --tests
```

Sanitizer'ы:

```bash
RUSTFLAGS="-Zsanitizer=address" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu detects_use_after_free -- --nocapture

RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu race_increment -- --ignored --nocapture
RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu reset_counter_resets_shared_state -- --ignored --nocapture
RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu read_after_sleep_observes_counter_value -- --ignored --nocapture
```

Бенчи:

```bash
cargo bench
```

Concurrency-тесты помечены `#[ignore]`, потому что используют общий глобальный счетчик и запускаются вручную, отдельно от обычного `cargo test`.
