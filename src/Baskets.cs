// Money Grove - categories and baskets.
// A basket is a category's money for the month. In the baskets style the user sets money aside in each basket
// ahead of time and spending takes it out; with spending limits the amount is a limit; tracking only just shows
// what was spent. Baskets are the same idea as envelopes. A subcategory (Groceries: Milk) is part of its parent's basket.
// Nothing here touches the screen, so it can be tested on its own.

using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;

namespace MoneyGrove
{
    public static class Baskets
    {
        static readonly StringComparer Cmp = StringComparer.CurrentCultureIgnoreCase;
        public static bool NamesEqual(string x, string y) { return Cmp.Equals(x ?? "", y ?? ""); }

        public static string MonthKey(DateTime d) { return d.ToString("yyyy-MM", CultureInfo.InvariantCulture); }
        public static DateTime MonthStart(string key)
        {
            DateTime d;
            return DateTime.TryParseExact(key + "-01", "yyyy-MM-dd", CultureInfo.InvariantCulture, DateTimeStyles.None, out d) ? d : new DateTime(Schedule.Today.Year, Schedule.Today.Month, 1);
        }
        public static string ThisMonth { get { return MonthKey(Schedule.Today); } }
        public static string Shift(string key, int months) { return MonthKey(MonthStart(key).AddMonths(months)); }

        public static string TopLevel(string category)
        {
            if (string.IsNullOrWhiteSpace(category)) return "";
            int i = category.IndexOf(':');
            return (i < 0 ? category : category.Substring(0, i)).Trim();
        }

        static string Clean(string name)
        {
            name = (name ?? "").Trim();
            int i = name.IndexOf(':');
            if (i < 0) return name;
            string parent = name.Substring(0, i).Trim(), child = name.Substring(i + 1).Trim();
            return child.Length == 0 ? parent : parent + ": " + child;
        }

        public static Category Find(Budget b, string name)
        {
            name = Clean(name);
            return b.Categories.FirstOrDefault(c => Cmp.Equals(c.Name, name));
        }

        /// <summary>Makes sure a category (and its parent) is in the list. Returns its name as stored.</summary>
        public static string Ensure(Budget b, string name)
        {
            name = Clean(name);
            if (name.Length == 0) return "";
            var existing = Find(b, name);
            if (existing != null) { existing.Hidden = false; return existing.Name; }
            string parent = TopLevel(name);
            if (name.Contains(":"))
            {
                var p = Find(b, parent);
                if (p == null) b.Categories.Add(new Category { Name = parent });
                else { p.Hidden = false; name = p.Name + name.Substring(name.IndexOf(':')); }
            }
            b.Categories.Add(new Category { Name = name, Income = Find(b, parent) != null && Find(b, parent).Income });
            return name;
        }

        /// <summary>The starter set, plus any categories already in use, for a budget that has none yet.</summary>
        public static void StartCategories(Budget b)
        {
            foreach (var c in S.StarterCategories)
                if (Find(b, c) == null) b.Categories.Add(new Category { Name = c, Income = c == S.IncomeCategory });
            foreach (var used in b.Transactions.Select(t => t.Category).Concat(b.Recurring.Select(r => r.Category)))
                if (!string.IsNullOrWhiteSpace(used)) Ensure(b, used);
        }

        public static IEnumerable<string> VisibleNames(Budget b)
        {
            return b.Categories.Where(c => !c.Hidden).Select(c => c.Name).OrderBy(n => n, Cmp);
        }

        /// <summary>The baskets: visible top-level categories that aren't for income.</summary>
        public static List<Category> All(Budget b)
        {
            return b.Categories.Where(c => !c.IsSub && !c.Hidden && !c.Income).OrderBy(c => c.Name, Cmp).ToList();
        }

        static bool InMonth(Txn t, string month) { return t.Date != null && t.Date.StartsWith(month, StringComparison.Ordinal); }

