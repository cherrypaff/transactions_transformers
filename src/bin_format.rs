use crate::error::{Error, Result};
use crate::{Transaction, TransactionStatus, TransactionType};
use std::io::{Cursor, Read, Write};

const MAGIC: [u8; 4] = *b"YPBN";
const MIN_RECORD_BODY_SIZE: usize = 46;

pub(crate) fn read_from<R: Read>(reader: &mut R) -> Result<Vec<Transaction>> {
    let mut records = Vec::new();

    loop {
        let Some(magic) = read_magic_or_eof(reader)? else {
            break;
        };

        if magic != MAGIC {
            return Err(Error::InvalidBinaryMagic(magic));
        }

        let record_size = read_u32(reader)? as usize;
        if record_size < MIN_RECORD_BODY_SIZE {
            return Err(Error::InvalidBinaryRecordSize {
                min_size: MIN_RECORD_BODY_SIZE,
                actual_size: record_size,
            });
        }

        let mut body = vec![0_u8; record_size];
        reader.read_exact(&mut body)?;
        records.push(parse_record_body(&body)?);
    }

    Ok(records)
}

pub(crate) fn write_to<W: Write>(writer: &mut W, transactions: &[Transaction]) -> Result<()> {
    for transaction in transactions {
        transaction.validate()?;

        let mut body = Vec::new();
        write_u64(&mut body, transaction.tx_id)?;
        body.write_all(&[transaction.tx_type.to_bin_code()])?;
        write_u64(&mut body, transaction.from_user_id)?;
        write_u64(&mut body, transaction.to_user_id)?;
        write_i64(&mut body, serialize_amount(transaction)?)?;
        write_u64(&mut body, transaction.timestamp)?;
        body.write_all(&[transaction.status.to_bin_code()])?;

        let description_bytes = transaction.description.as_bytes();
        let description_len = u32::try_from(description_bytes.len()).map_err(|_| {
            Error::InvalidRecord("description is too long for binary format".to_string())
        })?;
        write_u32(&mut body, description_len)?;
        body.write_all(description_bytes)?;

        writer.write_all(&MAGIC)?;
        write_u32(
            writer,
            u32::try_from(body.len()).map_err(|_| {
                Error::InvalidRecord("record body is too large for binary format".to_string())
            })?,
        )?;
        writer.write_all(&body)?;
    }

    Ok(())
}

fn parse_record_body(body: &[u8]) -> Result<Transaction> {
    let mut cursor = Cursor::new(body);
    let tx_id = read_u64(&mut cursor)?;
    let tx_type = TransactionType::from_bin_code(read_u8(&mut cursor)?)?;
    let from_user_id = read_u64(&mut cursor)?;
    let to_user_id = read_u64(&mut cursor)?;
    let amount_raw = read_i64(&mut cursor)?;
    let timestamp = read_u64(&mut cursor)?;
    let status = TransactionStatus::from_bin_code(read_u8(&mut cursor)?)?;
    let description_len = read_u32(&mut cursor)? as usize;

    let fixed_size = cursor.position() as usize;
    if body.len() != fixed_size + description_len {
        return Err(Error::InvalidRecord(format!(
            "binary description size mismatch: body has {} trailing bytes, expected {}",
            body.len().saturating_sub(fixed_size),
            description_len
        )));
    }

    let mut description_bytes = vec![0_u8; description_len];
    cursor.read_exact(&mut description_bytes)?;
    let description = String::from_utf8(description_bytes)?;

    let amount = normalize_amount(amount_raw)?;
    let record = Transaction {
        tx_id,
        tx_type,
        from_user_id,
        to_user_id,
        amount,
        timestamp,
        status,
        description,
    };
    record.validate()?;
    Ok(record)
}

fn read_magic_or_eof<R: Read>(reader: &mut R) -> Result<Option<[u8; 4]>> {
    let mut magic = [0_u8; 4];
    let bytes_read = reader.read(&mut magic)?;

    if bytes_read == 0 {
        return Ok(None);
    }

    if bytes_read < 4 {
        reader.read_exact(&mut magic[bytes_read..])?;
    }

    Ok(Some(magic))
}

fn read_u8<R: Read>(reader: &mut R) -> Result<u8> {
    let mut buffer = [0_u8; 1];
    reader.read_exact(&mut buffer)?;
    Ok(buffer[0])
}

fn read_u32<R: Read>(reader: &mut R) -> Result<u32> {
    let mut buffer = [0_u8; 4];
    reader.read_exact(&mut buffer)?;
    Ok(u32::from_be_bytes(buffer))
}

fn read_u64<R: Read>(reader: &mut R) -> Result<u64> {
    let mut buffer = [0_u8; 8];
    reader.read_exact(&mut buffer)?;
    Ok(u64::from_be_bytes(buffer))
}

fn read_i64<R: Read>(reader: &mut R) -> Result<i64> {
    let mut buffer = [0_u8; 8];
    reader.read_exact(&mut buffer)?;
    Ok(i64::from_be_bytes(buffer))
}

fn write_u32<W: Write>(writer: &mut W, value: u32) -> Result<()> {
    writer.write_all(&value.to_be_bytes())?;
    Ok(())
}

fn write_u64<W: Write>(writer: &mut W, value: u64) -> Result<()> {
    writer.write_all(&value.to_be_bytes())?;
    Ok(())
}

fn write_i64<W: Write>(writer: &mut W, value: i64) -> Result<()> {
    writer.write_all(&value.to_be_bytes())?;
    Ok(())
}

fn serialize_amount(transaction: &Transaction) -> Result<i64> {
    let amount = i64::try_from(transaction.amount)
        .map_err(|_| Error::InvalidRecord("amount does not fit into i64".to_string()))?;

    Ok(match transaction.tx_type {
        TransactionType::Withdrawal => -amount,
        TransactionType::Deposit | TransactionType::Transfer => amount,
    })
}

fn normalize_amount(value: i64) -> Result<u64> {
    if value == i64::MIN {
        return Err(Error::InvalidRecord(
            "binary amount cannot be equal to i64::MIN".to_string(),
        ));
    }

    Ok(value.unsigned_abs())
}
