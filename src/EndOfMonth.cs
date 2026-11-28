using System;
using System.Collections.Generic;
using System.Linq;

namespace MoneyGrove
{
    /// <summary>Where leftover money can go: a goal, or a savings account (not in a goal).</summary>
    public class LeftoverTarget
    {
        public Goal Goal;
        public Account Savings;
    }

    /// <summary>Everything the end-of-month offer shows, worked out at one moment.</summary>
    public class LeftoverFigures
    {
        public string Month;                // "yyyy-MM": the month that is ending or has just ended
        public Account Main;                // where free money is moved from
        public decimal Balance, Buffer, BillsAhead, InBaskets, InGoals;
        public DateTime? NextIncome;
        public decimal Free;                // free to move: never below zero
        public decimal SavedOnBills;        // bills that came in under their estimates this month
        public decimal SavedShown;          // the part of that still free to move
        public decimal LeftOver { get { return Free - SavedShown; } }
        public List<KeyValuePair<string, decimal>> BasketLeftovers = new List<KeyValuePair<string, decimal>>();
        public decimal BasketTotal { get { return BasketLeftovers.Sum(x => x.Value); } }
        public List<Goal> Goals = new List<Goal>();
        public List<Account> SavingsAccounts = new List<Account>();
        public bool HasTargets { get { return Goals.Count > 0 || SavingsAccounts.Count > 0; } }
        public bool AnythingToOffer { get { return Main != null && HasTargets && (Free > 0 || BasketTotal > 0); } }
    }

    public static class EndOfMonth
    {
        /// <summary>The month the leftovers belong to: this month on its last day, otherwise last month.</summary>
        public static string MonthFor(DateTime today)
        {
            return today.AddDays(1).Month != today.Month ? Baskets.MonthKey(today) : Baskets.MonthKey(today.AddMonths(-1));
        }

        /// <summary>
        /// The month to offer leftovers for right now, or null. The offer comes from the last day of the month
        /// until the first income of the new month arrives, and only until it's been answered or dismissed.
        /// </summary>
        public static string OfferMonth(Budget b)
        {
            if (b == null || !b.OpenAccounts().Any()) return null;
            var today = Schedule.Today;
            string month = MonthFor(today);
            if (b.Settings.LeftoversDoneMonth == month) return null;
            var start = Baskets.MonthStart(month);
            // Nothing to offer for a month before the budget began.
            if (!b.Accounts.Any(a => Account.ParseDate(a.StartingDate) < start.AddMonths(1))) return null;
            if (month != Baskets.ThisMonth)
            {
                // Nothing is offered for a month that ended before this feature was there: it starts with this month's end.
                if (b.Settings.LeftoversDoneMonth == null) return null;
                string firstOfNew = Account.DateText(start.AddMonths(1));
                bool incomeArrived = b.Transactions.Any(t => t.Kind == TxnKinds.MoneyIn && t.Amount > 0 && string.CompareOrdinal(t.Date, firstOfNew) >= 0);
                if (incomeArrived) return null;
            }
            return month;
        }

        public static Account MainAccount(Budget b)
        {
            var main = b.FindAccount(b.Settings.MainAccountId);
            if (main != null && !main.Closed && main.Type != AccountTypes.Savings && !main.IsCredit) return main;
            return b.OpenAccounts().FirstOrDefault(a => a.Type == AccountTypes.Checking)
                ?? b.OpenAccounts().FirstOrDefault(a => a.Type == AccountTypes.Cash);
        }

