use core::fmt;

use crate::Dinar;

/// Whose separators and currency symbol to write. Digits are Western in both, as in Algeria.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Locale {
    /// `1 234,56 DA`
    #[default]
    Fr,
    /// `1.234,56 دج`
    Ar,
}

/// The sign between groups of three digits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Group {
    /// The one of the locale: a narrow no-break space in French, a full stop in Arabic.
    #[default]
    OfLocale,
    /// `1 234,56` in both languages, for a page that holds the two.
    NarrowSpace,
    /// `1.234,56` in both languages.
    FullStop,
}

/// How [`Dinar::format`] writes an amount. The default is French with the symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Format {
    /// Whose separators and symbol.
    pub locale: Locale,
    /// Whether the currency symbol follows the number.
    pub symbol: bool,
    /// Between the thousands.
    pub group: Group,
}

impl Default for Format {
    fn default() -> Self {
        Self {
            locale: Locale::Fr,
            symbol: true,
            group: Group::OfLocale,
        }
    }
}

// The code points of Unicode CLDR for fr-DZ and ar-DZ, written here so that the output does not
// depend on the system.
const NO_BREAK_SPACE: char = '\u{a0}';
const NARROW_NO_BREAK_SPACE: char = '\u{202f}';
const LEFT_TO_RIGHT_MARK: char = '\u{200e}';

pub(crate) fn write(amount: Dinar, format: Format, out: &mut impl fmt::Write) -> fmt::Result {
    let (group, symbol) = match format.locale {
        Locale::Fr => (NARROW_NO_BREAK_SPACE, "DA"),
        Locale::Ar => ('.', "دج"),
    };
    let group = match format.group {
        Group::OfLocale => group,
        Group::NarrowSpace => NARROW_NO_BREAK_SPACE,
        Group::FullStop => '.',
    };
    if amount.is_negative() {
        if format.locale == Locale::Ar {
            out.write_char(LEFT_TO_RIGHT_MARK)?;
        }
        out.write_char('-')?;
    }
    let centimes = amount.centimes().unsigned_abs();
    let dinars = (centimes / 100).to_string();
    for (at, digit) in dinars.char_indices() {
        if at > 0 && (dinars.len() - at) % 3 == 0 {
            out.write_char(group)?;
        }
        out.write_char(digit)?;
    }
    write!(out, ",{:02}", centimes % 100)?;
    if format.symbol {
        write!(out, "{NO_BREAK_SPACE}{symbol}")?;
    }
    Ok(())
}

pub(crate) fn decimal_string(amount: Dinar) -> String {
    let sign = if amount.is_negative() { "-" } else { "" };
    let centimes = amount.centimes().unsigned_abs();
    format!("{sign}{}.{:02}", centimes / 100, centimes % 100)
}
