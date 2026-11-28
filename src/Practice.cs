// Money Grove - the practice budget: a made-up budget to try everything in without touching real money.
// It's built fresh around today's date, so its bills are coming up, its paycheck came in recently and
// its baskets are part way through the month. It lives in Money Grove's own folder, is never remembered as
// the last budget, and says it's for practice when it opens and on Home.

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace MoneyGrove
{
    public static class Practice
    {
        public static string FilePath { get { return Path.Combine(Storage.AppFolder, S.PracticeFileName); } }

        /// <summary>A fresh practice budget, dated around this day.</summary>
        public static Budget Make(DateTime today)
        {
            today = today.Date;
            var b = new Budget { Name = S.PracticeName, IsPractice = true };
            b.Settings.BudgetStyle = BudgetStyles.Baskets;
            b.Settings.SetupFinished = true;
            b.Settings.ArrivalsCheckedThrough = Account.DateText(today);
            Baskets.StartCategories(b);
            b.FixUp();
            b.Settings.FillsFrom = Baskets.ThisMonth;   // baskets fill when money is put in, from this month
            string start = Account.DateText(today.AddDays(-35));
            Func<int, string> ago = days => Account.DateText(today.AddDays(-days));

            var chk = new Account { Name = "Everyday checking", Type = AccountTypes.Checking, StartingBalance = 1420m, StartingDate = start, Buffer = 100m };
            var sav = new Account { Name = "Savings", Type = AccountTypes.Savings, StartingBalance = 650m, StartingDate = start };
            var card = new Account { Name = "Sample Visa", Type = AccountTypes.CreditCard, StartingBalance = -1240m, StartingDate = start, CreditLimit = 3000m, InterestRate = 24.99m };
            var loan = new Account { Name = "Car loan", Type = AccountTypes.Loan, StartingBalance = -3200m, StartingDate = start, InterestRate = 6.9m };
            b.Accounts.AddRange(new[] { chk, sav, card, loan });
            b.Settings.MainAccountId = chk.Id;

            // Money that has come and gone this past month.
            Func<Account, TxnDraft, Txn> add = (a, d) => TxnEditor.Apply(b, a, d, null, true);
            var pay = add(chk, new TxnDraft { Kind = TxnDraft.KindIn, Payee = "Paycheck", Amount = 1150m, Date = today.AddDays(-12), Category = "Income", Cleared = true });
            add(chk, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Corner Market", Amount = 86.42m, Date = today.AddDays(-10), Category = "Groceries", Cleared = true });
            add(chk, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Drugstore", Amount = 12.99m, Date = today.AddDays(-8), Category = "Health", Cleared = true });
            add(chk, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Fuel Stop", Amount = 38m, Date = today.AddDays(-6), Category = "Transportation", Cleared = true });
            add(chk, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Pizza Place", Amount = 24.50m, Date = today.AddDays(-4), Category = "Dining out" });
            add(chk, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Corner Market", Amount = 54.18m, Date = today.AddDays(-3), Category = "Groceries" });
            add(card, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Online store", Amount = 42.99m, Date = today.AddDays(-7), Category = "Shopping", Cleared = true });
            // A card payment with part of it going to interest: $150 paid, $25 of it interest.
            add(chk, new TxnDraft { Kind = TxnDraft.KindTransferOut, Amount = 150m, OtherAccountId = card.Id, Interest = 25m, Date = today.AddDays(-20), Cleared = true });
            var toSavings = add(chk, new TxnDraft { Kind = TxnDraft.KindTransferOut, Amount = 100m, OtherAccountId = sav.Id, Date = today.AddDays(-11), Cleared = true });
            // Something entered ahead of time: it counts on its date.
            add(chk, new TxnDraft { Kind = TxnDraft.KindOut, Payee = "Birthday gift", Amount = 30m, Date = today.AddDays(5), Category = "Gifts" });

            // Anything more than a few days old has cleared at the bank, both sides of transfers and interest included.
            foreach (var t in b.Transactions.Where(t => t.When <= today.AddDays(-5)))
            {
                t.Cleared = true;
                t.ClearedOn = Account.DateText(t.When.AddDays(2) > today ? today : t.When.AddDays(2));
            }

            // Bills, income and repeating transfers.
            Action<Recurring, DateTime> rec = (r, next) => { r.RemindDays = 3; Schedule.Start(r, next); b.Recurring.Add(r); };
            rec(new Recurring { Kind = RecKinds.Income, Name = "Paycheck", Amount = 1150m, AccountId = chk.Id, Category = "Income", Frequency = Frequencies.EveryTwoWeeks }, today.AddDays(2));
            rec(new Recurring { Kind = RecKinds.Bill, Name = "Rent", Amount = 875m, AccountId = chk.Id, Category = "Housing" }, Next(today, 1));
            rec(new Recurring { Kind = RecKinds.Bill, Name = "Electric", Amount = 95m, AmountVaries = true, AccountId = chk.Id, Category = "Utilities" }, today.AddDays(3));
            rec(new Recurring { Kind = RecKinds.Bill, Name = "Phone", Amount = 55m, AccountId = chk.Id, Category = "Phone and internet", Autopay = true }, today.AddDays(9));
            rec(new Recurring { Kind = RecKinds.Bill, Name = "Streaming service", Amount = 15.49m, AccountId = chk.Id, Category = "Subscriptions" }, today.AddDays(14));
            rec(new Recurring { Kind = RecKinds.Transfer, Name = S.TransferTo(card.Name), Amount = 150m, AccountId = chk.Id, ToAccountId = card.Id }, today.AddDays(10));
            rec(new Recurring { Kind = RecKinds.Transfer, Name = S.TransferTo(loan.Name), Amount = 289m, AccountId = chk.Id, ToAccountId = loan.Id }, today.AddDays(17));

            // Goals.
            var emergency = new Goal { Kind = GoalKinds.Emergency, Name = "Emergency fund", Target = 1000m, AccountId = sav.Id };
            var trip = new Goal { Kind = GoalKinds.Save, Name = "Vacation", Target = 500m, AccountId = sav.Id, TargetDate = Account.DateText(today.AddMonths(6)) };
            var payoff = new Goal { Kind = GoalKinds.Debt, Name = "Pay off " + card.Name, Target = 1300m, AccountId = card.Id, StartOwed = 1300m };
            b.Goals.AddRange(new[] { emergency, trip, payoff });
            b.GoalMoves.Add(new GoalMove { Date = start, AccountId = sav.Id, ToGoalId = emergency.Id, Amount = 650m });
            b.FindTxn(toSavings.LinkId).GoalId = trip.Id;

            // Baskets for this month, filled from the paycheck.
            string month = Baskets.ThisMonth;
            var plan = new Dictionary<string, decimal>
            {
                { "Housing", 875m }, { "Groceries", 400m }, { "Utilities", 150m }, { "Phone and internet", 55m }, { "Transportation", 150m },
                { "Dining out", 80m }, { "Health", 50m }, { "Entertainment", 40m }, { "Subscriptions", 20m }, { "Shopping", 60m }, { "Gifts", 40m }
            };
            foreach (var kv in plan) Baskets.SetAmount(b, kv.Key, month, kv.Value);
            Baskets.Fill(b, new[]
            {
                new KeyValuePair<string, decimal>("Groceries", 250m), new KeyValuePair<string, decimal>("Transportation", 100m),
                new KeyValuePair<string, decimal>("Dining out", 60m), new KeyValuePair<string, decimal>("Health", 30m),
                new KeyValuePair<string, decimal>("Shopping", 50m), new KeyValuePair<string, decimal>("Gifts", 40m),
                new KeyValuePair<string, decimal>("Utilities", 100m)
            }, month, pay.Id);
            Trees.Update(b);
            return b;
        }

        /// <summary>The next time this day of the month comes round, after today.</summary>
        static DateTime Next(DateTime today, int day)
        {
            var d = new DateTime(today.Year, today.Month, day);
            return d > today ? d : d.AddMonths(1);
        }

        /// <summary>Writes a fresh practice budget to its file.</summary>
        public static string CreateFresh()
        {
            Directory.CreateDirectory(Storage.AppFolder);
            var b = Make(Schedule.Today);
            Storage.SaveBudget(FilePath, b);
            return FilePath;
        }
    }
}
