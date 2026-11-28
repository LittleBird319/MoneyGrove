using System; using System.Linq; using System.Collections.Generic; using MoneyGrove;
static class RipeningTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,26);
    string m = "2026-11";
    var b = new Budget(); b.FixUp(); b.Settings.BudgetStyle = BudgetStyles.Baskets;
    b.Categories.Add(new Category{Name="Income", Income=true});
    var chk = new Account{Name="Checking", StartingBalance=0m, Buffer=50m}; b.Accounts.Add(chk);
    foreach (var n in new[]{"Rent","Groceries"}) Baskets.Ensure(b, n);
    Baskets.SetAmount(b,"Rent",m,500m); Baskets.SetAmount(b,"Groceries",m,400m);
    Baskets.MoveInFillOrder(b,"Rent",-1);
    Check(!b.Settings.FillRightAway && Baskets.IsRipening(b,m), "ripening is the default");
    Check(Baskets.Ripening(b,"Rent",m)==500m && Baskets.Ripening(b,"Groceries",m)==400m && Baskets.RipeningTotal(b,m)==900m, "each basket's usual amount is ripening");
    Check(Baskets.Left(b,"Groceries",m)==0m && Baskets.NotInABasket(b,m)==0m && Baskets.ReadyToFill(b,m)==0m, "ripening money isn't counted as money you have");
    Check(!Baskets.OverPlan(b,m).Any(), "a basket that's only ripening isn't called over plan");

    var pay = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Paycheck", Amount=700m, Date=D(2026,11,26), Category="Income"}, null, true);
    Check(Baskets.NotInABasket(b,m)==700m && Baskets.ReadyToFill(b,m)==650m, "ready to fill keeps the $50 safety buffer");
    var plan = Baskets.FillPlan(b, Baskets.ReadyToFill(b,m), m);
    Check(plan.Count==2 && plan[0].Key=="Rent" && plan[0].Value==500m && plan[1].Value==150m, "ripe fruit is picked in fill order: rent $500, groceries $150");
    Baskets.Fill(b, plan, m, pay.Id);
    Check(Baskets.Ripening(b,"Rent",m)==0m && Baskets.Ripening(b,"Groceries",m)==250m && Baskets.Left(b,"Groceries",m)==150m, "groceries: $150 in, $250 still ripening");
    Check(Ledger.Total(b,chk) - (Baskets.Left(b,"Rent",m)+Baskets.Left(b,"Groceries",m)) == chk.Buffer, "filling never goes into the safety buffer");

    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Aldi", Amount=200m, Date=D(2026,11,26), Category="Groceries"}, null, true);
    Check(Baskets.PastWhatsIn(b,"Groceries",m)==50m, "spending $200 goes $50 past what's in groceries");
    Check(Baskets.Shortfall(b,"Groceries",m)==0m && Baskets.Ripening(b,"Groceries",m)==200m, "by default the $50 comes out of ripening: $200 still ripening, not short");
    b.Settings.ShortWhenUnripe = true;
    Check(Baskets.Shortfall(b,"Groceries",m)==50m && Baskets.Ripening(b,"Groceries",m)==250m, "set to call it short: $50 short, $250 still ripening");
    b.Settings.ShortWhenUnripe = false;

    // Ripe fruit first: money not in a basket covers it (what the app does when spending is saved).
    var gift = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Gift", Amount=30m, Date=D(2026,11,26), Category="Income"}, null, true);
    decimal put = Math.Min(Baskets.PastWhatsIn(b,"Groceries",m), Baskets.ReadyToFill(b,m));
    Check(put==30m, "$30 of ripe money is ready to cover groceries");
    Baskets.Fill(b, new[]{ new KeyValuePair<string,decimal>("Groceries", put) }, m, null);
    Check(Baskets.PastWhatsIn(b,"Groceries",m)==20m && Baskets.Ripening(b,"Groceries",m)==200m && Baskets.ReadyToFill(b,m)==0m, "after covering, $20 past what's in, $200 still ripening");

    // Next money in: what's promised is picked in, and groceries ends at $400 less the $200 spent.
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Paycheck", Amount=600m, Date=D(2026,11,27), Category="Income"}, null, true);
    Schedule.TodayOverride = D(2026,11,27);
    plan = Baskets.FillPlan(b, Baskets.ReadyToFill(b,m), m);
    Check(plan.Count==1 && plan[0].Key=="Groceries" && plan[0].Value==220m, "only the $220 still promised is picked in");
    Baskets.Fill(b, plan, m, null);
    Check(Baskets.Left(b,"Groceries",m)==200m && Baskets.Ripening(b,"Groceries",m)==0m, "groceries ends with $200, the $400 promised less $200 spent");

    // A new month promises the usual amount again, less what's carried in.
    Schedule.TodayOverride = D(2026,12,1);
    Check(Baskets.Ripening(b,"Groceries","2026-12")==200m && Baskets.Ripening(b,"Rent","2026-12")==0m, "December: groceries ripens $200 to get back to $400; rent's $500 carried in");

    // Someone's share of a bill isn't yours to set aside.
    Schedule.TodayOverride = D(2026,11,27);
    var b2 = new Budget(); b2.FixUp(); b2.Settings.BudgetStyle = BudgetStyles.Baskets;
    var c2 = new Account{Name="Checking"}; b2.Accounts.Add(c2);
    Baskets.Ensure(b2,"Rent"); Baskets.SetAmount(b2,"Rent",m,780m);
    b2.Recurring.Add(new Recurring{Name="Rent share", Kind=RecKinds.Income, Amount=387.50m, Category="Rent", AccountId=c2.Id, NextScheduled="2026-11-30"});
    Check(Baskets.Ripening(b2,"Rent",m)==392.50m, "rent ripens only your part when a share is expected");

    // Fill right away: nothing ripens; filling tops up to the usual amount.
    b.Settings.FillRightAway = true;
    Check(!Baskets.IsRipening(b,m) && Baskets.RipeningTotal(b,m)==0m, "fill right away: nothing ripens");
    b.Settings.FillRightAway = false;

    // Older budgets get ripening, and the settings are saved.
    var round = Storage.Deserialize<Budget>(Storage.Serialize(b)); round.FixUp();
    Check(!round.Settings.FillRightAway && !round.Settings.ShortWhenUnripe && !round.Settings.NoRipeFirst, "the new settings save and default to ripening, take from ripening, ripe money first");
    Schedule.TodayOverride = null;
    return fails;
  }
}
