//! An amount said in words, as a payslip or a receipt closes it against an addition.

mod arabic;
mod french;

use crate::{Dinar, Locale};

pub(crate) fn say(amount: Dinar, locale: Locale) -> String {
    let centimes = amount.centimes().unsigned_abs();
    let (dinars, centimes) = (centimes / 100, centimes % 100);

    match locale {
        Locale::Fr => french::say(amount.is_negative(), dinars, centimes),
        Locale::Ar => arabic::say(amount.is_negative(), dinars, centimes),
    }
}
