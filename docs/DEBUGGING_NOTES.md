# Debugging Notes

Рабочий лог по исправлению `broken-app`, проверке корректности и последующей оптимизации. Файл ведется итеративно: по мере нахождения новых дефектов, исправлений и повторных прогонов сюда добавляются новые записи.

## 1. Контекст

- Проект: `broken-app`
- Цель: исправить дефекты, подтвердить отсутствие UB / утечек / гонок, затем оптимизировать горячие участки.
- Ориентир по поведению: `reference-app`

## 2. Начальные проверки

### Базовый запуск

- `cargo test`
  - результат на старте: `fail`
  - наблюдение: падал `sums_even_numbers`

- `cargo +nightly miri test`
  - результат на старте: `fail`
  - наблюдение: обнаружен UB в `sum_even`

- `valgrind --leak-check=full cargo test --tests`
  - результат на старте: `fail`
  - наблюдение: прогон аварийно завершался на том же дефекте и не дошел до нормальной проверки утечек

### Компиляция

- `cargo check`
  - текущий результат: `ok`
  - примечание: предупреждения компилятора по небезопасным операциям внутри `unsafe fn` устранены

## 3. Журнал исправлений

### Исправление 1: `average_positive`

- Файл: `src/lib.rs`
- Симптом: падал `averages_only_positive`, среднее считалось неверно при наличии неположительных значений
- Причина: усреднение должно учитывать только положительные элементы
- Исправление: функция переписана так, чтобы фильтровать неположительные значения перед вычислением суммы и количества
- Регрессионное покрытие: `averages_only_positive`
- Статус: исправлено

### Исправление 2: off-by-one в `sum_even`

- Файл: `src/lib.rs`
- Симптом: падал `sums_even_numbers`, Miri показывал UB
- Причина: цикл `0..=values.len()` выходил за границы среза
- Исправление: верхняя граница цикла изменена на `0..values.len()`
- Регрессионное покрытие: `sums_even_numbers`
- Статус: исправлено

### Исправление 3: use-after-free в `use_after_free`

- Файл: `src/lib.rs`
- Симптом: Miri падал на `detects_use_after_free` с сообщением о доступе к памяти после освобождения
- Как подтверждено: отдельным тестом `detects_use_after_free`
- Причина: происходило чтение `*raw` после `drop(Box::from_raw(raw))`
- Исправление: чтение значения перенесено до освобождения памяти, повторное разыменование после `drop` убрано
- Регрессионное покрытие: `detects_use_after_free`
- Статус: исправлено

### Исправление 4: `normalize`

- Файл: `src/lib.rs`
- Симптом: исходная реализация некорректно работала с внутренними пробельными символами
- Как подтверждено: тестом `normalize_collapses_internal_whitespace` и сверкой с `reference-app`
- Причина: использовался `replace(' ', "")`, который удалял только обычные пробелы и не нормализовал остальные виды whitespace
- Исправление: функция переписана через `split_whitespace()`, удаление всех видов пробельных символов и приведение результата к нижнему регистру
- Регрессионное покрытие: `normalize_simple`, `normalize_collapses_internal_whitespace`
- Статус: исправлено

### Исправление 5: утечка в `leak_buffer`

- Файл: `src/lib.rs`
- Симптом: `cargo +nightly miri test` завершался ошибкой `memory leaked`
- Как подтверждено: стек Miri вел в `broken_app::leak_buffer`, тест-триггер `counts_non_zero_bytes`
- Причина: владение буфером передавалось через `Box::into_raw`, но память не освобождалась
- Исправление: raw pointer для владения сохранен как `*mut [u8]`, в конце функции владение восстанавливается через `Box::from_raw(...)`
- Регрессионное покрытие поведения: `counts_non_zero_bytes`
- Инструментальное подтверждение устранения утечки: `cargo +nightly miri test`
- Статус: исправлено

### Исправление 6: data race в `concurrency`

- Файл: `src/concurrency.rs`
- Симптом: `ThreadSanitizer` сообщал `data race`, а обычные тесты на concurrency могли возвращать неверные значения
- Как подтверждено:
  - `RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu race_increment -- --nocapture`
  - `RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu reset_counter_resets_shared_state -- --nocapture`
  - `RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu read_after_sleep_observes_counter_value -- --nocapture`
