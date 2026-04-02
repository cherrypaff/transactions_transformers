use std::env;
use std::fs::File;
use std::process::ExitCode;
use std::str::FromStr;
use ypbank_parser::{compare_transactions, parse_transactions, DataFormat};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args = CompareArgs::parse()?;

    let mut file1 = File::open(&args.file1)
        .map_err(|error| format!("failed to open first file '{}': {error}", args.file1))?;
    let mut file2 = File::open(&args.file2)
        .map_err(|error| format!("failed to open second file '{}': {error}", args.file2))?;

    let records1 = parse_transactions(&mut file1, args.format1)
        .map_err(|error| format!("failed to parse '{}': {error}", args.file1))?;
    let records2 = parse_transactions(&mut file2, args.format2)
        .map_err(|error| format!("failed to parse '{}': {error}", args.file2))?;

    compare_transactions(&records1, &records2)
        .map_err(|error| format!("files differ: {error}"))?;

    println!(
        "The transaction records in '{}' and '{}' are identical.",
        args.file1, args.file2
    );
    Ok(())
}

struct CompareArgs {
    file1: String,
    format1: DataFormat,
    file2: String,
    format2: DataFormat,
}

impl CompareArgs {
    fn parse() -> Result<Self, String> {
        let mut file1 = None;
        let mut format1 = None;
        let mut file2 = None;
        let mut format2 = None;

        let mut args = env::args().skip(1);
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--help" | "-h" => return Err(Self::usage().to_string()),
                "--file1" => file1 = Some(next_value(&mut args, &flag, Self::usage())?),
                "--format1" => {
                    let value = next_value(&mut args, &flag, Self::usage())?;
                    format1 = Some(parse_format(&value, "--format1")?)
                }
                "--file2" => file2 = Some(next_value(&mut args, &flag, Self::usage())?),
                "--format2" => {
                    let value = next_value(&mut args, &flag, Self::usage())?;
                    format2 = Some(parse_format(&value, "--format2")?)
                }
                _ => return Err(format!("unknown argument '{flag}'\n{}", Self::usage())),
            }
        }

        Ok(Self {
            file1: file1
                .ok_or_else(|| format!("missing required argument '--file1'\n{}", Self::usage()))?,
            format1: format1.ok_or_else(|| {
                format!("missing required argument '--format1'\n{}", Self::usage())
            })?,
            file2: file2
                .ok_or_else(|| format!("missing required argument '--file2'\n{}", Self::usage()))?,
            format2: format2.ok_or_else(|| {
                format!("missing required argument '--format2'\n{}", Self::usage())
            })?,
        })
    }

    fn usage() -> &'static str {
        "Usage: ypbank_compare --file1 <path> --format1 <csv|text|binary> --file2 <path> --format2 <csv|text|binary>"
    }
}

fn parse_format(value: &str, flag: &str) -> Result<DataFormat, String> {
    DataFormat::from_str(value).map_err(|error| format!("invalid value for {flag}: {error}"))
}

fn next_value(
    args: &mut impl Iterator<Item = String>,
    flag: &str,
    usage: &str,
) -> Result<String, String> {
    args.next()
        .ok_or_else(|| format!("missing value for argument '{flag}'\n{usage}"))
}
