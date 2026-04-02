use crate::error::{Error, Result};
use crate::{Transaction, TransactionStatus, TransactionType};
use std::io::{BufRead, BufReader, Read, Write};

pub(crate) fn read_from<R: Read>(reader: &mut R) -> Result<Vec<Transaction>> {
    let reader = BufReader::new(reader);
    let mut builder = RecordBuilder::default();
    let mut records = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();

        if trimmed.is_empty() {
            if let Some(record) = builder.finish()? {
                records.push(record);
            }
            continue;
        }

        if trimmed.starts_with('#') {
            continue;
        }

        let (key, value) = trimmed
            .split_once(':')
            .ok_or_else(|| Error::InvalidRecord(format!("invalid text line '{trimmed}'")))?;
        builder.set_field(key.trim(), value.trim())?;
    }

    if let Some(record) = builder.finish()? {
        records.push(record);
    }

    Ok(records)
}

pub(crate) fn write_to<W: Write>(writer: &mut W, transactions: &[Transaction]) -> Result<()> {
    for (index, transaction) in transactions.iter().enumerate() {
        transaction.validate()?;
        if index > 0 {
            writer.write_all(b"\n")?;
        }

        let description = escape_description(&transaction.description);
        let record = format!(
            "TX_ID: {}\nTX_TYPE: {}\nFROM_USER_ID: {}\nTO_USER_ID: {}\nAMOUNT: {}\nTIMESTAMP: {}\nSTATUS: {}\nDESCRIPTION: \"{}\"\n",
            transaction.tx_id,
            transaction.tx_type.as_str(),
            transaction.from_user_id,
            transaction.to_user_id,
            transaction.amount,
            transaction.timestamp,
            transaction.status.as_str(),
            description
        );
        writer.write_all(record.as_bytes())?;
    }

    Ok(())
}

#[derive(Default)]
struct RecordBuilder {
    tx_id: Option<u64>,
    tx_type: Option<TransactionType>,
    from_user_id: Option<u64>,
    to_user_id: Option<u64>,
    amount: Option<u64>,
    timestamp: Option<u64>,
    status: Option<TransactionStatus>,
    description: Option<String>,
    has_any_field: bool,
}

impl RecordBuilder {
    fn set_field(&mut self, key: &str, value: &str) -> Result<()> {
        match key {
            "TX_ID" => set_once(&mut self.tx_id, "TX_ID", parse_u64("TX_ID", value)?)?,
            "TX_TYPE" => {
                set_once(&mut self.tx_type, "TX_TYPE", TransactionType::parse(value)?)?
            }
            "FROM_USER_ID" => {
                set_once(
                    &mut self.from_user_id,
                    "FROM_USER_ID",
                    parse_u64("FROM_USER_ID", value)?,
                )?
            }
            "TO_USER_ID" => {
                set_once(
                    &mut self.to_user_id,
                    "TO_USER_ID",
                    parse_u64("TO_USER_ID", value)?,
                )?
            }
            "AMOUNT" => set_once(&mut self.amount, "AMOUNT", parse_u64("AMOUNT", value)?)?,
            "TIMESTAMP" => {
                set_once(
                    &mut self.timestamp,
                    "TIMESTAMP",
                    parse_u64("TIMESTAMP", value)?,
                )?
            }
            "STATUS" => set_once(&mut self.status, "STATUS", TransactionStatus::parse(value)?)?,
            "DESCRIPTION" => {
                set_once(
                    &mut self.description,
                    "DESCRIPTION",
                    parse_quoted_description(value)?,
                )?
            }
            _ => return Err(Error::UnknownField(key.to_string())),
        }

        self.has_any_field = true;
        Ok(())
    }

    fn finish(&mut self) -> Result<Option<Transaction>> {
        if !self.has_any_field {
            return Ok(None);
        }

        let record = Transaction {
            tx_id: take_required(&mut self.tx_id, "TX_ID")?,
            tx_type: take_required(&mut self.tx_type, "TX_TYPE")?,
            from_user_id: take_required(&mut self.from_user_id, "FROM_USER_ID")?,
            to_user_id: take_required(&mut self.to_user_id, "TO_USER_ID")?,
            amount: take_required(&mut self.amount, "AMOUNT")?,
            timestamp: take_required(&mut self.timestamp, "TIMESTAMP")?,
            status: take_required(&mut self.status, "STATUS")?,
            description: take_required(&mut self.description, "DESCRIPTION")?,
        };

        record.validate()?;
        self.has_any_field = false;
        Ok(Some(record))
    }
}

fn set_once<T>(slot: &mut Option<T>, field: &'static str, value: T) -> Result<()> {
    if slot.is_some() {
        return Err(Error::DuplicateField(field));
    }

    *slot = Some(value);
    Ok(())
}

fn take_required<T>(slot: &mut Option<T>, field: &'static str) -> Result<T> {
    slot.take().ok_or(Error::MissingField(field))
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
