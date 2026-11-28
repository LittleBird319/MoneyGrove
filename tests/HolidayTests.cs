using System; using System.Linq; using MoneyGrove;
static class HolidayTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    var h26 = Holidays.ForYear(2026).Select(h => h.Key).ToList();
    Check(h26.Count == 10, "ten bank closings in 2026 (July 4 is a Saturday)");
    Check(Holidays.BankHoliday(D(2026,11,26)) == "Thanksgiving" && Holidays.BankHoliday(D(2026,1,19)) == "Martin Luther King Jr. Day"
          && Holidays.BankHoliday(D(2026,5,25)) == "Memorial Day" && Holidays.BankHoliday(D(2026,9,7)) == "Labor Day"
          && Holidays.BankHoliday(D(2026,10,12)) == "Columbus Day" && Holidays.BankHoliday(D(2026,2,16)) == "Presidents Day", "the Monday and Thursday holidays");
    Check(Holidays.BankHoliday(D(2026,7,3)) == null && Holidays.BankHoliday(D(2026,7,4)) == null, "July 4, 2026 is a Saturday: banks aren't closed the Friday");
    Check(Holidays.BankHoliday(D(2027,12,27)) == null && Holidays.BankHoliday(D(2027,12,25)) == null, "Christmas 2027 is a Saturday: nothing extra closed");
    Check(Holidays.BankHoliday(D(2026,6,19)) == "Juneteenth" && Holidays.BankHoliday(D(2027,6,21)) == null && Holidays.BankHoliday(D(2027,7,5)) == "Independence Day", "a Sunday holiday is kept on the Monday");
    Check(Holidays.BankHoliday(D(2026,11,11)) == "Veterans Day" && Holidays.BankHoliday(D(2026,12,25)) == "Christmas Day" && Holidays.BankHoliday(D(2027,1,1)) == "New Year's Day", "fixed-date holidays");

    Schedule.BankHolidays = true;
    Check(Schedule.AdjustWeekend(D(2026,11,26), WeekendRules.Before) == D(2026,11,25), "Thanksgiving, business day before: Wednesday");
    Check(Schedule.AdjustWeekend(D(2026,11,26), WeekendRules.After) == D(2026,11,27), "Thanksgiving, business day after: Friday");
    Check(Schedule.AdjustWeekend(D(2026,9,7), WeekendRules.Nearest) == D(2026,9,8), "Labor Day, nearest: Tuesday (one day) over Friday (three)");
    Check(Schedule.AdjustWeekend(D(2026,9,6), WeekendRules.After) == D(2026,9,8), "Sunday before Labor Day, after: skips the holiday Monday to Tuesday");
    Check(Schedule.AdjustWeekend(D(2026,9,6), WeekendRules.Nearest) == D(2026,9,4), "Sunday before Labor Day, nearest: Friday and Tuesday are as near, so the one before");
    Check(Schedule.AdjustWeekend(D(2026,11,26), WeekendRules.AsIs) == D(2026,11,26), "left where it falls stays put");
    Check(Schedule.EarliestFor(D(2026,11,27), 2) == D(2026,11,24), "two business days before the Friday after Thanksgiving: Tuesday");

    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=100m}; b.Accounts.Add(chk);
    var pay = new Recurring{Kind=RecKinds.Income, Name="Paycheck", Amount=900m, AccountId=chk.Id, Frequency=Frequencies.Monthly, Weekend=WeekendRules.Before};
    Schedule.Start(pay, D(2026,12,25)); b.Recurring.Add(pay);
    Schedule.TodayOverride = D(2026,12,20);
    Check(Schedule.Due(pay) == D(2026,12,24), "a paycheck on Christmas comes the day before");
    Console.WriteLine("   said: " + S.AttentionRecurring(b, pay));
    Check(S.AttentionRecurring(b, pay).Contains("moved from Friday, December 25, for Christmas Day"), "says it was moved for the holiday");

    Schedule.BankHolidays = false;
    Check(Schedule.Due(pay) == D(2026,12,25) && !S.AttentionRecurring(b, pay).Contains("moved"), "with holidays turned off, Christmas is an ordinary Friday");
    Schedule.TodayOverride = null;
    return fails;
  }
}
