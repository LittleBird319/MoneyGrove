using System; using System.Linq; using MoneyGrove;
static class InterestTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  public static int Run(){
    Schedule.TodayOverride = D(2026,11,25);
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=3000m, StartingDate="2026-09-01"}; b.Accounts.Add(chk);
    var visa = new Account{Name="Visa", Type=AccountTypes.CreditCard, StartingBalance=-2490m, CreditLimit=5000m, InterestMonthly=50m, StartingDate="2026-09-01"};
    b.Accounts.Add(visa);

    // Alex's example: pay $250 from checking, $50 of it interest. $2,490 owed becomes $2,290.
    Check(Interest.IsPayment(chk, TxnDraft.KindTransferOut, visa) && Interest.IsPayment(visa, TxnDraft.KindIn, null) && Interest.IsPayment(visa, TxnDraft.KindTransferIn, chk), "the interest box shows for payments to a card");
    Check(!Interest.IsPayment(chk, TxnDraft.KindOut, null) && !Interest.IsPayment(visa, TxnDraft.KindOut, null) && !Interest.IsPayment(chk, TxnDraft.KindTransferOut, null), "but not for spending or other moves");
    var pay = TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferOut, Amount=250m, OtherAccountId=visa.Id, Interest=50m, Date=D(2026,11,25)}, null, true);
    Check(Ledger.Total(b, chk) == 2750m, "the full $250 comes out of checking");
    Check(Ledger.Total(b, visa) == -2290m, "$2,490 owed becomes $2,290");
    var charge = b.Transactions.Single(t => t.InterestOf != null);
    Check(charge.AccountId == visa.Id && charge.Amount == -50m && charge.Category == "Interest" && charge.Payee == "Interest charge", "the $50 is an interest charge on the Visa, in the Interest category");
    Check(b.Categories.Any(c => c.Name == "Interest"), "the Interest category is added so reports show it");
    Check(b.Transactions.Any(t => t.AccountId == visa.Id && t.Amount == 250m), "the $250 payment is on the Visa too");
    Check(TxnDraft.From(b, pay).Interest == 50m && TxnDraft.From(b, b.FindTxn(pay.LinkId)).Interest == 50m, "editing the payment, from either side, shows its $50 of interest");

    // Change it, then empty the box.
    var d = TxnDraft.From(b, pay); d.Interest = 30m;
    TxnEditor.Apply(b, chk, d, pay, true);
    Check(Ledger.Total(b, visa) == -2270m && b.Transactions.Count(t => t.InterestOf != null) == 1, "changing the interest to $30 changes the charge, not adds another");
    d = TxnDraft.From(b, pay); d.Interest = 0;
    TxnEditor.Apply(b, chk, d, pay, true);
    Check(Ledger.Total(b, visa) == -2240m && !b.Transactions.Any(t => t.InterestOf != null), "emptying the box takes the interest away");

    // Paying on the card itself (money in), then deleting the payment takes its interest.
    var p2 = TxnEditor.Apply(b, visa, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Payment", Amount=100m, Interest=20m, Date=D(2026,11,20)}, null, true);
    Check(Ledger.Total(b, visa) == -2160m, "a payment entered on the card: $100 with $20 interest, owed goes down $80");
    Ledger.RemoveTxn(b, p2, true);
    Check(Ledger.Total(b, visa) == -2240m && !b.Transactions.Any(t => t.InterestOf != null), "deleting the payment deletes its interest");

    // A loan works the same way, and the estimate is a hint.
    var loan = new Account{Name="Car loan", Type=AccountTypes.Loan, StartingBalance=-6000m, InterestRate=12m}; b.Accounts.Add(loan);
    Check(Interest.Estimate(b, loan) == 60m, "12% a year on $6,000 owed: about $60 a month, given as a hint");
    TxnEditor.Apply(b, chk, new TxnDraft{Kind=TxnDraft.KindTransferOut, Amount=300m, OtherAccountId=loan.Id, Interest=60m, Date=D(2026,11,25)}, null, true);
    Check(Ledger.Total(b, loan) == -5760m, "a $300 loan payment with $60 interest: owed goes down $240");

    // The interest box: empty is none; it can't be more than the payment.
    Check(TransactionDialog.InterestProblem("", 250m) == null && TransactionDialog.InterestProblem("50", 250m) == null, "empty or $50 interest is fine");
    Check(TransactionDialog.InterestProblem("300", 250m) != null && TransactionDialog.InterestProblem("abc", 250m) != null, "more than the payment, or not a number, is a problem");
    Check(S.InterestSplitSaid("Visa", 250m, 50m, "$2,290.00 owed") == "Of your $250.00 payment, $50.00 went to interest and $200.00 to what you owe. Visa total balance $2,290.00 owed.", "says how the payment split, and what's owed");

    // The statement's own interest line matches the interest typed, weeks later, so it isn't counted twice.
    var b2 = new Budget(); b2.FixUp();
    var c2 = new Account{Name="Checking", StartingBalance=1000m, StartingDate="2026-09-01"}; b2.Accounts.Add(c2);
    var v2 = new Account{Name="Visa", Type=AccountTypes.CreditCard, StartingBalance=-2490m, StartingDate="2026-09-01"}; b2.Accounts.Add(v2);
    TxnEditor.Apply(b2, c2, new TxnDraft{Kind=TxnDraft.KindTransferOut, Amount=250m, OtherAccountId=v2.Id, Interest=50m, Date=D(2026,11,5)}, null, true);
    var st = new Statement();
    st.Lines.Add(new StatementLine{Date=D(2026,11,5), Description="PAYMENT THANK YOU", Amount=250m});
    st.Lines.Add(new StatementLine{Date=D(2026,11,28), Description="INTEREST CHARGE ON PURCHASES", Amount=-50m});
    var plan = Importer.Plan(b2, v2, st);
    Check(plan[0].Kind == ImportKind.Match, "the payment line matches the payment");
    Check(plan[1].Kind == ImportKind.Match && plan[1].Match != null && plan[1].Match.InterestOf != null, "the interest line, 23 days later, matches the interest you typed");
    var st2 = new Statement();
    st2.Lines.Add(new StatementLine{Date=D(2026,11,28), Description="FINANCE CHARGE", Amount=-48.17m});
    var plan2 = Importer.Plan(b2, v2, st2);
    Check(plan2[0].Kind == ImportKind.Match && S.ImportItemText(b2, v2, plan2[0]).Contains("changes it from $50.00 to the statement's $48.17"), "an estimate that was a little off still matches, and says it will be corrected");
    Importer.Apply(b2, v2, plan2, "csv");
    Check(Ledger.Total(b2, v2) == -2288.17m && b2.Transactions.Count(t => t.AccountId == v2.Id && t.Amount < 0) == 1, "the statement's $48.17 replaces the $50 estimate, not added on top");

    // With a rate or monthly interest set, a new payment fills in this month's estimate, so interest isn't forgotten.
    var b3 = new Budget(); b3.FixUp();
    var v3 = new Account{Name="Visa", Type=AccountTypes.CreditCard, StartingBalance=-2400m, InterestRate=24m, StartingDate="2026-09-01"}; b3.Accounts.Add(v3);
    var plain = new Account{Name="Discover", Type=AccountTypes.CreditCard, StartingBalance=-500m, StartingDate="2026-09-01"}; b3.Accounts.Add(plain);
    Check(Interest.Suggested(b3, v3, D(2026,11,25)) == 48m, "24% a year on $2,400 owed: $48 filled in");
    Check(Interest.Suggested(b3, plain, D(2026,11,25)) == 0, "a card with no rate set: the box starts empty");
    TxnEditor.Apply(b3, v3, new TxnDraft{Kind=TxnDraft.KindIn, Payee="Payment", Amount=200m, Interest=48m, Date=D(2026,11,25)}, null, true);
    Check(Interest.Suggested(b3, v3, D(2026,11,28)) == 0, "a second payment the same month doesn't fill it in again");
    Check(Interest.Suggested(b3, v3, D(2026,12,20)) > 0, "next month it does");

    var round = Storage.Deserialize<Budget>(Storage.Serialize(b)); round.FixUp();
    Check(round.Transactions.Count(t => t.InterestOf != null) == 1 && round.Accounts.First(x => x.Name == "Car loan").InterestRate == 12m, "the link between payment and interest is saved");
    Schedule.TodayOverride = null;

    // Sounds queued after the next message: each plays once, in order, then the words.
    Speech.TakePending(false);
    Speech.QueueSoundAfterNext(SoundId.GoalReached, "Goal reached.");
    Speech.QueueSoundAfterNext(SoundId.LeafRustle, "");
    Speech.QueueSoundAfterNext(SoundId.LeafRustle, "");
    Check(Speech.TakePending(false) == "Goal reached." && !Speech.HasPending, "a goal and a tree growing: both kept (the rustle no longer replaces or is replaced), words once");
    Speech.QueueSoundAfterNext(SoundId.LeafRustle, "");
    Check(Speech.HasPending && Speech.TakePending(false) == "", "a tree growing with picture words off still queues the rustle");
    return fails;
  }
}
