using System; using System.IO; using System.Linq; using MoneyGrove;
static class SharingTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    string dir = Path.Combine(Path.GetTempPath(), "mgshare" + Guid.NewGuid().ToString("N")); Directory.CreateDirectory(dir);
    string path = Path.Combine(dir, "Home.moneygrove");
    var b = new Budget { Name = "Home" }; b.FixUp();
    var chk = new Account { Name = "Checking", StartingBalance = 500m, StartingDate = "2026-11-01" }; b.Accounts.Add(chk);
    Storage.SaveBudget(path, b);

    Check(InUse.Read(path) == null, "a budget nobody has open has no in-use note");
    InUse.Claim(path, "Alex", null);
    var mine = InUse.Read(path);
    Check(mine != null && mine.Name == "Alex" && !InUse.HeldByOther(mine, DateTime.Now), "our own note doesn't stop us");
    // Pat's computer has it open: a note from another run of Money Grove.
    var his = new InUseNote { Name = "Pat", Computer = "PAT-PC", Session = "his", Opened = DateTime.UtcNow.AddMinutes(-20).ToString("o"), Seen = DateTime.UtcNow.AddMinutes(-1).ToString("o") };
    File.WriteAllText(InUse.NotePath(path), Storage.Serialize(his));
    Check(InUse.HeldByOther(InUse.Read(path), DateTime.Now), "Pat has it open: wait");
    Check(S.InUseWait("Home", "Pat", "PAT-PC", DateTime.Today.AddHours(16).AddMinutes(10)).StartsWith("Pat has Home open on PAT-PC, since 4:10 PM."), "says who has it, where, and since when");
    InUse.Release(path);
    Check(File.Exists(InUse.NotePath(path)), "closing ours never removes someone else's note");
    his.Seen = DateTime.UtcNow.AddMinutes(-40).ToString("o");
    File.WriteAllText(InUse.NotePath(path), Storage.Serialize(his));
    var stale = InUse.Read(path);
    Check(!InUse.HeldByOther(stale, DateTime.Now) && InUse.Stale(stale, DateTime.Now), "a note not touched for 40 minutes: a computer that stopped, so ask");
    InUse.Claim(path, "Alex", null); InUse.Release(path);
    Check(!File.Exists(InUse.NotePath(path)), "our note goes when we close it");

    // Entered by.
    var sess = new BudgetSession(b, path);
    BudgetSession.WhoAmI = () => "Alex";
    sess.Change("add", () => TxnEditor.Apply(b, chk, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Corner Market", Amount = 20m }, null, true));
    Check(b.Transactions.Last().EnteredBy == null, "with the setting off, nothing is noted");
    b.Settings.NoteEnteredBy = true;
    sess.Change("add", () => TxnEditor.Apply(b, chk, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Pharmacy", Amount = 8m }, null, true));
    Check(b.Transactions.Last().EnteredBy == "Alex", "with it on, a new transaction notes who entered it");
    BudgetSession.WhoAmI = () => "Pat";
    var first = b.Transactions.First(t => t.Payee == "Pharmacy");
    sess.Change("edit", () => { first.Amount = -9m; });
    Check(first.EnteredBy == "Alex", "changing it later doesn't change who entered it");
    BudgetSession.WhoAmI = null;

    // A Dropbox conflicted copy: Pat added a transaction and a bill, and both changed the same transaction.
    var copy = Storage.Deserialize<Budget>(Storage.Serialize(b)); copy.FixUp();
    var cchk = copy.FindAccount(chk.Id);
    TxnEditor.Apply(copy, cchk, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Gas station", Amount = 35m }, null, true);
    copy.Recurring.Add(new Recurring { Name = "Water", Amount = 40m, AccountId = chk.Id });
    var both = copy.Transactions.First(t => t.Payee == "Corner Market"); both.Amount = -22m; both.ChangedAt = "2099-01-01T00:00:00";
    var copyPath = Path.Combine(dir, "Home (Pat's conflicted copy 2026-11-25).moneygrove");
    Storage.SaveBudget(copyPath, copy);
    File.WriteAllText(Path.Combine(dir, "Homework.moneygrove"), "{}");
    Check(Conflicts.Find(path).SequenceEqual(new[] { copyPath }), "Dropbox's conflicted copy is found (and only it)");
    Check(Conflicts.Who(copyPath) == "Pat", "and whose it is");
    var items = Conflicts.Compare(b, Storage.LoadBudget(copyPath));
    Check(items.Count(i => !i.Changed) == 2 && items.Count(i => i.Changed) == 1, "two new things in the copy, and one changed in both");
    Check(items.First(i => i.Changed).UseCopy, "changed in both: the more recent change is checked");
    Console.WriteLine(string.Join(" / ", items.Select(i => i.Said))); Check(items.Any(i => i.Said.StartsWith("New transaction: Gas station, ")), "each is described plainly");
    int n = Conflicts.Apply(b, Storage.LoadBudget(copyPath), items);
    Check(n == 3 && b.Transactions.Any(t => t.Payee == "Gas station") && b.Recurring.Any(r => r.Name == "Water") && b.Transactions.First(t => t.Payee == "Corner Market").Amount == -22m, "combining takes what was checked");
    Check(b.Transactions.Count(t => t.Payee == "Pharmacy") == 1, "nothing is doubled");
    var again = Conflicts.Compare(b, Storage.LoadBudget(copyPath));
    Check(again.Count == 0, "after combining, the copy has nothing new");
    try { Directory.Delete(dir, true); } catch { }
    return fails;
  }
}
static class StyleEachTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    var b = new Budget(); b.FixUp(); b.Settings.BudgetStyle = BudgetStyles.Limits;
    var alex = new AppSettings(); alex.FixUp(); var pat = new AppSettings(); pat.FixUp();
    AppSettings.LocalSet(alex.StyleByBudget, b.Id, BudgetStyles.Baskets);
    var was = Baskets.MyStyle;
    Baskets.MyStyle = x => AppSettings.LocalGet(alex.StyleByBudget, x.Id);
    Check(Baskets.Style(b) == BudgetStyles.Baskets, "on Alex's computer the budget is in baskets");
    Baskets.MyStyle = x => AppSettings.LocalGet(pat.StyleByBudget, x.Id);
    Check(Baskets.Style(b) == BudgetStyles.Limits, "on Pat's, with no choice of his own, it's the budget's spending limits");
    Baskets.MyStyle = null;
    Check(Baskets.Style(b) == BudgetStyles.Limits, "with no computer's choice, the budget's own style");
    Check(Storage.Serialize(b).IndexOf("baskets") < 0, "Alex's choice isn't in the budget file");
    Baskets.MyStyle = was;
    return fails;
  }
}