        static bool IsIncomeIn(Txn t) { return t.Amount > 0 && t.Kind == TxnKinds.MoneyIn; }

        /// <summary>Spending in this basket during the month (refunds back into it count against spending; income given this category doesn't).</summary>
        public static decimal Spent(Budget b, string basket, string month)
        {
            return b.Transactions.Where(t => !t.IsTransfer && !IsIncomeIn(t) && InMonth(t, month) && Cmp.Equals(TopLevel(t.Category), basket)).Sum(t => -t.Amount);
        }

        /// <summary>Income given this basket's category during the month: it goes into the basket.</summary>
        public static decimal CameIn(Budget b, string basket, string month)
        {
            return b.Transactions.Where(t => !t.IsTransfer && IsIncomeIn(t) && InMonth(t, month) && Cmp.Equals(TopLevel(t.Category), basket)).Sum(t => t.Amount);
        }

        /// <summary>
        /// Income set up under Bills and income with this basket's category, expected in the month but not received yet.
        /// Counts for this month and later only; one that's overdue still counts in this month.
        /// </summary>
        public static decimal Expected(Budget b, string basket, string month)
        {
            if (string.CompareOrdinal(month, ThisMonth) < 0) return 0;
            DateTime start = MonthStart(month), end = start.AddMonths(1);
            bool thisMonth = month == ThisMonth;
            decimal total = 0;
            foreach (var r in b.Recurring)
            {
                if (!r.IsIncome || r.Paused || !Cmp.Equals(TopLevel(r.Category), basket) || string.IsNullOrEmpty(r.NextScheduled)) continue;
                DateTime scheduled = Schedule.Scheduled(r), due = Schedule.Due(r);
                decimal amount = r.NextAmount;
                for (int guard = 0; guard < 400 && due < end; guard++)
                {
                    if (due >= start || thisMonth) total += amount;
                    scheduled = Schedule.NextAfter(r, scheduled);
                    due = Schedule.AdjustWeekend(scheduled, r.Weekend);
                    amount = r.Amount;
                }
            }
            return total;
        }

        // ----- baskets that fill when money is put in -----

        /// <summary>
        /// For a budget from before baskets filled only when money is put in: from this month on they do. What the
        /// baskets hold now is kept, so this month's amount, which went in by itself on the 1st, becomes money put in.
        /// </summary>
        public static void StartFills(Budget b)
        {
            string month = ThisMonth;
            if (Style(b) == BudgetStyles.Baskets)
                foreach (var c in All(b))
                {
                    decimal set = SetAside(b, c.Name, month);
                    if (set != 0) b.BasketFills.Add(new BasketFill { Month = month, Basket = c.Name, Amount = set });
                }
            b.Settings.FillsFrom = month;
        }

        /// <summary>Does a basket fill only when money is put in, in this month? (The baskets style, from the change on.)</summary>
        public static bool FillsByHand(Budget b, string month)
        {
            return Style(b) == BudgetStyles.Baskets && string.CompareOrdinal(month, b.Settings.FillsFrom ?? "") >= 0;
        }

        /// <summary>Money put into this basket during the month.</summary>
        public static decimal FilledIn(Budget b, string basket, string month)
        {
            return b.BasketFills.Where(f => f.Month == month && Cmp.Equals(f.Basket, basket)).Sum(f => f.Amount);
        }

        /// <summary>Everything that went into the basket for the month: money put in, or the amount that went in by itself.</summary>
        public static decimal PutIn(Budget b, string basket, string month) { return FilledIn(b, basket, month) + GoesInByItself(b, basket, month); }

        /// <summary>What goes in by itself for the month: the amount set (or limit), unless the basket only fills when money is put in.</summary>
        static decimal GoesInByItself(Budget b, string basket, string month)
        {
            return FillsByHand(b, month) ? 0 : SetAside(b, basket, month);
        }

