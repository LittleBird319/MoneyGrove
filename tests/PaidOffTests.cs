using System; using System.Linq; using MoneyGrove;
static class PaidOffTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,24);
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=5000m, StartingDate="2026-09-01"}; b.Accounts.Add(chk);
    // A card that carried a balance since September, paid off in November: celebrated.
    var visa = new Account{Name="Visa", Type=AccountTypes.CreditCard, StartingBalance=-400m, CreditLimit=1000m, StartingDate="2026-09-01"}; b.Accounts.Add(visa);
    Check(!Ledger.IsPaidOff(b, visa) && Ledger.LastOwingDays(b, visa) == -1, "while money is owed, it isn't paid off");
    TxnEditor.Apply(b, visa, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Payment", Amount=400m, Date=D(2026,11,20)}, null, true);
    Check(Ledger.IsPaidOff(b, visa) && Ledger.LastOwingDays(b, visa) == 80 && Ledger.WorthCelebrating(b, visa), "paid off after 80 days owing: celebrated");
    // A card charged and paid in full within the month: paid off, but not celebrated.
    var disc = new Account{Name="Discover", Type=AccountTypes.CreditCard, StartingBalance=0m, CreditLimit=1000m, StartingDate="2026-09-01"}; b.Accounts.Add(disc);
    Check(!Ledger.IsPaidOff(b, disc), "a card that never owed anything isn't 'paid off'");
    TxnEditor.Apply(b, disc, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Kroger", Amount=60m, Date=D(2026,11,2)}, null, true);
    TxnEditor.Apply(b, disc, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Payment", Amount=60m, Date=D(2026,11,18)}, null, true);
    Check(Ledger.IsPaidOff(b, disc) && !Ledger.WorthCelebrating(b, disc), "paying in full after 16 days: no fanfare");
    // A loan: any payoff is celebrated, and it behaves like money owed.
    var car = new Account{Name="Car loan", Type=AccountTypes.Loan, StartingBalance=-300m, StartingDate="2026-11-10"}; b.Accounts.Add(car);
    Check(car.IsCredit && car.IsLoan && !car.IsCard, "a loan is money owed, not a card");
    Check(Ledger.OwedKinds(b) == "credit cards and loans" && S.AllAccountsTotalWithCards("$1.00", Ledger.OwedKinds(b)).Contains("including credit cards and loans"), "the all accounts total says it includes loans");
    Check(Ledger.AllAccountsTotal(b) == 5000m - 300m, "and counts what's owed on the loan as a minus");
    Check(Ledger.CheckOverdraw(b, car, -50m, null) == null, "no overdraw warning on a loan (there's no limit to run into)");
    TxnEditor.Apply(b, car, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Final payment", Amount=300m, Date=D(2026,11,15)}, null, true);
    Check(Ledger.WorthCelebrating(b, car), "a loan paid off after only 5 days is still celebrated");
    // Pictures and words.
    Check(Icons.ForAccount(b, car) == IconArt.Loan && Icons.ForAccount(b, visa) == IconArt.Credit, "a loan paper for a loan, a card for a card");
    Check(S.GardenCard("Visa", 0m, false, true).Contains("sprout") && S.CardRowWords(0m, false, true).Contains("paid off"), "paid off: the sprout, in words");
    Check(S.PaidOffSaid("Visa", "Pip", true) == "Visa is paid off. Pip planted a sprout where the stairs were." && S.PaidOffSaid("Visa", "Pip", false) == "Visa is paid off.", "what's said when it's paid off");
    Check(S.DraftKindName(TxnDraft.KindIn, car) == "Payment (money in)", "a loan's money in is a payment");
    Check(S.AccountTypeName(AccountTypes.Loan).StartsWith("Loan"), "Loan is an account type");
    Schedule.TodayOverride = null;
    return fails;
  }
}
