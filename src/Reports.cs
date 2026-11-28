using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text;

namespace MoneyGrove
{
    /// <summary>A stretch of time a report covers, first and last day included.</summary>
    public class ReportPeriod
    {
        public string Kind;                 // this month, last month, this year, last year, all, custom
        public DateTime Start, End;
        public string Name;                 // "November 2026", "2026", "October 3 to November 2, 2026"
        public bool SoFar { get { return Start <= Schedule.Today && End > Schedule.Today; } }

        public const string ThisMonth = "this month", LastMonth = "last month", ThisYear = "this year", LastYear = "last year", All = "all", Custom = "custom";
        public static readonly string[] Kinds = { ThisMonth, LastMonth, ThisYear, LastYear, All, Custom };

        public static ReportPeriod Make(string kind, Budget b, DateTime? from = null, DateTime? to = null)
        {
            var t = Schedule.Today;
            var p = new ReportPeriod { Kind = kind };
            switch (kind)
            {
                case LastMonth: p.Start = new DateTime(t.Year, t.Month, 1).AddMonths(-1); p.End = p.Start.AddMonths(1).AddDays(-1); break;
                case ThisYear: p.Start = new DateTime(t.Year, 1, 1); p.End = new DateTime(t.Year, 12, 31); break;
                case LastYear: p.Start = new DateTime(t.Year - 1, 1, 1); p.End = new DateTime(t.Year - 1, 12, 31); break;
                case All:
                    p.Start = b.Accounts.Count == 0 ? t : b.Accounts.Min(a => Account.ParseDate(a.StartingDate));
                    if (b.Transactions.Count > 0) { var first = b.Transactions.Min(x => x.When); if (first < p.Start) p.Start = first; }
                    p.End = t;
                    break;
                case Custom: p.Start = (from ?? t).Date; p.End = (to ?? t).Date; if (p.End < p.Start) { var x = p.Start; p.Start = p.End; p.End = x; } break;
                default: p.Kind = ThisMonth; p.Start = new DateTime(t.Year, t.Month, 1); p.End = p.Start.AddMonths(1).AddDays(-1); break;
            }
            p.Name = NameOf(p);
            return p;
        }

        static string NameOf(ReportPeriod p)
        {
            var c = CultureInfo.CurrentCulture;
            if (p.Kind == All) return S.AllTime;
            if (p.Start.Day == 1 && p.End == p.Start.AddMonths(1).AddDays(-1)) return p.Start.ToString("MMMM yyyy", c);
            if (p.Start.Month == 1 && p.Start.Day == 1 && p.End.Month == 12 && p.End.Day == 31 && p.Start.Year == p.End.Year) return p.Start.Year.ToString(c);
            return p.Start.ToString(p.Start.Year == p.End.Year ? "MMMM d" : "MMMM d, yyyy", c) + " to " + p.End.ToString("MMMM d, yyyy", c);
        }

        /// <summary>The period just before, of the same kind and length. Null for all time.</summary>
        public ReportPeriod Previous()
        {
            if (Kind == All) return null;
            var p = new ReportPeriod { Kind = Custom };
            if (Start.Day == 1 && End == Start.AddMonths(1).AddDays(-1)) { p.Start = Start.AddMonths(-1); p.End = Start.AddDays(-1); }
            else if (Start.Month == 1 && Start.Day == 1 && End.Month == 12 && End.Day == 31) { p.Start = Start.AddYears(-1); p.End = End.AddYears(-1); }
            else { int days = (End - Start).Days + 1; p.End = Start.AddDays(-1); p.Start = p.End.AddDays(-(days - 1)); }
            p.Name = NameOf(p);
            return p;
        }

        public bool Contains(Txn t) { var d = t.When; return d >= Start && d <= End; }
    }

    /// <summary>A finished report: a real table, and the one or two sentences that say its main point.</summary>
    public class Report
    {
        public string Title;
        public string Period;
        public List<string> Columns = new List<string>();
        public List<string[]> Rows = new List<string[]>();
        public string Summary;
        public string Empty;                // what to show when there are no rows
    }

    public static class Reports
    {
        public const string Spending = "spending", InOut = "in and out", Balances = "balances", Bills = "bills", GoalProgress = "goals", Find = "find";
        public static readonly string[] All = { InOut, Spending, Balances, Bills, GoalProgress, Find };

        // ------------------------------------------------------------------ what counts

