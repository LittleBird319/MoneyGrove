using System; using System.Linq; using MoneyGrove;
static class LaterTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,25);
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=3000m, StartingDate="2026-11-01", Buffer=100m}; b.Accounts.Add(chk);
    // Alex's example: money to Sam, dated December 1, entered November 25.
    var t = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Sam", Amount=250m, Date=D(2026,12,1), Cleared=true}, null, true);
    t.CreatedAt = "2026-11-25T09:00:00";   // typed in on the 25th, whatever day the computer says it is
    Check(Ledger.Total(b, chk) == 3000m && Ledger.Cleared(b, chk) == 3000m, "dated December 1: the total and cleared balances don't change yet");
    Check(Ledger.Projected(b, chk) == 2750m && Ledger.LastLater(b, chk) == D(2026,12,1), "the projected balance includes it");
    Check(S.AccountRow(chk, 3000m, 3000m, 2750m, D(2026,12,1)) == "Checking, $3,000.00, by December 1 $2,750.00", "Home says the balance now and by December 1");
    Check(S.ProjectedSaid(chk, 2750m, D(2026,12,1), 3000m) == " By December 1, with entries dated later: $2,750.00.", "speaking the balance adds what it will be");
    Check(S.ProjectedSaid(chk, 3000m, null, 3000m) == "", "nothing extra when nothing is dated later");
    Schedule.TodayOverride = D(2026,12,1);
    Check(Ledger.Total(b, chk) == 2750m && Ledger.LastLater(b, chk) == null, "on December 1 it counts");
    Schedule.TodayOverride = D(2026,11,25);
    // A later payment still counts toward an overdraw.
    Check(Ledger.CheckOverdraw(b, chk, -2700m, null, D(2026,11,25)) == null, "spending $2,700 today doesn't warn: the December 1 entry hasn't happened");
    Check(Ledger.CheckOverdraw(b, chk, -2700m, null, D(2026,12,2)) != null, "but $2,700 dated December 2 does: by then the $250 has gone out");
    Check(TxnEditor.Check(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Amount=2800m, Date=D(2026,11,25)}, null) == null, "entering $2,800 today, $3,000 now with a $100 buffer: no warning");
    // Income dated later asks where it goes on its day, not now; and it's noticed when that day comes.
    var pay = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Paycheck", Amount=900m, Date=D(2026,11,28)}, null, true);
    pay.CreatedAt = "2026-11-25T09:30:00";
    Check(!Baskets.AsksWhereItGoes(b, pay), "a paycheck dated November 28 doesn't ask about baskets yet");
    Check(Ledger.Arrived(b, D(2026,11,25)).Count == 0, "nothing has arrived yet on the 25th");
    Schedule.TodayOverride = D(2026,11,28);
    Check(Baskets.AsksWhereItGoes(b, pay) && Ledger.Arrived(b, D(2026,11,25)).Select(x => x.Payee).SequenceEqual(new[]{"Paycheck"}), "on the 28th the paycheck has arrived, and asks where it goes");
    Check(Schedule.AsOf(D(2026,11,25), () => Ledger.Total(b, chk)) == 3000m && Schedule.Today == D(2026,11,28), "balances as of an earlier day, without changing today");
    Schedule.TodayOverride = D(2026,12,1);
    Check(Ledger.Arrived(b, D(2026,11,28)).Select(x => x.Payee).SequenceEqual(new[]{"Sam"}), "on December 1, Sam's arrives");
    b.Transactions.Remove(pay);
    Schedule.TodayOverride = D(2026,11,25);
    var ahead = Schedule.LookAhead(b, chk, 7);
    Check(ahead == null, "no look-ahead warning while there's enough");
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Rent", Amount=2700m, Date=D(2026,11,25)}, null, true);
    ahead = Schedule.LookAhead(b, chk, 7);
    Check(ahead != null && ahead.TriggerName == "Sam" && S.AttentionLookAhead(ahead).Contains("when Sam, $250.00, goes out"), "the look-ahead warning names the entry dated later");
    // Where a budget opens.
    Check(Ledger.StartAccount(b) == chk, "only one account: it opens straight into it");
    var sav = new Account{Name="Savings", Type=AccountTypes.Savings}; b.Accounts.Add(sav);
    Check(Ledger.StartAccount(b) == null, "two accounts, automatic: Home");
    b.Settings.OpenTo = sav.Id;
    Check(Ledger.StartAccount(b) == sav, "an account chosen in Settings: it opens there");
    sav.Closed = true;
    Check(Ledger.StartAccount(b) == chk, "a chosen account that's closed: automatic again (one open account left)");
    b.Settings.OpenTo = BudgetSettings.OpenToHome; sav.Closed = false;
    Check(Ledger.StartAccount(b) == null, "Home chosen: always Home");
    var round = Storage.Deserialize<Budget>(Storage.Serialize(b));
    Check(round.Settings.OpenTo == BudgetSettings.OpenToHome, "the choice is saved with the budget");
    Schedule.TodayOverride = null;
    return fails;
  }
}
