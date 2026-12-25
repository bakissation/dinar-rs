use core::cmp::Ordering;
use core::fmt::{self, Write as _};

use rust_decimal::Decimal;

use crate::format::{self, Format};
use crate::{Locale, MoneyError, parse, words};

/// The largest whole number that JavaScript reads exactly, 2^53 - 1.
const LIMIT: i64 = 9_007_199_254_740_991;

/// An amount in Algerian dinars, held as a whole number of centimes (1 DA = 100 centimes).
///
/// It stays within plus or minus 9 007 199 254 740 991 centimes, so that an amount written to JSON
/// is read exactly by JavaScript. There are no operators: every sum says that it can overflow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dinar(i64);

/// What becomes of a fraction of a centime.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Rounding {
    /// To the nearest, a half away from zero: 1.5 gives 2, -1.5 gives -2.
    HalfUp,
    /// To the nearest, a half to the even neighbour: 0.5 gives 0, 1.5 gives 2.
    HalfEven,
    /// Down, toward minus infinity.
    Floor,
    /// Up, toward plus infinity.
    Ceil,
}

impl Dinar {
    /// No money.
    pub const ZERO: Self = Self(0);

    /// An amount from centimes.
    ///
    /// # Errors
    /// [`MoneyError::Overflow`] beyond the limit of the type.
    pub const fn from_centimes(centimes: i64) -> Result<Self, MoneyError> {
        if centimes < -LIMIT || centimes > LIMIT {
            return Err(MoneyError::Overflow);
        }
        Ok(Self(centimes))
    }

    /// An amount from whole dinars.
    ///
    /// # Errors
    /// [`MoneyError::Overflow`] beyond the limit of the type.
    pub const fn from_dinars(dinars: i64) -> Result<Self, MoneyError> {
        match dinars.checked_mul(100) {
            Some(centimes) => Self::from_centimes(centimes),
            None => Err(MoneyError::Overflow),
        }
    }

    /// Reads what a person wrote: `1 234,56`, `1,234.56`, `5000 DA`, `٨٠٦٫٥`.
    ///
    /// The last `.`, `,` or `،` is the decimal separator, so `1.234` is 1.23 DA. Beyond two decimals the
    /// third one rounds half up. Do not use it where a thousands separator may stand alone.
    ///
    /// # Errors
    /// [`MoneyError::Parse`] when the text is not an amount, [`MoneyError::Overflow`] when it is too large.
    pub fn parse(text: &str) -> Result<Self, MoneyError> {
        parse::amount(text)
    }

    /// Reads `1234.5`, `1234.50` or `-1234`, and nothing looser: the pair of [`Dinar::to_decimal_string`].
    ///
    /// # Errors
    /// [`MoneyError::Parse`] on any other form, [`MoneyError::Overflow`] when it is too large.
    pub fn parse_decimal_string(text: &str) -> Result<Self, MoneyError> {
        parse::decimal_string(text)
    }

    /// The amount in centimes.
    #[must_use]
    pub const fn centimes(self) -> i64 {
        self.0
    }

    /// The sum of two amounts.
    ///
    /// # Errors
    /// [`MoneyError::Overflow`] beyond the limit of the type.
    pub const fn add(self, other: Self) -> Result<Self, MoneyError> {
        Self::from_centimes(self.0 + other.0)
    }

    /// The difference of two amounts.
    ///
    /// # Errors
    /// [`MoneyError::Overflow`] beyond the limit of the type.
    pub const fn subtract(self, other: Self) -> Result<Self, MoneyError> {
        Self::from_centimes(self.0 - other.0)
    }

    /// The amount times a factor, exact before the one rounding.
    ///
    /// A quotient such as 1/3 is already cut when it becomes a `Decimal`: 300 centimes times it, rounded
    /// down, is 99. Give the two whole numbers to [`Dinar::multiply_ratio`] instead.
    ///
    /// # Errors
    /// [`MoneyError::Overflow`] beyond the limit of the type.
    pub fn multiply(self, factor: Decimal, rounding: Rounding) -> Result<Self, MoneyError> {
        self.scale(factor.mantissa(), 10_u128.pow(factor.scale()), rounding)
    }

