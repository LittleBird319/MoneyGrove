using System; using System.Linq; using System.Collections.Generic; using MoneyGrove;
static class ScreenPictureTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,24);
    var b = new Budget(); b.FixUp(); b.Settings.BudgetStyle = BudgetStyles.Baskets;
    var chk = new Account{Name="Checking", StartingBalance=2000m}; b.Accounts.Add(chk);
    // Bills: a bell when due, pause bars when paused, nothing otherwise.
    var elec = new Recurring{Kind=RecKinds.Bill, Name="Duke Energy", Amount=90m, AccountId=chk.Id}; Schedule.Start(elec, D(2026,11,25)); b.Recurring.Add(elec);
    var spot = new Recurring{Kind=RecKinds.Bill, Name="Spotify", Amount=11m, AccountId=chk.Id, Paused=true}; Schedule.Start(spot, D(2026,12,5)); b.Recurring.Add(spot);
    var later = new Recurring{Kind=RecKinds.Bill, Name="Phone", Amount=40m, AccountId=chk.Id}; Schedule.Start(later, D(2026,12,20)); b.Recurring.Add(later);
    Check(Icons.ForBillRow(elec) == Icons.Electric + "|" + IconArt.Bell, "a bill due tomorrow: the plug and a bell");
    Check(Icons.ForBillRow(spot) == IconArt.Music + "|" + IconArt.Pause, "a paused bill: pause bars");
    Check(Icons.ForBillRow(later) == Icons.Phone + "|", "a bill not due for weeks: no sign");
    // Baskets: a picture from the name, and fruit for how full.
    foreach (var n in new[]{"Groceries","Fun money","Dining out"}) Baskets.Ensure(b, n);
    Baskets.SetAmount(b,"Groceries","2026-11",400m); Baskets.SetAmount(b,"Fun money","2026-11",100m); Baskets.SetAmount(b,"Dining out","2026-11",80m);
    Baskets.Fill(b, new[]{ new KeyValuePair<string,decimal>("Groceries",400m), new KeyValuePair<string,decimal>("Fun money",30m) }, "2026-11", null);
    Check(Icons.ForBasketRow(b,"Groceries","2026-11") == IconArt.Cart + "|basket3", "a full grocery basket: the cart, and three fruit");
    Check(Icons.ForBasketRow(b,"Fun money","2026-11") == IconArt.Basket + "|basket1", "nothing fits 'Fun money': a woven basket, with a little fruit");
    Check(Icons.ForBasketRow(b,"Dining out","2026-11") == IconArt.Dining + "|basket0", "dining out with nothing in it: an empty basket");
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindOut, Payee="Aldi", Amount=150m, Category="Groceries"}, null, true);
    Check(Icons.BasketFullness(b,"Groceries","2026-11") == 2, "spend $150 of $400: more than half full");
    PicturesState.Speak = true; PicturesState.On = true;
    Check(S.BasketPictureWords(b,"Groceries","2026-11") == "a grocery cart, basket more than half full", "in words");
    b.Settings.BudgetStyle = BudgetStyles.Tracking;
    Check(Icons.ForBasketRow(b,"Groceries","2026-11") == IconArt.Cart + "|", "just tracking: no fruit to count");
    // Goals: picture by kind or name, and the tree stage.
    var trip = new Goal{Name="Vacation", Kind=GoalKinds.Save, Target=1000m, AccountId=chk.Id}; b.Goals.Add(trip);
    var rainy = new Goal{Name="Emergency fund", Kind=GoalKinds.Emergency, Target=1000m, AccountId=chk.Id}; b.Goals.Add(rainy);
    Check(Icons.ForGoal(b, trip) == IconArt.Plane && Icons.ForGoal(b, rainy) == IconArt.Umbrella, "a vacation goal gets the airplane, an emergency fund the umbrella");
    Check(Icons.ForGoal(b, new Goal{Name="Something", Kind=GoalKinds.Save}) == IconArt.Piggy, "a savings goal that fits nothing: the piggy bank");
    Check(Icons.StagePicture(Trees.Seed) == IconArt.Seed && Icons.StagePicture(Trees.Sprout) == IconArt.Sprout && Icons.StagePicture(Trees.SmallTree) == IconArt.Tree && Icons.StagePicture(Trees.FullTree) == IconArt.FullTree, "the four stages");
    Check(S.GoalStageWords(Trees.Sprout) == "a sprout", "a stage in words");
    PicturesState.Speak = false;
    Schedule.TodayOverride = null;
    return fails;
  }
}
