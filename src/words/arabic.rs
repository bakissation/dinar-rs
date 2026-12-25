//! Nominative, without vowel marks, as the Journal officiel writes its amounts.

const UNDER_11: [&str; 11] = [
    "صفر",
    "واحد",
    "اثنان",
    "ثلاثة",
    "أربعة",
    "خمسة",
    "ستة",
    "سبعة",
    "ثمانية",
    "تسعة",
    "عشرة",
];
const TENS: [&str; 8] = [
    "عشرون",
    "ثلاثون",
    "أربعون",
    "خمسون",
    "ستون",
    "سبعون",
    "ثمانون",
    "تسعون",
];
const HUNDREDS: [&str; 7] = [
    "ثلاثمائة",
    "أربعمائة",
    "خمسمائة",
    "ستمائة",
    "سبعمائة",
    "ثمانمائة",
    "تسعمائة",
];

/// The forms of something that is counted.
struct Noun {
    /// One, and after a number that ends on 00, 01 or 02.
    singular: &'static str,
    dual: &'static str,
    /// The dual right before another noun.
    dual_before_a_noun: &'static str,
    /// After 3 to 10.
    plural: &'static str,
    /// After 11 to 99: the singular in the accusative.
    accusative: &'static str,
}

const DINAR: Noun = Noun {
    singular: "دينار",
    dual: "ديناران",
    dual_before_a_noun: "دينارا",
    plural: "دنانير",
    accusative: "دينارا",
};
const CENTIME: Noun = Noun {
    singular: "سنتيم",
    dual: "سنتيمان",
    dual_before_a_noun: "سنتيما",
    plural: "سنتيمات",
    accusative: "سنتيما",
};
const SCALES: [(u64, Noun); 3] = [
    (
        1_000_000_000,
        Noun {
            singular: "مليار",
            dual: "ملياران",
            dual_before_a_noun: "مليارا",
            plural: "ملايير",
            accusative: "مليارا",
        },
    ),
    (
        1_000_000,
        Noun {
            singular: "مليون",
            dual: "مليونان",
            dual_before_a_noun: "مليونا",
            plural: "ملايين",
            accusative: "مليونا",
        },
    ),
    (
        1_000,
        Noun {
            singular: "ألف",
            dual: "ألفان",
            dual_before_a_noun: "ألفا",
            plural: "آلاف",
            accusative: "ألفا",
        },
    ),
];

pub(super) fn say(is_negative: bool, dinars: u64, centimes: u64) -> String {
    let minus = if is_negative { "ناقص " } else { "" };

    format!(
        "{minus}{} و{}",
        counted(dinars, &DINAR),
        counted(centimes, &CENTIME)
    )
}

fn counted(count: u64, noun: &Noun) -> String {
    match count {
        1 => format!("{} {}", noun.singular, UNDER_11[1]),
        2 => noun.dual.to_owned(),
        _ => format!(
            "{} {}",
            number_before_a_noun(count),
            noun.after(count, false)
        ),
    }
}

impl Noun {
    /// Its form after a number of three or more. The noun follows the last part of its own number.
    const fn after(&self, count: u64, is_before_a_noun: bool) -> &'static str {
        match count % 100 {
            3..=10 => self.plural,
            11.. if !is_before_a_noun => self.accusative,
            _ => self.singular,
        }
    }

    /// So many thousands, millions or milliards.
    fn scale(&self, count: u64, is_before_a_noun: bool) -> String {
        match count {
            1 => self.singular.to_owned(),
            2 if is_before_a_noun => self.dual_before_a_noun.to_owned(),
            2 => self.dual.to_owned(),
            _ => format!(
                "{} {}",
                number_before_a_noun(count),
                self.after(count, is_before_a_noun)
            ),
        }
    }
}

/// The parts from the largest to the smallest. The last one loses its ending, because the noun is right after it.
fn number_before_a_noun(count: u64) -> String {
    let mut parts = Vec::new();
    let mut rest = count;

    for (size, noun) in &SCALES {
        let many = rest / size;
        rest %= size;
        if many > 0 {
            parts.push(noun.scale(many, rest == 0));
        }
    }

    let (hundreds, units) = (rest / 100, rest % 100);
    match hundreds {
        0 => {}
        1 => parts.push("مائة".to_owned()),
        2 if units == 0 => parts.push("مائتا".to_owned()),
        2 => parts.push("مائتان".to_owned()),
        _ => parts.push(word(&HUNDREDS, hundreds - 3)),
    }
    if units > 0 || count == 0 {
        parts.push(under_100(units));
    }

    parts.join(" و")
}

fn under_100(count: u64) -> String {
    match count {
        0..=10 => word(&UNDER_11, count),
        11 => "أحد عشر".to_owned(),
        12 => "اثنا عشر".to_owned(),
        13..20 => format!("{} عشر", word(&UNDER_11, count - 10)),
        _ => {
            let ten = word(&TENS, count / 10 - 2);
            match count % 10 {
                0 => ten,
                unit => format!("{} و{ten}", word(&UNDER_11, unit)),
            }
        }
    }
}

fn word(words: &[&str], at: u64) -> String {
    let word = usize::try_from(at).ok().and_then(|at| words.get(at));

    word.copied().unwrap_or_default().to_owned()
}
