use crate::{Dinar, MoneyError};

const CURRENCY: [&str; 6] = ["dzd", "dinars", "dinar", "da", "دينار", "دج"];

/// What a person writes: any spaces, one decimal separator, a currency word at either end.
pub(crate) fn amount(text: &str) -> Result<Dinar, MoneyError> {
    let text: String = text.chars().filter_map(plain).collect();
    let text = without_currency(&text);
    let (negative, text) = match text.strip_prefix(['-', '+']) {
        Some(rest) => (text.starts_with('-'), without_currency(rest)),
        None => (false, text),
    };

    let (whole, decimals) = match text.rfind(['.', ',']) {
        Some(at) => (&text[..at], &text[at + 1..]),
        None => (text, ""),
    };
    // "1,234.567,89": both separators used for thousands, so neither reading is safe.
    if whole.contains('.') && whole.contains(',') {
        return Err(MoneyError::Parse);
    }
    let whole = digits(whole, |c| matches!(c, ' ' | '.' | ','))?;
    let decimals = digits(decimals, |c| c == ' ')?;
    if whole.is_empty() && decimals.is_empty() {
        return Err(MoneyError::Parse);
    }

    let round_up = decimals.get(2).is_some_and(|&third| third >= 5);
    let decimal = |at: usize| u128::from(decimals.get(at).copied().unwrap_or(0));
    let whole = whole.iter().fold(0_u64, |total, &digit| {
        total.saturating_mul(10).saturating_add(u64::from(digit))
    });
    let centimes = u128::from(whole) * 100 + decimal(0) * 10 + decimal(1) + u128::from(round_up);
    signed(negative, centimes)
}

/// What a decimal column holds: `-?digits`, then a dot and one or two digits, or nothing.
pub(crate) fn decimal_string(text: &str) -> Result<Dinar, MoneyError> {
    let (negative, text) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (whole, decimals) = match text.split_once('.') {
        Some((_, "")) => return Err(MoneyError::Parse),
        Some(parts) => parts,
        None => (text, ""),
    };
    if whole.is_empty() || decimals.len() > 2 {
        return Err(MoneyError::Parse);
    }
    digits(whole, |_| false)?;
    digits(decimals, |_| false)?;
    amount(&format!(
        "{}{whole}.{decimals}",
        if negative { "-" } else { "" }
    ))
}

fn signed(negative: bool, centimes: u128) -> Result<Dinar, MoneyError> {
    let centimes = i64::try_from(centimes).map_err(|_| MoneyError::Overflow)?;
    Dinar::from_centimes(if negative { -centimes } else { centimes })
}

fn digits(text: &str, skip: impl Fn(char) -> bool) -> Result<Vec<u8>, MoneyError> {
    text.chars()
        .filter(|&c| !skip(c))
        .map(|c| match c {
            '0'..='9' => Ok(c as u8 - b'0'),
            _ => Err(MoneyError::Parse),
        })
        .collect()
}

/// One form for each character: ASCII digits and letters, `.` and `,`, plain spaces, no direction mark.
fn plain(c: char) -> Option<char> {
    let ascii_digit = |zero: char| char::from_digit(u32::from(c) - u32::from(zero), 10);
    match c {
        '\u{200e}' | '\u{200f}' | '\u{61c}' => None,
        '٠'..='٩' => ascii_digit('٠'),
        '۰'..='۹' => ascii_digit('۰'),
        // The decimal sign of Arabic, and the comma that an Arabic keyboard gives in its place.
        '٫' | '،' => Some(','),
        '٬' => Some(' '),
        // The spaces of JavaScript, which are not those of `char::is_whitespace`.
        '\t'..='\r'
        | '\u{a0}'
        | '\u{1680}'
        | '\u{2000}'..='\u{200a}'
        | '\u{2028}'
        | '\u{2029}'
        | '\u{202f}'
        | '\u{205f}'
        | '\u{3000}'
        | '\u{feff}' => Some(' '),
        _ => Some(c.to_ascii_lowercase()),
    }
}

fn without_currency(mut text: &str) -> &str {
    loop {
        text = text.trim_matches(' ');
        // One word at a time, so that "dinars" is always tried before "dinar".
        let rest = CURRENCY
            .iter()
            .find_map(|word| text.strip_prefix(word).or_else(|| text.strip_suffix(word)));
        match rest {
            Some(rest) => text = rest,
            None => return text,
        }
    }
}
