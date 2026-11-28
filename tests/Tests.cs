using System; using System.IO; using System.Linq; using MoneyGrove;
static class Tests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static int Main(){
    // The tests expect US dollars and US dates, whatever the computer running them is set to.
    var us = new System.Globalization.CultureInfo("en-US");
    System.Threading.Thread.CurrentThread.CurrentCulture = us; System.Threading.Thread.CurrentThread.CurrentUICulture = us;
    System.Globalization.CultureInfo.DefaultThreadCurrentCulture = us; System.Globalization.CultureInfo.DefaultThreadCurrentUICulture = us;
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=100m};
    var sav = new Account{Name="Savings", Type=AccountTypes.Savings, StartingBalance=500m};
    var visa = new Account{Name="Visa", Type=AccountTypes.CreditCard, StartingBalance=-200m, CreditLimit=1000m, Buffer=50m};
    b.Accounts.AddRange(new[]{chk,sav,visa});
    // spending, uncleared
    var t1 = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Walmart", Amount=60m, Category="Groceries"}, null, true);
    Check(Ledger.Total(b,chk)==40m, "total includes uncleared ($40)");
    Check(Ledger.Cleared(b,chk)==100m, "cleared excludes uncleared ($100)");
    // overdraw caused by uncleared
    var w = TxnEditor.Check(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Amount=50m}, null);
    Check(w!=null && w.NewBalance==-10m && w.Shortfall==10m && w.CausedByUncleared && w.UnclearedCount==1, "overdraw warns, caused by uncleared");
    Console.WriteLine("   msg: "+S.OverdrawMessage(w));
    Check(TxnEditor.Check(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Amount=40m}, null)==null, "exactly to $0 with $0 buffer: no warning");
    Check(TxnEditor.Check(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Amount=500m}, null)==null, "money in never warns");
    // editing the same transaction bigger
    var we = TxnEditor.Check(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Amount=120m}, t1);
    Check(we!=null && we.NewBalance==-20m && we.UnclearedCount==0, "edit to bigger amount warns, doesn't count itself as other uncleared");
    // transfer
    var tr = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferIn, Amount=200m, OtherAccountId=sav.Id}, null, true);
    var p = b.FindTxn(tr.LinkId);
    Check(p!=null && p.AccountId==sav.Id && p.Amount==-200m && tr.Amount==200m, "transfer mirrors on the other account");
    Check(tr.Payee=="Transfer from Savings" && p.Payee=="Transfer to Checking", "transfer payees");
    Check(Ledger.AllAccountsTotal(b)==100m-60m+500m-200m, "transfers don't change all accounts total");
    // transfer-in overdraw check applies to the account money leaves
    var wt = TxnEditor.Check(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferIn, Amount=400m, OtherAccountId=sav.Id}, null);
    Check(wt!=null && wt.Account==sav && wt.NewBalance==-100m, "transfer in checks the source account");
    // change transfer amount on both sides
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferIn, Amount=150m, OtherAccountId=sav.Id}, tr, true);
    Check(b.FindTxn(tr.LinkId).Amount==-150m, "editing a transfer updates both sides");
    // convert transfer to plain money in
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Gift", Amount=150m}, tr, true);
    Check(b.FindTxn(p.Id)==null && tr.LinkId==null && tr.Kind==TxnKinds.MoneyIn, "transfer changed to money in removes other side");
    // credit card
    var wc = TxnEditor.Check(b, visa, new TxnDraft{Kind=TxnDraft.KindOut, Amount=760m}, null);
    Check(wc!=null && wc.IsCredit && wc.NewBalance==40m && wc.Shortfall==10m, "credit card warns on available credit below buffer");
    Check(Money.Balance(visa, -200m, true).EndsWith(" owed"), "card says owed: "+Money.Balance(visa,-200m,true));
    // pay card from checking
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferOut, Amount=20m, OtherAccountId=visa.Id}, null, true);
    Check(Ledger.Total(b,visa)==-180m, "card payment lowers amount owed");
    // attention
    var att = Ledger.Attention(b);
    Console.WriteLine("   attention: "+string.Join(" | ", att.Select(a=>a.Text)));
    Check(att.Count>0 && att.Where(a=>!a.IsBillsNote).All(a=>a.Urgency==3), "attention lists waiting-to-clear");
    chk.Buffer = 500m;
    att = Ledger.Attention(b);
    Check(att[0].Urgency==0 && att[0].AccountId==chk.Id, "below-buffer comes first (urgency order)");
    chk.Buffer = 0m;
    Console.WriteLine("   opening: "+Ledger.OpeningSummary(b));
    // usual category
    Check(Ledger.UsualCategory(b,"walmart")=="Groceries", "remembers the payee's usual category");
    // money parsing / formatting
    decimal d; Check(Money.TryParse("$1,234.5", out d) && d==1234.50m, "parse $1,234.5");
    Check(!Money.TryParse("abc", out d), "reject abc");
    Check(Money.Say(-12.4m).StartsWith("minus "), "speech says minus: "+Money.Say(-12.4m)+" / screen: "+Money.Show(-12.4m));
    // storage round trip, session undo
    string dir = Path.Combine(Path.GetTempPath(), "mgtest"+Guid.NewGuid().ToString("N").Substring(0,6));
    string path = Path.Combine(dir, "Budget.moneygrove");
    Storage.SaveBudget(path, b);
    var b2 = Storage.LoadBudget(path);
    Check(b2.Accounts.Count==3 && b2.Transactions.Count==b.Transactions.Count && Ledger.Total(b2, b2.Accounts[0])==Ledger.Total(b,chk), "save and load round trip");
    var s = new BudgetSession(b2, path);
    int before = b2.Transactions.Count;
    s.Change("add", ()=> s.Budget.Transactions.Add(new Txn{AccountId=b2.Accounts[0].Id, Amount=-1m}));
    Check(Storage.LoadBudget(path).Transactions.Count==before+1, "autosave after change");
    s.Undo();
    Check(s.Budget.Transactions.Count==before && Storage.LoadBudget(path).Transactions.Count==before, "undo restores and saves");
    s.Redo();
    Check(s.Budget.Transactions.Count==before+1, "redo");
    Check(s.SaveWithBackup() && Storage.ListBackups(path).Count==1, "Ctrl+S makes a backup");
    var tooNew = File.ReadAllText(path).Replace("\"FormatVersion\": " + Budget.CurrentFormatVersion, "\"FormatVersion\": 99");
    File.WriteAllText(path+"2.moneygrove", tooNew);
    try { Storage.LoadBudget(path+"2.moneygrove"); Check(false,"newer file refused"); } catch(BudgetFileException){ Check(true,"newer file refused"); }
    Console.WriteLine("--- file excerpt ---"); Console.WriteLine(string.Join("\n", File.ReadAllLines(path).Take(28)));
    fails += ScheduleTests.Run();
    fails += BasketsTests.Run();
    fails += EndOfMonthTests.Run();
    fails += ImportTests.Run();
    fails += FileImportTests.Run();
    fails += ReportsTests.Run();
    fails += PicturesTests.Run();
    fails += DateTests.Run();
    fails += AccountToolsTests.Run();
    fails += SearchTests.Run();
    fails += EarlyTests.Run();
    fails += HolidayTests.Run();
    fails += OrderTests.Run();
    fails += FillTests.Run();
    fails += RipeningTests.Run();
    fails += SaveSoundTests.Run();
    fails += PictureTests.Run();
    fails += BadgeTests.Run();
    fails += PaidOffTests.Run();
    fails += InterestTests.Run();
    fails += UpdaterTests.Run();
    fails += ScreenPictureTests.Run();
        fails += LaterTests.Run();
        fails += PracticeTests.Run();
        fails += SoundVolumeTests.Run();
        fails += VoiceTests.Run();
        fails += BackupVoiceTests.Run();
        fails += LockTests.Run();
        fails += SharingTests.Run();
        fails += StyleEachTests.Run();
    Console.WriteLine(fails==0? "ALL PASSED": fails+" FAILED");
    return fails;
  }
}