        /// <summary>Income expected but not here yet, when it counts toward the basket (never once baskets fill by hand: it isn't here).</summary>
        public static decimal ExpectedCounted(Budget b, string basket, string month)
        {
            return FillsByHand(b, month) ? 0 : Expected(b, basket, month);
        }

        /// <summary>
        /// How far the basket is short: spent more than it holds. Income expected for this basket (like someone's share
        /// of the rent) isn't in it until it arrives, but it keeps the basket from being called short in the meantime.
        /// With ripening, spending past what's in the basket comes out of its ripening money first (unless the setting
        /// says to call it short), so it's only short once that's used up too.
        /// </summary>
        public static decimal Shortfall(Budget b, string basket, string month)
        {
            decimal pending = FillsByHand(b, month) ? Expected(b, basket, month) : 0;
            if (IsRipening(b, month) && !b.Settings.ShortWhenUnripe) pending += Promised(b, basket, month);
            return Math.Max(0, -(Left(b, basket, month) + pending));
        }

        /// <summary>How far spending has gone past what's in the basket now (expected income for it counts as there).</summary>
        public static decimal PastWhatsIn(Budget b, string basket, string month)
        {
            decimal pending = FillsByHand(b, month) ? Expected(b, basket, month) : 0;
            return Math.Max(0, -(Left(b, basket, month) + pending));
        }

        // ----- ripening -----

        /// <summary>
        /// Is this month's money ripening? In the baskets style (filling when money is put in), unless the setting says to
        /// fill right away. Only this month and later ripen: a past month's promise is over.
        /// </summary>
        public static bool IsRipening(Budget b, string month)
        {
            return FillsByHand(b, month) && !b.Settings.FillRightAway && string.CompareOrdinal(month, ThisMonth) >= 0;
        }

        /// <summary>
        /// The money promised to the basket for the month that hasn't reached it yet: its usual amount, less what it
        /// carried in, what was put in, what came in under its category, what was moved in, and income expected for it
        /// (someone's share of a bill isn't yours to set aside). This is what gets picked in when money is there.
        /// </summary>
        public static decimal Promised(Budget b, string basket, string month)
        {
            if (!IsRipening(b, month)) return 0;
            var cat = Find(b, basket);
            if (cat != null && cat.Income) return 0;
            decimal reached = Carried(b, basket, month) + FilledIn(b, basket, month) + CameIn(b, basket, month)
                            + Math.Max(0, MovedIn(b, basket, month)) + Expected(b, basket, month);
            return Math.Max(0, Usual(b, basket, month) - reached);
        }

        /// <summary>
        /// Ripening money as said on the Baskets screen: what's promised, less any spending past what's in the basket
        /// when that comes out of the ripening money (the default).
        /// </summary>
        public static decimal Ripening(Budget b, string basket, string month)
        {
            decimal promised = Promised(b, basket, month);
            if (promised <= 0 || b.Settings.ShortWhenUnripe) return promised;
            return Math.Max(0, promised - PastWhatsIn(b, basket, month));
        }

        /// <summary>All ripening money for the month.</summary>
        public static decimal RipeningTotal(Budget b, string month) { return All(b).Sum(c => Ripening(b, c.Name, month)); }

        /// <summary>
        /// Money that's really there to put in baskets: everyday money not in a basket, less the safety buffers of your
        /// checking and cash accounts, so filling baskets never counts on money below a buffer. Uncleared entries count;
        /// entries dated later don't. Never below zero.
        /// </summary>
        public static decimal ReadyToFill(Budget b, string month)
        {
            decimal buffers = b.OpenAccounts().Where(a => a.Type == AccountTypes.Checking || a.Type == AccountTypes.Cash).Sum(a => Math.Max(0, a.Buffer));
            return Math.Max(0, NotInABasket(b, month) - buffers);
        }

        /// <summary>The basket's usual amount: what filling it back up aims for (the most recent amount set).</summary>
        public static decimal Usual(Budget b, string basket, string month) { return SetAside(b, basket, month); }

