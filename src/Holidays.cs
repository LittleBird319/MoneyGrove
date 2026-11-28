// Money Grove - US bank holidays: the days the Federal Reserve is closed, so banks don't move money.
// A holiday on a Sunday is kept on the Monday after. One on a Saturday isn't moved (banks are open that Friday).
// Used by the weekend rules for bills and income, when the budget's setting says to count them.

using System;
using System.Collections.Generic;

namespace MoneyGrove
{
    public static class Holidays
    {
        /// <summary>The holiday's name if banks are closed that day, otherwise null.</summary>
        public static string BankHoliday(DateTime d)
        {
            d = d.Date;
            foreach (var h in ForYear(d.Year)) if (h.Key == d) return h.Value;
            return null;
        }

        public static bool IsBankHoliday(DateTime d) { return BankHoliday(d) != null; }

        /// <summary>Every bank holiday in a year, on the day banks are closed for it.</summary>
        public static List<KeyValuePair<DateTime, string>> ForYear(int year)
        {
            var list = new List<KeyValuePair<DateTime, string>>();
            Action<DateTime, string> add = (day, name) => list.Add(new KeyValuePair<DateTime, string>(day, name));
            Action<int, int, string> fixedDay = (month, day, name) =>
            {
                var date = new DateTime(year, month, day);
                if (date.DayOfWeek == DayOfWeek.Sunday) date = date.AddDays(1);   // kept on the Monday
                if (date.DayOfWeek != DayOfWeek.Saturday) add(date, name);         // a Saturday holiday closes nothing extra
            };
            fixedDay(1, 1, S.HolidayNewYear);
            add(Nth(year, 1, DayOfWeek.Monday, 3), S.HolidayMlk);
            add(Nth(year, 2, DayOfWeek.Monday, 3), S.HolidayPresidents);
            add(Last(year, 5, DayOfWeek.Monday), S.HolidayMemorial);
            if (year >= 2022) fixedDay(6, 19, S.HolidayJuneteenth);
            fixedDay(7, 4, S.HolidayIndependence);
            add(Nth(year, 9, DayOfWeek.Monday, 1), S.HolidayLabor);
            add(Nth(year, 10, DayOfWeek.Monday, 2), S.HolidayColumbus);
            fixedDay(11, 11, S.HolidayVeterans);
            add(Nth(year, 11, DayOfWeek.Thursday, 4), S.HolidayThanksgiving);
            fixedDay(12, 25, S.HolidayChristmas);
            return list;
        }

        static DateTime Nth(int year, int month, DayOfWeek day, int n)
        {
            var d = new DateTime(year, month, 1);
            while (d.DayOfWeek != day) d = d.AddDays(1);
            return d.AddDays(7 * (n - 1));
        }

        static DateTime Last(int year, int month, DayOfWeek day)
        {
            var d = new DateTime(year, month, DateTime.DaysInMonth(year, month));
            while (d.DayOfWeek != day) d = d.AddDays(-1);
            return d;
        }

        /// <summary>
        /// Whether a new budget counts bank holidays before the user chooses: yes when Windows is set to the United States.
        /// </summary>
        public static bool DefaultOn()
        {
            try { return System.Globalization.RegionInfo.CurrentRegion.TwoLetterISORegionName == "US"; }
            catch { return false; }
        }
    }
}
