// Money Grove - balances, overdraw checks, transfers and the attention list.
// Nothing here touches the screen, so it can be tested on its own.

using System;
using System.Collections.Generic;
using System.Linq;

namespace MoneyGrove
{
    public class OverdrawInfo
    {
        public Account Account;
        public decimal NewBalance;          // total balance after the change (for a card: available credit)
        public decimal Buffer;
        public decimal Shortfall;           // how far below the buffer
        public int UnclearedCount;
        public decimal UnclearedSum;
        public bool CausedByUncleared;      // the cleared balance alone would be fine
        public bool IsCredit;
    }

    public class AttentionItem
    {
        public int Urgency;                 // 0 = overdraw, 1 = bills and income, 2 = over plan, 3 = waiting to clear, 4 = the no-bills note
        public string Basket;
        public string Text;
        public string AccountId;
        public string RecurringId;
        public bool IsBillsNote;
        public bool IsLeftovers;
        public string ImportQuestionId;
    }

    public static class Ledger
    {
        public static IEnumerable<Txn> Of(Budget b, Account a)
        {
            return b.Transactions.Where(t => t.AccountId == a.Id);
        }

        /// <summary>Has its date come? (Something dated later hasn't happened yet.)</summary>
        public static bool HasHappened(Txn t) { return t.When <= Schedule.Today; }

        /// <summary>Total balance: everything entered up to today, cleared or not. Entries dated later aren't counted yet.</summary>
        public static decimal Total(Budget b, Account a)
        {
            return a.StartingBalance + Of(b, a).Where(HasHappened).Sum(t => t.Amount);
        }

        /// <summary>Cleared balance: what the bank should show.</summary>
        public static decimal Cleared(Budget b, Account a)
        {
            return a.StartingBalance + Of(b, a).Where(t => t.Cleared && HasHappened(t)).Sum(t => t.Amount);
        }

        /// <summary>Projected balance: everything entered, including entries dated later.</summary>
        public static decimal Projected(Budget b, Account a)
        {
            return a.StartingBalance + Of(b, a).Sum(t => t.Amount);
        }

        /// <summary>The date of the last entry dated after today, or null when there's none.</summary>
        public static DateTime? LastLater(Budget b, Account a)
        {
            var later = Of(b, a).Where(t => !HasHappened(t)).ToList();
            return later.Count == 0 ? (DateTime?)null : later.Max(t => t.When);
        }

        /// <summary>
        /// Which account to open to: the one chosen in Settings, or Home; with the setting on automatic, the account
        /// itself when there's only one. Null means Home.
        /// </summary>
        public static Account StartAccount(Budget b)
        {
            if (b == null) return null;
            var open = b.OpenAccounts().ToList();
            string to = b.Settings.OpenTo;
            if (to == BudgetSettings.OpenToHome) return null;
            if (!string.IsNullOrEmpty(to))
            {
                var a = b.FindAccount(to);
                if (a != null && !a.Closed) return a;
            }
            return open.Count == 1 ? open[0] : null;
        }

        /// <summary>Transactions that have happened but haven't cleared (entries dated later aren't waiting to clear yet).</summary>
        public static int UnclearedCount(Budget b, Account a)
        {
            return Of(b, a).Count(t => !t.Cleared && HasHappened(t));
        }

        public static decimal UnclearedSum(Budget b, Account a)
        {
            return Of(b, a).Where(t => !t.Cleared && HasHappened(t)).Sum(t => t.Amount);
        }

        /// <summary>
        /// Entries dated later whose day has come since a budget was last checked: those dated after `since`, up to
        /// today, that were entered before their date.
        /// </summary>
        public static List<Txn> Arrived(Budget b, DateTime since)
        {
            var today = Schedule.Today;
            return b.Transactions.Where(t => t.When > since.Date && t.When <= today && EnteredOn(t) < t.When).ToList();
        }

