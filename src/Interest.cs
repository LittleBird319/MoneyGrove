// Money Grove - interest on credit cards and loans. When you pay a card or loan, you can say how much of the payment
// went to interest. The whole payment still leaves checking; on the card, Money Grove records the payment and an
// interest charge, so what you owe goes down by the payment less the interest: pay $250 with $50 of interest and
// $2,490 owed becomes $2,290. The charge is in the Interest category, so reports show it, and it's linked to the
// payment, so changing or deleting the payment changes or deletes it too. When a statement is imported, its own
// interest line is matched to the interest you typed, so it isn't counted twice.

using System;
using System.Linq;

namespace MoneyGrove
{
    public static class Interest
    {
        public const string Category = "Interest";

        /// <summary>
        /// The side of a transaction that's a payment to a card or loan: money in on a card or loan, or the card's half
        /// of a transfer from another account. Null when it isn't a payment to one.
        /// </summary>
        public static Txn PaymentSide(Budget b, Txn t)
        {
            if (t == null) return null;
            Func<Txn, bool> isPayment = x =>
            {
                var a = b.FindAccount(x.AccountId);
                return a != null && a.IsCredit && x.Amount > 0 && x.Kind != TxnKinds.Refund;
            };
            if (isPayment(t)) return t;
            var partner = b.FindTxn(t.LinkId);
            return partner != null && isPayment(partner) ? partner : null;
        }

        /// <summary>Would a draft from this account be a payment to a card or loan? (For showing the interest box.)</summary>
        public static bool IsPayment(Account account, string kind, Account other)
        {
            if (account == null) return false;
            if (kind == TxnDraft.KindIn) return account.IsCredit;
            if (kind == TxnDraft.KindTransferIn) return account.IsCredit;
            if (kind == TxnDraft.KindTransferOut) return other != null && other.IsCredit;
            return false;
        }

        /// <summary>The interest charge entered with a payment, if any.</summary>
        public static Txn ChargeFor(Budget b, Txn payment)
        {
            return payment == null ? null : b.Transactions.FirstOrDefault(x => x.InterestOf == payment.Id);
        }

        /// <summary>
        /// Keeps a payment's interest charge in step with what was typed: adds it, changes its amount and date, or
        /// takes it away when the interest is now 0 (or it's no longer a payment to a card or loan).
        /// </summary>
        public static void Sync(Budget b, Txn saved, decimal interest)
        {
            var payment = PaymentSide(b, saved);
            // Anything linked to this transaction (or its other half) that no longer belongs
            var mine = b.Transactions.Where(x => x.InterestOf != null && (x.InterestOf == saved.Id || (saved.LinkId != null && x.InterestOf == saved.LinkId))).ToList();
            if (payment == null || interest <= 0)
            {
                foreach (var x in mine) b.Transactions.Remove(x);
                return;
            }
            foreach (var x in mine.Where(x => x.InterestOf != payment.Id)) b.Transactions.Remove(x);
            var charge = ChargeFor(b, payment);
            if (charge == null)
            {
                Baskets.Ensure(b, Category);
                charge = new Txn { AccountId = payment.AccountId, Payee = S.InterestPayee, Category = Category, Kind = TxnKinds.MoneyOut, InterestOf = payment.Id };
                b.Transactions.Add(charge);
            }
            charge.AccountId = payment.AccountId;
            charge.Amount = -Math.Abs(interest);
            charge.Date = payment.Date;
        }

        /// <summary>Adds interest to a payment made another way (marking a bill paid).</summary>
        public static void AddTo(Budget b, Txn madeByPaying, decimal interest)
        {
            if (interest > 0) Sync(b, madeByPaying, interest);
        }

        /// <summary>
        /// Does a statement line look like an interest charge? ("INTEREST CHARGE ON PURCHASES", "FINANCE CHARGE")
        /// </summary>
        public static bool LooksLikeInterest(string text)
        {
            string s = (text ?? "").ToLowerInvariant();
            return s.Contains("interest") || s.Contains("finance charge");
        }

        /// <summary>How far apart a statement's interest line and the interest you typed can be: about a statement month.</summary>
        public const int MatchDays = 45;

        /// <summary>
        /// What to fill the interest box with for a new payment: the month's estimate, from the rate or monthly amount
        /// the card or loan has, unless interest is already on it for that month (from an earlier payment or a
        /// statement). 0 when there's nothing to suggest, and the box starts empty.
        /// </summary>
        public static decimal Suggested(Budget b, Account debt, DateTime when)
        {
            if (debt == null || !debt.IsCredit || !debt.HasInterest) return 0;
            bool already = b.Transactions.Any(t => t.AccountId == debt.Id && t.Amount < 0 && t.When.Year == when.Year && t.When.Month == when.Month
                && (t.InterestOf != null || string.Equals(t.Category, Category, StringComparison.CurrentCultureIgnoreCase) || LooksLikeInterest(t.Payee)));
            return already ? 0 : Estimate(b, debt);
        }

        /// <summary>A month's interest estimate, from the account's monthly amount or yearly rate (0 when not known).</summary>
        public static decimal Estimate(Budget b, Account a)
        {
            if (a == null || !a.IsCredit) return 0;
            if (a.InterestMonthly > 0) return a.InterestMonthly;
            if (a.InterestRate <= 0) return 0;
            decimal owed = -Ledger.Total(b, a);
            return owed <= 0 ? 0 : Math.Round(owed * a.InterestRate / 100m / 12m, 2, MidpointRounding.AwayFromZero);
        }
    }
}
