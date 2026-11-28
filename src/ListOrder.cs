// Money Grove - how lists are laid out: the order of transactions and accounts, and which columns the account
// screen shows. These are the user's own choices (kept with the app settings, not in a budget), chosen from the
// View menu. The running balance is always worked out in date order, whatever order the rows are shown in.

using System;
using System.Collections.Generic;
using System.Linq;

namespace MoneyGrove
{
    public static class TxnSorts
    {
        // Each sort's natural order comes first; "reversed" flips it.
        public const string Date = "date";           // newest first
        public const string Payee = "payee";         // A to Z
        public const string Amount = "amount";       // largest first, money in or out alike
        public const string Category = "category";   // A to Z, no category last
        public const string Status = "status";       // not cleared first
        public static readonly string[] All = { Date, Payee, Amount, Category, Status };
    }

    public static class AccountSorts
    {
        public const string Mine = "mine";           // the order you arrange them in (Move account up and down)
        public const string Name = "name";           // A to Z
        public const string Balance = "balance";     // largest total first
        public const string Type = "type";           // checking, savings, credit card, cash
        public static readonly string[] All = { Mine, Name, Balance, Type };
    }

    public static class RegisterColumns
    {
        public const string Payee = "payee", Amount = "amount", Type = "type", Date = "date", Status = "status",
            Category = "category", Memo = "memo", Balance = "balance", EnteredBy = "enteredby";
        public static readonly string[] All = { Payee, Amount, Type, Date, Status, Category, Memo, Balance, EnteredBy };
        /// <summary>What the account screen showed before columns could be chosen.</summary>
        public static readonly string[] Default = { Payee, Amount, Type, Date, Status, Category, Balance };

        /// <summary>The columns to show, in order: the saved choice, cleaned up, or the default when there's none.</summary>
        public static List<string> Chosen(AppSettings app)
        {
            var list = (app.RegisterColumns ?? new List<string>()).Where(c => All.Contains(c)).Distinct().ToList();
            return list.Count > 0 ? list : Default.ToList();
        }
    }

    public static class ListOrder
    {
        /// <summary>
        /// The account's transactions in the order to show them. <paramref name="inDateOrder"/> is oldest first,
        /// as the ledger keeps them. Rows that tie (the same payee, say) are always newest first.
        /// </summary>
        public static List<Txn> SortTxns(List<Txn> inDateOrder, string sortBy, bool reversed)
        {
            // Position in date order (oldest = 0) breaks ties, newest first, so equal rows stay in a sensible order.
            var pos = new Dictionary<Txn, int>();
            for (int i = 0; i < inDateOrder.Count; i++) pos[inDateOrder[i]] = i;
            IOrderedEnumerable<Txn> o;
            var text = StringComparer.CurrentCultureIgnoreCase;
            switch (sortBy)
            {
                case TxnSorts.Payee:
                    o = reversed ? inDateOrder.OrderByDescending(t => t.Payee ?? "", text) : inDateOrder.OrderBy(t => t.Payee ?? "", text);
                    break;
                case TxnSorts.Amount:
                    o = reversed ? inDateOrder.OrderBy(t => Math.Abs(t.Amount)) : inDateOrder.OrderByDescending(t => Math.Abs(t.Amount));
                    break;
                case TxnSorts.Category:
                    // No category goes last either way: it's not a name that sorts.
                    o = inDateOrder.OrderBy(t => string.IsNullOrEmpty(t.Category) ? 1 : 0);
                    o = reversed ? o.ThenByDescending(t => t.Category ?? "", text) : o.ThenBy(t => t.Category ?? "", text);
                    break;
                case TxnSorts.Status:
                    o = reversed ? inDateOrder.OrderBy(t => t.Cleared ? 0 : 1) : inDateOrder.OrderBy(t => t.Cleared ? 1 : 0);
                    break;
                default:   // date
                    return reversed ? inDateOrder.ToList() : Enumerable.Reverse(inDateOrder).ToList();
            }
            return o.ThenByDescending(t => pos[t]).ToList();
        }

        /// <summary>Open accounts in the order to show them.</summary>
        public static List<Account> SortAccounts(Budget b, string sortBy, bool reversed)
        {
            var open = b.OpenAccounts().ToList();
            var mine = new Dictionary<Account, int>();
            for (int i = 0; i < open.Count; i++) mine[open[i]] = i;
            var text = StringComparer.CurrentCultureIgnoreCase;
            List<Account> list;
            switch (sortBy)
            {
                case AccountSorts.Name:
                    list = open.OrderBy(a => a.Name ?? "", text).ThenBy(a => mine[a]).ToList();
                    break;
                case AccountSorts.Balance:
                    list = open.OrderByDescending(a => Ledger.Total(b, a)).ThenBy(a => mine[a]).ToList();
                    break;
                case AccountSorts.Type:
                    list = open.OrderBy(a => Math.Max(0, Array.IndexOf(AccountTypes.All, a.Type))).ThenBy(a => mine[a]).ToList();
                    break;
                default:
                    list = open;
                    break;
            }
            if (reversed) list.Reverse();
            return list;
        }

        /// <summary>
        /// Moves an open account one place up (-1) or down (+1) among the open accounts, in your own order.
        /// Closed accounts keep their places. False when it's already first or last.
        /// </summary>
        public static bool MoveAccount(Budget b, Account a, int direction)
        {
            var open = b.OpenAccounts().ToList();
            int i = open.IndexOf(a);
            int j = i + direction;
            if (i < 0 || j < 0 || j >= open.Count) return false;
            int x = b.Accounts.IndexOf(a), y = b.Accounts.IndexOf(open[j]);
            b.Accounts[x] = open[j];
            b.Accounts[y] = a;
            return true;
        }
    }
}