    /// The amount times `numerator / denominator`, for a ratio that no decimal holds, such as 100/119.
    ///
    /// # Errors
    /// [`MoneyError::InvalidInput`] when the denominator is zero, [`MoneyError::Overflow`] beyond the limit
    /// of the type.
    pub fn multiply_ratio(
        self,
        numerator: i64,
        denominator: i64,
        rounding: Rounding,
    ) -> Result<Self, MoneyError> {
        if denominator == 0 {
            return Err(MoneyError::InvalidInput);
        }
        let numerator = i128::from(numerator) * i128::from(denominator.signum());
        self.scale(numerator, u128::from(denominator.unsigned_abs()), rounding)
    }

    /// A percentage of the amount: `percentage(19)` is 19 % of it.
    ///
    /// # Errors
    /// [`MoneyError::Overflow`] beyond the limit of the type.
    pub fn percentage(self, percent: Decimal, rounding: Rounding) -> Result<Self, MoneyError> {
        self.scale(
            percent.mantissa(),
            100 * 10_u128.pow(percent.scale()),
            rounding,
        )
    }

    fn scale(
        self,
        numerator: i128,
        denominator: u128,
        rounding: Rounding,
    ) -> Result<Self, MoneyError> {
        let negative = (self.0 < 0) != (numerator < 0);
        let (quotient, rest) =
            multiply_divide(self.0.unsigned_abs(), numerator.unsigned_abs(), denominator)
                .ok_or(MoneyError::Overflow)?;
        let away_from_zero = match rounding {
            Rounding::HalfUp => rest >= denominator - rest,
            Rounding::HalfEven => match rest.cmp(&(denominator - rest)) {
                Ordering::Less => false,
                Ordering::Equal => quotient % 2 == 1,
                Ordering::Greater => true,
            },
            Rounding::Floor => negative && rest > 0,
            Rounding::Ceil => !negative && rest > 0,
        };
        let centimes = quotient
            .checked_add(u128::from(away_from_zero))
            .and_then(|centimes| i64::try_from(centimes).ok())
            .ok_or(MoneyError::Overflow)?;
        Self::from_centimes(if negative { -centimes } else { centimes })
    }

    /// Shares the amount by weight. The shares always add up to it: each is cut to the centime below,
    /// and the centimes left over go one by one to the first shares, whatever their weight.
    ///
    /// Weights need no common total, so give them whole: `[1, 5]`, not the quotients `[1/6, 5/6]`, which
    /// are already cut and move a centime.
    ///
    /// # Errors
    /// [`MoneyError::InvalidInput`] without weights, with a negative one, when all are zero, or when
    /// their total needs more than 38 digits. A quotient such as 1/3 takes 28 of them for its decimals.
    pub fn allocate(self, weights: &[Decimal]) -> Result<Vec<Self>, MoneyError> {
        let weights: Vec<Decimal> = weights.iter().map(Decimal::normalize).collect();
        let scale = weights.iter().map(Decimal::scale).max().unwrap_or(0);
        let mut parts = Vec::with_capacity(weights.len());
        let mut total = 0_i128;
        for weight in &weights {
            let part = 10_i128
                .checked_pow(scale - weight.scale())
                .and_then(|power| weight.mantissa().checked_mul(power))
                .filter(|part| *part >= 0)
                .ok_or(MoneyError::InvalidInput)?;
            total = total.checked_add(part).ok_or(MoneyError::InvalidInput)?;
            parts.push(part.unsigned_abs());
        }
        if total == 0 {
            return Err(MoneyError::InvalidInput);
        }

        let amount = self.0.unsigned_abs();
        let mut shares = Vec::with_capacity(parts.len());
        for part in parts {
            let share = multiply_divide(amount, part, total.unsigned_abs())
                .and_then(|(share, _)| i64::try_from(share).ok())
                .ok_or(MoneyError::Overflow)?;
            shares.push(share);
        }
        let left = self.0.abs() - shares.iter().sum::<i64>();
        Ok(self.signed(shares, left))
    }

    /// Shares the amount equally, the centimes left over going to the first shares.
    ///
    /// The list has `parts` entries of 8 bytes: bound a number that comes from outside.
    ///
    /// # Errors
    /// [`MoneyError::InvalidInput`] for no part at all.
    pub fn split(self, parts: u32) -> Result<Vec<Self>, MoneyError> {
        if parts == 0 {
            return Err(MoneyError::InvalidInput);
        }
        let amount = self.0.abs();
        let share = amount / i64::from(parts);
        let shares = (0..parts).map(|_| share);
        Ok(self.signed(shares, amount % i64::from(parts)))
    }

