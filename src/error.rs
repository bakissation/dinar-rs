use core::fmt;

/// Why an amount could not be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MoneyError {
    /// The result is beyond plus or minus 9 007 199 254 740 991 centimes.
    Overflow,
    /// The text is not an amount.
    Parse,
    /// A ratio over zero, or weights that nothing can be shared by.
    InvalidInput,
}

impl MoneyError {
    /// The stable code, the same as in the npm package.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Overflow => "OVERFLOW",
            Self::Parse => "PARSE_ERROR",
            Self::InvalidInput => "INVALID_INPUT",
        }
    }
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Overflow => "the amount is too large",
            Self::Parse => "the text is not an amount",
            Self::InvalidInput => "the ratio or the weights are not valid",
        })
    }
}

impl core::error::Error for MoneyError {}
