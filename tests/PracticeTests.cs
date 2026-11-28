using System; using System.Linq; using MoneyGrove;
static class PracticeTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    foreach (var day in new[]{ new DateTime(2026,11,25), new DateTime(2026,1,1), new DateTime(2026,2,28), new DateTime(2026,12,31), new DateTime(2027,3,15) })
    {
      Schedule.TodayOverride = day;
      string when = day.ToString("MMM d yyyy");
      Budget b = null;
      try { b = Practice.Make(day); } catch (Exception ex) { Check(false, when + ": practice budget made (" + ex.Message + ")"); continue; }
      var chk = b.Accounts.First(a => a.Name == "Everyday checking");
      Check(b.IsPractice && b.Name == "Practice budget" && b.Settings.SetupFinished, when + ": marked as the practice budget");
      Check(b.Accounts.Count == 4 && b.Recurring.Count == 7 && b.Goals.Count == 3, when + ": four accounts, seven bills and income, three goals");
      Check(Ledger.Total(b, chk) == 1420m + 1150m - 86.42m - 12.99m - 38m - 24.50m - 54.18m - 150m - 100m, when + ": checking adds up (the gift dated later not yet counted)");
      Check(Ledger.Projected(b, chk) == Ledger.Total(b, chk) - 30m, when + ": the gift dated later shows in what's coming");
      Check(b.Recurring.All(r => Schedule.Due(r) >= day), when + ": nothing is overdue");
      Check(b.Transactions.Any(t => t.InterestOf != null && t.Amount == -25m), when + ": a card payment with interest");
      var att = Ledger.Attention(b);
      Check(att.Any(i => i.Urgency == 1), when + ": something needs attention (a bill coming soon)");
      Check(!att.Any(i => i.Urgency == 0), when + ": no overdraw warning to start with");
      Check(Baskets.NotInABasket(b, Baskets.ThisMonth) >= 0, when + ": baskets don't hold more than there is");
      Check(Goals.Saved(b, b.Goals.First(g => g.Name == "Emergency fund")) == 650m && Goals.Saved(b, b.Goals.First(g => g.Name == "Vacation")) == 100m, when + ": goals part way");
      var round = Storage.Deserialize<Budget>(Storage.Serialize(b)); round.FixUp();
      Check(round.IsPractice && round.Transactions.Count == b.Transactions.Count, when + ": saves and opens again");
    }
    Schedule.TodayOverride = null;
    return fails;
  }
}