        static DateTime EnteredOn(Txn t)
        {
            DateTime d;
            string s = t.CreatedAt ?? "";
            if (s.Length >= 10 && DateTime.TryParseExact(s.Substring(0, 10), "yyyy-MM-dd", System.Globalization.CultureInfo.InvariantCulture, System.Globalization.DateTimeStyles.None, out d)) return d;
            return DateTime.MinValue;
        }

        /// <summary>The balance on a day: everything dated on or before it.</summary>
        public static decimal BalanceOn(Budget b, Account a, DateTime day)
        {
            return a.StartingBalance + Of(b, a).Where(t => t.When <= day.Date).Sum(t => t.Amount);
        }

        public static decimal AllAccountsTotal(Budget b)
        {
            return b.OpenAccounts().Sum(a => Total(b, a));
        }

        // ----- debts paid off -----

        /// <summary>
        /// How long, in days, the last stretch of owing lasted before the balance reached zero or above, when it's paid
        /// off now. -1 when money is still owed, or nothing was ever owed.
        /// </summary>
        public static int LastOwingDays(Budget b, Account a)
        {
            if (!a.IsCredit) return -1;
            decimal running = a.StartingBalance;
            DateTime? since = running < 0 ? (DateTime?)Account.ParseDate(a.StartingDate) : null;
            int last = -1;
            foreach (var t in InOrder(b, a))
            {
                running += t.Amount;
                if (running < 0 && since == null) since = t.When;
                else if (running >= 0 && since != null) { last = (t.When - since.Value).Days; since = null; }
            }
            return running >= 0 ? last : -1;
        }

        /// <summary>Paid off: a credit card or loan that owed money and now owes nothing.</summary>
        public static bool IsPaidOff(Budget b, Account a) { return a.IsCredit && LastOwingDays(b, a) >= 0; }

        /// <summary>How long a card must have carried a balance for paying it off to be celebrated (paying in full each month isn't).</summary>
        public const int CelebrateAfterDays = 31;

        /// <summary>Whether reaching zero just now is worth the goal reached sound: any loan, or a card that carried a balance for a while.</summary>
        public static bool WorthCelebrating(Budget b, Account a)
        {
            int days = LastOwingDays(b, a);
            return days >= 0 && (a.IsLoan || days >= CelebrateAfterDays);
        }

        /// <summary>"credit cards", "loans", or "credit cards and loans": what the all accounts total includes.</summary>
        public static string OwedKinds(Budget b)
        {
            bool cards = b.OpenAccounts().Any(a => a.IsCard), loans = b.OpenAccounts().Any(a => a.IsLoan);
            return cards && loans ? "credit cards and loans" : loans ? "loans" : "credit cards";
        }

        /// <summary>Whether any open account is a credit card (so the all accounts total says it includes cards).</summary>
        public static bool HasCards(Budget b) { return b.OpenAccounts().Any(a => a.IsCredit); }

        /// <summary>What's owed on open credit cards, as a positive amount: the part the all accounts total counts as a minus.</summary>
        public static decimal OwedOnCards(Budget b)
        {
            return -b.OpenAccounts().Where(a => a.IsCredit).Select(a => Total(b, a)).Where(v => v < 0).Sum();
        }

        /// <summary>The all accounts total as spoken, saying plainly when credit cards are part of it.</summary>
        public static string AllAccountsTotalSaid(Budget b)
        {
            string total = Money.Say(AllAccountsTotal(b));
            return HasCards(b) ? S.AllAccountsTotalWithCards(total, OwedKinds(b)) : S.AllAccountsTotalSpoken(total);
        }