        /// <summary>How much it takes to bring the basket back up to its usual amount this month.</summary>
        public static decimal Needs(Budget b, string basket, string month)
        {
            return Math.Max(0, Usual(b, basket, month) - Left(b, basket, month));
        }

        /// <summary>Baskets in the order they're filled: the ones given a place first, then the rest by name.</summary>
        public static List<Category> InFillOrder(Budget b)
        {
            return All(b).OrderBy(c => c.FillRank > 0 ? 0 : 1).ThenBy(c => c.FillRank).ThenBy(c => c.Name, Cmp).ToList();
        }

        /// <summary>Moves a basket one place up (-1) or down (+1) in the fill order. False when it's already first or last.</summary>
        public static bool MoveInFillOrder(Budget b, string basket, int direction)
        {
            var order = InFillOrder(b);
            int i = order.FindIndex(c => Cmp.Equals(c.Name, basket));
            int j = i + direction;
            if (i < 0 || j < 0 || j >= order.Count) return false;
            var x = order[i]; order[i] = order[j]; order[j] = x;
            for (int k = 0; k < order.Count; k++) order[k].FillRank = k + 1;
            return true;
        }

        /// <summary>
        /// How money would fill the baskets back up to their usual amounts, in fill order, until it runs out.
        /// Only baskets that need something are listed.
        /// </summary>
        public static List<KeyValuePair<string, decimal>> FillPlan(Budget b, decimal available, string month)
        {
            var plan = new List<KeyValuePair<string, decimal>>();
            decimal left = Math.Max(0, available);
            bool ripening = IsRipening(b, month);
            foreach (var c in InFillOrder(b))
            {
                // Ripening: fill what was promised for the month. Otherwise: back up to the usual amount.
                decimal need = ripening ? Promised(b, c.Name, month) : Needs(b, c.Name, month);
                if (need <= 0) continue;
                decimal give = Math.Min(need, left);
                plan.Add(new KeyValuePair<string, decimal>(c.Name, give));
                left -= give;
            }
            return plan;
        }

        /// <summary>Puts money into baskets (amounts of zero are skipped).</summary>
        public static void Fill(Budget b, IEnumerable<KeyValuePair<string, decimal>> amounts, string month, string txnId)
        {
            foreach (var p in amounts)
                if (p.Value > 0) b.BasketFills.Add(new BasketFill { Month = month, Basket = p.Key, Amount = p.Value, TxnId = txnId });
        }

        /// <summary>
        /// Income that should ask where it goes: money in (not a transfer or refund) to checking or cash, recently,
        /// that wasn't given a basket's category (that money already goes into its basket).
        /// </summary>
        public static bool AsksWhereItGoes(Budget b, Txn t)
        {
            if (t.Amount <= 0 || t.Kind != TxnKinds.MoneyIn) return false;
            if (!Ledger.HasHappened(t)) return false;   // dated later: asked about on its day
            var a = b.FindAccount(t.AccountId);
            if (a == null || a.Closed || (a.Type != AccountTypes.Checking && a.Type != AccountTypes.Cash)) return false;
            if ((Schedule.Today - t.When).TotalDays > 31 || t.When > Schedule.Today.AddDays(31)) return false;
            if (b.BasketFills.Any(f => f.TxnId == t.Id)) return false;
            string top = TopLevel(t.Category);
            return string.IsNullOrEmpty(top) || !All(b).Any(c => Cmp.Equals(c.Name, top));
        }

        /// <summary>The amount set aside (or the limit) for this month: the most recent amount set on or before it.</summary>
        public static decimal SetAside(Budget b, string basket, string month)
        {
            var a = b.BasketAmounts.Where(x => Cmp.Equals(x.Category, basket) && string.CompareOrdinal(x.Month, month) <= 0)
                     .OrderByDescending(x => x.Month, StringComparer.Ordinal).FirstOrDefault();
            return a == null ? 0 : a.Amount;
        }

