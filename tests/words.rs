//! What holds for the words of every amount. The words themselves are in `vectors/words.json`.

use dinar::{Dinar, Locale};

const LIMIT: i64 = 9_007_199_254_740_991;

fn is_arabic(letter: char) -> bool {
    ('\u{600}'..='\u{6ff}').contains(&letter)
}

/// Amounts of every size: the generator is that of Knuth, cut to a length that changes each time.
fn amounts() -> impl Iterator<Item = Dinar> {
    let mut state = 20_261_224_u64;

    (0..20_000_u32).map(move |round| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let length = 10_i64.pow(1 + round % 16);
        let centimes = i64::try_from(state >> 11).unwrap() % LIMIT.min(length);

        Dinar::from_centimes(if round % 7 == 0 { -centimes } else { centimes }).unwrap()
    })
}

#[test]
fn never_empty() {
    for amount in amounts() {
        for locale in [Locale::Fr, Locale::Ar] {
            let words = amount.in_words(locale);
            let of_the_other = |letter: char| match locale {
                Locale::Fr => is_arabic(letter),
                _ => letter.is_alphabetic() && !is_arabic(letter),
            };

            assert!(words.len() > 10, "{amount}: {words}");
            assert!(!words.contains("  "), "{amount}: {words}");
            assert_eq!(words, words.trim(), "{amount}");
            assert!(!words.contains(char::is_numeric), "{amount}: {words}");
            assert!(!words.contains(of_the_other), "{amount}: {words}");
        }
    }
}

/// Two amounts never have the same words.
#[test]
fn one_amount_for_each_words() {
    for locale in [Locale::Fr, Locale::Ar] {
        let mut seen = std::collections::HashMap::new();
        let small = (-1_500..=1_500).map(|centimes| centimes * 101);
        let small = small.map(|centimes| Dinar::from_centimes(centimes).unwrap());

        for amount in amounts().chain(small) {
            let before = seen.insert(amount.in_words(locale), amount);
            assert!(before.is_none_or(|before| before == amount), "{amount}");
        }
    }
}
