//! An exact Algerian Dinar (DZD) money type.

mod dinar;
mod error;
mod format;
mod parse;

pub use dinar::{Dinar, Rounding};
pub use error::MoneyError;
pub use format::{Format, Locale};
pub use rust_decimal::Decimal;
