// Money Grove - bills, income and repeating transfers: when they come due, paying them, and looking ahead.
// Nothing here touches the screen, so it can be tested on its own.

using System;
using System.Collections.Generic;
using System.Linq;

namespace MoneyGrove
{
    public enum DueState { Upcoming, DueSoon, DueToday, NotYetPaid, Paused, CanComeNow }

    public class LookAheadWarning
    {
        public Account Account;
        public DateTime Date;
        public decimal Balance;        // total balance then (for a card: available credit)
        public decimal Below;          // how far below the buffer
        public Recurring Trigger;
        /// <summary>Or, when an entry dated later sets it off: that entry's name (such as "Transfer to Sam").</summary>
        public string TriggerName;
        public decimal TriggerAmount;
        public bool IncomeNotCounted;  // expected income in the window was left out
    }

    public static class Schedule
    {
        public static DateTime Today { get { return TodayOverride ?? DateTime.Today; } }

        /// <summary>The bill, income or repeating transfer a transaction belongs to (either side of a transfer), or null.</summary>
        public static Recurring RecurringOf(Budget b, Txn t)
        {
            if (t == null) return null;
            var r = b.FindRecurring(t.RecurringId);
            if (r != null) return r;
            var partner = b.FindTxn(t.LinkId);
            return partner == null ? null : b.FindRecurring(partner.RecurringId);
        }

        /// <summary>Works something out as it was on an earlier day (balances as of then).</summary>
        public static T AsOf<T>(DateTime day, Func<T> work)
        {
            var was = TodayOverride;
            TodayOverride = day.Date;
            try { return work(); }
            finally { TodayOverride = was; }
        }
        /// <summary>For tests only.</summary>
        public static DateTime? TodayOverride;

        public static DateTime Scheduled(Recurring r) { return Account.ParseDate(r.NextScheduled); }

        /// <summary>The date the next occurrence is due, after any postponing and the weekend rule.</summary>
        public static DateTime Due(Recurring r)
        {
            if (!string.IsNullOrEmpty(r.NextDateOverride)) return Account.ParseDate(r.NextDateOverride);
            return AdjustWeekend(Scheduled(r), r.Weekend);
        }

        /// <summary>
        /// Whether US bank holidays count as days money doesn't move, like weekends. Set from the open budget's setting
        /// (MainForm keeps it in step); tests set it directly.
        /// </summary>
        public static bool BankHolidays;

        /// <summary>A day banks move money: a weekday, and not a bank holiday when those count.</summary>
        public static bool IsBusinessDay(DateTime d)
        {
            if (d.DayOfWeek == DayOfWeek.Saturday || d.DayOfWeek == DayOfWeek.Sunday) return false;
            return !(BankHolidays && Holidays.IsBankHoliday(d));
        }

        /// <summary>
        /// Moves a date off a weekend (and a bank holiday, when those count) by the item's rule:
        /// the business day before, the business day after, or whichever is nearer (the one before when they're as near).
        /// </summary>
        public static DateTime AdjustWeekend(DateTime d, string rule)
        {
            if (rule != WeekendRules.Before && rule != WeekendRules.After && rule != WeekendRules.Nearest) return d;
            if (IsBusinessDay(d)) return d;
            var before = d; while (!IsBusinessDay(before)) before = before.AddDays(-1);
            var after = d; while (!IsBusinessDay(after)) after = after.AddDays(1);
            if (rule == WeekendRules.Before) return before;
            if (rule == WeekendRules.After) return after;
            return (d - before).Days <= (after - d).Days ? before : after;
        }

        public const int MaxEarlyDays = 3;

        /// <summary>The earliest it can show up: <paramref name="weekdays"/> business days before the due date.</summary>
        public static DateTime EarliestFor(DateTime due, int weekdays)
        {
            var d = due;
            for (int left = Math.Max(0, Math.Min(MaxEarlyDays, weekdays)); left > 0; )
            {
                d = d.AddDays(-1);
                if (IsBusinessDay(d)) left--;
            }
            return d;
        }

        /// <summary>The earliest the next occurrence can show up (the due date itself unless it can come early).</summary>
        public static DateTime Earliest(Recurring r) { return EarliestFor(Due(r), r.EarlyDays); }

