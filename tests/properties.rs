//! What holds for every amount.

use dinar::{Decimal, Dinar, Format, Group, Locale, MoneyError, Rounding};
use proptest::prelude::*;

const LIMIT: i64 = 9_007_199_254_740_991;

fn amount() -> impl Strategy<Value = Dinar> {
    prop_oneof![-LIMIT..=LIMIT, -100_000_i64..=100_000]
        .prop_map(|centimes| Dinar::from_centimes(centimes).unwrap())
}

fn weights() -> impl Strategy<Value = Vec<Decimal>> {
    prop::collection::vec((0_i64..=1_000_000, 0_u32..=6), 1..40)
        .prop_map(|weights| {
            weights
                .into_iter()
                .map(|(n, scale)| Decimal::new(n, scale))
                .collect()
        })
        .prop_filter("one weight above zero", |weights: &Vec<Decimal>| {
            weights.iter().any(|weight| !weight.is_zero())
        })
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn shares_add_up(amount in amount(), weights in weights(), parts in 1_u32..500) {
        let shares = amount.allocate(&weights).unwrap();
        prop_assert_eq!(shares.len(), weights.len());
        prop_assert_eq!(Dinar::sum(shares), Ok(amount));

        let shares = amount.split(parts).unwrap();
        prop_assert_eq!(shares.len(), usize::try_from(parts).unwrap());
        let first = shares[0].centimes();
        prop_assert!(shares.iter().all(|share| (first - share.centimes()).abs() <= 1));
        prop_assert_eq!(Dinar::sum(shares), Ok(amount));
    }

    #[test]
    fn text_round_trips(amount in amount()) {
        prop_assert_eq!(Dinar::parse_decimal_string(&amount.to_decimal_string()), Ok(amount));
        prop_assert_eq!(Dinar::parse(&amount.to_decimal_string()), Ok(amount));
        prop_assert_eq!(Dinar::parse(&amount.to_string()), Ok(amount));
        for (locale, symbol) in [(Locale::Fr, false), (Locale::Ar, true), (Locale::Ar, false)] {
            for group in [Group::OfLocale, Group::NarrowSpace, Group::FullStop] {
                prop_assert_eq!(Dinar::parse(&amount.format(Format { locale, symbol, group })), Ok(amount));
            }
        }
    }

    /// The product of these needs up to 180 bits: against long multiplication in base 10^9.
    #[test]
    fn long_factors_are_exact(amount in amount(), mantissa in 0..=79_228_162_514_264_337_593_543_950_335_i128) {
        let factor = Decimal::from_i128_with_scale(mantissa, 28);
        let product = long_product(amount.centimes().unsigned_abs(), mantissa.unsigned_abs());
        let (whole, rest) = product.split_at(product.len() - 28);
        let whole: i64 = whole.parse().unwrap();
        let away = i64::from(rest.bytes().any(|digit| digit != b'0'));
        let negative = amount.is_negative();
        let sign = if negative { -1 } else { 1 };
        for (rounding, expected) in [
            (Rounding::Floor, whole + if negative { away } else { 0 }),
            (Rounding::Ceil, whole + if negative { 0 } else { away }),
            (Rounding::HalfUp, whole + i64::from(rest.as_bytes()[0] >= b'5')),
        ] {
            let expected = Dinar::from_centimes(sign * expected);
            prop_assert_eq!(amount.multiply(factor, rounding), expected);
        }
    }
}

/// `a * b` in decimal digits, at least 29 of them.
fn long_product(mut a: u64, mut b: u128) -> String {
    let mut digits = vec![0_u64; 64];
    let mut left = Vec::new();
    while a > 0 {
        left.push(a % 10);
        a /= 10;
    }
    let mut at = 0;
    while b > 0 {
        let digit = u64::try_from(b % 10).unwrap();
        for (i, other) in left.iter().enumerate() {
            digits[at + i] += digit * other;
        }
        b /= 10;
        at += 1;
    }
    let mut carry = 0;
    for digit in &mut digits {
        carry += *digit;
        *digit = carry % 10;
        carry /= 10;
    }
    digits.iter().rev().map(u64::to_string).collect()
}

#[test]
fn halves_are_exact() {
    let mut halves = 0;
    for percent in 1..=100_i64 {
        for centimes in 1..=1_000_000_i64 {
            let product = centimes * percent;
            if product % 100 != 50 {
                continue;
            }
            halves += 1;
            let up = Dinar::from_centimes(product / 100 + 1);
            let down = Dinar::from_centimes(-(product / 100) - 1);
            let amount = Dinar::from_centimes(centimes).unwrap();
            let percent = Decimal::from(percent);
            assert_eq!(
                amount.percentage(percent, Rounding::HalfUp),
                up,
                "{percent}% of {centimes}"
            );
            assert_eq!(amount.negate().percentage(percent, Rounding::HalfUp), down);
        }
    }
    println!("{halves} halves");
}

