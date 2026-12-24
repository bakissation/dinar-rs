//! The spelling before the reform of 1990, as in Algerian official texts: a hyphen under a hundred only.

const UNDER_20: [&str; 20] = [
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze",
    "douze", "treize", "quatorze", "quinze", "seize", "dix-sept", "dix-huit", "dix-neuf",
];

pub(super) fn say(is_negative: bool, dinars: u64, centimes: u64) -> String {
    let minus = if is_negative { "moins " } else { "" };

    format!(
        "{minus}{} et {}",
        counted(dinars, "dinar"),
        counted(centimes, "centime")
    )
}

fn counted(count: u64, noun: &str) -> String {
    // A million and a milliard are nouns: un million de dinars.
    let of = if count > 0 && count % 1_000_000 == 0 {
        "de "
    } else {
        ""
    };

    format!("{} {of}{noun}{}", number(count), plural(count))
}

fn plural(count: u64) -> &'static str {
    if count >= 2 { "s" } else { "" }
}

fn number(count: u64) -> String {
    if count == 0 {
        return UNDER_20[0].to_owned();
    }

    let mut parts = Vec::new();
    let mut rest = count;

    for (size, noun) in [(1_000_000_000, "milliard"), (1_000_000, "million")] {
        let many = rest / size;
        rest %= size;
        if many > 0 {
            parts.push(format!("{} {noun}{}", number(many), plural(many)));
        }
    }

    let thousands = rest / 1_000;
    rest %= 1_000;
    if thousands == 1 {
        parts.push("mille".to_owned());
    } else if thousands > 1 {
        parts.push(format!("{} mille", under_1000(thousands, false)));
    }
    if rest > 0 {
        parts.push(under_1000(rest, true));
    }

    parts.join(" ")
}

/// `vingt` and `cent` take an s when they are multiplied and nothing follows, neither a number nor `mille`.
fn under_1000(count: u64, is_last: bool) -> String {
    let (hundreds, rest) = (count / 100, count % 100);
    let hundred = match hundreds {
        0 => return under_100(rest, is_last),
        1 => "cent".to_owned(),
        _ if rest == 0 && is_last => format!("{} cents", under_100(hundreds, true)),
        _ => format!("{} cent", under_100(hundreds, true)),
    };

    if rest == 0 {
        hundred
    } else {
        format!("{hundred} {}", under_100(rest, is_last))
    }
}

fn under_100(count: u64, is_last: bool) -> String {
    // Seventy and ninety go on from sixty and eighty: soixante-dix, quatre-vingt-dix.
    let (ten, unit) = match count {
        0..20 => (0, count),
        70..80 | 90.. => (count / 10 - 1, count % 10 + 10),
        _ => (count / 10, count % 10),
    };
    let unit_word = UNDER_20[usize::from(u8::try_from(unit).unwrap_or_default())];
    let ten_word = match ten {
        0 => return unit_word.to_owned(),
        2 => "vingt",
        3 => "trente",
        4 => "quarante",
        5 => "cinquante",
        6 => "soixante",
        _ if unit == 0 && is_last => "quatre-vingts",
        _ => "quatre-vingt",
    };

    match unit {
        0 => ten_word.to_owned(),
        1 | 11 if ten != 8 => format!("{ten_word} et {unit_word}"),
        _ => format!("{ten_word}-{unit_word}"),
    }
}
