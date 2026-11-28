using System; using System.Linq; using MoneyGrove;
static class EarlyTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    // Friday, November 27, 2026 is payday. Up to two weekdays early: Wednesday the 25th.
    Check(Schedule.EarliestFor(D(2026,11,27), 2) == D(2026,11,25), "two weekdays before a Friday is Wednesday");
    Check(Schedule.EarliestFor(D(2026,11,30), 2) == D(2026,11,26), "two weekdays before a Monday skips the weekend: Thursday");
    Check(Schedule.EarliestFor(D(2026,11,27), 0) == D(2026,11,27), "not early: the day itself");
    Check(Schedule.AdjustWeekend(D(2026,11,28), WeekendRules.Nearest) == D(2026,11,27) && Schedule.AdjustWeekend(D(2026,11,29), WeekendRules.Nearest) == D(2026,11,30), "nearest weekday: Saturday to Friday, Sunday to Monday");

    // Payday falls on Saturday the 28th, moved to Friday, and can come 2 weekdays early.
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=100m, Buffer=0m}; b.Accounts.Add(chk);
    var pay = new Recurring{Kind=RecKinds.Income, Name="Paycheck", Amount=1200m, AccountId=chk.Id, Frequency=Frequencies.EveryTwoWeeks, Weekend=WeekendRules.Before, EarlyDays=2};
    Schedule.Start(pay, D(2026,11,28)); b.Recurring.Add(pay);
    Check(Schedule.Due(pay) == D(2026,11,27) && Schedule.Earliest(pay) == D(2026,11,25), "the weekend move comes first, then early counts back from Friday");

    Schedule.TodayOverride = D(2026,11,24);
    Check(Schedule.State(pay) != DueState.CanComeNow && !Schedule.NeedingAttention(b).Contains(pay), "Tuesday: not yet");
    Check(S.AttentionRecurring(b, pay).Contains("can arrive as early as Wednesday"), "says how early it can arrive");
    Schedule.TodayOverride = D(2026,11,25);
    Check(Schedule.State(pay) == DueState.CanComeNow && Schedule.NeedingAttention(b).Contains(pay), "Wednesday: income could arrive, so it needs attention");
    Console.WriteLine("   said: " + S.AttentionRecurring(b, pay));
    Check(S.DueStateName(pay) == "Could arrive any day now", "its status");

    // A bill that can come out early is counted from its earliest day when looking ahead; income only from its due date.
    var rent = new Recurring{Kind=RecKinds.Bill, Name="Rent", Amount=150m, AccountId=chk.Id, Frequency=Frequencies.Monthly, EarlyDays=2};
    Schedule.Start(rent, D(2026,12,1)); b.Recurring.Add(rent);   // Tuesday, December 1: earliest Friday, November 27
    Schedule.TodayOverride = D(2026,11,25);
    var w = Schedule.LookAhead(b, chk, 2);
    Check(w != null && w.Trigger == rent && w.Date == D(2026,11,27), "an early bill counts from the earliest day it could come out");
    b.Settings.CountExpectedIncome = true;
    w = Schedule.LookAhead(b, chk, 2);
    Check(w != null && w.Trigger == rent, "on the same day, money out is still counted before money in, to be safe");
    rent.EarlyDays = 0;
    Check(Schedule.LookAhead(b, chk, 2) == null, "not early: rent is outside the two days");

    // Importing: a deposit on Wednesday matches the paycheck due Friday.
    Check(Schedule.DaysFromWindow(pay, D(2026,11,25)) == 0 && Schedule.DaysFromWindow(pay, D(2026,11,24)) == 1 && Schedule.DaysFromWindow(pay, D(2026,11,29)) == 2, "how far a date is from when it can come");
    Schedule.TodayOverride = null;
    return fails;
  }
}