        /// <summary>How many days a date is from the time it could show up: 0 anywhere from the earliest day through the due date.</summary>
        public static double DaysFromWindow(Recurring r, DateTime d)
        {
            var due = Due(r);
            var earliest = Earliest(r);
            if (d.Date < earliest) return (earliest - d.Date).TotalDays;
            if (d.Date > due) return (d.Date - due).TotalDays;
            return 0;
        }

        static DateTime OnDay(int year, int month, int day, bool lastDay)
        {
            int dim = DateTime.DaysInMonth(year, month);
            return new DateTime(year, month, lastDay ? dim : Math.Max(1, Math.Min(day, dim)));
        }

        static DateTime AddMonthsKeepDay(DateTime d, int months, int day, bool lastDay)
        {
            var m = new DateTime(d.Year, d.Month, 1).AddMonths(months);
            return OnDay(m.Year, m.Month, day <= 0 ? d.Day : day, lastDay);
        }

        /// <summary>The scheduled date after <paramref name="scheduled"/>.</summary>
        public static DateTime NextAfter(Recurring r, DateTime scheduled)
        {
            switch (r.Frequency)
            {
                case Frequencies.Weekly: return scheduled.AddDays(7);
                case Frequencies.EveryTwoWeeks: return scheduled.AddDays(14);
                case Frequencies.Yearly: return AddMonthsKeepDay(scheduled, 12, r.DayOfMonth, r.LastDayOfMonth);
                case Frequencies.TwiceAMonth:
                {
                    var candidates = new List<DateTime>();
                    for (int k = 0; k <= 2; k++)
                    {
                        var m = new DateTime(scheduled.Year, scheduled.Month, 1).AddMonths(k);
                        candidates.Add(OnDay(m.Year, m.Month, r.DayOfMonth, false));
                        candidates.Add(OnDay(m.Year, m.Month, r.SecondDay, r.LastDayOfMonth));
                    }
                    return candidates.Where(c => c > scheduled).Min();
                }
                case Frequencies.Custom:
                {
                    int n = Math.Max(1, r.CustomEvery);
                    if (r.CustomUnit == "days") return scheduled.AddDays(n);
                    if (r.CustomUnit == "weeks") return scheduled.AddDays(7 * n);
                    return AddMonthsKeepDay(scheduled, n, r.DayOfMonth, r.LastDayOfMonth);
                }
                default: return AddMonthsKeepDay(scheduled, 1, r.DayOfMonth, r.LastDayOfMonth);
            }
        }

        /// <summary>Sets the schedule from the first date the user chose.</summary>
        public static void Start(Recurring r, DateTime first)
        {
            if (r.DayOfMonth <= 0 || r.Frequency != Frequencies.TwiceAMonth) r.DayOfMonth = first.Day;
            if (r.LastDayOfMonth && r.Frequency != Frequencies.TwiceAMonth) first = OnDay(first.Year, first.Month, 31, true);
            r.NextScheduled = Account.DateText(first);
            r.NextDateOverride = null;
            r.NextAmountOverride = null;
        }

        public static DueState State(Recurring r)
        {
            if (r.Paused) return DueState.Paused;
            int days = (Due(r) - Today).Days;
            if (days < 0) return DueState.NotYetPaid;
            if (days == 0) return DueState.DueToday;
            if (r.EarlyDays > 0 && Earliest(r) <= Today) return DueState.CanComeNow;
            if (days <= r.RemindDays) return DueState.DueSoon;
            return DueState.Upcoming;
        }

        /// <summary>The most recent transaction that paid or received this item.</summary>
        public static Txn LastPayment(Budget b, Recurring r)
        {
            return b.Transactions.Where(t => t.RecurringId == r.Id && (!r.IsTransfer || t.Amount < 0))
                    .OrderByDescending(t => t.Date, StringComparer.Ordinal).ThenByDescending(t => t.CreatedAt, StringComparer.Ordinal)
                    .FirstOrDefault();
        }

        /// <summary>Moves on to the next occurrence (after paying, receiving or skipping).</summary>
        public static void Advance(Recurring r)
        {
            r.NextScheduled = Account.DateText(NextAfter(r, Scheduled(r)));
            r.NextDateOverride = null;
            r.NextAmountOverride = null;
        }

