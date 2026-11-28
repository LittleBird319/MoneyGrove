using System; using System.Linq; using MoneyGrove;
static class AccountToolsTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    Schedule.TodayOverride = new DateTime(2026,11,22);
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=500m, StartingDate="2026-10-01"};
    var old = new Account{Name="Old savings", Type=AccountTypes.Savings, StartingBalance=100m, StartingDate="2026-10-01"};
    b.Accounts.Add(chk); b.Accounts.Add(old);
    TxnEditor.Apply(b, old, new TxnDraft{Kind=TxnDraft.KindIn, Amount=20m, Date=new DateTime(2026,11,2)}, null, true);
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferOut, OtherAccountId=old.Id, Amount=50m, Date=new DateTime(2026,11,3)}, null, true);
    b.Recurring.Add(new Recurring{Name="Save", Kind=RecKinds.Transfer, AccountId=chk.Id, ToAccountId=old.Id, Amount=10m});
    b.Goals.Add(new Goal{Name="Trip", Kind=GoalKinds.Save, Target=500m, AccountId=old.Id});
    b.Settings.MainAccountId = old.Id;
    decimal before = Ledger.Total(b, chk);
    var sum = AccountTools.Summary(b, old.Id);
    Check(sum.Transactions == 2 && sum.Recurring == 1 && sum.Goals == 1 && sum.Transfers == 1, "what deleting would remove");
    AccountTools.Delete(b, old.Id);
    var left = b.Transactions.Single(t => t.AccountId == chk.Id);
    Check(b.FindAccount(old.Id) == null && b.Transactions.All(t => t.AccountId == chk.Id) && b.Recurring.Count == 0 && b.Goals.Count == 0 && b.Settings.MainAccountId == null, "the account and everything only it used are gone");
    Check(left.LinkId == null && !left.IsTransfer && left.Payee == "Transfer to Old savings" && Ledger.Total(b, chk) == before, "the other side of a transfer stays, as ordinary money out: " + left.Payee);
    Check(S.DeleteAccountQuestion("Old savings", 2, 1, 1, 1, false).StartsWith("Delete Old savings for good? This removes the account with its 2 transactions, 1 bill, income or repeating transfer and 1 goal."), "the question names what goes");
    return fails;
  }
}
