use crate::Transaction;
use std::fmt::{Display, Formatter};

/// Удобный псевдоним для результата, используемого в крейте парсера.
pub type Result<T> = std::result::Result<T, Error>;

/// Тип ошибок, используемый при парсинге, сериализации и сравнении.
#[derive(Debug)]
pub enum Error {
    /// Ошибка операции ввода-вывода.
    Io(std::io::Error),
    /// Не удалось декодировать строку в UTF-8.
    Utf8(std::string::FromUtf8Error),
    /// Переданное имя формата не поддерживается.
    UnknownFormat(String),
    /// Заголовок входных данных не совпал с ожидаемым.
    InvalidHeader {
        /// Ожидаемое значение заголовка.
        expected: &'static str,
        /// Фактическое значение заголовка.
        actual: String,
    },
    /// В записи отсутствует обязательное поле.
    MissingField(&'static str),
    /// Поле повторяется в записи, где оно должно встречаться ровно один раз.
    DuplicateField(&'static str),
    /// Во входных данных содержится неподдерживаемое имя поля.
    UnknownField(String),
    /// Значение поля не удалось разобрать как число.
    InvalidNumber {
        /// Имя поля.
        field: &'static str,
        /// Исходное значение, полученное из входных данных.
        value: String,
    },
    /// Значение поля не удалось разобрать как элемент перечисления.
    InvalidEnumValue {
        /// Имя поля.
        field: &'static str,
        /// Исходное значение, полученное из входных данных.
        value: String,
    },
    /// Поле описания содержит некорректные кавычки.
    InvalidDescription(String),
    /// Запись не удовлетворяет ограничениям формата.
    InvalidRecord(String),
    /// Бинарные данные содержат неверную magic-последовательность.
    InvalidBinaryMagic([u8; 4]),
    /// Некорректный размер бинарной записи.
    InvalidBinaryRecordSize {
        /// Минимально допустимый размер тела записи.
        min_size: usize,
        /// Фактический размер, прочитанный из входных данных.
        actual_size: usize,
    },
    /// При сравнении обнаружено различие между транзакциями.
    TransactionMismatch {
        /// Индекс несовпавшей записи, начиная с нуля.
        index: usize,
        /// Транзакция из первого входного набора данных.
        left: Option<Transaction>,
        /// Транзакция из второго входного набора данных.
        right: Option<Transaction>,
    },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Utf8(err) => write!(f, "UTF-8 decoding error: {err}"),
            Self::UnknownFormat(value) => write!(
                f,
                "unknown format '{value}', expected one of: csv, text, binary"
            ),
            Self::InvalidHeader { expected, actual } => {
                write!(f, "invalid header: expected '{expected}', got '{actual}'")
            }
            Self::MissingField(field) => write!(f, "missing required field '{field}'"),
            Self::DuplicateField(field) => write!(f, "duplicate field '{field}'"),
            Self::UnknownField(field) => write!(f, "unknown field '{field}'"),
            Self::InvalidNumber { field, value } => {
                write!(f, "invalid numeric value '{value}' for field '{field}'")
            }
            Self::InvalidEnumValue { field, value } => {
                write!(f, "invalid value '{value}' for field '{field}'")
            }
            Self::InvalidDescription(value) => write!(f, "invalid description field: {value}"),
            Self::InvalidRecord(message) => write!(f, "invalid transaction record: {message}"),
            Self::InvalidBinaryMagic(value) => write!(
                f,
                "invalid binary magic: expected 'YPBN', got bytes {:02X?}",
                value
            ),
            Self::InvalidBinaryRecordSize {
                min_size,
                actual_size,
            } => write!(
                f,
                "invalid binary record size: expected at least {min_size} bytes, got {actual_size}"
            ),
            Self::TransactionMismatch { index, left, right } => {
                write!(
                    f,
                    "transactions differ at index {index}: left={left:?}, right={right:?}"
                )
            }
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<std::string::FromUtf8Error> for Error {
    fn from(value: std::string::FromUtf8Error) -> Self {
        Self::Utf8(value)
    }
}
