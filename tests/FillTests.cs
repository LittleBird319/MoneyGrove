using System; using System.Linq; using System.Collections.Generic; using MoneyGrove;
static class FillTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  static KeyValuePair<string,decimal> P(string k, decimal v){ return new KeyValuePair<string,decimal>(k,v); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,24);
    var b = new Budget(); b.FixUp(); b.Settings.BudgetStyle = BudgetStyles.Baskets;
    b.Categories.Add(new Category{Name="Income", Income=true});
    Check(b.Settings.FillsFrom == "2026-11", "a new budget fills baskets by hand from the start");
    var chk = new Account{Name="Checking", StartingBalance=0m}; b.Accounts.Add(chk);
    foreach (var n in new[]{"Rent","Groceries","Fun"}) Baskets.Ensure(b, n);
    Baskets.SetAmount(b,"Rent","2026-11",500m); Baskets.SetAmount(b,"Groceries","2026-11",400m); Baskets.SetAmount(b,"Fun","2026-11",50m);
    Check(Baskets.Left(b,"Groceries","2026-11")==0m && Baskets.Needs(b,"Groceries","2026-11")==400m, "setting a usual amount doesn't put money in");

    var pay = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Paycheck", Amount=900m, Date=D(2026,11,24), Category="Income"}, null, true);
    Check(Baskets.AsksWhereItGoes(b, pay), "a paycheck into checking asks where it goes");
    Check(Baskets.NotInABasket(b,"2026-11")==900m, "it's all not in a basket at first");

    // Fill order: Rent first, then Groceries, then Fun.
    Baskets.MoveInFillOrder(b,"Rent",-1);   // names sort Fun, Groceries, Rent; move Rent up twice
    Baskets.MoveInFillOrder(b,"Rent",-1);
    Baskets.MoveInFillOrder(b,"Fun",1);
    Check(string.Join(",", Baskets.InFillOrder(b).Select(c=>c.Name))=="Rent,Groceries,Fun", "baskets in the fill order you set");
    var plan = Baskets.FillPlan(b, 900m, "2026-11");
    Check(plan.Count==3 && plan[0].Value==500m && plan[1].Value==400m && plan[2].Value==0m, "$900 fills rent and groceries; nothing left for fun");
    Baskets.Fill(b, plan, "2026-11", pay.Id);
    Check(Baskets.Left(b,"Rent","2026-11")==500m && Baskets.Left(b,"Groceries","2026-11")==400m && Baskets.NotInABasket(b,"2026-11")==0m, "money is in the baskets now");
    Check(!Baskets.AsksWhereItGoes(b, pay), "once put in baskets it doesn't ask again");

    // Spending takes it out, and it's gone.
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Aldi", Amount=150m, Date=D(2026,11,25), Category="Groceries"}, null, true);
    Check(Baskets.Left(b,"Groceries","2026-11")==250m && Baskets.Needs(b,"Groceries","2026-11")==150m, "spent grocery money is gone");
    Schedule.TodayOverride = D(2026,12,2);
    Check(Baskets.Left(b,"Groceries","2026-12")==250m && Baskets.Left(b,"Rent","2026-12")==500m, "a new month doesn't refill anything: what's left stays");
    Baskets.Find(b,"Groceries").ResetsEachMonth = true;
    Check(Baskets.Left(b,"Groceries","2026-12")==0m && Baskets.NotInABasket(b,"2026-12")==Baskets.EverydayMoney(b)-500m, "a basket that starts fresh gives what's left back to money not in a basket");
    Baskets.Find(b,"Groceries").ResetsEachMonth = false;

    // Next pay: refill only what's needed.
    var pay2 = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Paycheck", Amount=900m, Date=D(2026,12,2)}, null, true);
    plan = Baskets.FillPlan(b, Baskets.NotInABasket(b,"2026-12"), "2026-12");
    Check(plan.Count==2 && plan[0].Key=="Groceries" && plan[0].Value==150m && plan[1].Key=="Fun" && plan[1].Value==50m, "next pay tops up groceries and fun, rent is still full");
    Baskets.Fill(b, plan, "2026-12", pay2.Id);
    Check(Baskets.NotInABasket(b,"2026-12")==700m, "$700 left not in a basket");
    Ledger.RemoveTxn(b, b.FindTxn(pay2.Id), true);
    Check(Baskets.Left(b,"Fun","2026-12")==0m && Baskets.Left(b,"Groceries","2026-12")==250m, "deleting the income takes back what it put in");

    // What doesn't ask.
    var sav = new Account{Name="Savings", Type=AccountTypes.Savings}; b.Accounts.Add(sav);
    var toSav = TxnEditor.Apply(b, sav, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Interest", Amount=2m, Date=D(2026,12,2)}, null, true);
    var share = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Rent share", Amount=500m, Date=D(2026,12,2), Category="Rent"}, null, true);
    var refund = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindRefund, Payee="Aldi", Amount=5m, Date=D(2026,12,2), Category="Groceries"}, null, true);
    var old = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Old deposit", Amount=20m, Date=D(2026,9,1)}, null, true);
    var xfer = TxnEditor.Apply(b, sav, new TxnDraft{Kind=TxnDraft.KindTransferOut, Amount=1m, OtherAccountId=chk.Id, Date=D(2026,12,2)}, null, true);
    Check(!Baskets.AsksWhereItGoes(b,toSav) && !Baskets.AsksWhereItGoes(b,share) && !Baskets.AsksWhereItGoes(b,refund) && !Baskets.AsksWhereItGoes(b,old) && !Baskets.AsksWhereItGoes(b,b.FindTxn(xfer.LinkId)),
          "savings, money for a basket, refunds, old imports and transfers don't ask");

    // A budget from before: what the baskets hold is kept.
    Schedule.TodayOverride = D(2026,11,24);
    var ob = new Budget(); ob.Settings.BudgetStyle = BudgetStyles.Baskets;
    ob.Accounts.Add(new Account{Name="Checking", StartingBalance=1000m});
    ob.Categories.Add(new Category{Name="Groceries"});
    ob.BasketAmounts.Add(new BasketAmount{Month="2026-10", Category="Groceries", Amount=300m});
    ob.FixUp();
    Check(ob.Settings.FillsFrom=="2026-11" && Baskets.Left(ob,"Groceries","2026-11")==600m, "an older budget keeps October's leftover and November's $300 already in");
    Check(Baskets.Left(ob,"Groceries","2026-12")==600m, "and from December nothing goes in by itself");
    var round = Storage.Deserialize<Budget>(Storage.Serialize(ob)); round.FixUp();
    Check(round.BasketFills.Count==1 && Baskets.Left(round,"Groceries","2026-11")==600m, "fills are saved, and opening again doesn't add them twice");

    // Spending limits still reset each month.
    var lb = new Budget(); lb.FixUp(); lb.Settings.BudgetStyle = BudgetStyles.Limits;
    lb.Accounts.Add(new Account{Name="Checking", StartingBalance=1000m}); Baskets.Ensure(lb,"Fun"); Baskets.SetAmount(lb,"Fun","2026-11",50m);
    Check(Baskets.Left(lb,"Fun","2026-11")==50m && Baskets.Left(lb,"Fun","2026-12")==100m, "spending limits still go in each month");
    Schedule.TodayOverride = null;
    return fails;
  }
}
