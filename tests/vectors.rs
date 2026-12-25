//! The cases of `vectors/*.json`, which the npm package runs too (`vectors/check.mjs`).

use std::cmp::Ordering;
use std::fs;
use std::path::Path;

use dinar::{Decimal, Dinar, Format, Group, Locale, MoneyError, Rounding};
use serde_json::{Value, json};

const FILES: [&str; 5] = ["parse", "arithmetic", "allocate", "format", "words"];

#[test]
fn every_case() {
    let mut faults = Vec::new();
    for file in FILES {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("vectors/{file}.json"));
        let vectors: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let cases = vectors["cases"].as_array().unwrap();
        assert!(!cases.is_empty(), "{file} has no case");
        for case in cases {
            let got = answer(case["fn"].as_str().unwrap(), &case["args"])
                .unwrap_or_else(|error| json!({ "error": error.code() }));
            if got != case["expect"] {
                faults.push(format!("{file}: got {got} for {case}"));
            }
        }
        println!("{file}: {} cases", cases.len());
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

fn answer(function: &str, args: &Value) -> Result<Value, MoneyError> {
    let whole = |name: &str| args[name].as_i64().unwrap();
    let decimal = |value: &Value| value.as_str().unwrap().parse::<Decimal>().unwrap();
    let amount = || Dinar::from_centimes(whole("centimes"));
    let other = || Dinar::from_centimes(whole("other"));
    let rounding = || match args["rounding"].as_str().unwrap() {
        "half-up" => Rounding::HalfUp,
        "half-even" => Rounding::HalfEven,
        "floor" => Rounding::Floor,
        "ceil" => Rounding::Ceil,
        mode => panic!("unknown rounding {mode}"),
    };
    let locale = || match args.get("locale").and_then(Value::as_str) {
        None | Some("fr") => Locale::Fr,
        Some("ar") => Locale::Ar,
        Some(locale) => panic!("unknown locale {locale}"),
    };
    let one = |amount: Dinar| json!({ "centimes": amount.centimes() });
    let all = |amounts: Vec<Dinar>| {
        let centimes: Vec<i64> = amounts.into_iter().map(Dinar::centimes).collect();
        json!({ "centimes": centimes })
    };
    let value = |value: Value| json!({ "value": value });

    Ok(match function {
        "fromCentimes" => one(amount()?),
        "fromDinars" => one(Dinar::from_dinars(
            args["dinars"].as_str().unwrap().parse().unwrap(),
        )?),
        "fromString" => one(Dinar::parse(args["text"].as_str().unwrap())?),
        "add" => one(amount()?.add(other()?)?),
        "subtract" => one(amount()?.subtract(other()?)?),
        "multiply" => one(amount()?.multiply(decimal(&args["factor"]), rounding())?),
        "percentage" => one(amount()?.percentage(decimal(&args["percent"]), rounding())?),
        "multiplyRatio" => {
            one(amount()?.multiply_ratio(whole("numerator"), whole("denominator"), rounding())?)
        }
        "negate" => one(amount()?.negate()),
        "abs" => one(amount()?.abs()),
        "sum" => {
            let items = args["items"].as_array().unwrap().iter();
            let items = items.map(|item| Dinar::from_centimes(item.as_i64().unwrap()));
            one(Dinar::sum(items.collect::<Result<Vec<_>, _>>()?)?)
        }
        "allocate" => {
            let weights = args["weights"].as_array().unwrap().iter().map(decimal);
            all(amount()?.allocate(&weights.collect::<Vec<_>>())?)
        }
        "split" => all(amount()?.split(whole("parts").try_into().unwrap())?),
        "compare" => value(json!(match amount()?.cmp(&other()?) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        })),
        "equals" => value(json!(amount()? == other()?)),
        "lessThan" => value(json!(amount()? < other()?)),
        "lessThanOrEqual" => value(json!(amount()? <= other()?)),
        "greaterThan" => value(json!(amount()? > other()?)),
        "greaterThanOrEqual" => value(json!(amount()? >= other()?)),
        "isZero" => value(json!(amount()?.is_zero())),
        "isPositive" => value(json!(amount()?.is_positive())),
        "isNegative" => value(json!(amount()?.is_negative())),
        "toString" => value(json!(amount()?.to_string())),
        "toJSON" => value(json!(to_json(amount()?))),
        "format" => {
            let amount = match args.get("text") {
                Some(text) => Dinar::parse(text.as_str().unwrap())?,
                None => amount()?,
            };
            let group = match args.get("group").and_then(Value::as_str) {
                None | Some("locale") => Group::OfLocale,
                Some("narrow-space") => Group::NarrowSpace,
                Some("full-stop") => Group::FullStop,
                Some(group) => panic!("unknown group {group}"),
            };
            let symbol = args
                .get("symbol")
                .is_none_or(|symbol| symbol.as_bool().unwrap());
            value(json!(amount.format(Format {
                locale: locale(),
                symbol,
                group,
            })))
        }
        "inWords" => value(json!(amount()?.in_words(locale()))),
        _ => panic!("unknown function {function}"),
    })
}

#[cfg(feature = "serde")]
fn to_json(amount: Dinar) -> String {
    serde_json::to_string(&amount).unwrap()
}

/// Without the feature there is no JSON form; the number of centimes is what it would hold.
#[cfg(not(feature = "serde"))]
fn to_json(amount: Dinar) -> String {
    amount.centimes().to_string()
}
