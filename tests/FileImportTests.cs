using System; using System.IO; using System.Linq; using MoneyGrove;
static class FileImportTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  static string Dir() {
    foreach (var p in new[] { "tests/samples", "../tests/samples", Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "../tests/samples") })
      if (Directory.Exists(p)) return p;
    return "tests/samples";
  }
  static byte[] Bytes(string f) { return File.ReadAllBytes(Path.Combine(Dir(), f)); }
  static Statement Csv(string f, Account a = null) {
    var rows = StatementFiles.CsvRows(StatementFiles.Text(Bytes(f)));
    var map = StatementFiles.Guess(rows);
    return StatementFiles.ReadCsv(rows, map, StatementFiles.GuessUnsignedIsOut(rows, map, a), map.DayFirst);
  }
  static decimal Sum(Statement s) { return s.Lines.Sum(l => l.Amount); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,2);
    Check(StatementFiles.Detect("x.ofx", Bytes("bank-sgml.ofx")) == StatementFileType.Ofx && StatementFiles.Detect("x.qfx", Bytes("card-xml.qfx")) == StatementFileType.Ofx
       && StatementFiles.Detect("x.qif", Bytes("bank.qif")) == StatementFileType.Qif && StatementFiles.Detect("x.csv", Bytes("amex-card.csv")) == StatementFileType.Csv, "file types are told apart by their contents");

    var ofx = StatementFiles.ReadOfx(StatementFiles.Text(Bytes("bank-sgml.ofx")));
    Check(ofx.Lines.Count == 8 && Sum(ofx) == 512.30m && ofx.EndBalance == 1512.30m && ofx.Lines[0].Id == "2026100201", "OFX (older SGML style): 8 lines, ids, ending balance");
    Check(ofx.Lines[2].Details.StartsWith("Check 1042") && ofx.Lines[7].Description == "BOOKSHOP & CAFE" && ofx.Lines[0].Date == D(2026,10,2) && ofx.Period == "October 2026", "OFX check numbers, escaped characters, dates, period");
    var qfx = StatementFiles.ReadOfx(StatementFiles.Text(Bytes("card-xml.qfx")));
    Check(qfx.Lines.Count == 3 && Sum(qfx) == 166.63m && qfx.EndBalance == -266.53m && qfx.Lines[1].Description == "GAS STATION 55", "QFX (newer XML style) for a card: charges negative, payment positive");

    var qif = StatementFiles.ReadQif(StatementFiles.Text(Bytes("bank.qif")), null);
    Check(qif.Lines.Count == 5 && Sum(qif) == 971.30m && qif.Lines[0].Date == D(2026,10,2) && qif.Lines[0].Category == "Food: Groceries", "QIF: dates like 10/ 2'26, categories");
    Check(qif.Lines[3].TransferAccountName == "Savings" && qif.Lines[2].Details.StartsWith("Check 1042") && qif.Lines[4].Details == "A birthday present", "QIF: transfers, check numbers, memos");

    var chase = Csv("chase-checking.csv");
    Check(chase.Lines.Count == 8 && Sum(chase) == 512.30m && chase.Lines.Any(l => l.Description == "PAYROLL ACME CO" && l.Amount == 1200m), "CSV like Chase: a Details column of DEBIT and CREDIT isn't taken for the description");
    var bofa = Csv("bofa-checking.csv");
    Check(bofa.Lines.Count == 6 && Sum(bofa) == 512.30m && bofa.Lines[1].Amount == 1200m, "CSV like Bank of America: summary lines on top and the balance line skipped, quoted amounts with commas");
    var cap = Csv("capitalone-card.csv");
    Check(cap.Lines.Count == 4 && Sum(cap) == 121.73m && cap.Lines[2].Amount == -44.90m && cap.Lines[3].Category == "Payment/Credit" && cap.Lines[0].Date == D(2026,10,2), "CSV like Capital One: separate debit and credit columns, ISO dates, category column");
    var wf = Csv("wellsfargo-checking.csv");
    Check(wf.Lines.Count == 4 && Sum(wf) == 659.90m && wf.Lines[3].Description == "BOOKSHOP" && wf.Lines[0].Date == D(2026,10,2), "CSV like Wells Fargo: no headings at all");
    var eu = Csv("european-semicolon.csv");
    Check(eu.Lines.Count == 4 && Sum(eu) == 659.90m && eu.Lines[0].Date == D(2026,10,2) && eu.Lines[1].Amount == 1200m, "CSV with semicolons, day-first dates and decimal commas");
    var card = new Account { Name = "Amex", Type = AccountTypes.CreditCard };
    var amex = Csv("amex-card.csv", card);
    Check(amex.Lines.Count == 4 && amex.Lines[2].Amount == -44.90m && amex.Lines[3].Amount == 250m, "CSV like Amex: plain amounts on a card are charges, minus is a payment");

    // OFX ids keep a second import from adding anything, and a QIF transfer goes to the account it names
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=1000m, StartingDate="2026-10-01"}; var sav = new Account{Name="Savings", Type=AccountTypes.Savings, StartingDate="2026-10-01"};
    b.Accounts.Add(chk); b.Accounts.Add(sav);
    var p1 = Importer.Plan(b, chk, ofx);
    Importer.Apply(b, chk, p1, "ofx");
    Check(Ledger.Total(b, chk) == 1512.30m && p1.First(i => i.Line.Description == "TRANSFER TO SAVINGS").Kind == ImportKind.Transfer, "OFX import: the account ends where the bank says");
    Check(Importer.Plan(b, chk, ofx).All(i => i.Kind == ImportKind.AlreadyImported), "the bank's ids stop the same file coming in twice");
    var b2 = new Budget(); b2.FixUp();
    var c2 = new Account{Name="Checking", StartingBalance=0m, StartingDate="2026-10-01"}; var s2 = new Account{Name="Savings", Type=AccountTypes.Savings, StartingDate="2026-10-01"};
    b2.Accounts.Add(c2); b2.Accounts.Add(s2);
    var p2 = Importer.Plan(b2, c2, qif);
    Check(p2[3].Kind == ImportKind.Transfer && p2[3].Other.Id == s2.Id && p2[0].Category == "Food: Groceries", "QIF import: [Savings] is a transfer, and the file's category is used");
    Importer.Apply(b2, c2, p2, "qif");
    Check(Ledger.Total(b2, s2) == 100m && Baskets.Find(b2, "Food: Groceries") != null, "the transfer reached savings, and the category was added");

    Check(Importer.TransferAccount(b2, c2, new StatementLine { Description = "ONLINE TRANSFER TO SAVINGS" }) == s2 && Importer.TransferAccount(b2, c2, new StatementLine { Description = "PAYMENT TO JOHN" }) == null, "a transfer named in the middle of a description");
    var map = StatementFiles.Guess(StatementFiles.CsvRows(StatementFiles.Text(Bytes("capitalone-card.csv"))));
    var back = CsvMap.Parse(map.ToString());
    Check(back != null && back.Date == map.Date && back.Out == map.Out && back.In == map.In && back.Category == map.Category, "the columns chosen are saved and read back");
    Check(StatementFiles.Money("(12.40)") == -12.40m && StatementFiles.Money("1.234,56", true) == 1234.56m && StatementFiles.Money("$1,200.00") == 1200m && StatementFiles.Money("5.00 DR") == -5m && StatementFiles.Money("abc") == null, "money written loosely");
    // Money Talks (APH) data files: settings in braces, then QIF-style records
    var mtText = StatementFiles.Text(Bytes("money-talks.mtf"));
    Check(StatementFiles.Detect("x.dat", Bytes("money-talks.mtf")) == StatementFileType.Mtf, "a Money Talks file is recognized by what's inside");
    var info = StatementFiles.MtfHeader(mtText);
    Check(info.StartBalance == 500m && info.MinBalance == 25m && info.Institution == "Sample Bank", "its starting balance, minimum balance and bank");
    var mt = StatementFiles.ReadMtf(mtText, null);
    Check(mt.Lines.Count == 5 && mt.StartBalance == 500m && Sum(mt) == 1070.25m && mt.Lines[1].Amount == 1250m, "its transactions and amounts");
    Check(mt.Lines[0].Details == "dining: lunch with a friend" && mt.Lines[0].Category == "Dining: cafe" && mt.Lines[4].Details.StartsWith("Check 1042"), "its type word kept with the memo, categories, and check numbers");
    Check(mt.Lines.Count(l => l.NotCleared) == 2 && !mt.Lines[0].NotCleared, "what isn't cleared in Money Talks comes in not cleared");
    var b3 = new Budget(); b3.FixUp();
    var savLate = new Account{Name="Savings", Type=AccountTypes.Savings, StartingDate="2026-10-15"}; b3.Accounts.Add(savLate);
    var fromMt = new Account{Name="From Money Talks", StartingBalance=info.StartBalance, Buffer=info.MinBalance, StartingDate="2026-10-01"};
    var p3 = Importer.Plan(b3, fromMt, mt);
    Check(p3[2].Kind == ImportKind.New, "a transfer to an account that hadn't started yet comes in as an ordinary transaction");
    b3.Accounts.Add(fromMt);
    Importer.Apply(b3, fromMt, p3, "mtf");
    Check(Ledger.Total(b3, fromMt) == 1570.25m && Ledger.Cleared(b3, fromMt) == 1637.50m && Ledger.Total(b3, savLate) == 0m, "a new account from Money Talks ends where the file does");
    Schedule.TodayOverride = null;
    return fails;
  }
}
