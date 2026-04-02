use std::env;
use std::fs::File;
use std::process::ExitCode;
use std::str::FromStr;
use ypbank_parser::{parse_transactions, write_transactions, DataFormat};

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
    let args = ConverterArgs::parse()?;

    let mut input = File::open(&args.input)
        .map_err(|error| format!("failed to open input file '{}': {error}", args.input))?;
    let records = parse_transactions(&mut input, args.input_format)
        .map_err(|error| format!("failed to parse '{}': {error}", args.input))?;

    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    write_transactions(&mut handle, args.output_format, &records)
        .map_err(|error| format!("failed to write {} output: {error}", args.output_format))?;

    Ok(())
}

struct ConverterArgs {
    input: String,
    input_format: DataFormat,
    output_format: DataFormat,
}

impl ConverterArgs {
    fn parse() -> Result<Self, String> {
        let mut input = None;
        let mut input_format = None;
        let mut output_format = None;

        let mut args = env::args().skip(1);
        println!("args: {:?}", args);
        // args: Skip { iter: Args { inner: ["target/debug/ypbank_converter", "--input", "files/examples/records_example.txt", "--input-format", "text", "--output-format", "csv"] }, n: 1 }
        while let Some(flag) = args.next() {
            match flag.as_str() {
                "--help" | "-h" => return Err(Self::usage().to_string()),
                "--input" => input = Some(next_value(&mut args, &flag, Self::usage())?),
                "--input-format" => {
                    let value = next_value(&mut args, &flag, Self::usage())?;
                    input_format = Some(parse_format(&value, "--input-format")?)
                }
                "--output-format" => {
                    let value = next_value(&mut args, &flag, Self::usage())?;
                    output_format = Some(parse_format(&value, "--output-format")?)
                }
                _ => return Err(format!("unknown argument '{flag}'\n{}", Self::usage())),
            }
        }

        Ok(Self {
            input: input
                .ok_or_else(|| format!("missing required argument '--input'\n{}", Self::usage()))?,
            input_format: input_format.ok_or_else(|| {
                format!("missing required argument '--input-format'\n{}", Self::usage())
            })?,
            output_format: output_format.ok_or_else(|| {
                format!(
                    "missing required argument '--output-format'\n{}",
                    Self::usage()
                )
            })?,
        })
    }

    fn usage() -> &'static str {
        "Usage: ypbank_converter --input <input_file> --input-format <csv|text|binary> --output-format <csv|text|binary>"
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
