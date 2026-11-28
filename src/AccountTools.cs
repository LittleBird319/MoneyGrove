// Money Grove - deleting an account for good, with everything that belongs only to it.

using System;
using System.Collections.Generic;
using System.Linq;

namespace MoneyGrove
{
    public class DeleteSummary
    {
        public int Transactions, Recurring, Goals, Transfers;
    }

    public static class AccountTools
    {
        /// <summary>What deleting an account would remove: its transactions, its bills and income, its goals,
        /// and how many transfers with other accounts would stay in those accounts as ordinary transactions.</summary>
        public static DeleteSummary Summary(Budget b, string id)
        {
            var mine = b.Transactions.Where(t => t.AccountId == id).ToList();
            var ids = new HashSet<string>(mine.Select(t => t.Id));
            return new DeleteSummary
            {
                Transactions = mine.Count,
                Recurring = b.Recurring.Count(r => r.AccountId == id || r.ToAccountId == id),
                Goals = b.Goals.Count(g => g.AccountId == id),
                Transfers = b.Transactions.Count(t => t.AccountId != id && t.LinkId != null && ids.Contains(t.LinkId)),
            };
        }

        /// <summary>
        /// Removes the account and its transactions, bills, income, transfers and goals. The other side of a transfer
        /// stays in its own account as an ordinary transaction, so that account's balance doesn't change.
        /// </summary>
        public static void Delete(Budget b, string id)
        {
            var a = b.FindAccount(id);
            if (a == null) return;
            var mine = new HashSet<string>(b.Transactions.Where(t => t.AccountId == id).Select(t => t.Id));
            foreach (var t in b.Transactions.Where(t => t.AccountId != id && t.LinkId != null && mine.Contains(t.LinkId)))
            {
                t.LinkId = null;
                t.Kind = t.Amount < 0 ? TxnKinds.MoneyOut : TxnKinds.MoneyIn;
                if (string.IsNullOrWhiteSpace(t.Payee)) t.Payee = S.TransferWithDeleted(t.Amount < 0, a.Name);
            }
            b.Transactions.RemoveAll(t => t.AccountId == id);

            var recurring = new HashSet<string>(b.Recurring.Where(r => r.AccountId == id || r.ToAccountId == id).Select(r => r.Id));
            b.Recurring.RemoveAll(r => recurring.Contains(r.Id));
            foreach (var t in b.Transactions.Where(t => t.RecurringId != null && recurring.Contains(t.RecurringId))) { t.RecurringId = null; t.OccurrenceDate = null; }

            var goals = new HashSet<string>(b.Goals.Where(g => g.AccountId == id).Select(g => g.Id));
            b.Goals.RemoveAll(g => goals.Contains(g.Id));
            foreach (var t in b.Transactions.Where(t => t.GoalId != null && goals.Contains(t.GoalId))) t.GoalId = null;
            b.GoalMoves.RemoveAll(m => m.AccountId == id);
            b.ImportQuestions.RemoveAll(q => q.AccountId == id);
            if (b.Settings.MainAccountId == id) b.Settings.MainAccountId = null;
            b.Accounts.RemoveAll(x => x.Id == id);
        }
    }
}