        /// <summary>Money that came in: not a transfer between your own accounts, and not a refund.</summary>
        public static bool IsIncome(Txn t) { return !t.IsTransfer && t.Amount > 0 && t.Kind != TxnKinds.Refund; }
        /// <summary>Spending, as a positive number; a refund counts against it.</summary>
        public static decimal SpentBy(Txn t)
        {
            if (t.IsTransfer) return 0;
            if (t.Amount < 0) return -t.Amount;
            if (t.Kind == TxnKinds.Refund) return -t.Amount;
            return 0;
        }

        static IEnumerable<Txn> In(Budget b, ReportPeriod p) { return b.Transactions.Where(p.Contains); }
        public static decimal MoneyIn(Budget b, ReportPeriod p) { return In(b, p).Where(IsIncome).Sum(t => t.Amount); }
        public static decimal MoneyOut(Budget b, ReportPeriod p) { return In(b, p).Sum(SpentBy); }

        static string CategoryOf(Txn t) { return string.IsNullOrWhiteSpace(t.Category) ? S.NoCategory : Baskets.TopLevel(t.Category); }

        public static Report Make(Budget b, string kind, ReportPeriod p, string search = null)
        {
            switch (kind)
            {
                case Spending: return SpendingReport(b, p);
                case Balances: return BalancesReport(b, p);
                case Bills: return BillsReport(b, p);
                case GoalProgress: return GoalsReport(b);
                case Find: return FindReport(b, p, search);
                default: return InOutReport(b, p);
            }
        }

        // ------------------------------------------------------------------ money in and out

        static Report InOutReport(Budget b, ReportPeriod p)
        {
            var r = new Report { Title = S.ReportName(InOut), Period = p.Name, Empty = S.ReportNothingIn(p.Name) };
            bool oneMonth = p.Start.Year == p.End.Year && p.Start.Month == p.End.Month;
            if (oneMonth)
            {
                r.Columns.AddRange(new[] { S.ColAccount, S.ColMoneyIn, S.ColMoneyOut, S.ColDifference });
                foreach (var a in b.Accounts.Where(a => !a.Closed || In(b, p).Any(t => t.AccountId == a.Id)))
                {
                    var ts = In(b, p).Where(t => t.AccountId == a.Id).ToList();
                    decimal i = ts.Where(IsIncome).Sum(t => t.Amount), o = ts.Sum(SpentBy);
                    if (i == 0 && o == 0) continue;
                    r.Rows.Add(new[] { a.Name, Money.Show(i), Money.Show(o), S.Difference(i - o) });
                }
            }
            else
            {
                r.Columns.AddRange(new[] { S.ColMonth, S.ColMoneyIn, S.ColMoneyOut, S.ColDifference });
                var last = p.End > Schedule.Today ? Schedule.Today : p.End;   // no rows for months still to come
                for (var m = new DateTime(p.Start.Year, p.Start.Month, 1); m <= last; m = m.AddMonths(1))
                {
                    var mp = ReportPeriod.Make(ReportPeriod.Custom, b, m < p.Start ? p.Start : m, m.AddMonths(1).AddDays(-1) > p.End ? p.End : m.AddMonths(1).AddDays(-1));
                    decimal i = MoneyIn(b, mp), o = MoneyOut(b, mp);
                    if (i == 0 && o == 0 && r.Rows.Count == 0) continue;   // skip empty months before anything happened
                    r.Rows.Add(new[] { m.ToString("MMMM yyyy", CultureInfo.CurrentCulture), Money.Show(i), Money.Show(o), S.Difference(i - o) });
                }
            }
            decimal tin = MoneyIn(b, p), tout = MoneyOut(b, p);
            if (r.Rows.Count > 0) r.Rows.Add(new[] { S.Total, Money.Show(tin), Money.Show(tout), S.Difference(tin - tout) });
            var prev = p.Previous();
            r.Summary = S.InOutSummary(p, tin, tout, prev, prev == null ? 0 : MoneyOut(b, prev), prev != null && b.Transactions.Any(prev.Contains));
            return r;
        }

        // ------------------------------------------------------------------ spending by category

