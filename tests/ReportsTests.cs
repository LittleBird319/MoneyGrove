using System; using System.Linq; using MoneyGrove;
static class ReportsTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,22);
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=500m, StartingDate="2026-10-01"};
    var sav = new Account{Name="Savings", Type=AccountTypes.Savings, StartingBalance=100m, StartingDate="2026-10-01"};
    b.Accounts.Add(chk); b.Accounts.Add(sav);
    Action<Account,string,decimal,DateTime,string> add = (a, kind, amt, d, cat) => TxnEditor.Apply(b, a, new TxnDraft{Kind=kind, Payee=cat+" place", Amount=amt, Date=d, Category=cat}, null, true);
    add(chk, TxnDraft.KindIn, 1000m, D(2026,10,3), "Income");
    add(chk, TxnDraft.KindOut, 300m, D(2026,10,5), "Rent");
    add(chk, TxnDraft.KindOut, 100m, D(2026,10,9), "Groceries");
    add(chk, TxnDraft.KindIn, 800m, D(2026,11,3), "Income");
    add(chk, TxnDraft.KindOut, 300m, D(2026,11,5), "Rent");
    add(chk, TxnDraft.KindOut, 50m, D(2026,11,8), "Groceries: Produce");
    add(chk, TxnDraft.KindRefund, 10m, D(2026,11,9), "Groceries");
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferOut, Amount=200m, Date=D(2026,11,10), OtherAccountId=sav.Id}, null, true);

    var nov = ReportPeriod.Make(ReportPeriod.ThisMonth, b);
    Check(nov.Name == "November 2026" && nov.Previous().Name == "October 2026" && nov.SoFar, "this month, last month, and \"so far\"");
    Check(Reports.MoneyIn(b, nov) == 800m && Reports.MoneyOut(b, nov) == 340m, "money in and out leave out transfers, and a refund lowers spending rather than counting as income");
    var io = Reports.Make(b, Reports.InOut, nov);
    Check(io.Summary.Contains("$800.00 came in and $340.00 was spent") && io.Summary.Contains("$60.00 less than October 2026"), "the month's summary: received, spent, and more or less than last month");
    Check(io.Rows.Last()[0] == "Total" && io.Columns.Count == 4, "a total row, with column headings");
    var sp = Reports.Make(b, Reports.Spending, nov);
    Check(sp.Rows[0][0] == "Rent" && sp.Rows.Any(r => r[0] == "Groceries" && r[1] == "$40.00" && r[3] == "$100.00" && r[4] == "$60.00 less"), "spending by category: subcategories count in their parent, compared with last month in neutral words");
    Check(sp.Summary.Contains("The most was Rent"), "spending summary names the biggest");
    var bal = Reports.Make(b, Reports.Balances, ReportPeriod.Make(ReportPeriod.LastMonth, b));
    Check(bal.Columns.Contains("All accounts") && bal.Rows.Last()[3] == "$1,200.00" && bal.Summary.Contains("went from $600.00"), "balances over time, with the total of all accounts");
    var year = Reports.Make(b, Reports.InOut, ReportPeriod.Make(ReportPeriod.ThisYear, b));
    Check(year.Rows.Count == 3 && year.Rows[0][0] == "October 2026", "a year goes month by month, starting when things began");
    var find = Reports.Make(b, Reports.Find, ReportPeriod.Make(ReportPeriod.All, b), "rent");
    Check(find.Rows.Count == 2 && find.Summary.StartsWith("2 transactions match"), "finding transactions by payee");
    Check(Reports.Make(b, Reports.Find, ReportPeriod.Make(ReportPeriod.All, b), "300").Rows.Count == 2, "and by amount");
    var custom = ReportPeriod.Make(ReportPeriod.Custom, b, D(2026,11,1), D(2026,11,10));
    Check(custom.Previous().Start == D(2026,10,22) && custom.Previous().End == D(2026,10,31), "a range of dates compares with the same number of days before it");
    var html = Reports.Html(sp);
    Check(html.Contains("<th scope=\"col\">Category</th>") && html.Contains("<caption>") && Reports.Csv(sp).StartsWith("\"Category\",\"Spent\""), "saved as a real table, or as CSV");
    Check(!sp.Rows.Any(r => r.Any(c => c.Contains("overspent"))), "no judging words");
    Schedule.TodayOverride = null;
    return fails;
  }
}