        /// <summary>Transactions oldest first, the order running balances are figured in.</summary>
        /// <summary>
        /// The account's transactions oldest first, for the running balance. On the same date, money in comes before
        /// money out. A payment that would take the account below its safety buffer waits until after the next money
        /// coming in, so the list doesn't show a dip that the next deposit covers.
        /// </summary>
        public static List<Txn> InOrder(Budget b, Account a)
        {
            var byDate = Of(b, a).OrderBy(t => t.Date, StringComparer.Ordinal)
                                 .ThenBy(t => t.Amount > 0 ? 0 : 1)
                                 .ThenBy(t => t.CreatedAt, StringComparer.Ordinal).ToList();
            if (a.IsCredit && a.CreditLimit <= 0) return byDate;
            decimal extra = a.IsCredit ? a.CreditLimit : 0;
            decimal running = a.StartingBalance;
            var result = new List<Txn>(byDate.Count);
            var waiting = new List<Txn>();
            for (int i = 0; i < byDate.Count; i++)
            {
                var t = byDate[i];
                bool moreMoneyLater = false;
                for (int k = i + 1; k < byDate.Count && !moreMoneyLater; k++) moreMoneyLater = byDate[k].Amount > 0;
                if (t.Amount < 0 && running + t.Amount + extra < a.Buffer && moreMoneyLater)
                {
                    waiting.Add(t);
                    continue;
                }
                result.Add(t);
                running += t.Amount;
                if (t.Amount > 0 && waiting.Count > 0)
                {
                    // Money came in: let waiting payments through, in order, unless they still need more to come.
                    var still = new List<Txn>();
                    foreach (var w in waiting)
                    {
                        if (running + w.Amount + extra < a.Buffer && moreMoneyLater) still.Add(w);
                        else { result.Add(w); running += w.Amount; }
                    }
                    waiting = still;
                }
            }
            result.AddRange(waiting);
            return result;
        }

        /// <summary>
        /// Would putting <paramref name="newAmount"/> into account <paramref name="a"/> (replacing
        /// <paramref name="replacing"/> if this is an edit) take it below its safety buffer?
        /// Counts transactions that have not cleared yet. Returns null when there is nothing to warn about.
        /// </summary>
        /// <param name="on">The new amount's date (today when not given). The balance checked is the one on that day:
        /// entries dated later don't count against something today. (Home's look-ahead warns about those.)</param>
        public static OverdrawInfo CheckOverdraw(Budget b, Account a, decimal newAmount, Txn replacing, DateTime? on = null)
        {
            if (a == null || newAmount >= 0) return null;
            DateTime day = (on ?? Schedule.Today).Date;
            if (day < Schedule.Today) day = Schedule.Today;   // backdated: what matters is the balance now
            decimal oldAmount = 0, oldCleared = 0, oldCounted = 0;
            if (replacing != null && replacing.AccountId == a.Id)
            {
                oldAmount = replacing.Amount;
                if (replacing.Cleared && HasHappened(replacing)) oldCleared = replacing.Amount;
                if (replacing.When <= day) oldCounted = replacing.Amount;
            }
            // Editing that makes the amount smaller (less money out) never warns.
            if (replacing != null && replacing.AccountId == a.Id && newAmount >= oldAmount) return null;

            decimal total = BalanceOn(b, a, day) - oldCounted + newAmount;
            decimal clearedOnly = Cleared(b, a) - oldCleared + newAmount;
            bool replacingWaits = replacing != null && replacing.AccountId == a.Id && !replacing.Cleared && HasHappened(replacing);
            int unclearedCount = UnclearedCount(b, a) - (replacingWaits ? 1 : 0);
            decimal unclearedSum = UnclearedSum(b, a) - (replacingWaits ? oldAmount : 0);

            decimal measure = total, measureCleared = clearedOnly;
            if (a.IsCredit)
            {
                if (a.CreditLimit <= 0) return null;   // no limit known, nothing to measure against
                measure = a.CreditLimit + total;
                measureCleared = a.CreditLimit + clearedOnly;
            }
            if (measure >= a.Buffer) return null;

            return new OverdrawInfo
            {
                Account = a,
                NewBalance = measure,
                Buffer = a.Buffer,
                Shortfall = a.Buffer - measure,
                UnclearedCount = unclearedCount,
                UnclearedSum = unclearedSum,
                CausedByUncleared = unclearedCount > 0 && measureCleared >= a.Buffer,
                IsCredit = a.IsCredit
            };
        }