        static Report SpendingReport(Budget b, ReportPeriod p)
        {
            var r = new Report { Title = S.ReportName(Spending), Period = p.Name, Empty = S.ReportNothingSpent(p.Name) };
            var prev = p.Previous();
            r.Columns.AddRange(new[] { S.ColCategory, S.ColSpent, S.ColShare });
            if (prev != null) { r.Columns.Add(prev.Name); r.Columns.Add(S.ColCompared); }
            var now = In(b, p).GroupBy(CategoryOf).ToDictionary(g => g.Key, g => g.Sum(SpentBy));
            var before = prev == null ? new Dictionary<string, decimal>() : In(b, prev).GroupBy(CategoryOf).ToDictionary(g => g.Key, g => g.Sum(SpentBy));
            decimal total = now.Values.Where(v => v > 0).Sum();
            foreach (var cat in now.Keys.Union(before.Keys).Where(k => (now.ContainsKey(k) && now[k] != 0) || (before.ContainsKey(k) && before[k] != 0))
                                  .OrderByDescending(k => now.ContainsKey(k) ? now[k] : 0).ThenBy(k => k, StringComparer.CurrentCultureIgnoreCase))
            {
                decimal v = now.ContainsKey(cat) ? now[cat] : 0, pv = before.ContainsKey(cat) ? before[cat] : 0;
                var row = new List<string> { cat, Money.Show(v), total > 0 && v > 0 ? Math.Round(v * 100 / total) + " percent" : "" };
                if (prev != null) { row.Add(Money.Show(pv)); row.Add(S.Compared(v - pv)); }
                r.Rows.Add(row.ToArray());
            }
            if (r.Rows.Count > 0)
            {
                decimal ptotal = before.Values.Sum();
                var row = new List<string> { S.Total, Money.Show(now.Values.Sum()), "" };
                if (prev != null) { row.Add(Money.Show(ptotal)); row.Add(S.Compared(now.Values.Sum() - ptotal)); }
                r.Rows.Add(row.ToArray());
            }
            var top = now.Where(kv => kv.Value > 0).OrderByDescending(kv => kv.Value).FirstOrDefault();
            r.Summary = S.SpendingSummary(p, now.Values.Sum(), now.Count(kv => kv.Value > 0), top.Key, top.Value, prev, before.Values.Sum(), prev != null && b.Transactions.Any(prev.Contains));
            return r;
        }

        // ------------------------------------------------------------------ balances over time

        public static decimal BalanceOn(Budget b, Account a, DateTime d)
        {
            string ds = Account.DateText(d);
            return a.StartingBalance + b.Transactions.Where(t => t.AccountId == a.Id && string.CompareOrdinal(t.Date, ds) <= 0).Sum(t => t.Amount);
        }

        static Report BalancesReport(Budget b, ReportPeriod p)
        {
            var r = new Report { Title = S.ReportName(Balances), Period = p.Name, Empty = S.ReportNoAccounts };
            var accounts = b.Accounts.Where(a => Account.ParseDate(a.StartingDate) <= p.End && (!a.Closed || b.Transactions.Any(t => t.AccountId == a.Id && p.Contains(t)))).ToList();
            if (accounts.Count == 0) return r;
            r.Columns.Add(S.ColDate);
            r.Columns.AddRange(accounts.Select(a => a.Name));
            if (accounts.Count > 1) r.Columns.Add(S.AllAccountsCol);
            // Points: weekly within a month or two, monthly beyond that; always the first and last day.
            var end = p.End > Schedule.Today ? Schedule.Today : p.End;
            var points = new List<DateTime>();
            if ((end - p.Start).TotalDays <= 62) for (var d = p.Start; d < end; d = d.AddDays(7)) points.Add(d);
            else for (var d = new DateTime(p.Start.Year, p.Start.Month, 1).AddMonths(1).AddDays(-1); d < end; d = d.AddDays(1).AddMonths(1).AddDays(-1)) points.Add(d < p.Start ? p.Start : d);
            if (points.Count == 0 || points[0] != p.Start) points.Insert(0, p.Start);
            if (points.Last() != end) points.Add(end);
            decimal firstTotal = 0, lastTotal = 0;
            foreach (var d in points.Distinct())
            {
                var row = new List<string> { d.ToString("MMM d, yyyy", CultureInfo.CurrentCulture) };
                decimal total = 0;
                foreach (var a in accounts)
                {
                    if (Account.ParseDate(a.StartingDate) > d) { row.Add(""); continue; }
                    decimal v = BalanceOn(b, a, d);
                    total += v;
                    row.Add(Money.Balance(a, v, false));
                }
                if (accounts.Count > 1) row.Add(Money.Show(total));
                if (r.Rows.Count == 0) firstTotal = total;
                lastTotal = total;
                r.Rows.Add(row.ToArray());
            }
            r.Summary = S.BalancesSummary(accounts.Count > 1, accounts.Count == 1 ? accounts[0] : null, points.First(), firstTotal, points.Last(), lastTotal);
            return r;
        }

