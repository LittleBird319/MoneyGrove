using System; using System.IO; using System.Linq; using MoneyGrove;
static class ImportTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  static string Sample() {
    foreach (var p in new[] { "tests/sample-statement.pdf", "../tests/sample-statement.pdf", Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "../tests/sample-statement.pdf") })
      if (File.Exists(p)) return p;
    return "tests/sample-statement.pdf";
  }
  public static int Run(){
    Schedule.TodayOverride = D(2026,10,25);
    var lines = PdfText.Open(Sample()).Lines();
    Check(lines.Any(l => l.Text.Contains("GREEN MOUNTAIN GROCERY")), "PDF text comes out (compressed stream, simple font)");
    var st = StatementReader.Read(lines);
    Check(st.Lines.Count == 8 && st.StartBalance == 1000m && st.EndBalance == 1512.30m && st.AddsUp, "statement read: 8 lines, balances found, it adds up");
    Check(!st.UnsignedIsOut && st.Lines[1].Amount == 1200m && st.Lines[0].Amount == -45.20m, "minus means out, no sign means in (worked out from the balances)");
    Check(st.Lines[0].Date == D(2026,10,2) && st.Period == "October 2026", "dates and period");

    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Everyday Checking", StartingBalance=1000m, StartingDate="2026-10-01"};
    var sav = new Account{Name="Savings", Type=AccountTypes.Savings, StartingDate="2026-10-01"};
    b.Accounts.Add(chk); b.Accounts.Add(sav);
    var pay = new Recurring{Name="Acme paycheck", Kind=RecKinds.Income, Amount=1200m, AccountId=chk.Id}; Schedule.Start(pay, D(2026,10,3)); b.Recurring.Add(pay);
    var water = new Recurring{Name="City water", Amount=40m, AmountVaries=true, AccountId=chk.Id}; Schedule.Start(water, D(2026,10,4)); b.Recurring.Add(water);
    var rent = new Recurring{Name="Rent", Amount=450m, AccountId=chk.Id}; Schedule.Start(rent, D(2026,10,15)); b.Recurring.Add(rent);
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Green Mountain", Amount=45.20m, Date=D(2026,10,1)}, null, true);
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Coffee", Amount=4.50m, Date=D(2026,10,5)}, null, true);
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Coffee", Amount=4.50m, Date=D(2026,10,6)}, null, true);
    // an earlier purchase at the bookshop, in another account, teaches the category
    TxnEditor.Apply(b, sav, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Bookshop", Amount=1m, Date=D(2026,10,2), Category="Books"}, null, true);

    var plan = Importer.Plan(b, chk, st);
    Func<string, ImportItem> item = d => plan.First(i => i.Line.Description.StartsWith(d));
    Check(item("GREEN").Kind == ImportKind.Match, "an entry with the same amount a day apart is matched");
    Check(item("PAYROLL").Kind == ImportKind.PaysBill && item("CITY").Kind == ImportKind.PaysBill && item("RENT").Kind == ImportKind.PaysBill, "paycheck, a varying bill and rent are matched to what was set up");
    var coffees = plan.Where(i => i.Line.Description == "COFFEE CORNER").ToList();
    Check(coffees.All(c => c.Kind == ImportKind.Match) && coffees[0].Match.When == D(2026,10,5) && coffees[1].Match.When == D(2026,10,6), "two alike purchases each match the entry on their own day");
    Check(item("TRANSFER").Kind == ImportKind.Transfer && item("TRANSFER").Other.Id == sav.Id, "a transfer to savings is recognized");
    Check(item("BOOKSHOP").Kind == ImportKind.New && item("BOOKSHOP").Category == "Books", "a new payee gets the category used for it before");

    var r = Importer.Apply(b, chk, plan, "pdf");
    Check(Ledger.Total(b, chk) == 1512.30m && Ledger.Cleared(b, chk) == 1512.30m, "after the import the account matches the statement, all cleared");
    Check(Ledger.Total(b, sav) == 99m, "the transfer reached savings once");
    Check(Schedule.Scheduled(rent) == D(2026,11,15) && b.Transactions.Any(t => t.RecurringId == water.Id && t.Amount == -38.60m), "bills are marked paid with the statement's amounts");
    var again = Importer.Plan(b, chk, st);
    Check(again.All(i => i.Kind == ImportKind.AlreadyImported), "importing the same statement again skips every line");

    // two possible entries on the same day: asked about, not guessed
    var b2 = new Budget(); b2.FixUp();
    var c2 = new Account{Name="Checking", StartingBalance=1000m, StartingDate="2026-10-01"}; b2.Accounts.Add(c2);
    TxnEditor.Apply(b2, c2, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Coffee", Amount=4.50m, Date=D(2026,10,5)}, null, true);
    TxnEditor.Apply(b2, c2, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Coffee shop", Amount=4.50m, Date=D(2026,10,5)}, null, true);
    var p2 = Importer.Plan(b2, c2, st);
    var first = p2.First(i => i.Line.Description == "COFFEE CORNER");
    Check(first.Kind == ImportKind.Ambiguous && first.Candidates.Count == 2, "two possible matches go to a question");
    Importer.Apply(b2, c2, p2, "pdf");
    Check(b2.ImportQuestions.Count == 1 && Ledger.Attention(b2).Any(x => x.ImportQuestionId != null), "the question shows in Needs attention");
    var q = b2.ImportQuestions[0];
    Importer.Answer(b2, q, q.CandidateIds[1], false);
    Check(b2.ImportQuestions.Count == 0 && b2.FindTxn(q.CandidateIds[1]).Cleared && b2.FindTxn(q.CandidateIds[1]).ImportKey != null, "answering clears the chosen entry");
    Check(Importer.Plan(b2, c2, st).All(i => i.Kind == ImportKind.AlreadyImported), "and the line isn't imported again");

    // the starting balance already counts what came before it
    var b3 = new Budget(); b3.FixUp();
    var c3 = new Account{Name="Checking", StartingBalance=1512.30m, StartingDate="2026-10-10"}; b3.Accounts.Add(c3);
    var p3 = Importer.Plan(b3, c3, st);
    Check(p3.Count(i => i.Kind == ImportKind.BeforeStart) == 6 && p3.Where(i => i.Kind == ImportKind.BeforeStart).All(i => !i.Include), "lines before the starting date are left out to start with");

    Check(Importer.Similar("DoorDash DD *DoorDash Hannaford", "Hannaford groceries") && !Importer.Similar("Pe3 Hlp Brattleboro VT", "Rent"), "telling payees apart");
    int sign; Check(StatementReader.ParseMoney("+ $2,878.20", out sign) == 2878.20m && sign == 1 && StatementReader.ParseMoney("(12.40)", out sign) == 12.40m && sign == -1 && StatementReader.ParseMoney("5.00 CR", out sign) == 5m && sign == 1, "reading amounts and their signs");
    Schedule.TodayOverride = null;
    return fails;
  }
}
