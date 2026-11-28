using System; using System.Linq; using System.Collections.Generic; using MoneyGrove;
static class PictureTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    var want = new Dictionary<string,string> {
      {"SSI", IconArt.Ssi}, {"SSDI deposit", IconArt.Ssi}, {"Social Security", IconArt.Ssi}, {"EBT", IconArt.Ebt}, {"food stamps", IconArt.Ebt}, {"SNAP benefits", IconArt.Ebt},
      {"Credit card payment", IconArt.Credit}, {"Visa", IconArt.Credit}, {"debt", IconArt.Debt}, {"student loan", IconArt.Debt}, {"Affirm", IconArt.Debt},
      {"allowance", IconArt.Allowance}, {"pocket money", IconArt.Allowance}, {"dentist", IconArt.Tooth}, {"Dental", IconArt.Tooth},
      {"doctor copay", IconArt.Doctor}, {"medical", IconArt.Doctor}, {"Walgreens", IconArt.Pills}, {"prescription", IconArt.Pills},
      {"expenses", IconArt.Receipt}, {"dog food", IconArt.Paw}, {"Netflix", IconArt.Tv}, {"gas station", IconArt.GasPump}, {"gas company", IconArt.Flame},
      {"Groceries", IconArt.Cart}, {"Home Depot", IconArt.Wrench}, {"rent", Icons.Rent}, {"paw", IconArt.Paw}, {"dogs", IconArt.Paw}, {"Uber", IconArt.Taxi},
    };
    var wrong = want.Where(p => IconArt.Find(p.Key) != p.Value).Select(p => p.Key + " -> " + (IconArt.Find(p.Key) ?? "nothing")).ToList();
    Check(wrong.Count == 0, "typing finds the right picture" + (wrong.Count > 0 ? ": " + string.Join("; ", wrong) : ""));
    Check(IconArt.Find("zzqx") == null && IconArt.Find("") == null, "nothing found for nonsense or nothing");
    Check(IconArt.All.Select(p => p.Id).Distinct().Count() == IconArt.All.Count, "no picture listed twice");
    Check(IconArt.Choosable.Count() >= 45, "at least 45 pictures to choose from (" + IconArt.Choosable.Count() + ")");
    Check(Icons.BillIcons.Contains(Icons.Electric) && Icons.BillIcons.Contains(Icons.Rent), "the original bill pictures are still there, so saved choices keep working");
    using (var bmp = new System.Drawing.Bitmap(40, 40))
    using (var g = System.Drawing.Graphics.FromImage(bmp))
    using (var pen = new System.Drawing.Pen(System.Drawing.Color.Black))
    {
      var unDrawn = IconArt.All.Where(p => !IconArt.Draw(g, p.Id, new System.Drawing.RectangleF(0,0,40,40), false, pen, System.Drawing.Color.Black, System.Drawing.Color.Teal, System.Drawing.Color.Brown))
                    .Select(p => p.Id).Where(id => !new[]{ Icons.In, Icons.Out, Icons.Transfer, Icons.Income, Icons.Rent, Icons.Electric, Icons.Phone, Icons.Internet, Icons.Car, Icons.Other }.Contains(id)).ToList();
      Check(unDrawn.Count == 0, "every new picture has a drawing" + (unDrawn.Count > 0 ? ": " + string.Join(", ", unDrawn) : ""));
    }
    // Guesses for transactions and bills.
    Check(Icons.ForTxn(new Txn{ Payee="Kroger", Amount=-20m, Kind=TxnKinds.MoneyOut }) == IconArt.Cart, "a Kroger purchase gets the cart");
    Check(Icons.ForTxn(new Txn{ Payee="Deposit", Amount=943m, Kind=TxnKinds.MoneyIn, Category="SSI" }) == IconArt.Ssi, "an SSI deposit, by its category");
    Check(Icons.ForTxn(new Txn{ Payee="Bob", Amount=-5m, Kind=TxnKinds.MoneyOut }) == Icons.Out && Icons.ForTxn(new Txn{ Payee="Bob", Amount=5m, Kind=TxnKinds.MoneyIn }) == Icons.In, "nothing fits: money in or out, as before");
    Check(Icons.ForTxn(new Txn{ Payee="Bob", Amount=-5m, Kind=TxnKinds.MoneyOut, Icon=IconArt.Gift }) == IconArt.Gift, "a picture you chose wins");
    Check(Icons.ForTxn(new Txn{ Kind=TxnKinds.Transfer, Amount=-5m, Payee="Transfer to Savings" }) == Icons.Transfer, "a transfer keeps the transfer picture");
    Check(Icons.ForTxn(new Txn{ Kind=TxnKinds.Refund, Amount=5m, Payee="Bob" }) == IconArt.Refund, "a refund gets the arrow curving back");
    Check(Icons.ForBill(new Recurring{ Name="Duke Energy" }) == Icons.Electric && Icons.ForBill(new Recurring{ Name="Spotify" }) == IconArt.Music, "bills guess from their names");
    Check(Icons.ForBill(new Recurring{ Name="Something", Kind=RecKinds.Income }) == IconArt.Paycheck, "income that fits nothing gets the paycheck");
    // Saved with the transaction.
    var b = new Budget(); b.FixUp(); var chk = new Account{Name="Checking"}; b.Accounts.Add(chk);
    var t = TxnEditor.Apply(b, chk, new TxnDraft{ Kind=TxnDraft.KindOut, Payee="Chewy", Amount=30m, Icon=IconArt.Paw }, null, true);
    var back = Storage.Deserialize<Budget>(Storage.Serialize(b)); back.FixUp();
    Check(back.Transactions[0].Icon == IconArt.Paw && TxnDraft.From(back, back.Transactions[0]).Icon == IconArt.Paw, "a chosen picture is saved, and comes back when editing");
    // Credit cards.
    var visa = new Account{Name="Visa", Type=AccountTypes.CreditCard, StartingBalance=-250m}; b.Accounts.Add(visa);
    Check(Icons.ForAccount(b, visa) == IconArt.Credit && Icons.ForAccount(b, chk) == IconArt.Pond, "account pictures: a card for a credit card, a pond for checking");
    Check(GardenView.Owed(b, visa) == 250m && S.GardenCard("Visa", 250m).Contains("stairs going down"), "a card with money owed has the stairs");
    Check(!S.GardenCard("Visa", 0m).Contains("stairs"), "a card with nothing owed doesn't");
    return fails;
  }
}