        public static LeftoverFigures Figure(Budget b, string month)
        {
            var f = new LeftoverFigures { Month = month, Main = MainAccount(b) };
            f.Goals = b.Goals.Where(g => !Goals.IsReached(b, g)).Where(g => { var a = b.FindAccount(g.AccountId); return a != null && !a.Closed; })
                       .OrderBy(g => g.Name, StringComparer.CurrentCultureIgnoreCase).ToList();
            f.SavingsAccounts = b.OpenAccounts().Where(a => a.Type == AccountTypes.Savings && (f.Main == null || a.Id != f.Main.Id)).ToList();
            if (f.Main == null) return f;
            var main = f.Main;
            var today = Schedule.Today;
            string thisMonth = Baskets.ThisMonth;

            f.Balance = Ledger.Total(b, main);          // counts what hasn't cleared yet
            f.Buffer = main.Buffer;

            // Bills, and transfers out, due before the next income into this account.
            var incomes = b.Recurring.Where(r => r.IsIncome && !r.Paused && r.AccountId == main.Id).Select(r => Schedule.Due(r)).ToList();
            if (incomes.Count > 0) f.NextIncome = incomes.Min();
            DateTime until = f.NextIncome.HasValue ? (f.NextIncome.Value < today ? today : f.NextIncome.Value) : today.AddDays(30);
            foreach (var r in b.Recurring.Where(r => !r.IsIncome && !r.Paused && r.AccountId == main.Id))
            {
                DateTime scheduled = Schedule.Scheduled(r), due = Schedule.Due(r);
                decimal amount = r.NextAmount;
                for (int guard = 0; guard < 400 && due < until; guard++)
                {
                    f.BillsAhead += amount;
                    scheduled = Schedule.NextAfter(r, scheduled);
                    due = Schedule.AdjustWeekend(scheduled, r.Weekend);
                    amount = r.Amount;
                }
            }

            // Money already promised: what's in the baskets, and goals kept in this account.
            if (Baskets.Style(b) == BudgetStyles.Baskets)
                f.InBaskets = Baskets.All(b).Sum(c => Math.Max(0, Baskets.Left(b, c.Name, thisMonth) - Baskets.ExpectedCounted(b, c.Name, thisMonth)));
            foreach (var g in b.Goals.Where(g => g.AccountId == main.Id))
                f.InGoals += g.WholeAccount ? Math.Max(0, f.Balance) : Math.Max(0, Goals.Saved(b, g));

            f.Free = Math.Max(0, f.Balance - f.Buffer - f.BillsAhead - f.InBaskets - f.InGoals);

            // Bills that came in under their estimates during the month.
            foreach (var r in b.Recurring.Where(r => r.IsBill && r.AmountVaries && r.AccountId == main.Id))
                foreach (var t in b.Transactions.Where(t => t.RecurringId == r.Id && t.Amount < 0 && t.Date != null && t.Date.StartsWith(month, StringComparison.Ordinal)))
                    f.SavedOnBills += Math.Max(0, r.Amount - (-t.Amount));
            f.SavedShown = Math.Min(f.SavedOnBills, f.Free);

            // What's left in baskets that roll over (a basket that starts fresh already gave its leftover back).
            if (Baskets.Style(b) == BudgetStyles.Baskets)
            {
                foreach (var c in Baskets.All(b))
                {
                    if (c.ResetsEachMonth) continue;
                    decimal left = Baskets.Left(b, c.Name, month) - Baskets.ExpectedCounted(b, c.Name, month);
                    if (month != thisMonth) left = Math.Min(left, Baskets.Left(b, c.Name, thisMonth) - Baskets.ExpectedCounted(b, c.Name, thisMonth));
                    if (left > 0) f.BasketLeftovers.Add(new KeyValuePair<string, decimal>(c.Name, left));
                }
            }
            return f;
        }

        /// <summary>Puts money from the main account toward a goal or into savings. Returns the amount moved.</summary>
        public static decimal MoveTo(Budget b, Account main, LeftoverTarget target, decimal amount, string memo)
        {
            if (amount <= 0) return 0;
            if (target.Goal != null)
            {
                var g = b.FindGoal(target.Goal.Id);
                var acc = b.FindAccount(g.AccountId);
                if (acc.Id == main.Id)
                {
                    // The goal is kept in this same account: no money leaves, it's just set aside for the goal.
                    b.GoalMoves.Add(new GoalMove { Date = Account.DateText(Schedule.Today), AccountId = main.Id, FromGoalId = null, ToGoalId = g.Id, Amount = amount });
                    return amount;
                }
                var t = TxnEditor.Apply(b, main, new TxnDraft { Kind = TxnDraft.KindTransferOut, Amount = amount, OtherAccountId = acc.Id, Date = Schedule.Today, Memo = memo }, null, true);
                var partner = b.FindTxn(t.LinkId);
                if (partner != null && Goals.IsShared(g)) partner.GoalId = g.Id;
                return amount;
            }
            TxnEditor.Apply(b, main, new TxnDraft { Kind = TxnDraft.KindTransferOut, Amount = amount, OtherAccountId = target.Savings.Id, Date = Schedule.Today, Memo = memo }, null, true);
            return amount;
        }

        /// <summary>
        /// Takes leftovers out of the chosen baskets for the month and moves the money. Stops when the account has
        /// no more to give above its safety buffer. Returns what was moved, and fills in what had to be left behind.
        /// </summary>
        public static decimal MoveBaskets(Budget b, Account main, string month, IList<KeyValuePair<string, decimal>> chosen, LeftoverTarget target, string memo, out decimal couldNotMove)
        {
            decimal room = Math.Max(0, Ledger.Total(b, main) - main.Buffer);
            decimal moved = 0;
            couldNotMove = 0;
            foreach (var kv in chosen)
            {
                decimal take = Math.Min(kv.Value, room - moved);
                if (take < kv.Value) couldNotMove += kv.Value - Math.Max(0, take);
                if (take <= 0) continue;
                b.BasketMoves.Add(new BasketMove { Month = month, From = kv.Key, To = "", Amount = take });
                moved += take;
            }
            if (moved > 0) MoveTo(b, main, target, moved, memo);
            return moved;
        }
    }
}