        /// <summary>Is the account already below its buffer right now?</summary>
        public static decimal? BelowBufferNow(Budget b, Account a)
        {
            decimal measure = Total(b, a);
            if (a.IsCredit)
            {
                if (a.CreditLimit <= 0) return null;
                measure += a.CreditLimit;
            }
            if (measure < a.Buffer) return a.Buffer - measure;
            return null;
        }

        public static List<AttentionItem> Attention(Budget b)
        {
            var list = new List<AttentionItem>();
            foreach (var a in b.OpenAccounts())
            {
                var below = BelowBufferNow(b, a);
                if (below.HasValue)
                {
                    list.Add(new AttentionItem { Urgency = 0, AccountId = a.Id, Text = S.AttentionBelowBuffer(a, Total(b, a), below.Value) });
                    continue;
                }
                var ahead = Schedule.LookAhead(b, a, b.Settings.LookAheadDays);
                if (ahead != null)
                    list.Add(new AttentionItem { Urgency = 0, AccountId = a.Id, RecurringId = ahead.Trigger == null ? null : ahead.Trigger.Id, Text = S.AttentionLookAhead(ahead) });
            }
            foreach (var r in Schedule.NeedingAttention(b))
                list.Add(new AttentionItem { Urgency = 1, AccountId = r.AccountId, RecurringId = r.Id, Text = S.AttentionRecurring(b, r) });
            foreach (var a in b.OpenAccounts())
            {
                int n = UnclearedCount(b, a);
                if (n > 0)
                    list.Add(new AttentionItem { Urgency = 3, AccountId = a.Id, Text = S.AttentionWaiting(a.Name, n) });
            }
            foreach (var q in b.ImportQuestions)
                list.Add(new AttentionItem { Urgency = 2, ImportQuestionId = q.Id, AccountId = q.AccountId, Text = S.AttentionImportQuestion(b, q) });
            string leftoverMonth = EndOfMonth.OfferMonth(b);
            if (leftoverMonth != null)
            {
                var f = EndOfMonth.Figure(b, leftoverMonth);
                if (f.AnythingToOffer) list.Add(new AttentionItem { Urgency = 2, IsLeftovers = true, Text = S.AttentionLeftovers(f) });
            }
            foreach (var over in Baskets.OverPlan(b, Baskets.ThisMonth))
                list.Add(new AttentionItem { Urgency = 2, Basket = over.Key, Text = S.AttentionOverPlan(over.Key, over.Value) });
            if (b.Recurring.Count == 0 && !b.Settings.BillsNoteDismissed && b.OpenAccounts().Any())
                list.Add(new AttentionItem { Urgency = 4, IsBillsNote = true, Text = S.NoBillsYetNote });
            return list.OrderBy(i => i.Urgency).ToList();
        }

        // ----- Transfers -----

        /// <summary>Makes (or updates) the other side of a transfer so the two always mirror each other.</summary>
        public static Txn MirrorTransfer(Budget b, Txn side, Account other)
        {
            var from = b.FindAccount(side.AccountId);
            Txn partner = b.FindTxn(side.LinkId);
            if (partner == null)
            {
                partner = new Txn { Kind = TxnKinds.Transfer, Cleared = false };
                b.Transactions.Add(partner);
            }
            partner.AccountId = other.Id;
            partner.Kind = TxnKinds.Transfer;
            partner.Amount = -side.Amount;
            partner.Date = side.Date;
            partner.Memo = side.Memo;
            partner.Category = "";
            partner.EnteredBy = side.EnteredBy;
            partner.ChangedAt = Txn.Stamp();
            partner.LinkId = side.Id;
            side.LinkId = partner.Id;
            side.Category = "";
            side.Payee = side.Amount < 0 ? S.TransferTo(other.Name) : S.TransferFrom(other.Name);
            partner.Payee = partner.Amount < 0 ? S.TransferTo(from.Name) : S.TransferFrom(from.Name);
            return partner;
        }

