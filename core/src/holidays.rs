//! US bank holidays: the days the Federal Reserve is closed, so banks don't move money. A holiday on a
//! Sunday is kept on the Monday after. One on a Saturday isn't moved (banks are open that Friday).

use chrono::{Datelike, Days, NaiveDate, Weekday};

use crate::s;

/// The holiday's name if banks are closed that day.
pub fn bank_holiday(d: NaiveDate) -> Option<&'static str> {
    for_year(d.year()).into_iter().find(|(day, _)| *day == d).map(|(_, n)| n)
}

pub fn is_bank_holiday(d: NaiveDate) -> bool {
    bank_holiday(d).is_some()
}

/// Every bank holiday in a year, on the day banks are closed for it.
pub fn for_year(year: i32) -> Vec<(NaiveDate, &'static str)> {
    let mut list = Vec::new();
    let fixed = |list: &mut Vec<(NaiveDate, &'static str)>, month: u32, day: u32, name: &'static str| {
        let mut date = NaiveDate::from_ymd_opt(year, month, day).expect("valid");
        if date.weekday() == Weekday::Sun {
            date = date + Days::new(1);
        }
        if date.weekday() != Weekday::Sat {
            list.push((date, name));
        }
    };
    fixed(&mut list, 1, 1, s::HOLIDAY_NEW_YEAR);
    list.push((nth(year, 1, Weekday::Mon, 3), s::HOLIDAY_MLK));
    list.push((nth(year, 2, Weekday::Mon, 3), s::HOLIDAY_PRESIDENTS));
    list.push((last(year, 5, Weekday::Mon), s::HOLIDAY_MEMORIAL));
    if year >= 2022 {
        fixed(&mut list, 6, 19, s::HOLIDAY_JUNETEENTH);
    }
    fixed(&mut list, 7, 4, s::HOLIDAY_INDEPENDENCE);
    list.push((nth(year, 9, Weekday::Mon, 1), s::HOLIDAY_LABOR));
    list.push((nth(year, 10, Weekday::Mon, 2), s::HOLIDAY_COLUMBUS));
    fixed(&mut list, 11, 11, s::HOLIDAY_VETERANS);
    list.push((nth(year, 11, Weekday::Thu, 4), s::HOLIDAY_THANKSGIVING));
    fixed(&mut list, 12, 25, s::HOLIDAY_CHRISTMAS);
    list
}

fn nth(year: i32, month: u32, day: Weekday, n: u64) -> NaiveDate {
    let mut d = NaiveDate::from_ymd_opt(year, month, 1).expect("valid");
    while d.weekday() != day {
        d = d + Days::new(1);
    }
    d + Days::new(7 * (n - 1))
}

fn last(year: i32, month: u32, day: Weekday) -> NaiveDate {
    let mut d = crate::dates::last_of_month(year, month);
    while d.weekday() != day {
        d = d - Days::new(1);
    }
    d
}

/// Whether a new budget counts bank holidays before the user chooses: yes when Windows is set to the United States.
pub fn default_on() -> bool {
    crate::region::is_us()
}
