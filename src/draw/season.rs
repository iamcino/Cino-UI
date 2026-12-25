//! Which season it is, worked out from the date alone: nothing is asked, stored or sent.

use crate::draw::material::Kind;

/// The first day of Tết as month and day, from 2027 on. After the last year the kit
/// knows, there is no Tết until it learns more dates.
const TET: [(u32, u32); 14] = [
    (2, 6), (1, 26), (2, 13), (2, 2), (1, 23), (2, 11), (1, 31), (2, 19), (2, 8), (1, 28), (2, 15), (2, 4), (1, 24), (2, 12),
];
const FIRST: i32 = 2027;

/// Days since 1 January of the year.
fn day_of(year: i32, month: u32, day: u32) -> i32 {
    const BEFORE: [i32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    BEFORE[(month.clamp(1, 12) - 1) as usize] + i32::from(leap && month > 2) + day as i32 - 1
}

/// The season on a day of the person's own calendar, or none. Christmas runs from
/// 1 December to 6 January, Tết from two weeks before its first day to a week after.
///
/// Offer the season beside the four materials while this gives one, and go back to
/// the material the person had when it gives none.
pub fn on(year: i32, month: u32, day: u32) -> Option<Kind> {
    if month == 12 || (month == 1 && day <= 6) {
        return Some(Kind::Christmas);
    }
    let (m, d) = *TET.get(usize::try_from(year - FIRST).ok()?)?;
    let away = day_of(year, month, day) - day_of(year, m, d);
    (-14..=7).contains(&away).then_some(Kind::Tet)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seasons_come_and_go() {
        assert_eq!(on(2026, 11, 30), None);
        assert_eq!(on(2026, 12, 1), Some(Kind::Christmas));
        assert_eq!(on(2027, 1, 6), Some(Kind::Christmas));
        assert_eq!(on(2027, 1, 7), None);
        assert_eq!(on(2027, 1, 22), None);
        assert_eq!(on(2027, 1, 23), Some(Kind::Tet));
        assert_eq!(on(2027, 2, 13), Some(Kind::Tet));
        assert_eq!(on(2027, 2, 14), None);
        assert_eq!(on(2032, 2, 11), Some(Kind::Tet));
        assert_eq!((on(2026, 2, 17), on(2041, 2, 1), on(-5, 0, 0)), (None, None, None));
    }

    #[test]
    fn the_two_seasons_never_meet() {
        for year in FIRST..FIRST + TET.len() as i32 {
            assert_eq!(on(year, 1, 7), None, "{year}");
        }
    }
}
