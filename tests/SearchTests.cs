using System; using System.Linq; using MoneyGrove;
static class SearchTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,23);
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=1000m, StartingDate="2026-10-01"};
    var visa = new Account{Name="Visa", Type=AccountTypes.CreditCard, StartingBalance=-1000m, CreditLimit=3000m, StartingDate="2026-10-01"};
    b.Accounts.Add(chk); b.Accounts.Add(visa);
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Walmart", Amount=42.17m, Date=D(2026,11,3), Category="Groceries"}, null, true);
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Electric company", Amount=88m, Date=D(2026,11,10), Category="Utilities"}, null, true);
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Paycheck", Amount=42.17m, Date=D(2026,11,15), Category="Income"}, null, true);
    TxnEditor.Apply(b, visa, new TxnDraft{Kind=TxnDraft.KindOut, Payee="walmart.com", Amount=15m, Date=D(2026,11,10), Category="Household"}, null, true);

    var r = TransactionSearch.Find(b, new SearchQuery{Text="walmart"});
    Check(r.Count == 2 && r[0].Payee == "walmart.com", "by name, any case, every account, newest first");
    r = TransactionSearch.Find(b, new SearchQuery{Text="groc"});
    Check(r.Count == 1 && r[0].Payee == "Walmart", "a category matches as well as a payee");
    r = TransactionSearch.Find(b, new SearchQuery{Text="walmart", AccountId=visa.Id});
    Check(r.Count == 1 && r[0].AccountId == visa.Id, "just one account");

    decimal? lo, hi;
    Check(TransactionSearch.TryAmounts("$42.17", out lo, out hi) && lo == 42.17m && hi == 42.17m, "one amount reads as exactly that");
    r = TransactionSearch.Find(b, new SearchQuery{Min=lo, Max=hi});
    Check(r.Count == 2, "an amount finds money in and money out alike");
    Check(TransactionSearch.TryAmounts("10 to 50", out lo, out hi) && lo == 10m && hi == 50m, "a range with 'to'");
    Check(TransactionSearch.TryAmounts("50-10", out lo, out hi) && lo == 10m && hi == 50m, "a range with a dash, either way round");
    Check(TransactionSearch.TryAmounts("-15", out lo, out hi) && lo == 15m && hi == 15m, "a minus sign alone isn't a range");
    Check(TransactionSearch.TryAmounts("", out lo, out hi) && lo == null && hi == null, "empty amount means any amount");
    Check(!TransactionSearch.TryAmounts("lots", out lo, out hi), "words aren't an amount");
    r = TransactionSearch.Find(b, new SearchQuery{Min=10m, Max=50m});
    Check(r.Count == 3, "a range of amounts");

    DateTime? f, t;
    Check(TransactionSearch.TryDates("11/10/2026", "", Schedule.Today, false, out f, out t) == null && f == D(2026,11,10) && t == D(2026,11,10), "a date alone is that one day");
    r = TransactionSearch.Find(b, new SearchQuery{From=f, To=t});
    Check(r.Count == 2, "by date");
    Check(TransactionSearch.TryDates("11/15/2026", "11/1/2026", Schedule.Today, false, out f, out t) == null && f == D(2026,11,1) && t == D(2026,11,15), "a date range, either way round");
    Check(TransactionSearch.TryDates("", "11/5/2026", Schedule.Today, false, out f, out t) == null && f == null && t == D(2026,11,5), "through date alone: everything up to then");
    Check(TransactionSearch.TryDates("soon", "", Schedule.Today, false, out f, out t) == "date", "a date that can't be read is named");
    r = TransactionSearch.Find(b, new SearchQuery{Text="walmart", From=D(2026,11,1), To=D(2026,11,5)});
    Check(r.Count == 1 && r[0].Payee == "Walmart", "name and date together must both match");
    Check(TransactionSearch.Find(b, new SearchQuery()).Count == 0, "nothing asked, nothing found");

    // The all accounts total includes credit cards, with what's owed as a minus.
    Check(Ledger.AllAccountsTotal(b) == (1000m - 42.17m - 88m + 42.17m) + (-1000m - 15m), "all accounts total counts money owed on a card as a minus");
    Check(Ledger.HasCards(b) && Ledger.OwedOnCards(b) == 1015m, "how much is owed on cards");
    Check(Ledger.AllAccountsTotalSaid(b).StartsWith("All accounts total, including credit cards: minus $103.00") || Ledger.AllAccountsTotalSaid(b).Contains("including credit cards"), "the total says it includes credit cards");
    Console.WriteLine("   said: " + Ledger.AllAccountsTotalSaid(b));
    Schedule.TodayOverride = null;
    return fails;
  }
}