        public static decimal MovedIn(Budget b, string basket, string month)
        {
            return b.BasketMoves.Where(m => m.Month == month && Cmp.Equals(m.To, basket)).Sum(m => m.Amount)
                 - b.BasketMoves.Where(m => m.Month == month && Cmp.Equals(m.From, basket)).Sum(m => m.Amount);
        }

        static string FirstMonth(Budget b, string basket)
        {
            var months = b.BasketAmounts.Where(x => Cmp.Equals(x.Category, basket)).Select(x => x.Month)
                .Concat(b.BasketMoves.Where(m => Cmp.Equals(m.From, basket) || Cmp.Equals(m.To, basket)).Select(m => m.Month))
                .Concat(b.BasketFills.Where(f => Cmp.Equals(f.Basket, basket)).Select(f => f.Month))
                .Concat(b.Transactions.Where(t => !t.IsTransfer && t.Date != null && t.Date.Length >= 7 && Cmp.Equals(TopLevel(t.Category), basket)).Select(t => t.Date.Substring(0, 7)))
                .ToList();
            return months.Count == 0 ? null : months.OrderBy(m => m, StringComparer.Ordinal).First();
        }

        /// <summary>Unspent money carried in from last month (only positive amounts carry; nothing carries if it resets each month).</summary>
        public static decimal Carried(Budget b, string basket, string month)
        {
            var cat = Find(b, basket);
            if (cat != null && cat.ResetsEachMonth) return 0;
            string first = FirstMonth(b, basket);
            if (first == null || string.CompareOrdinal(first, month) >= 0) return 0;
            decimal carry = 0;
            for (string m = first; string.CompareOrdinal(m, month) < 0; m = Shift(m, 1))
            {
                decimal left = carry + GoesInByItself(b, basket, m) + FilledIn(b, basket, m) + MovedIn(b, basket, m) + CameIn(b, basket, m) + ExpectedCounted(b, basket, m) - Spent(b, basket, m);
                carry = left > 0 ? left : 0;
            }
            return carry;
        }

        /// <summary>What's left in the basket for the month. Negative means over plan.</summary>
        public static decimal Left(Budget b, string basket, string month)
        {
            return Carried(b, basket, month) + GoesInByItself(b, basket, month) + FilledIn(b, basket, month) + MovedIn(b, basket, month) + CameIn(b, basket, month) + ExpectedCounted(b, basket, month) - Spent(b, basket, month);
        }

        /// <summary>
        /// Does this basket have a plan this month: an amount you set, money you moved in, or money carried in?
        /// Income that came in under its category doesn't make a plan by itself, so a bill someone pays part of
        /// isn't called over plan when you never set an amount for it.
        /// </summary>
        public static bool HasPlan(Budget b, string basket, string month)
        {
            return SetAside(b, basket, month) != 0 || FilledIn(b, basket, month) != 0 || MovedIn(b, basket, month) != 0 || Carried(b, basket, month) != 0;
        }

        /// <summary>Everyday money: checking, cash and credit cards (savings is for goals; a loan isn't spending money).</summary>
        public static decimal EverydayMoney(Budget b)
        {
            return b.OpenAccounts().Where(a => a.Type != AccountTypes.Savings && !a.IsLoan).Sum(a => Ledger.Total(b, a));
        }

        /// <summary>Baskets style: everyday money that isn't in any basket yet this month.</summary>
        public static decimal NotInABasket(Budget b, string month)
        {
            // Your everyday money, less what every basket shows as left. A basket below zero has already spent
            // money it wasn't given, and that money came out of what you have, so it counts too. Money that's
            // only expected isn't in the accounts yet, so it's left out.
            return EverydayMoney(b) - All(b).Sum(c => Left(b, c.Name, month) - ExpectedCounted(b, c.Name, month));
        }

