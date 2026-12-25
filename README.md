# dinar

An exact Algerian Dinar (DZD) money type for Rust. An amount is a whole number of **centimes**, every
operation that can overflow says so, and every fraction of a centime is rounded the way you ask.

- **Exact**: percentages, factors and ratios are computed on integers. 29 % of 0.50 DA is 0.15 DA, not the 0.14 of floating point.
- **Lossless sharing**: `allocate` and `split` always add up to the amount you started from.
- **French and Arabic**: writes `1 234,56 DA` and `1.234,56 دج`, reads both, Arabic digits included.
- **In words**: `mille deux cents dinars et quatre-vingts centimes`, `ألف ومائتا دينار وثمانون سنتيما`.
- **Safe with JavaScript**: amounts stay within what a JSON number holds exactly, and the test vectors are shared with the npm package [`@bakissation/dinar`](https://www.npmjs.com/package/@bakissation/dinar).

## Quick setup

```sh
cargo add dinar
cargo add dinar --features serde   # amounts in JSON, as whole centimes
```

```rust
use dinar::{Decimal, Dinar, Format, Locale, MoneyError, Rounding};

fn main() -> Result<(), MoneyError> {
    let price = Dinar::from_dinars(1_500)?;
    let tax = price.percentage(Decimal::from(19), Rounding::HalfUp)?;
    let total = price.add(tax)?;
    assert_eq!(total.to_decimal_string(), "1785.00");
    assert_eq!(total.to_string(), "1\u{202f}785,00\u{a0}DA");
    assert_eq!(
        total.format(Format { locale: Locale::Ar, symbol: false, ..Format::default() }),
        "1.785,00",
    );
    assert_eq!(
        total.in_words(Locale::Fr),
        "mille sept cent quatre-vingt-cinq dinars et zéro centime",
    );

    // Back to the amount before tax: 100/119, a ratio that no decimal holds.
    assert_eq!(total.multiply_ratio(100, 119, Rounding::HalfUp)?, price);

    // Three shares, no centime lost.
    let shares = Dinar::from_centimes(100)?.split(3)?;
    assert_eq!(shares.iter().map(|share| share.centimes()).collect::<Vec<_>>(), [34, 33, 33]);

    // What a person typed, and what a decimal column holds.
    assert_eq!(Dinar::parse("1 234,56 DA")?.centimes(), 123_456);
    assert_eq!(Dinar::parse_decimal_string("1234.56")?.centimes(), 123_456);
    Ok(())
}
```

`Dinar::parse` takes the last `.`, `,` or `،` for the decimal separator, so `1.234` is 1.23 DA. When a thousands
separator may stand alone in your input, check the text before you parse it.

## Who maintains it

Built and maintained by **Abdelbaki Berkati**: [berkati.xyz](https://berkati.xyz), [@bakissation](https://github.com/bakissation).
The TypeScript twin is [bakissation/dinar](https://github.com/bakissation/dinar). Licence: [MIT](https://github.com/bakissation/dinar-rs/blob/main/LICENSE).
