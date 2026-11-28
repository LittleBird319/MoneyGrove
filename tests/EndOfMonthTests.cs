using System; using System.Linq; using System.Collections.Generic; using MoneyGrove;
static class EndOfMonthTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,30);
    var b = new Budget(); b.FixUp(); b.Settings.BudgetStyle = BudgetStyles.Baskets;
    var chk = new Account{Name="Checking", StartingBalance=1000m, Buffer=100m, StartingDate="2026-10-01"};
    var sav = new Account{Name="Savings", Type=AccountTypes.Savings, StartingBalance=0m, StartingDate="2026-10-01"};
    b.Accounts.Add(chk); b.Accounts.Add(sav); b.Settings.MainAccountId = chk.Id;
    var rent = new Recurring{Name="Rent", Amount=400m, AccountId=chk.Id, Category="Housing"}; Schedule.Start(rent, D(2026,12,1)); b.Recurring.Add(rent);
    var pay = new Recurring{Name="Paycheck", Kind=RecKinds.Income, Amount=1500m, AccountId=chk.Id}; Schedule.Start(pay, D(2026,12,5)); b.Recurring.Add(pay);
    var water = new Recurring{Name="Water", Amount=50m, AmountVaries=true, AccountId=chk.Id, Category="Utilities"}; Schedule.Start(water, D(2026,11,20)); b.Recurring.Add(water);
    Schedule.MarkPaid(b, water, 30m, D(2026,11,20), "");
    Baskets.Ensure(b,"Groceries"); Baskets.SetAmount(b,"Groceries","2026-11",200m);
    Baskets.Ensure(b,"Dining out"); Baskets.SetAmount(b,"Dining out","2026-11",100m); Baskets.Find(b,"Dining out").ResetsEachMonth = true;
    // Baskets fill when money is put in: this month's pay went into both.
    Baskets.Fill(b, new[]{ new System.Collections.Generic.KeyValuePair<string,decimal>("Groceries",200m), new System.Collections.Generic.KeyValuePair<string,decimal>("Dining out",100m) }, "2026-11", null);
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Amount=150m, Category="Groceries", Date=D(2026,11,10)}, null, true);
    var g = new Goal{Name="Trip", Kind=GoalKinds.Save, Target=1000m, AccountId=sav.Id}; b.Goals.Add(g);

    Check(EndOfMonth.OfferMonth(b)=="2026-11", "offered on the last day of the month");
    Schedule.TodayOverride = D(2026,12,3);
    Check(EndOfMonth.OfferMonth(b)==null, "a month that ended before leftovers were ever offered isn't offered");
    Schedule.TodayOverride = D(2026,11,30);
    var f = EndOfMonth.Figure(b, "2026-11");
    // balance 1000 - 30 - 150 = 820; keep 100 buffer, 400 rent before the Dec 5 paycheck, 50 + 100 + 0 (utilities -30 below zero isn't counted) in baskets
    Console.WriteLine("   balance "+f.Balance+" bills "+f.BillsAhead+" baskets "+f.InBaskets+" free "+f.Free+" saved "+f.SavedOnBills);
    Check(f.Balance==820m && f.BillsAhead==400m && f.InBaskets==150m && f.Free==170m, "free to move keeps the buffer, bills before payday and basket money");
    Check(f.SavedOnBills==20m && f.SavedShown==20m && f.LeftOver==150m, "water came in $20 under its estimate");
    Check(f.BasketLeftovers.Count==1 && f.BasketLeftovers[0].Key=="Groceries" && f.BasketLeftovers[0].Value==50m, "only baskets that roll over offer leftovers");
    Check(f.AnythingToOffer && Ledger.Attention(b).Any(x=>x.IsLeftovers), "Needs attention shows the offer");

    EndOfMonth.MoveTo(b, chk, new LeftoverTarget{Goal=g}, 100m, "Left over from November");
    Check(Ledger.Total(b, chk)==720m && Goals.Saved(b, g)==100m, "moving toward a goal transfers to its account, for that goal");
    decimal stayed;
    decimal moved = EndOfMonth.MoveBaskets(b, chk, "2026-11", f.BasketLeftovers, new LeftoverTarget{Savings=sav}, "Left over", out stayed);
    Check(moved==50m && stayed==0m && Baskets.Left(b,"Groceries","2026-11")==0m && Ledger.Total(b, sav)==150m, "basket leftovers leave the basket and move to savings");

    b.Settings.LeftoversDoneMonth = "2026-11";
    Check(EndOfMonth.OfferMonth(b)==null, "not offered again once answered");
    b.Settings.LeftoversDoneMonth = "2026-10";
    Schedule.TodayOverride = D(2026,12,3);
    Check(EndOfMonth.OfferMonth(b)=="2026-11", "still offered in the new month before income arrives");
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Amount=100m, Date=D(2026,12,3)}, null, true);
    Check(EndOfMonth.OfferMonth(b)==null, "the first income of the new month ends the offer");
    Schedule.TodayOverride = D(2026,11,15);
    Check(EndOfMonth.MonthFor(D(2026,11,15))=="2026-10" && EndOfMonth.MonthFor(D(2026,11,30))=="2026-11", "which month the leftovers belong to");
    Schedule.TodayOverride = null;
    return fails;
  }
}