- Причина: общий глобальный счетчик использовался из нескольких потоков без корректной синхронизации
- Исправление: `static mut COUNTER: u64` заменен на `static COUNTER: AtomicU64`, доступ переписан через `load/store/fetch_add` с `Ordering::SeqCst`, лишний `unsafe` убран
- Регрессионное покрытие:
  - `race_increment_is_correct`
  - `reset_counter_resets_shared_state`
  - `read_after_sleep_observes_counter_value`
- Примечание по запуску тестов: concurrency-тесты помечены `#[ignore]`, потому что используют общий глобальный счетчик и предназначены для ручных прогонов / sanitizer-проверок
- Статус: исправлено

## 4. Проверки после исправлений

### После исправления `sum_even`

- `cargo test`
  - результат: `ok` для теста `sums_even_numbers`
  - вывод: дефект с выходом за границы больше не воспроизводится

- `cargo +nightly miri test`
  - результат: дефект в `sum_even` устранен
  - вывод: Miri перешел к следующей проблеме и обнаружил утечку памяти в `leak_buffer`

- `valgrind --leak-check=full cargo test --tests`
  - результат: прогон больше не падает на `sum_even`
  - вывод: дефект в `sum_even` устранен, дальнейшую проверку утечек нужно повторять уже после следующих фиксов

### После исправления `concurrency`

- `cargo test -- --test-threads=1`
  - результат: `ok`
  - вывод: все тесты проходят, если исключить параллельное наложение тестов на общий глобальный счетчик

- `RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu race_increment -- --ignored --nocapture`
  - результат: `ok`
  - вывод: `TSan` больше не сообщает `data race` для `race_increment`

- `RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu reset_counter_resets_shared_state -- --ignored --nocapture`
  - результат: `ok`
  - вывод: `TSan` не сообщает ошибок для сценария со сбросом счетчика

- `RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu read_after_sleep_observes_counter_value -- --ignored --nocapture`
  - результат: `ok`
  - вывод: `TSan` не сообщает ошибок для чтения значения после инкремента

- `RUSTFLAGS="-Zsanitizer=address" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu detects_use_after_free -- --nocapture`
  - результат: `ok`
  - вывод: `ASan` не воспроизводит ошибку памяти после фикса `use_after_free`

## 5. Текущий статус

- `average_positive`: исправлено
- `sum_even`: исправлено
- `use_after_free`: исправлено
- `normalize`: исправлено
- `leak_buffer`: исправлено
- `concurrency`: исправлено
- `cargo check`: проходит
- `cargo test -- --test-threads=1`: проходит
- `cargo +nightly miri test`: проходит
- `TSan` на ключевых concurrency-тестах: проходит
- `ASan` на `detects_use_after_free`: проходит

## 6. Шаг 4. Профилирование

### Flamegraph: `slow_fib`

- **Команда:** `cargo flamegraph --bin demo`
- **Сценарий:** запуск `demo.rs` с `slow_fib(50)` (остальные функции закомментированы)
- **Наблюдение:** `slow_fib` доминирует во времени выполнения из-за экспоненциальной сложности O(2^n)

**Flamegraph:**
![Flamegraph: slow_fib](assets/initial_slow_fib.svg)

### Flamegraph: `slow_dedup`

- **Команда:** `cargo flamegraph --bin demo`
- **Сценарий:** запуск `demo.rs` с `slow_dedup` на 10 000 элементов (остальные функции закомментированы)
- **Наблюдение:** распределение времени внутри `slow_dedup`:

| Функция | % времени | Проблема |
|---------|-----------|----------|
| `sort_unstable` | 36.66% | Сортировка на **каждой** итерации |
| `Iter::next` + `PartialEq::eq` | 63% | Линейный поиск дубликатов |

**Flamegraph:**
![Flamegraph: slow_dedup](assets/initial_slow_dedup.svg)

**Вывод:** `slow_dedup` имеет 2 основных кандидата на оптимизацию:
1. **O(n²)** — линейный поиск дубликатов через перебор `&out`
2. Сортировка после каждой вставки (бесполезно)

А вот участок
```rust
// лишняя копия, хотя можно было пушить значение напрямую
out.push(*v);
```
практически не влияет на производительность (не виден на flamegraph).

### Flamegraph: полный `demo` (с прицелом на `algo.rs`)

**Flamegraph:**
![Flamegraph: полный demo](assets/initial_full_demo.svg)
