using System; using System.Linq; using MoneyGrove;
static class BadgeTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,24);
    var b = new Budget(); b.FixUp(); var chk = new Account{Name="Checking", StartingBalance=2000m}; b.Accounts.Add(chk);
    var rent = new Recurring{Kind=RecKinds.Bill, Name="Rent", Amount=900m, AccountId=chk.Id, Frequency=Frequencies.Monthly}; Schedule.Start(rent, D(2026,11,24)); b.Recurring.Add(rent);
    var paid = Schedule.MarkPaid(b, rent, 900m, D(2026,11,24), "");
    var once = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Kroger", Amount=40m, Cleared=true}, null, true);
    Check(Icons.ForTxnWithBadges(b, paid) == Icons.Rent + "|r|u", "a rent payment: house, repeat sign, drop not filled yet");
    Check(Icons.ForTxnWithBadges(b, once) == IconArt.Cart + "|c", "a one-time cleared purchase: cart and a filled drop, no repeat sign");
    paid.Cleared = true;
    Check(Icons.ForTxnWithBadges(b, paid).EndsWith("|r|c"), "once cleared, the drop is filled");
    Check(S.RepeatsShort(rent) == "repeats monthly", "says how often: monthly");
    Check(S.RepeatsShort(new Recurring{Frequency=Frequencies.EveryTwoWeeks}) == "repeats every two weeks" && S.RepeatsShort(new Recurring{Frequency=Frequencies.Weekly}) == "repeats weekly"
          && S.RepeatsShort(new Recurring{Frequency=Frequencies.TwiceAMonth}) == "repeats twice a month" && S.RepeatsShort(new Recurring{Frequency=Frequencies.Yearly}) == "repeats yearly", "and the other schedules");
    Check(S.RepeatsShort(new Recurring{Frequency=Frequencies.Custom, CustomEvery=3, CustomUnit="months"}) == "repeats every 3 months" && S.RepeatsShort(new Recurring{Frequency=Frequencies.Custom, CustomEvery=1, CustomUnit="weeks"}) == "repeats every week", "another schedule");
    rent.Paused = true;
    Check(S.RepeatsShort(rent) == "repeats monthly, paused", "a paused one says so");
    b.Recurring.Remove(rent);
    Check(!Icons.ForTxnWithBadges(b, paid).Contains("|r"), "once the bill is ended and gone, its old payments don't show the repeat sign");
    Schedule.TodayOverride = null;
    return fails;
  }
}
