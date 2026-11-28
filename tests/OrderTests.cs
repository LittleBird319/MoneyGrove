using System; using System.Linq; using System.Collections.Generic; using MoneyGrove;
static class OrderTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  static string P(List<Txn> l){ return string.Join(",", l.Select(t => t.Payee)); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,24);
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=500m};
    var sav = new Account{Name="Savings", Type=AccountTypes.Savings, StartingBalance=2000m};
    var visa = new Account{Name="Visa", Type=AccountTypes.CreditCard, StartingBalance=-300m, CreditLimit=1000m};
    var cash = new Account{Name="Allowance cash", Type=AccountTypes.Cash, StartingBalance=40m};
    b.Accounts.Add(visa); b.Accounts.Add(chk); b.Accounts.Add(sav); b.Accounts.Add(cash);
    Action<string,decimal,int,string,bool> add = (p,amt,day,cat,cleared) => {
      TxnEditor.Apply(b, chk, new TxnDraft{Kind= amt<0?TxnDraft.KindOut:TxnDraft.KindIn, Payee=p, Amount=Math.Abs(amt), Date=D(2026,11,day), Category=cat}, null, true);
      if (cleared) b.Transactions.Last().Cleared = true; };
    add("Walmart", -42m, 3, "Groceries", true);
    add("Electric", -88m, 10, "Utilities", true);
    add("Paycheck", 900m, 15, "Income", false);
    add("Aldi", -15m, 20, "", false);
    var inDate = Ledger.InOrder(b, chk);
    Check(P(ListOrder.SortTxns(inDate, TxnSorts.Date, false)) == "Aldi,Paycheck,Electric,Walmart", "date: newest first, as before");
    Check(P(ListOrder.SortTxns(inDate, TxnSorts.Date, true)) == "Walmart,Electric,Paycheck,Aldi", "date reversed: oldest first");
    Check(P(ListOrder.SortTxns(inDate, TxnSorts.Payee, false)) == "Aldi,Electric,Paycheck,Walmart", "payee A to Z");
    Check(P(ListOrder.SortTxns(inDate, TxnSorts.Payee, true)) == "Walmart,Paycheck,Electric,Aldi", "payee Z to A");
    Check(P(ListOrder.SortTxns(inDate, TxnSorts.Amount, false)) == "Paycheck,Electric,Walmart,Aldi", "amount: largest first, in or out alike");
    Check(P(ListOrder.SortTxns(inDate, TxnSorts.Amount, true)) == "Aldi,Walmart,Electric,Paycheck", "amount reversed: smallest first");
    Check(P(ListOrder.SortTxns(inDate, TxnSorts.Category, false)) == "Walmart,Paycheck,Electric,Aldi", "category A to Z, none last");
    Check(P(ListOrder.SortTxns(inDate, TxnSorts.Category, true)) == "Electric,Paycheck,Walmart,Aldi", "category Z to A, none still last");
    Check(P(ListOrder.SortTxns(inDate, TxnSorts.Status, false)) == "Aldi,Paycheck,Electric,Walmart", "status: not cleared first, newest first within");

    Func<List<Account>,string> N = l => string.Join(",", l.Select(a => a.Name));
    Check(N(ListOrder.SortAccounts(b, AccountSorts.Mine, false)) == "Visa,Checking,Savings,Allowance cash", "my order is the budget's order");
    Check(N(ListOrder.SortAccounts(b, AccountSorts.Name, false)) == "Allowance cash,Checking,Savings,Visa", "by name");
    Check(N(ListOrder.SortAccounts(b, AccountSorts.Balance, false)) == "Savings,Checking,Allowance cash,Visa", "by balance, largest first, money owed last");
    Check(N(ListOrder.SortAccounts(b, AccountSorts.Type, false)) == "Checking,Savings,Visa,Allowance cash", "by type");
    Check(N(ListOrder.SortAccounts(b, AccountSorts.Name, true)) == "Visa,Savings,Checking,Allowance cash", "by name, reversed");

    sav.Closed = true;
    Check(ListOrder.MoveAccount(b, cash, -1) && N(ListOrder.SortAccounts(b, AccountSorts.Mine, false)) == "Visa,Allowance cash,Checking", "moving up skips over a closed account");
    Check(ListOrder.MoveAccount(b, cash, -1) && N(ListOrder.SortAccounts(b, AccountSorts.Mine, false)) == "Allowance cash,Visa,Checking", "moving up again");
    Check(!ListOrder.MoveAccount(b, cash, -1), "can't move the first one further up");
    Check(b.Accounts.Count == 4 && b.Accounts.Contains(sav), "the closed account is still kept");

    var app = new AppSettings();
    Check(RegisterColumns.Chosen(app).SequenceEqual(RegisterColumns.Default), "no choice yet: the usual columns");
    app.RegisterColumns = new List<string>{ "date", "nonsense", "payee", "date", "memo" };
    Check(RegisterColumns.Chosen(app).SequenceEqual(new[]{ "date", "payee", "memo" }), "chosen columns, cleaned up");
    var round = Storage.Deserialize<AppSettings>(Storage.Serialize(new AppSettings{ TxnSort = TxnSorts.Amount, TxnSortReversed = true, AccountSort = AccountSorts.Name, RegisterColumns = new List<string>{"memo"} }));
    Check(round.TxnSort == "amount" && round.TxnSortReversed && round.AccountSort == "name" && round.RegisterColumns[0] == "memo", "the choices are saved");
    var old = Storage.Deserialize<AppSettings>("{}"); old.FixUp();
    Check(old.TxnSort == TxnSorts.Date && old.AccountSort == AccountSorts.Mine && old.RegisterColumns != null, "settings from before 1.8 get the old order");
    Schedule.TodayOverride = null;
    return fails;
  }
}
