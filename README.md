# YPBank Parser, Converter and Comparer

Проект `my-system` состоит из трех target'ов:

- `ypbank_parser` — библиотека с парсингом, сериализацией и сравнением транзакций.
- `ypbank_converter` — консольное приложение для конвертации файлов между форматами.
- `ypbank_compare` — консольное приложение для сравнения двух файлов с транзакциями.

Поддерживаемые форматы:

- `csv`
- `text`
- `binary`

## Структура проекта

```text
my-system/
├── Cargo.toml
├── README.md
├── files/
│   └── examples/
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── csv_format.rs
│   ├── txt_format.rs
│   ├── bin_format.rs
│   ├── main.rs
│   └── bin/
│       └── comparer.rs
└── tests/
    └── format_roundtrip.rs
```

## Как запустить библиотеку `ypbank_parser`

Библиотека не запускается как отдельное CLI-приложение, но для нее можно:

Собрать библиотеку:

```bash
cargo build
```

Запустить тесты:

```bash
cargo test
```

Сгенерировать документацию:

```bash
cargo doc --no-deps --open
```

Если хотите использовать библиотеку из кода, импортируйте публичные элементы из `ypbank_parser`, например:

```rust
use ypbank_parser::{parse_transactions, write_transactions, DataFormat};
```

## Как запустить `ypbank_converter`

Конвертер читает входной файл, парсит его в одном формате и пишет результат в `stdout` в другом формате.

Общий вид команды:

```bash
cargo run --bin ypbank_converter -- \
  --input <input_file> \
  --input-format <csv|text|binary> \
  --output-format <csv|text|binary>
```

Примеры:

Конвертация `csv -> text`:

```bash
cargo run --bin ypbank_converter -- \
  --input files/examples/records_example.csv \
  --input-format csv \
  --output-format text
```

Конвертация `csv -> binary` в файл:

```bash
cargo run --bin ypbank_converter -- \
  --input files/examples/records_example.csv \
  --input-format csv \
  --output-format binary \
  > output.bin
```

Конвертация `text -> csv`:

```bash
cargo run --bin ypbank_converter -- \
  --input files/examples/records_example.txt \
  --input-format text \
  --output-format csv
```

## Как запустить `ypbank_compare`

Comparer читает два файла в любых поддерживаемых форматах и сравнивает записи по порядку.

Общий вид команды:

```bash
cargo run --bin ypbank_compare -- \
  --file1 <path> \
  --format1 <csv|text|binary> \
  --file2 <path> \
  --format2 <csv|text|binary>
```

Примеры:

Сравнение `csv` и `text`:

```bash
cargo run --bin ypbank_compare -- \
  --file1 files/examples/records_example.csv \
  --format1 csv \
  --file2 files/examples/records_example.txt \
  --format2 text
```

Сравнение бинарного файла и `csv`:

```bash
cargo run --bin ypbank_compare -- \
  --file1 output.bin \
  --format1 binary \
  --file2 files/examples/records_example.csv \
  --format2 csv
```

При совпадении данных программа выводит:

```text
The transaction records in 'file1' and 'file2' are identical.
```

Если записи отличаются, приложение завершится с ошибкой и покажет индекс первой несовпавшей транзакции.

## Полезные команды

Проверить, что проект собирается и тесты проходят:

```bash
cargo test
```

Собрать релизную версию:

```bash
cargo build --release
```