        /// <summary>The style chosen on this computer for a budget, if any (people sharing a budget can each use their own).</summary>
        public static Func<Budget, string> MyStyle;

        /// <summary>The style in use here: this computer's choice for the budget, or else the budget's own.</summary>
        public static string Style(Budget b)
        {
            string mine = MyStyle == null ? null : MyStyle(b);
            return !string.IsNullOrEmpty(mine) ? mine : b.Settings.BudgetStyle ?? "";
        }
        public static bool UsesPlans(Budget b) { return Style(b) == BudgetStyles.Baskets || Style(b) == BudgetStyles.Limits; }

        /// <summary>Baskets over plan this month, for the Needs attention list.</summary>
        public static IEnumerable<KeyValuePair<string, decimal>> OverPlan(Budget b, string month)
        {
            if (!UsesPlans(b)) yield break;
            foreach (var c in All(b))
            {
                if (!HasPlan(b, c.Name, month)) continue;
                decimal over = Shortfall(b, c.Name, month);
                if (over > 0) yield return new KeyValuePair<string, decimal>(c.Name, over);
            }
        }

        // ----- category changes -----

        static string Renamed(string value, string from, string to)
        {
            if (string.IsNullOrEmpty(value)) return value;
            if (Cmp.Equals(value.Trim(), from)) return to;
            // A parent rename carries its subcategories with it.
            if (!from.Contains(":") && Cmp.Equals(TopLevel(value), from)) return to + value.Substring(value.IndexOf(':'));
            return value;
        }

        /// <summary>Renames a category everywhere it's used. Renaming to an existing category merges them.</summary>
        public static void Rename(Budget b, string from, string to)
        {
            from = Clean(from); to = Clean(to);
            if (to.Length == 0 || Cmp.Equals(from, to) && from == to) return;
            foreach (var t in b.Transactions) t.Category = Renamed(t.Category, from, to);
            foreach (var r in b.Recurring) r.Category = Renamed(r.Category, from, to);
            foreach (var c in b.Categories) c.Name = Renamed(c.Name, from, to);
            foreach (var a in b.BasketAmounts) a.Category = Renamed(a.Category, from, to);
            foreach (var m in b.BasketMoves) { m.From = Renamed(m.From, from, to); m.To = Renamed(m.To, from, to); }
            foreach (var f in b.BasketFills) f.Basket = Renamed(f.Basket, from, to);
            // Merging can leave two entries with one name: keep one category, and add up amounts set for the same month.
            var merged = new List<Category>();
            foreach (var c in b.Categories)
            {
                var same = merged.FirstOrDefault(x => Cmp.Equals(x.Name, c.Name));
                if (same == null) merged.Add(c);
                else { same.Hidden = same.Hidden && c.Hidden; same.Income = same.Income || c.Income; }
            }
            b.Categories.Clear();
            b.Categories.AddRange(merged);
            var amounts = b.BasketAmounts.GroupBy(a => a.Month + "|" + a.Category.ToLowerInvariant())
                .Select(g => new BasketAmount { Month = g.First().Month, Category = g.First().Category, Amount = g.Sum(x => x.Amount) }).ToList();
            b.BasketAmounts.Clear();
            b.BasketAmounts.AddRange(amounts);
        }

        /// <summary>Sets the amount for a basket from this month on (replacing any set for this same month).</summary>
        public static void SetAmount(Budget b, string basket, string month, decimal amount)
        {
            b.BasketAmounts.RemoveAll(a => a.Month == month && Cmp.Equals(a.Category, basket));
            b.BasketAmounts.Add(new BasketAmount { Month = month, Category = basket, Amount = amount });
        }
    }

    public static class Goals
    {
        public static bool IsShared(Goal g) { return g.Kind != GoalKinds.Debt && !g.WholeAccount; }