        public static void RemoveTxn(Budget b, Txn t, bool alsoPartner)
        {
            var partner = b.FindTxn(t.LinkId);
            b.Transactions.Remove(t);
            // A payment's interest goes with it.
            b.Transactions.RemoveAll(x => x.InterestOf != null && (x.InterestOf == t.Id || (alsoPartner && partner != null && x.InterestOf == partner.Id)));
            // Money put in baskets as this came in goes back out with it.
            b.BasketFills.RemoveAll(f => f.TxnId == t.Id);
            if (partner != null)
            {
                if (alsoPartner) b.Transactions.Remove(partner);
                else { partner.LinkId = null; partner.Kind = partner.Amount < 0 ? TxnKinds.MoneyOut : TxnKinds.MoneyIn; }
            }
        }

        public static IEnumerable<string> KnownPayees(Budget b)
        {
            return b.Transactions.Where(t => !t.IsTransfer && !string.IsNullOrWhiteSpace(t.Payee))
                    .Select(t => t.Payee.Trim()).Distinct(StringComparer.CurrentCultureIgnoreCase)
                    .OrderBy(p => p, StringComparer.CurrentCultureIgnoreCase);
        }

        public static IEnumerable<string> KnownCategories(Budget b)
        {
            return Baskets.VisibleNames(b)
                    .Distinct(StringComparer.CurrentCultureIgnoreCase)
                    .OrderBy(c => c, StringComparer.CurrentCultureIgnoreCase);
        }

        /// <summary>The category this payee usually gets (most recent use), or null.</summary>
        public static string UsualCategory(Budget b, string payee)
        {
            if (string.IsNullOrWhiteSpace(payee)) return null;
            var last = b.Transactions.Where(t => !t.IsTransfer && !string.IsNullOrWhiteSpace(t.Category)
                                && string.Equals(t.Payee.Trim(), payee.Trim(), StringComparison.CurrentCultureIgnoreCase))
                        .OrderByDescending(t => t.Date, StringComparer.Ordinal).ThenByDescending(t => t.CreatedAt, StringComparer.Ordinal)
                        .FirstOrDefault();
            return last == null ? null : last.Category;
        }

        // ----- Speech summaries -----

        public static string AccountSummary(Budget b, Account a)
        {
            decimal total = Total(b, a), cleared = Cleared(b, a);
            if (total == cleared) return S.SummaryAllCleared(a.Name, Money.Balance(a, total, true));
            return S.SummaryTotalAndCleared(a.Name, Money.Balance(a, total, true), Money.Balance(a, cleared, true));
        }

        public static string OpeningSummary(Budget b)
        {
            var accounts = b.OpenAccounts().ToList();
            var parts = new List<string>();
            if (accounts.Count == 0)
            {
                parts.Add(S.NoAccountsYetSpoken);
            }
            else if (accounts.Count == 1)
            {
                parts.Add(AccountSummary(b, accounts[0]));
            }
            else
            {
                string mode = b.Settings.OpeningSpeech;
                var main = b.FindAccount(b.Settings.MainAccountId);
                if (mode == OpeningSpeech.MainAccount && main != null && !main.Closed)
                    parts.Add(AccountSummary(b, main));
                else if (mode == OpeningSpeech.AllTotal)
                    parts.Add(AllAccountsTotalSaid(b));
                else
                {
                    foreach (var a in accounts) parts.Add(AccountSummary(b, a));
                    parts.Add(AllAccountsTotalSaid(b));
                }
            }
            var att = Attention(b).Where(i => !i.IsBillsNote).ToList();
            if (att.Count > 0)
            {
                parts.Add(S.NeedsAttentionCount(att.Count));
                foreach (var i in att) parts.Add(i.Text);
            }
            return string.Join(" ", parts);
        }
    }
}
