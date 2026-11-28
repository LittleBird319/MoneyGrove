using System; using System.Linq; using MoneyGrove;
static class PicturesTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    Schedule.TodayOverride = new DateTime(2026,11,22);
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=500m, StartingDate="2026-10-01"};
    var sav = new Account{Name="Savings", Type=AccountTypes.Savings, StartingBalance=0m, StartingDate="2026-10-01"};
    var trip = new Account{Name="Trip", Type=AccountTypes.Savings, StartingBalance=0m, StartingDate="2026-10-01"};
    b.Accounts.Add(chk); b.Accounts.Add(sav); b.Accounts.Add(trip);
    b.Goals.Add(new Goal{Name="Vacation", Kind=GoalKinds.Save, Target=1000m, AccountId=trip.Id, WholeAccount=true});
    Check(Trees.IsPond(b, chk) && Trees.IsTree(b, sav) && Trees.IsTree(b, trip), "checking is a pond, savings and goals are trees");
    Check(Trees.Stage(b, sav) == Trees.Seed && Trees.Describe(b, sav) == "seed", "a new savings account is a seed");
    TxnEditor.Apply(b, sav, new TxnDraft{Kind=TxnDraft.KindIn, Amount=120m, Date=new DateTime(2026,11,5)}, null, true);
    TxnEditor.Apply(b, trip, new TxnDraft{Kind=TxnDraft.KindIn, Amount=650m, Date=new DateTime(2026,11,5)}, null, true);
    var grew = Trees.Update(b);
    Check(grew.Count == 2 && sav.TreeStage == Trees.Sprout && trip.TreeStage == Trees.SmallTree, "milestones and goal percent grow the trees");
    Check(Trees.Describe(b, trip) == "small tree, $650.00 of $1,000.00", "what's said about a tree with a goal");
    TxnEditor.Apply(b, trip, new TxnDraft{Kind=TxnDraft.KindOut, Amount=600m, Date=new DateTime(2026,11,6)}, null, true);
    Trees.Update(b);
    Check(Trees.Stage(b, trip) == Trees.SmallTree, "a tree never goes back a stage when money goes out");
    sav.TreeMilestones = "50;100;110";
    Trees.Update(b);
    Check(Trees.Stage(b, sav) == Trees.FullTree && Trees.Parse("1;2") == null && Trees.Parse("300;200;400") == null, "milestones you set, and nonsense ones refused");
    Check(Trees.Suggested(10000m)[0] == 500m && Trees.Suggested(100m)[2] == 1500m, "suggested milestones grow with a large starting balance");
    b.Settings.TreeGrowth = "growth"; var big = new Account{Name="Big", Type=AccountTypes.Savings, StartingBalance=2000m}; b.Accounts.Add(big);
    Check(Trees.Milestones(b, big)[0] == 200m && Trees.Milestones(b, big)[2] == 2000m, "growth from the starting balance");
    Check(Trees.Fruit(b, trip) == 0 && Trees.Fruit(b, big) == 0, "fruit: money in less money out this month");
    Func<string, string> icon = n => Icons.ForBill(new Recurring{Name=n});
    Check(icon("Green Mountain Power") == Icons.Electric && icon("Verizon cell phone") == Icons.Phone && icon("Comcast internet") == Icons.Internet
       && icon("Rent") == Icons.Rent && icon("Car payment") == Icons.Car && icon("Netflix") == IconArt.Tv && icon("Parent teacher dues") == Icons.Other, "bill pictures guessed from names, without matching inside words");
    Check(Icons.ForBill(new Recurring{Name="Rent", Icon=Icons.Car}) == Icons.Car, "a picture you choose wins");
    Check(GardenView.Describe(b).Contains("Checking: a pond, ") && GardenView.Describe(b).Contains("Trip: a tree, small tree"), "the picture in words");
    var whole = GardenView.Describe(b, new AppSettings{BirdName="Pip"});
    Check(whole.Contains("Pip, the bird, is in its nest on the bank of the Checking pond.") && whole.Contains("baskets"), "the whole picture, with the bird and baskets: " + whole);
    Check(S.PondDescription(1) == "a pond, full" && S.PondDescription(0.5) == "a pond, about half full" && S.PondDescription(0.1) == "a pond, low", "pond levels in words");
    Check(S.BirdFruitTo("", "Groceries") == "The bird carried fruit to the Groceries basket." && S.BirdDrop("Pip", "Checking", "Savings") == "Pip carried a drop of water from Checking to Savings.", "what the bird did, in words");
    Schedule.TodayOverride = null;
    return fails;
  }
}
