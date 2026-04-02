#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Парсер и сериализатор финансовых форматов YPBank.
//!
//! Крейт предоставляет общую модель транзакции и независимые от формата
//! функции, которые работают с любым источником чтения и записи,
//! реализующим стандартные трейты `Read` и `Write`.

mod bin_format;
mod csv_format;
mod error;
mod txt_format;

pub use error::{Error, Result};

use std::fmt::{Display, Formatter};
use std::io::{Read, Write};
use std::str::FromStr;

/// Поддерживаемые форматы файлов YPBank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataFormat {
    /// Представление списка транзакций в формате CSV.
    Csv,
    /// Текстовое представление списка транзакций.
    Text,
    /// Бинарное представление списка транзакций.
    Binary,
}

impl DataFormat {
    /// Возвращает имя формата для CLI.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Text => "text",
            Self::Binary => "binary",
        }
    }
}

impl Display for DataFormat {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for DataFormat {
    type Err = Error;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "csv" => Ok(Self::Csv),
            "text" | "txt" => Ok(Self::Text),
            "binary" | "bin" => Ok(Self::Binary),
            _ => Err(Error::UnknownFormat(value.to_string())),
        }
    }
}

/// Одна запись о финансовой транзакции.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    /// Уникальный идентификатор транзакции.
    pub tx_id: u64,
    /// Тип транзакции.
    pub tx_type: TransactionType,
    /// Идентификатор пользователя-отправителя. Для пополнений должен быть `0`.
    pub from_user_id: u64,
    /// Идентификатор пользователя-получателя. Для списаний должен быть `0`.
    pub to_user_id: u64,
    /// Абсолютная сумма транзакции в минимальных единицах валюты.
    pub amount: u64,
    /// Unix timestamp в миллисекундах.
    pub timestamp: u64,
    /// Статус транзакции.
    pub status: TransactionStatus,
    /// Человекочитаемое описание в кодировке UTF-8.
    pub description: String,
}

impl Transaction {
    pub(crate) fn validate(&self) -> Result<()> {
        match self.tx_type {
            TransactionType::Deposit if self.from_user_id != 0 => Err(Error::InvalidRecord(
                "deposit transactions must use FROM_USER_ID = 0".to_string(),
            )),
            TransactionType::Withdrawal if self.to_user_id != 0 => Err(Error::InvalidRecord(
                "withdrawal transactions must use TO_USER_ID = 0".to_string(),
            )),
            TransactionType::Transfer if self.from_user_id == 0 || self.to_user_id == 0 => Err(
                Error::InvalidRecord(
                    "transfer transactions must use non-zero FROM_USER_ID and TO_USER_ID"
                        .to_string(),
                ),
            ),
            _ => Ok(()),
        }
    }
}

/// Поддерживаемые типы транзакций.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionType {
    /// Деньги поступают на пользовательский счёт из системы.
    Deposit,
    /// Деньги переводятся между двумя пользовательскими счетами.
    Transfer,
    /// Деньги списываются с пользовательского счёта в систему.
    Withdrawal,
}

impl TransactionType {
    pub(crate) fn parse(value: &str) -> Result<Self> {
        match value {
            "DEPOSIT" => Ok(Self::Deposit),
            "TRANSFER" => Ok(Self::Transfer),
            "WITHDRAWAL" => Ok(Self::Withdrawal),
            _ => Err(Error::InvalidEnumValue {
                field: "TX_TYPE",
                value: value.to_string(),
            }),
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Deposit => "DEPOSIT",
            Self::Transfer => "TRANSFER",
            Self::Withdrawal => "WITHDRAWAL",
        }
    }

    pub(crate) fn from_bin_code(code: u8) -> Result<Self> {
        match code {
            0 => Ok(Self::Deposit),
            1 => Ok(Self::Transfer),
            2 => Ok(Self::Withdrawal),
            _ => Err(Error::InvalidEnumValue {
                field: "TX_TYPE",
                value: code.to_string(),
            }),
        }
    }

    pub(crate) fn to_bin_code(self) -> u8 {
        match self {
            Self::Deposit => 0,
            Self::Transfer => 1,
            Self::Withdrawal => 2,
        }
    }
}

/// Поддерживаемые статусы обработки транзакций.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionStatus {
    /// Транзакция успешно завершена.
    Success,
    /// Транзакция завершилась ошибкой.
    Failure,
    /// Транзакция всё ещё находится в обработке.
    Pending,
}

impl TransactionStatus {
    pub(crate) fn parse(value: &str) -> Result<Self> {
        match value {
            "SUCCESS" => Ok(Self::Success),
            "FAILURE" => Ok(Self::Failure),
            "PENDING" => Ok(Self::Pending),
            _ => Err(Error::InvalidEnumValue {
                field: "STATUS",
                value: value.to_string(),
            }),
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Success => "SUCCESS",
            Self::Failure => "FAILURE",
            Self::Pending => "PENDING",
        }
    }

    pub(crate) fn from_bin_code(code: u8) -> Result<Self> {
        match code {
            0 => Ok(Self::Success),
            1 => Ok(Self::Failure),
            2 => Ok(Self::Pending),
            _ => Err(Error::InvalidEnumValue {
                field: "STATUS",
                value: code.to_string(),
            }),
        }
    }

    pub(crate) fn to_bin_code(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Failure => 1,
            Self::Pending => 2,
        }
    }
}

/// Парсит записи транзакций из источника чтения в выбранном формате.
pub fn parse_transactions<R: Read>(reader: &mut R, format: DataFormat) -> Result<Vec<Transaction>> {
    match format {
        DataFormat::Csv => csv_format::read_from(reader),
        DataFormat::Text => txt_format::read_from(reader),
        DataFormat::Binary => bin_format::read_from(reader),
    }
}

/// Сериализует записи транзакций в приёмник записи в выбранном формате.
pub fn write_transactions<W: Write>(
    writer: &mut W,
    format: DataFormat,
    transactions: &[Transaction],
) -> Result<()> {
    match format {
        DataFormat::Csv => csv_format::write_to(writer, transactions),
        DataFormat::Text => txt_format::write_to(writer, transactions),
        DataFormat::Binary => bin_format::write_to(writer, transactions),
    }
}

/// Сравнивает два списка транзакций запись за записью.
///
/// Возвращает `Ok(())`, если оба списка содержат одинаковые транзакции
/// в одинаковом порядке. Иначе возвращает ошибку с описанием первого
/// найденного несовпадения.
pub fn compare_transactions(left: &[Transaction], right: &[Transaction]) -> Result<()> {
    let max_len = left.len().max(right.len());

    for index in 0..max_len {
        let left_record = left.get(index).cloned();
        let right_record = right.get(index).cloned();

        if left_record != right_record {
            return Err(Error::TransactionMismatch {
                index,
                left: left_record,
                right: right_record,
            });
        }
    }

    Ok(())
}