        /// <summary>Records this occurrence as paid or received: a transaction waiting to clear, then on to the next one.</summary>
        public static Txn MarkPaid(Budget b, Recurring r, decimal amount, DateTime date, string memo)
        {
            var account = b.FindAccount(r.AccountId);
            var t = new Txn
            {
                AccountId = account.Id, Date = Account.DateText(date), Payee = r.Name, Category = r.IsTransfer ? "" : r.Category,
                Memo = memo ?? "", RecurringId = r.Id, OccurrenceDate = r.NextScheduled, Cleared = false
            };
            amount = Math.Abs(amount);
            if (r.IsIncome) { t.Amount = amount; t.Kind = TxnKinds.MoneyIn; }
            else { t.Amount = -amount; t.Kind = r.IsTransfer ? TxnKinds.Transfer : TxnKinds.MoneyOut; }
            b.Transactions.Add(t);
            if (r.IsTransfer)
            {
                var to = b.FindAccount(r.ToAccountId);
                var partner = Ledger.MirrorTransfer(b, t, to);
                partner.RecurringId = r.Id;
                partner.OccurrenceDate = r.NextScheduled;
            }
            Advance(r);
            return t;
        }

        /// <summary>
        /// The payment P would take back: the one made for the occurrence just before the current one,
        /// still waiting to clear, while the current one isn't due yet. Otherwise null (P pays instead).
        /// </summary>
        public static Txn PaymentToTakeBack(Budget b, Recurring r)
        {
            if (r.Paused || State(r) != DueState.Upcoming) return null;
            var last = LastPayment(b, r);
            if (last == null || last.Cleared || string.IsNullOrEmpty(last.OccurrenceDate)) return null;
            if (NextAfter(r, Account.ParseDate(last.OccurrenceDate)) != Scheduled(r)) return null;
            // For a transfer, both sides must still be waiting to clear.
            var partner = b.FindTxn(last.LinkId);
            if (partner != null && partner.Cleared) return null;
            return last;
        }

        /// <summary>Removes the payment and puts the bill back to that occurrence.</summary>
        public static void TakeBack(Budget b, Recurring r, Txn payment)
        {
            r.NextScheduled = payment.OccurrenceDate;
            r.NextDateOverride = null;
            r.NextAmountOverride = null;
            Ledger.RemoveTxn(b, payment, true);
        }

        /// <summary>For an amount that changes: the average of the last few payments (or receipts), or null if there are none.</summary>
        public static decimal? SuggestEstimate(Budget b, Recurring r, out int count)
        {
            string name = (r.Name ?? "").Trim();
            var paid = b.Transactions.Where(t =>
                    (r.IsIncome ? t.Amount > 0 : t.Amount < 0) &&
                    ((r.Id != null && t.RecurringId == r.Id) ||
                     (!t.IsTransfer && name.Length > 0 && string.Equals((t.Payee ?? "").Trim(), name, StringComparison.CurrentCultureIgnoreCase))))
                .OrderByDescending(t => t.Date, StringComparer.Ordinal).ThenByDescending(t => t.CreatedAt, StringComparer.Ordinal)
                .Take(3).ToList();
            count = paid.Count;
            if (count == 0) return null;
            return Math.Round(paid.Average(t => Math.Abs(t.Amount)), 2);
        }

        /// <summary>Each occurrence (date and amount into or out of this account) from now through the window.</summary>
        static IEnumerable<KeyValuePair<DateTime, decimal>> Events(Budget b, Recurring r, Account a, DateTime until, bool countIncome)
        {
            if (r.Paused) yield break;
            decimal sign;
            if (r.IsBill && r.AccountId == a.Id) sign = -1;
            else if (r.IsTransfer && r.AccountId == a.Id) sign = -1;
            else if (r.IsTransfer && r.ToAccountId == a.Id) { if (!countIncome) yield break; sign = 1; }
            else if (r.IsIncome && r.AccountId == a.Id) { if (!countIncome) yield break; sign = 1; }
            else yield break;

            // Money going out that can come early is counted from the earliest day it could; money coming in only from
            // its due date, since arriving early isn't promised. Both are the safe way round.
            bool early = sign < 0 && !r.IsTransfer;
            DateTime scheduled = Scheduled(r);
            DateTime due = Due(r);
            decimal amount = r.NextAmount;
            for (int guard = 0; guard < 400; guard++)
            {
                DateTime when = early ? EarliestFor(due, r.EarlyDays) : due;
                if (when > until) break;
                yield return new KeyValuePair<DateTime, decimal>(when < Today ? Today : when, sign * amount);
                scheduled = NextAfter(r, scheduled);
                due = AdjustWeekend(scheduled, r.Weekend);
                amount = r.Amount;
            }
        }

