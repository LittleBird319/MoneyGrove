using System; using System.Linq; using MoneyGrove;
static class ScheduleTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static DateTime D(int y,int m,int d){ return new DateTime(y,m,d); }
  static Recurring R(string freq, DateTime first){ var r=new Recurring{Name="X",Amount=10m,Frequency=freq}; Schedule.Start(r, first); return r; }
  static DateTime Next(Recurring r){ Schedule.Advance(r); return Schedule.Scheduled(r); }
  public static int Run(){
    // frequencies
    var m = R(Frequencies.Monthly, D(2026,1,31));
    Check(Next(m)==D(2026,2,28) && Next(m)==D(2026,3,31) && Next(m)==D(2026,4,30), "monthly on the 31st clamps and comes back");
    var last = new Recurring{Frequency=Frequencies.Monthly, LastDayOfMonth=true}; Schedule.Start(last, D(2026,2,10));
    Check(Schedule.Scheduled(last)==D(2026,2,28) && Next(last)==D(2026,3,31), "last day of the month");
    var tw = new Recurring{Frequency=Frequencies.TwiceAMonth, DayOfMonth=1, SecondDay=15}; Schedule.Start(tw, D(2026,1,15));
    Check(Next(tw)==D(2026,2,1) && Next(tw)==D(2026,2,15) && Next(tw)==D(2026,3,1), "twice a month, 1st and 15th");
    var twl = new Recurring{Frequency=Frequencies.TwiceAMonth, DayOfMonth=15, LastDayOfMonth=true}; Schedule.Start(twl, D(2026,2,15));
    Check(Next(twl)==D(2026,2,28) && Next(twl)==D(2026,3,15), "twice a month, 15th and last day");
    Check(Next(R(Frequencies.EveryTwoWeeks, D(2026,11,20)))==D(2026,12,4), "every two weeks");
    Check(Next(R(Frequencies.Yearly, D(2028,2,29)))==D(2029,2,28), "yearly from Feb 29");
    var c = new Recurring{Frequency=Frequencies.Custom, CustomEvery=3, CustomUnit="months"}; Schedule.Start(c, D(2026,1,10));
    Check(Next(c)==D(2026,4,10), "every 3 months");
    // weekend rule: Nov 28 2026 is a Saturday
    var w = R(Frequencies.Monthly, D(2026,11,28)); w.Weekend=WeekendRules.Before;
    Check(Schedule.Due(w)==D(2026,11,27), "weekend moved to the Friday before");
    w.Weekend=WeekendRules.After; Check(Schedule.Due(w)==D(2026,11,30), "weekend moved to the Monday after");
    Check(Next(w)==D(2026,12,28), "weekend rule doesn't drift the schedule");

    // budget scenario, today = Sat Nov 21 2026
    Schedule.TodayOverride = D(2026,11,21);
    var b = new Budget(); b.FixUp();
    var chk = new Account{Name="Checking", StartingBalance=500m}; var sav = new Account{Name="Savings", Type=AccountTypes.Savings, StartingBalance=1000m};
    b.Accounts.Add(chk); b.Accounts.Add(sav);
    var rent = new Recurring{Name="Rent", Amount=450m, AccountId=chk.Id, RemindDays=3}; Schedule.Start(rent, D(2026,11,23)); b.Recurring.Add(rent);
    var pay = new Recurring{Name="Paycheck", Kind=RecKinds.Income, Amount=1200m, AccountId=chk.Id, Frequency=Frequencies.EveryTwoWeeks}; Schedule.Start(pay, D(2026,11,22)); b.Recurring.Add(pay);
    var elec = new Recurring{Name="Electric", Amount=85m, AmountVaries=true, AccountId=chk.Id, Autopay=true}; Schedule.Start(elec, D(2026,11,19)); b.Recurring.Add(elec);
    Check(Schedule.State(rent)==DueState.DueSoon && Schedule.State(elec)==DueState.NotYetPaid, "states: due soon, not yet paid");
    var att = Ledger.Attention(b);
    foreach (var a in att) Console.WriteLine("   "+a.Urgency+" "+a.Text);
    // look-ahead (2 days): 500 - 85 (overdue, counted today) - 450 (Mon) = -35, paycheck not counted
    var la = Schedule.LookAhead(b, chk, 2);
    Check(la!=null && la.Balance==-35m && la.Trigger==rent && la.IncomeNotCounted, "look-ahead warns, income not counted");
    b.Settings.CountExpectedIncome = true;
    Check(Schedule.LookAhead(b, chk, 2)==null, "with expected income counted: no warning");
    b.Settings.CountExpectedIncome = false;
    Check(att[0].Urgency==0 && att[1].RecurringId==elec.Id && att[2].RecurringId==rent.Id, "attention order: overdraw, then bills by due date");
    Check(!att.Any(a=>a.RecurringId==pay.Id), "income tomorrow isn't an attention item yet");
    // mark paid
    var t = Schedule.MarkPaid(b, elec, 91.20m, D(2026,11,21), null);
    Check(t.Amount==-91.20m && !t.Cleared && t.RecurringId==elec.Id && Schedule.Scheduled(elec)==D(2026,12,19), "mark paid: transaction waiting to clear, next month");
    int n; var est = Schedule.SuggestEstimate(b, elec, out n);
    Check(est==91.20m && n==1, "estimate from recent payments");
    // skip and postpone
    Schedule.Advance(pay); Check(Schedule.Scheduled(pay)==D(2026,12,6), "skip moves to the next paycheck");
    rent.NextDateOverride = Account.DateText(D(2026,11,30)); rent.NextAmountOverride = 500m;
    Check(Schedule.Due(rent)==D(2026,11,30) && rent.NextAmount==500m, "postpone this time only");
    Schedule.MarkPaid(b, rent, rent.NextAmount, D(2026,11,30), null);
    Check(Schedule.Scheduled(rent)==D(2026,12,23) && rent.NextAmountOverride==null && rent.NextDateOverride==null, "after this-time-only, the series carries on unchanged");
    // P toggles: take back the last payment while it's uncleared and the next isn't due yet
    var phone = new Recurring{Name="Phone", Amount=60m, AccountId=chk.Id, RemindDays=3}; Schedule.Start(phone, D(2026,11,21)); b.Recurring.Add(phone);
    Check(Schedule.PaymentToTakeBack(b, phone)==null, "nothing to take back before paying");
    decimal before = Ledger.Total(b, chk);
    var pt = Schedule.MarkPaid(b, phone, 60m, D(2026,11,21), null);
    var tb = Schedule.PaymentToTakeBack(b, phone);
    Check(tb!=null && tb.Id==pt.Id, "just-paid bill can be taken back");
    Schedule.TakeBack(b, phone, tb);
    Check(Schedule.Scheduled(phone)==D(2026,11,21) && b.FindTxn(pt.Id)==null && Ledger.Total(b, chk)==before, "take back restores the bill and the balance");
    var pt2 = Schedule.MarkPaid(b, phone, 60m, D(2026,11,21), null); pt2.Cleared = true;
    Check(Schedule.PaymentToTakeBack(b, phone)==null, "a cleared payment isn't taken back");
    pt2.Cleared = false;
    Schedule.TodayOverride = D(2026,12,19);
    Check(Schedule.PaymentToTakeBack(b, phone)==null, "once the next one is due soon, P pays instead");
    Schedule.TodayOverride = D(2026,11,21);
    // repeating transfer
    var tr = new Recurring{Name="To savings", Kind=RecKinds.Transfer, Amount=50m, AccountId=chk.Id, ToAccountId=sav.Id}; Schedule.Start(tr, D(2026,11,21)); b.Recurring.Add(tr);
    Schedule.MarkPaid(b, tr, 50m, D(2026,11,21), null);
    Check(Ledger.Total(b,sav)==1050m, "repeating transfer mirrors into savings");
    // paused
    tr.Paused = true; Check(Schedule.State(tr)==DueState.Paused && !Schedule.NeedingAttention(b).Contains(tr), "paused items stay quiet");
    // no-bills note
    var b2 = new Budget(); b2.FixUp(); b2.Accounts.Add(new Account{Name="A"});
    Check(Ledger.Attention(b2).Any(a=>a.IsBillsNote) && !Ledger.OpeningSummary(b2).Contains("No bills"), "no-bills note listed, not spoken at opening");
    b2.Settings.BillsNoteDismissed = true; Check(!Ledger.Attention(b2).Any(a=>a.IsBillsNote), "note dismissed stays gone");
    // round trip with new fields
    var json = Storage.Serialize(b); var back = Storage.Deserialize<Budget>(json); back.FixUp();
    Check(back.Recurring.Count==b.Recurring.Count && back.Recurring.First(r=>r.Name=="Electric").AmountVaries && back.Transactions.Any(x=>x.RecurringId==elec.Id), "bills saved and loaded");
    // Account transactions: money in first on a date; a payment that would overdraw waits for the next money in
    {
      var bq = new Budget(); bq.FixUp();
      var cq = new Account{Name="Checking", StartingBalance=100m}; bq.Accounts.Add(cq);
      Action<string,decimal,string> T = (date, amt, name) => bq.Transactions.Add(new Txn{AccountId=cq.Id, Date=date, Amount=amt, Payee=name, Kind=amt>0?TxnKinds.MoneyIn:TxnKinds.MoneyOut, CreatedAt=name});
      T("2026-11-01",-30m,"a Groceries"); T("2026-11-01",200m,"b Paycheck");
      T("2026-11-05",-500m,"c Rent"); T("2026-11-06",-20m,"d Phone"); T("2026-11-15",600m,"e Paycheck");
      T("2026-11-16",-40m,"f Water");
      var order = string.Join(",", Ledger.InOrder(bq, cq).Select(x => x.Payee.Substring(0,1)));
      Console.WriteLine("   register order: " + order);
      Check(order == "b,a,d,e,c,f", "register: money in first on a date, rent waits for the next paycheck");
    }
    Schedule.TodayOverride = null;
    return fails;
  }
}