/// The product of each is one rounding away from 2^128.
#[test]
fn the_last_rounding_can_overflow() {
    let factor = |text: &str| text.parse::<Decimal>().unwrap();
    let product = Dinar::from_centimes(163_461_922_715_233).unwrap();
    let percentage = Dinar::from_centimes(2_755_398_969_364_463).unwrap();
    let roundings = [Rounding::HalfUp, Rounding::HalfEven, Rounding::Ceil];
    for rounding in roundings {
        assert_eq!(
            product.multiply(factor("2081722527598946345933687.3305"), rounding),
            Err(MoneyError::Overflow)
        );
        assert_eq!(
            percentage.percentage(factor("12349658641246610958201602.337"), rounding),
            Err(MoneyError::Overflow)
        );
    }
    assert_eq!(
        product
            .negate()
            .multiply(factor("2081722527598946345933687.3305"), Rounding::Floor),
        Err(MoneyError::Overflow)
    );
}

#[test]
fn a_precision_never_cuts_the_text() {
    let amount = Dinar::from_centimes(123_456).unwrap();
    let text = "1\u{202f}234,56\u{a0}DA";
    assert_eq!(format!("{amount:.2}"), text);
    assert_eq!(format!("{amount:.0}"), text);
    // As a text is padded, precision or not.
    assert_eq!(format!("{amount:>13}"), format!("{text:>13}"));
    assert_eq!(format!("{amount:>13.2}"), format!("{text:>13}"));
    assert_eq!(format!("{amount:*^16.2}"), format!("{text:*^16}"));
    assert_eq!(format!("{amount:13}|"), format!("{text:13}|"));
    assert_eq!(format!("{amount:3.1}"), text);
}

#[test]
fn decimal_strings_are_strict() {
    let read = |text| Dinar::parse_decimal_string(text).map(Dinar::centimes);
    for (text, centimes) in [
        ("0", 0),
        ("-0.00", 0),
        ("1234.50", 123_450),
        ("1234.5", 123_450),
        ("-1234", -123_400),
        ("-0.01", -1),
        ("0099.90", 9_990),
        ("90071992547409.91", LIMIT),
    ] {
        assert_eq!(read(text), Ok(centimes), "{text}");
    }
    for text in [
        "",
        "-",
        ".",
        "1.",
        ".5",
        "+1",
        "--1",
        " 1",
        "1 ",
        "1 000",
        "1,5",
        "1.234",
        "1.2.3",
        "1e3",
        "1.5 DA",
        "٥",
        "1\u{a0}000",
        "-\u{200e}1",
    ] {
        assert_eq!(read(text), Err(MoneyError::Parse), "{text:?}");
    }
    for text in [
        "90071992547409.92",
        "-90071992547409.92",
        "99999999999999999999999999999999",
    ] {
        assert_eq!(read(text), Err(MoneyError::Overflow), "{text}");
    }
    assert_eq!(Dinar::ZERO.to_decimal_string(), "0.00");
    assert_eq!(
        Dinar::from_centimes(-5).unwrap().to_decimal_string(),
        "-0.05"
    );
    assert_eq!(
        Dinar::from_centimes(123_450).unwrap().to_decimal_string(),
        "1234.50"
    );
}

#[test]
fn a_constant_amount_is_checked_by_the_compiler() {
    const FEE: Dinar = match Dinar::from_dinars(1_500) {
        Ok(fee) => fee,
        Err(_) => panic!("too large"),
    };
    assert_eq!(FEE.centimes(), 150_000);
    assert_eq!(Dinar::from_dinars(i64::MAX), Err(MoneyError::Overflow));
    assert_eq!(Dinar::from_centimes(i64::MIN), Err(MoneyError::Overflow));
}

#[test]
fn weights_out_of_reach_are_refused() {
    let widest = [Decimal::MAX, Decimal::new(1, 28)];
    let amount = Dinar::from_centimes(100).unwrap();
    assert_eq!(amount.allocate(&widest), Err(MoneyError::InvalidInput));
    let shares = amount.allocate(&[Decimal::MAX, Decimal::MAX]).unwrap();
    assert_eq!(Dinar::sum(shares), Ok(amount));
}