        // ------------------------------------------------------------------ bills paid and coming up

        static Report BillsReport(Budget b, ReportPeriod p)
        {
            var r = new Report { Title = S.ReportName(Bills), Period = p.Name, Empty = S.ReportNoBills };
            r.Columns.AddRange(new[] { S.ColName, S.ColDate, S.ColAmount, S.ColAccount, S.ColStatus });
            var paid = b.Transactions.Where(t => t.RecurringId != null && p.Contains(t) && (!t.IsTransfer || t.Amount < 0))
                        .Select(t => new { t, rec = b.FindRecurring(t.RecurringId) }).Where(x => x.rec != null).OrderBy(x => x.t.Date, StringComparer.Ordinal).ToList();
            foreach (var x in paid)
            {
                var a = b.FindAccount(x.t.AccountId);
                r.Rows.Add(new[] { x.rec.Name, x.t.When.ToString("MMM d", CultureInfo.CurrentCulture), Money.Show(x.t.Amount), a == null ? "" : a.Name, x.rec.IsIncome ? S.StatusReceived : S.StatusPaid });
            }
            var until = Schedule.Today.AddDays(30);
            var coming = new List<Tuple<DateTime, Recurring, decimal>>();
            foreach (var rec in b.Recurring.Where(x => !x.Paused))
            {
                DateTime scheduled = Schedule.Scheduled(rec), due = Schedule.Due(rec);
                decimal amount = rec.NextAmount;
                for (int guard = 0; guard < 60 && due <= until; guard++)
                {
                    coming.Add(Tuple.Create(due, rec, amount));
                    scheduled = Schedule.NextAfter(rec, scheduled);
                    due = Schedule.AdjustWeekend(scheduled, rec.Weekend);
                    amount = rec.Amount;
                }
            }
            foreach (var c in coming.OrderBy(c => c.Item1))
            {
                var a = b.FindAccount(c.Item2.AccountId);
                r.Rows.Add(new[] { c.Item2.Name, c.Item1.ToString("MMM d", CultureInfo.CurrentCulture), (c.Item2.IsIncome ? "" : "-") + (c.Item2.AmountVaries ? S.About : "") + Money.Plain(c.Item3), a == null ? "" : a.Name,
                                   c.Item1 < Schedule.Today ? S.StatusNotYet(c.Item2.IsIncome) : S.StatusComing });
            }
            var bills = paid.Where(x => !x.rec.IsIncome).ToList();
            var comingBills = coming.Where(c => !c.Item2.IsIncome && c.Item1 >= Schedule.Today).ToList();
            int late = coming.Count(c => !c.Item2.IsIncome && c.Item1 < Schedule.Today);
            r.Summary = S.BillsSummary(p, bills.Count, bills.Sum(x => -x.t.Amount), comingBills.Count, comingBills.Sum(c => c.Item3), late);
            return r;
        }

        // ------------------------------------------------------------------ goals

        static Report GoalsReport(Budget b)
        {
            var r = new Report { Title = S.ReportName(GoalProgress), Period = S.Today, Empty = S.NoGoalsYet };
            r.Columns.AddRange(new[] { S.ColGoal, S.ColSaved, S.ColTarget, S.ColProgress, S.ColReachBy, S.ColEachMonth });
            foreach (var g in b.Goals.OrderBy(x => x.Name, StringComparer.CurrentCultureIgnoreCase))
            {
                decimal saved = Goals.Saved(b, g);
                string by = "", monthly = "";
                if (!string.IsNullOrEmpty(g.TargetDate))
                {
                    var d = Account.ParseDate(g.TargetDate);
                    by = d.ToString("MMMM yyyy", CultureInfo.CurrentCulture);
                    int months = Goals.MonthsUntil(d);
                    if (g.Target > saved && months > 0) monthly = Money.Show(Goals.MonthlyNeeded(g.Target, saved, months, 0));
                }
                r.Rows.Add(new[] { g.Name, Money.Show(saved), g.Target > 0 ? Money.Show(g.Target) : "", g.Target > 0 ? Goals.Percent(b, g) + " percent" : "", by, Goals.IsReached(b, g) ? S.GoalReachedWord : monthly });
            }
            r.Summary = S.GoalsSummary(b);
            return r;
        }