    /// Hands out the centimes left over, then gives the shares the sign of the amount.
    fn signed(self, shares: impl IntoIterator<Item = i64>, left: i64) -> Vec<Self> {
        let extra = (0..left).map(|_| 1).chain(core::iter::repeat(0));
        shares
            .into_iter()
            .zip(extra)
            .map(|(share, one)| Self((share + one) * self.0.signum()))
            .collect()
    }

    /// The sum of any number of amounts. Only the total has to be within the limit of the type.
    ///
    /// # Errors
    /// [`MoneyError::Overflow`] when the total is beyond it.
    pub fn sum(items: impl IntoIterator<Item = Self>) -> Result<Self, MoneyError> {
        let total: i128 = items.into_iter().map(|item| i128::from(item.0)).sum();
        i64::try_from(total)
            .map_err(|_| MoneyError::Overflow)
            .and_then(Self::from_centimes)
    }

    /// The amount with the other sign.
    #[must_use]
    pub const fn negate(self) -> Self {
        Self(-self.0)
    }

    /// The amount without its sign.
    #[must_use]
    pub const fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// Whether this is no money.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Whether this is more than zero.
    #[must_use]
    pub const fn is_positive(self) -> bool {
        self.0 > 0
    }

    /// Whether this is less than zero.
    #[must_use]
    pub const fn is_negative(self) -> bool {
        self.0 < 0
    }

    /// The amount for a reader: `1 234,56 DA`, with the no-break spaces of each locale.
    #[must_use]
    pub fn format(self, format: Format) -> String {
        let mut text = String::new();
        // A String never refuses a write.
        let _ = format::write(self, format, &mut text);
        text
    }

    /// The amount said in words, for a document that closes it against an addition: `mille deux cents dinars et
    /// quatre-vingts centimes`, `ألف ومائتا دينار وثمانون سنتيما`.
    ///
    /// The centimes are always said, and a sentence can start with it: the first letter is small. French follows the
    /// spelling before 1990, Arabic is in the nominative without vowel marks.
    #[must_use]
    pub fn in_words(self, locale: Locale) -> String {
        words::say(self, locale)
    }

    /// The amount for a machine: `1234.50`, always two decimals, never `-0.00`.
    #[must_use]
    pub fn to_decimal_string(self) -> String {
        format::decimal_string(self)
    }
}

/// `amount * numerator / denominator` and what is left, exact although the product may need 180 bits.
/// `None` when the quotient needs more than 128. The denominator is above zero and below 2^127.
fn multiply_divide(amount: u64, numerator: u128, denominator: u128) -> Option<(u128, u128)> {
    if let Some(product) = u128::from(amount).checked_mul(numerator) {
        return Some((product / denominator, product % denominator));
    }
    let whole = (numerator / denominator).checked_mul(u128::from(amount))?;
    let part = numerator % denominator;
    // amount * part / denominator, one bit of the amount at a time, so that nothing passes 2^128.
    let (mut quotient, mut rest) = (0, 0);
    for bit in (0..u64::BITS).rev() {
        quotient *= 2;
        rest *= 2;
        if rest >= denominator {
            quotient += 1;
            rest -= denominator;
        }
        if amount >> bit & 1 == 1 {
            rest += part;
            if rest >= denominator {
                quotient += 1;
                rest -= denominator;
            }
        }
    }
    Some((whole.checked_add(quotient)?, rest))
}

/// French, with the symbol: `1 234,56 DA`. Always two decimals: a precision, as in `{:>15.2}`, changes nothing.
impl fmt::Display for Dinar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.format(Format::default());
        // `Formatter::pad` would cut the text at the precision.
        let missing = f.width().unwrap_or(0).saturating_sub(text.chars().count());
        let before = match f.align() {
            Some(fmt::Alignment::Right) => missing,
            Some(fmt::Alignment::Center) => missing / 2,
            Some(fmt::Alignment::Left) | None => 0,
        };
        let fill = f.fill();
        let write_fill =
            |f: &mut fmt::Formatter<'_>, count| (0..count).try_for_each(|_| f.write_char(fill));

        write_fill(f, before)?;
        f.write_str(&text)?;
        write_fill(f, missing - before)
    }
}

/// A whole number of centimes.
#[cfg(feature = "serde")]
impl serde::Serialize for Dinar {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.0)
    }
}

/// A whole number of centimes, refused beyond the limit of the type.
#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Dinar {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let centimes = i64::deserialize(deserializer)?;
        Self::from_centimes(centimes).map_err(serde::de::Error::custom)
    }
}