        static bool HasExpectedIncome(Budget b, Account a, DateTime until)
        {
            return b.Recurring.Any(r => !r.Paused && ((r.IsIncome && r.AccountId == a.Id) || (r.IsTransfer && r.ToAccountId == a.Id)) && Due(r) <= until);
        }

        /// <summary>
        /// Would bills and transfers coming up in the next few days take this account below its safety buffer?
        /// Starts from the total balance (uncleared transactions included). Income counts only if the setting says so.
        /// </summary>
        public static LookAheadWarning LookAhead(Budget b, Account a, int days)
        {
            DateTime until = Today.AddDays(days);
            bool countIncome = b.Settings.CountExpectedIncome;
            var events = new List<Tuple<DateTime, decimal, Recurring>>();
            foreach (var r in b.Recurring)
                foreach (var e in Events(b, r, a, until, countIncome))
                    events.Add(Tuple.Create(e.Key, e.Value, r));
            // Entries dated later count on their date too (money in only when expected income is counted).
            var later = new Dictionary<Tuple<DateTime, decimal, Recurring>, Txn>();
            foreach (var t in Ledger.Of(b, a).Where(t => !Ledger.HasHappened(t) && t.When <= until && (t.Amount < 0 || countIncome)))
            {
                var e = Tuple.Create(t.When, t.Amount, (Recurring)null);
                events.Add(e);
                later[e] = t;
            }
            if (events.Count == 0) return null;
            // On the same day, money out is counted before money in, to be safe.
            events = events.OrderBy(e => e.Item1).ThenBy(e => e.Item2).ToList();
            decimal balance = Ledger.Total(b, a);
            decimal extra = a.IsCredit ? a.CreditLimit : 0;
            if (a.IsCredit && a.CreditLimit <= 0) return null;
            foreach (var e in events)
            {
                balance += e.Item2;
                if (e.Item2 < 0 && balance + extra < a.Buffer)
                {
                    return new LookAheadWarning
                    {
                        Account = a, Date = e.Item1, Balance = balance + extra, Below = a.Buffer - (balance + extra),
                        Trigger = e.Item3, TriggerAmount = -e.Item2,
                        TriggerName = e.Item3 != null ? e.Item3.Name : later.ContainsKey(e) ? S.LaterEntryName(later[e]) : "",
                        IncomeNotCounted = !countIncome && HasExpectedIncome(b, a, until)
                    };
                }
            }
            return null;
        }

        /// <summary>Bills due soon or not yet paid, and income expected today or earlier, soonest first.</summary>
        public static IEnumerable<Recurring> NeedingAttention(Budget b)
        {
            return b.Recurring.Where(r =>
            {
                var s = State(r);
                if (s == DueState.Paused || s == DueState.Upcoming) return false;
                if (r.IsIncome) return s == DueState.DueToday || s == DueState.NotYetPaid || s == DueState.CanComeNow;
                var acc = b.FindAccount(r.AccountId);
                return acc != null && !acc.Closed;
            }).OrderBy(r => Due(r)).ThenBy(r => r.Name, StringComparer.CurrentCultureIgnoreCase);
        }

        public static IEnumerable<Recurring> InOrder(Budget b)
        {
            return b.Recurring.OrderBy(r => r.Paused).ThenBy(r => Due(r)).ThenBy(r => r.Name, StringComparer.CurrentCultureIgnoreCase);
        }

        /// <summary>The next bill (not income) due for this account, for the quick status.</summary>
        public static Recurring NextBill(Budget b, Account a)
        {
            return b.Recurring.Where(r => !r.Paused && !r.IsIncome && r.AccountId == a.Id).OrderBy(r => Due(r)).FirstOrDefault();
        }
    }
}