        // ------------------------------------------------------------------ finding transactions

        static Report FindReport(Budget b, ReportPeriod p, string search)
        {
            var r = new Report { Title = S.ReportName(Find), Period = p.Name };
            r.Columns.AddRange(new[] { S.ColDate, S.ColAccount, S.ColPayee, S.ColAmount, S.ColCategory, S.ColMemo, S.ColCleared });
            string q = (search ?? "").Trim();
            if (q.Length == 0) { r.Empty = S.FindTypeSomething; r.Summary = S.FindTypeSomething; return r; }
            decimal amount;
            bool isAmount = decimal.TryParse(q.Replace("$", "").Replace(",", ""), NumberStyles.Number, CultureInfo.InvariantCulture, out amount);
            var found = b.Transactions.Where(p.Contains).Where(t =>
            {
                var a = b.FindAccount(t.AccountId);
                if (isAmount && Math.Abs(t.Amount) == Math.Abs(amount)) return true;
                return Has(t.Payee, q) || Has(t.Memo, q) || Has(t.Category, q) || (a != null && Has(a.Name, q));
            }).OrderByDescending(t => t.Date, StringComparer.Ordinal).ToList();
            foreach (var t in found)
            {
                var a = b.FindAccount(t.AccountId);
                r.Rows.Add(new[] { t.When.ToString("MMM d, yyyy", CultureInfo.CurrentCulture), a == null ? "" : a.Name, t.Payee, Money.Show(t.Amount), t.Category ?? "", t.Memo ?? "", t.Cleared ? S.Yes : S.No });
            }
            r.Empty = S.FindNothing(q, p.Name);
            r.Summary = found.Count == 0 ? S.FindNothing(q, p.Name) : S.FindSummary(found.Count, q, p.Name, found.Sum(t => -t.Amount));
            return r;
        }

        static bool Has(string s, string q) { return !string.IsNullOrEmpty(s) && s.IndexOf(q, StringComparison.CurrentCultureIgnoreCase) >= 0; }

        // ------------------------------------------------------------------ saving

        public static string Html(Report r)
        {
            Func<string, string> e = System.Net.WebUtility.HtmlEncode;
            var sb = new StringBuilder();
            sb.Append("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>").Append(e(r.Title + ", " + r.Period)).Append("</title>\n");
            sb.Append("<style>body{font-family:Segoe UI,Arial,sans-serif;font-size:12pt;margin:2em;color:#1d1d1d}table{border-collapse:collapse;margin-top:1em}th,td{border:1px solid #888;padding:.3em .6em;text-align:left}th{background:#eee}</style></head><body>\n");
            sb.Append("<h1>").Append(e(r.Title)).Append("</h1>\n<p>").Append(e(r.Period)).Append("</p>\n<p>").Append(e(r.Summary ?? "")).Append("</p>\n");
            if (r.Rows.Count == 0) sb.Append("<p>").Append(e(r.Empty ?? "")).Append("</p>\n");
            else
            {
                sb.Append("<table>\n<caption>").Append(e(r.Title + ", " + r.Period)).Append("</caption>\n<thead><tr>");
                foreach (var c in r.Columns) sb.Append("<th scope=\"col\">").Append(e(c)).Append("</th>");
                sb.Append("</tr></thead>\n<tbody>\n");
                foreach (var row in r.Rows)
                {
                    sb.Append("<tr>");
                    for (int i = 0; i < row.Length; i++)
                        sb.Append(i == 0 ? "<th scope=\"row\">" : "<td>").Append(e(row[i] ?? "")).Append(i == 0 ? "</th>" : "</td>");
                    sb.Append("</tr>\n");
                }
                sb.Append("</tbody></table>\n");
            }
            sb.Append("<p>").Append(e(S.ReportMadeBy(Schedule.Today))).Append("</p>\n</body></html>\n");
            return sb.ToString();
        }

        public static string Csv(Report r)
        {
            Func<string, string> q = s => "\"" + (s ?? "").Replace("\"", "\"\"") + "\"";
            var sb = new StringBuilder();
            sb.AppendLine(string.Join(",", r.Columns.Select(q)));
            foreach (var row in r.Rows) sb.AppendLine(string.Join(",", row.Select(q)));
            return sb.ToString();
        }
    }
}
