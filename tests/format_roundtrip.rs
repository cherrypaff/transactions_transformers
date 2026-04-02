use std::fmt::Display;
use std::io::Cursor;
use ypbank_parser::{compare_transactions, parse_transactions, write_transactions, DataFormat};

const CSV_EXAMPLE: &str = include_str!("../files/examples/records_example.csv");
const TEXT_EXAMPLE: &str = include_str!("../files/examples/records_example.txt");

#[test]
fn parses_course_examples_and_matches_across_formats() {
    let mut csv_reader = Cursor::new(CSV_EXAMPLE.as_bytes());
    let csv_records = must_ok(parse_transactions(&mut csv_reader, DataFormat::Csv));

    let mut text_reader = Cursor::new(TEXT_EXAMPLE.as_bytes());
    let text_records = must_ok(parse_transactions(&mut text_reader, DataFormat::Text));

    must_ok(compare_transactions(&csv_records, &text_records));
}

#[test]
fn binary_roundtrip_preserves_transactions() {
    let mut csv_reader = Cursor::new(CSV_EXAMPLE.as_bytes());
    let records = must_ok(parse_transactions(&mut csv_reader, DataFormat::Csv));

    let mut binary = Vec::new();
    must_ok(write_transactions(&mut binary, DataFormat::Binary, &records));

    let mut binary_reader = Cursor::new(binary);
    let parsed_back = must_ok(parse_transactions(&mut binary_reader, DataFormat::Binary));

    must_ok(compare_transactions(&records, &parsed_back));
}

#[test]
fn csv_and_text_serialization_roundtrip() {
    let mut text_reader = Cursor::new(TEXT_EXAMPLE.as_bytes());
    let records = must_ok(parse_transactions(&mut text_reader, DataFormat::Text));

    let mut csv = Vec::new();
    must_ok(write_transactions(&mut csv, DataFormat::Csv, &records));

    let mut csv_reader = Cursor::new(csv);
    let reparsed = must_ok(parse_transactions(&mut csv_reader, DataFormat::Csv));

    must_ok(compare_transactions(&records, &reparsed));
}

fn must_ok<T, E: Display>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("unexpected error: {error}"),
    }
}