        /// <summary>How much is saved toward the goal (for a debt: how much has been paid down).</summary>
        public static decimal Saved(Budget b, Goal g)
        {
            var a = b.FindAccount(g.AccountId);
            if (a == null) return 0;
            if (g.Kind == GoalKinds.Debt)
            {
                decimal owed = -Ledger.Total(b, a);
                return Math.Max(0, g.StartOwed - owed);
            }
            if (g.WholeAccount) return Ledger.Total(b, a);
            return b.Transactions.Where(t => t.AccountId == g.AccountId && t.GoalId == g.Id).Sum(t => t.Amount)
                 + b.GoalMoves.Where(m => m.ToGoalId == g.Id).Sum(m => m.Amount)
                 - b.GoalMoves.Where(m => m.FromGoalId == g.Id).Sum(m => m.Amount);
        }

        /// <summary>Goals that share this account (each holding part of it).</summary>
        public static List<Goal> SharedIn(Budget b, string accountId)
        {
            return b.Goals.Where(g => g.AccountId == accountId && IsShared(g)).OrderBy(g => g.Name, StringComparer.CurrentCultureIgnoreCase).ToList();
        }

        /// <summary>Money in the account that isn't in any of its goals. That's fine; it's simply not assigned.</summary>
        public static decimal NotInAGoal(Budget b, Account a)
        {
            return Ledger.Total(b, a) - SharedIn(b, a.Id).Sum(g => Saved(b, g));
        }

        public static int Percent(Budget b, Goal g)
        {
            if (g.Target <= 0) return 0;
            return (int)Math.Max(0, Math.Min(100, Math.Floor(Saved(b, g) / g.Target * 100)));
        }

        public static bool IsReached(Budget b, Goal g) { return g.Target > 0 && Saved(b, g) >= g.Target; }

        /// <summary>Goals at or past their target, for noticing the moment one is reached.</summary>
        public static HashSet<string> ReachedIds(Budget b)
        {
            return new HashSet<string>(b.Goals.Where(g => IsReached(b, g)).Select(g => g.Id));
        }

        public static int MonthsUntil(DateTime target)
        {
            var today = Schedule.Today;
            int months = (target.Year - today.Year) * 12 + target.Month - today.Month;
            return Math.Max(1, months);
        }

        /// <summary>For a goal with a date: what it takes each month from here. Null if there's no date or it's reached.</summary>
        public static decimal? MonthlyToDate(Budget b, Goal g, out int months)
        {
            months = 0;
            if (string.IsNullOrEmpty(g.TargetDate)) return null;
            decimal left = g.Target - Saved(b, g);
            if (left <= 0) return null;
            months = MonthsUntil(Account.ParseDate(g.TargetDate));
            return Math.Ceiling(left / months * 100) / 100;
        }

        // ----- the goal calculator -----

        /// <summary>Months to reach the target saving this much a month, with optional yearly interest. -1 if it never gets there.</summary>
        public static int MonthsToReach(decimal target, decimal saved, decimal monthly, decimal yearlyRatePercent)
        {
            if (saved >= target) return 0;
            double bal = (double)saved, r = (double)yearlyRatePercent / 100 / 12;
            for (int n = 1; n <= 1200; n++)
            {
                bal = bal * (1 + r) + (double)monthly;
                if (bal >= (double)target - 0.005) return n;
            }
            return -1;
        }

        /// <summary>How much to save each month to reach the target in this many months, with optional yearly interest.</summary>
        public static decimal MonthlyNeeded(decimal target, decimal saved, int months, decimal yearlyRatePercent)
        {
            if (months <= 0) months = 1;
            double i = (double)yearlyRatePercent / 100 / 12, n = months;
            double m;
            if (i == 0) m = ((double)target - (double)saved) / n;
            else
            {
                double grow = Math.Pow(1 + i, n);
                m = ((double)target - (double)saved * grow) * i / (grow - 1);
            }
            return Math.Max(0, Math.Ceiling((decimal)m * 100) / 100);
        }
    }
}
