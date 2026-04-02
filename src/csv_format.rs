use crate::error::{Error, Result};
use crate::{Transaction, TransactionStatus, TransactionType};
use std::io::{BufRead, BufReader, Read, Write};

const CSV_HEADER: &str =
    "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION";

pub(crate) fn read_from<R: Read>(reader: &mut R) -> Result<Vec<Transaction>> {
    let mut reader = BufReader::new(reader);
    let mut first_header = String::new();

    if reader.read_line(&mut first_header)? == 0 {
        return Err(Error::InvalidHeader {
            expected: CSV_HEADER,
            actual: "<empty>".to_string(),
        });
    }

    let header = first_header.trim_end_matches(['\r', '\n']);
    if header != CSV_HEADER {
        return Err(Error::InvalidHeader {
            expected: CSV_HEADER,
            actual: header.to_string(),
        });
    }

    let mut records = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.splitn(8, ',').collect();
        if parts.len() != 8 {
            return Err(Error::InvalidRecord(format!(
                "CSV record must contain 8 columns, got {}",
                parts.len()
            )));
        }

        let record = Transaction {
            tx_id: parse_u64("TX_ID", parts[0])?,
            tx_type: TransactionType::parse(parts[1].trim())?,
            from_user_id: parse_u64("FROM_USER_ID", parts[2])?,
            to_user_id: parse_u64("TO_USER_ID", parts[3])?,
            amount: parse_u64("AMOUNT", parts[4])?,
            timestamp: parse_u64("TIMESTAMP", parts[5])?,
            status: TransactionStatus::parse(parts[6].trim())?,
            description: parse_quoted_description(parts[7])?,
        };
        record.validate()?;
        records.push(record);
    }

    Ok(records)
}

pub(crate) fn write_to<W: Write>(writer: &mut W, transactions: &[Transaction]) -> Result<()> {
    writer.write_all(CSV_HEADER.as_bytes())?;
    writer.write_all(b"\n")?;

    for transaction in transactions {
        transaction.validate()?;
        let description = escape_description(&transaction.description);
        let line = format!(
            "{},{},{},{},{},{},{},\"{}\"\n",
            transaction.tx_id,
            transaction.tx_type.as_str(),
            transaction.from_user_id,
            transaction.to_user_id,
            transaction.amount,
            transaction.timestamp,
            transaction.status.as_str(),
            description
        );
        writer.write_all(line.as_bytes())?;
    }

    Ok(())
}

fn parse_u64(field: &'static str, value: &str) -> Result<u64> {
    value
        .trim()
        .parse::<u64>()
        .map_err(|_| Error::InvalidNumber {
            field,
            value: value.trim().to_string(),
        })
}

fn parse_quoted_description(value: &str) -> Result<String> {
    let value = value.trim();
    if !(value.starts_with('"') && value.ends_with('"') && value.len() >= 2) {
        return Err(Error::InvalidDescription(value.to_string()));
    }

    Ok(value[1..value.len() - 1].replace("\"\"", "\""))
}

fn escape_description(value: &str) -> String {
    value.replace('"', "\"\"")
}
