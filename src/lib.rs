#![doc = include_str!("../README.md")]

mod dinar;
mod error;
mod format;
mod parse;
mod words;

pub use dinar::{Dinar, Rounding};
pub use error::MoneyError;
pub use format::{Format, Group, Locale};
pub use rust_decimal::Decimal;
