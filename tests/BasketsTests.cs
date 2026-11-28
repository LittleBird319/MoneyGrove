using System.Collections.Generic;
using System; using System.Linq; using MoneyGrove;
static class BasketsTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,21);
    var b = new Budget(); b.FixUp(); Baskets.StartCategories(b);
    // This budget was in use before baskets filled by hand: that starts in December, so November works the old way.
    b.Settings.FillsFrom = "2026-12";
    var chk = new Account{Name="Checking", StartingBalance=1000m}; b.Accounts.Add(chk);
    var sav = new Account{Name="Savings", Type=AccountTypes.Savings, StartingBalance=500m}; b.Accounts.Add(sav);
    Check(Baskets.Find(b,"income").Income && !Baskets.All(b).Any(c=>c.Name=="Income"), "starter set, income isn't a basket");
    Func<string,decimal,string,Txn> spend = (cat,amt,date) => { var t = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Amount=amt, Category=cat, Date=DateTime.Parse(date)}, null, true); return t; };
    // subcategory goes into the parent's basket and is added to the list
    spend("Groceries: Milk", 4m, "2026-10-05"); spend("groceries", 96m, "2026-10-20");
    Check(Baskets.Find(b,"Groceries: Milk")!=null, "typed subcategory added");
    Check(Baskets.Spent(b,"Groceries","2026-10")==100m, "subcategory spending counts in the parent basket");
    // amounts repeat until changed; leftovers roll over
    Baskets.SetAmount(b, "Groceries", "2026-10", 150m);
    Check(Baskets.SetAside(b,"Groceries","2026-11")==150m, "amount repeats into the next month");
    Check(Baskets.Carried(b,"Groceries","2026-11")==50m, "unspent $50 rolls over");
    spend("Groceries", 180m, "2026-11-10");
    Check(Baskets.Left(b,"Groceries","2026-11")==20m, "left = carried + set aside - spent");
    spend("Groceries", 40m, "2026-11-15");
    b.Settings.BudgetStyle = BudgetStyles.Baskets;
    var over = Baskets.OverPlan(b,"2026-11").ToList();
    Check(over.Count==1 && over[0].Key=="Groceries" && over[0].Value==20m, "over plan by $20");
    Check(Ledger.Attention(b).Any(a=>a.Urgency==2 && a.Basket=="Groceries"), "over plan is in Needs attention");
    // move money between baskets for this month only
    Baskets.SetAmount(b, "Dining out", "2026-11", 60m);
    b.BasketMoves.Add(new BasketMove{Month="2026-11", From="Dining out", To="Groceries", Amount=20m});
    Check(Baskets.Left(b,"Groceries","2026-11")==0m && Baskets.Left(b,"Dining out","2026-11")==40m, "moving money covers it");
    Check(Baskets.Left(b,"Dining out","2026-12")==40m, "a move is for one month; dining out carries its $40 into December, and its $60 doesn't go in by itself any more");
    Check(Baskets.Needs(b,"Dining out","2026-12")==20m, "it needs $20 to be back to its usual $60");
    // resetting basket doesn't carry: what's left goes back to money not in a basket
    Baskets.Find(b,"Dining out").ResetsEachMonth = true;
    Check(Baskets.Left(b,"Dining out","2026-12")==0m && Baskets.Needs(b,"Dining out","2026-12")==60m, "a basket that resets doesn't carry");
    Baskets.Find(b,"Dining out").ResetsEachMonth = false;
    // a refund lowers spending
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindRefund, Amount=5m, Category="Groceries", Date=D(2026,11,16)}, null, true);
    Check(Baskets.Spent(b,"Groceries","2026-11")==215m, "a refund lowers the basket's spending");
    // income given a basket's category goes into the basket
    decimal before = Baskets.Left(b,"Groceries","2026-11");
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindIn, Amount=50m, Category="Groceries", Date=D(2026,11,17)}, null, true);
    Check(Baskets.CameIn(b,"Groceries","2026-11")==50m && Baskets.Spent(b,"Groceries","2026-11")==215m && Baskets.Left(b,"Groceries","2026-11")==before+50m, "income for a basket adds to it, not to spending");
    // not in a basket
    decimal everyday = Ledger.Total(b, chk);
    Check(Baskets.NotInABasket(b,"2026-11")==everyday - Baskets.All(b).Sum(c=>Baskets.Left(b,c.Name,"2026-11")-Baskets.Expected(b,c.Name,"2026-11")), "money not in a basket");
    // a sample like the user's: all income under one basket, bills paid from others with no amounts set
    {
      var by = new Budget(); by.FixUp(); by.Settings.BudgetStyle = BudgetStyles.Baskets;
      var cy = new Account{Name="Checking", StartingBalance=0m}; by.Accounts.Add(cy);
      TxnEditor.Apply(by, cy, new TxnDraft{Kind=TxnDraft.KindIn, Amount=1923.68m, Category="expenses", Date=D(2026,11,1)}, null, true);
      TxnEditor.Apply(by, cy, new TxnDraft{Kind=TxnDraft.KindIn, Amount=387.50m, Category="rent", Date=D(2026,11,2)}, null, true);
      TxnEditor.Apply(by, cy, new TxnDraft{Kind=TxnDraft.KindOut, Amount=779.95m, Category="rent", Date=D(2026,11,3)}, null, true);
      TxnEditor.Apply(by, cy, new TxnDraft{Kind=TxnDraft.KindOut, Amount=50m, Category="electric", Date=D(2026,11,3)}, null, true);
      Check(!Baskets.OverPlan(by,"2026-11").Any(), "part-paid bill with no amount set isn't over plan");
      Check(Baskets.NotInABasket(by,"2026-11")==0m, "all income in a basket, bills paid from others: nothing set aside beyond what you have");
    }
    // rename and merge
    Baskets.Rename(b, "Groceries", "Food");
    Check(b.Transactions.Any(t=>t.Category=="Food: Milk") && Baskets.SetAside(b,"Food","2026-11")==150m && Baskets.Find(b,"Groceries")==null, "rename carries subcategories, amounts and transactions");
    Baskets.SetAmount(b, "Dining out", "2026-10", 30m);
    Baskets.SetAmount(b, "Food", "2026-10", 150m);
    Baskets.Rename(b, "Dining out", "Food");
    Check(b.Categories.Count(c=>c.Name=="Food")==1 && Baskets.SetAside(b,"Food","2026-10")==180m, "merging adds amounts and keeps one category");
    // goals
    var vac = new Goal{Name="Vacation", Target=1000m, AccountId=sav.Id};
    var ef = new Goal{Name="Emergency", Kind=GoalKinds.Emergency, Target=2000m, AccountId=sav.Id};
    b.Goals.Add(vac); b.Goals.Add(ef);
    Check(Goals.NotInAGoal(b, sav)==500m, "starting money isn't in a goal yet");
    b.GoalMoves.Add(new GoalMove{AccountId=sav.Id, ToGoalId=vac.Id, Amount=300m});
    var tr = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferOut, Amount=100m, OtherAccountId=sav.Id}, null, true);
    b.FindTxn(tr.LinkId).GoalId = vac.Id;
    Check(Goals.Saved(b,vac)==400m && Goals.Percent(b,vac)==40 && Goals.NotInAGoal(b,sav)==200m, "goal saved from a move and a transfer; the rest isn't in a goal");
    b.GoalMoves.Add(new GoalMove{AccountId=sav.Id, FromGoalId=vac.Id, ToGoalId=ef.Id, Amount=50m});
    Check(Goals.Saved(b,vac)==350m && Goals.Saved(b,ef)==50m, "moving between goals");
    var visa = new Account{Name="Visa", Type=AccountTypes.CreditCard, StartingBalance=-800m}; b.Accounts.Add(visa);
    var debt = new Goal{Name="Pay off Visa", Kind=GoalKinds.Debt, Target=800m, AccountId=visa.Id, StartOwed=800m}; b.Goals.Add(debt);
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferOut, Amount=200m, OtherAccountId=visa.Id}, null, true);
    Check(Goals.Saved(b,debt)==200m && Goals.Percent(b,debt)==25, "debt goal grows as the amount owed falls");
    var whole = new Goal{Name="House", Target=500m, AccountId=sav.Id, WholeAccount=true};
    Check(Goals.Saved(b,whole)==Ledger.Total(b,sav), "a whole-account goal is the account's balance");
    // calculator
    Check(Goals.MonthsToReach(1000m, 0m, 200m, 0m)==5, "saving $200 a month reaches $1,000 in 5 months");
    Check(Goals.MonthlyNeeded(1000m, 400m, 6, 0m)==100m, "$100 a month for 6 months");
    Check(Goals.MonthlyNeeded(1200m, 0m, 12, 5m) < 100m && Goals.MonthlyNeeded(1200m, 0m, 12, 5m) > 95m, "interest lowers the monthly amount a little: "+Goals.MonthlyNeeded(1200m,0m,12,5m));
    Check(Goals.MonthsToReach(1000m, 0m, 0m, 0m)==-1, "never reaches it at $0 a month");
    vac.TargetDate = "2027-05-01"; int months; var per = Goals.MonthlyToDate(b, vac, out months);
    Check(months==6 && per==108.34m, "pace to a date: "+per+" for "+months+" months");
    // round trip
    var json = Storage.Serialize(b); var back = Storage.Deserialize<Budget>(json); back.FixUp();
    Check(back.Goals.Count==3 && back.BasketMoves.Count==1 && back.Categories.Count==b.Categories.Count, "baskets and goals saved and loaded");
    // migrating an old file builds categories from what's used
    var old = new Budget{FormatVersion=2}; old.Transactions.Add(new Txn{Category="Pets: Food"}); old.FixUp();
    Check(Baskets.Find(old,"Pets")!=null && Baskets.Find(old,"Pets: Food")!=null && Baskets.Find(old,"Groceries")!=null, "old budgets get the starter set plus their own categories");
    // expected income for a basket: the rent paid in full before a half-share comes in isn't over plan
    {
      var bx = new Budget(); bx.FixUp(); bx.Settings.BudgetStyle = BudgetStyles.Baskets;
      var cx = new Account{Name="Checking", StartingBalance=2000m}; bx.Accounts.Add(cx);
      Baskets.Ensure(bx, "Rent"); Baskets.SetAmount(bx, "Rent", "2026-11", 500m);
      Baskets.Fill(bx, new[]{ new KeyValuePair<string,decimal>("Rent", 500m) }, "2026-11", null);   // my half, put in when my pay came in
      var share = new Recurring{Name="Rent share", Kind=RecKinds.Income, Amount=500m, AccountId=cx.Id, Category="Rent"}; Schedule.Start(share, D(2026,11,25)); bx.Recurring.Add(share);
      TxnEditor.Apply(bx, cx, new TxnDraft{Kind=TxnDraft.KindOut, Amount=1000m, Category="Rent", Date=D(2026,11,20)}, null, true);
      Check(Baskets.Expected(bx,"Rent","2026-11")==500m && Baskets.Left(bx,"Rent","2026-11")==-500m && Baskets.Shortfall(bx,"Rent","2026-11")==0m && !Baskets.OverPlan(bx,"2026-11").Any(), "expected income isn't in the basket yet, but keeps it from showing over plan");
      Schedule.MarkPaid(bx, share, 500m, D(2026,11,25), "");
      Check(Baskets.CameIn(bx,"Rent","2026-11")==500m && Baskets.Expected(bx,"Rent","2026-11")==0m && Baskets.Left(bx,"Rent","2026-11")==0m, "once received it counts as came in, not twice");
      Check(Baskets.Expected(bx,"Rent","2026-12")==500m, "next month's share is expected in December");
    }
    Schedule.TodayOverride = null;
    return fails;
  }
}
