using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;

namespace MoneyGrove
{
    public enum ImportKind
    {
        AlreadyImported,    // this line came in before: skipped
        BeforeStart,        // dated before the account's starting balance, so already counted in it
        Match,              // one of your entries: it gets cleared
        PaysBill,           // pays (or receives) a bill or income you set up
        Transfer,           // to or from another of your accounts
        New,                // added as a new transaction
        Ambiguous,          // more than one entry could be it: you choose, from Needs attention
    }

    /// <summary>What an import will do with one statement line.</summary>
    public class ImportItem
    {
        public StatementLine Line;
        public ImportKind Kind;
        public string Key;
        public bool Include = true;
        public Txn Match;
        public Recurring Bill;
        public Account Other;
        public List<Txn> Candidates = new List<Txn>();
        public string Category = "";
    }

    public class ImportResult
    {
        public int Cleared, Added, BillsPaid, Transfers, Questions, AlreadyImported, Left;
    }

    /// <summary>Matches statement lines against an account, then applies them. One shared step for every file type.</summary>
    public static class Importer
    {
        public const int MatchDays = 5;
        public const int BillDays = 6;

        static readonly HashSet<string> Noise = new HashSet<string>(StringComparer.OrdinalIgnoreCase)
        {
            "the", "and", "cash", "app", "card", "pay", "payment", "payments", "inc", "com", "www", "llc", "pos", "debit", "credit",
            "purchase", "dd", "to", "from", "transfer", "online", "mobile", "pmt", "ach", "direct", "deposit", "visa", "recurring", "bill"
        };

        public static List<string> Words(string s)
        {
            return Regex.Split((s ?? "").ToLowerInvariant(), @"[^a-z0-9]+").Where(w => w.Length >= 3 && !Noise.Contains(w) && !w.All(char.IsDigit)).Distinct().ToList();
        }

        /// <summary>Do two descriptions plausibly name the same payee?</summary>
        public static bool Similar(string a, string b)
        {
            var wa = Words(a); var wb = Words(b);
            if (wa.Intersect(wb).Any()) return true;
            string ca = Regex.Replace((a ?? "").ToLowerInvariant(), "[^a-z0-9]", ""), cb = Regex.Replace((b ?? "").ToLowerInvariant(), "[^a-z0-9]", "");
            if (ca.Length >= 4 && cb.Length >= 4 && (ca.Contains(cb) || cb.Contains(ca))) return true;
            // "Netflix" and "NETFLIX.COM": a word of one starting the other's.
            return wa.Any(x => x.Length >= 4 && wb.Any(y => y.StartsWith(x) || x.StartsWith(y)));
        }

        static string Normal(string s) { return Regex.Replace((s ?? "").ToLowerInvariant(), "[^a-z0-9]+", " ").Trim(); }

        /// <summary>A key for the line that stays the same however often the file is imported.</summary>
        static string BaseKey(StatementLine l)
        {
            if (!string.IsNullOrEmpty(l.Id)) return "id|" + l.Id;
            return Account.DateText(l.Date) + "|" + l.Amount.ToString("0.00", System.Globalization.CultureInfo.InvariantCulture) + "|" + Normal(l.Description);
        }

        /// <summary>"To Savings" or "From Savings": another of your accounts, if exactly one fits.</summary>
        public static Account TransferAccount(Budget b, Account a, StatementLine l)
        {
            string named;
            if (!string.IsNullOrEmpty(l.TransferAccountName)) named = l.TransferAccountName;
            else
            {
                var m = Regex.Match(l.Description ?? "", @"(?:^|\btransfer\s+)(?:to|from)\s+(.+)$", RegexOptions.IgnoreCase);
                if (!m.Success) return null;
                named = m.Groups[1].Value;
            }
            var exact = b.OpenAccounts().Where(x => x.Id != a.Id && string.Equals(x.Name, named.Trim(), StringComparison.CurrentCultureIgnoreCase)).ToList();
            if (exact.Count == 1) return exact[0];
            var words = Regex.Split(named.ToLowerInvariant(), "[^a-z0-9]+").Where(w => w.Length > 0).ToList();
            if (words.Count == 0) return null;
            var fits = b.OpenAccounts().Where(x => x.Id != a.Id)
                .Where(x => { var name = Regex.Split(x.Name.ToLowerInvariant(), "[^a-z0-9]+"); return words.All(w => name.Contains(w)); }).ToList();
            return fits.Count == 1 ? fits[0] : null;
        }

        /// <summary>The category you used last time for this payee, if any.</summary>
        static string LearnedCategory(Budget b, string payee)
        {
            string n = Normal(payee);
            var t = b.Transactions.Where(x => !x.IsTransfer && !string.IsNullOrEmpty(x.Category) && Normal(x.Payee) == n)
                     .OrderByDescending(x => x.Date, StringComparer.Ordinal).FirstOrDefault();
            return t == null ? "" : t.Category;
        }

        public static List<ImportItem> Plan(Budget b, Account a, Statement st)
        {
            var items = new List<ImportItem>();
            var seen = new Dictionary<string, int>();
            var existingKeys = new HashSet<string>(b.Transactions.Where(t => t.AccountId == a.Id && t.ImportKey != null).Select(t => t.ImportKey));
            foreach (var q in b.ImportQuestions.Where(q => q.AccountId == a.Id)) existingKeys.Add(q.ImportKey);
            foreach (var k in a.ImportLeftOut ?? new List<string>()) existingKeys.Add(k);
            var used = new HashSet<string>();
            var start = Account.ParseDate(a.StartingDate);
            var billsUsed = new HashSet<string>();

            foreach (var l in st.Lines)
            {
                string bk = BaseKey(l);
                int n; seen.TryGetValue(bk, out n); seen[bk] = n + 1;
                var it = new ImportItem { Line = l, Key = bk + "#" + n };
                items.Add(it);
                if (existingKeys.Contains(it.Key)) { it.Kind = ImportKind.AlreadyImported; it.Include = false; continue; }
                if (l.Date < start) { it.Kind = ImportKind.BeforeStart; it.Include = false; continue; }

                // The statement's interest line: the interest entered with a payment, so it isn't counted twice.
                // (Interest is charged on the statement date, which can be weeks from the payment.) The amounts needn't
                // agree: what was entered may be Money Grove's estimate, and the statement's amount replaces it.
                if (l.Amount < 0 && Interest.LooksLikeInterest(l.Description + " " + l.Details))
                {
                    var typed = b.Transactions.Where(t => t.AccountId == a.Id && t.InterestOf != null && t.ImportKey == null && !used.Contains(t.Id)
                                                          && Math.Abs((t.When - l.Date).TotalDays) <= Interest.MatchDays)
                                  .OrderBy(t => t.Amount == l.Amount ? 0 : 1).ThenBy(t => Math.Abs((t.When - l.Date).TotalDays)).FirstOrDefault();
                    if (typed != null) { it.Kind = ImportKind.Match; it.Match = typed; used.Add(typed.Id); continue; }
                }

                // Your own entries with the same amount, within a few days.
                var cands = b.Transactions.Where(t => t.AccountId == a.Id && t.ImportKey == null && !used.Contains(t.Id) && t.Amount == l.Amount
                                                      && Math.Abs((t.When - l.Date).TotalDays) <= MatchDays)
                              .OrderBy(t => Math.Abs((t.When - l.Date).TotalDays)).ToList();
                if (cands.Count > 0)
                {
                    var similar = cands.Where(t => Similar(t.Payee + " " + t.Memo, l.Description + " " + l.Details)).ToList();
                    Txn pick = cands.Count == 1 ? cands[0] : similar.Count == 1 ? similar[0] : null;
                    if (pick == null)
                    {
                        // Two alike: the one on the very same day.
                        var pool = similar.Count > 1 ? similar : cands;
                        var sameDay = pool.Where(t => t.When == l.Date).ToList();
                        if (sameDay.Count == 1) pick = sameDay[0];
                    }
                    if (pick != null) { it.Kind = ImportKind.Match; it.Match = pick; used.Add(pick.Id); continue; }
                    it.Kind = ImportKind.Ambiguous;
                    it.Candidates = similar.Count > 1 ? similar : cands;
                    foreach (var c in it.Candidates) used.Add(c.Id);
                    continue;
                }

                // A bill or income you set up, around its due date.
                // The name has to fit, unless the amount is exact, the bill's amount never changes, and it's due within 3 days.
                string said = l.Description + " " + l.Details;
                decimal size = Math.Abs(l.Amount);
                var bill = b.Recurring.Where(r => !r.Paused && !billsUsed.Contains(r.Id) && r.AccountId == a.Id && (l.Amount > 0 ? r.IsIncome : !r.IsIncome))
                    .Where(r =>
                    {
                        double days = Schedule.DaysFromWindow(r, l.Date);   // 0 anywhere from the earliest day it can come through its due date
                        if (days > BillDays) return false;
                        bool name = Similar(r.Name, said);
                        if (name) return r.NextAmount == size || r.AmountVaries;
                        return r.NextAmount == size && !r.AmountVaries && days <= 3;
                    })
                    .OrderBy(r => r.NextAmount == size ? 0 : 1).ThenBy(r => Schedule.DaysFromWindow(r, l.Date)).FirstOrDefault();
                if (bill != null)
                {
                    it.Kind = ImportKind.PaysBill; it.Bill = bill; billsUsed.Add(bill.Id);
                    continue;
                }

                // A transfer, unless the other account hadn't started yet (its starting balance already covers it).
                var other = TransferAccount(b, a, l);
                if (other != null && Account.ParseDate(other.StartingDate) <= l.Date) { it.Kind = ImportKind.Transfer; it.Other = other; continue; }

                it.Kind = ImportKind.New;
                it.Category = !string.IsNullOrWhiteSpace(l.Category) ? l.Category.Trim() : LearnedCategory(b, l.Description);
            }
            return items;
        }

        /// <summary>Applies the included lines. Call inside one undo step, so the whole import can be undone.</summary>
        public static ImportResult Apply(Budget b, Account a, List<ImportItem> items, string fileType)
        {
            var r = new ImportResult();
            string today = Account.DateText(Schedule.Today);
            foreach (var it in items)
            {
                var l = it.Line;
                if (it.Kind == ImportKind.AlreadyImported) { r.AlreadyImported++; continue; }
                if (!it.Include) { r.Left++; continue; }
                var kind = it.Kind;
                if (kind == ImportKind.BeforeStart)
                {
                    // You checked a line from before the starting balance: it comes in as a new transaction.
                    kind = ImportKind.New;
                    it.Category = LearnedCategory(b, l.Description);
                }
                switch (kind)
                {
                    case ImportKind.Match:
                    {
                        var t = b.FindTxn(it.Match.Id);
                        t.ImportKey = it.Key;
                        // Interest entered with a payment (perhaps estimated): the statement's amount is the real one.
                        if (t.InterestOf != null && t.Amount != l.Amount) { t.Amount = l.Amount; t.ChangedAt = Txn.Stamp(); }
                        if (!l.Unsettled && !t.Cleared) { t.Cleared = true; t.ClearedOn = today; t.ChangedAt = Txn.Stamp(); r.Cleared++; }
                        break;
                    }
                    case ImportKind.PaysBill:
                    {
                        var bill = b.FindRecurring(it.Bill.Id);
                        var t = Schedule.MarkPaid(b, bill, Math.Abs(l.Amount), l.Date, "");
                        t.ImportKey = it.Key;
                        if (!l.Unsettled) { t.Cleared = true; t.ClearedOn = today; }
                        r.BillsPaid++;
                        break;
                    }
                    case ImportKind.Transfer:
                    {
                        var other = b.FindAccount(it.Other.Id);
                        // The other half may already be there from importing the other account.
                        var half = b.Transactions.FirstOrDefault(t => t.AccountId == other.Id && t.Amount == -l.Amount && string.IsNullOrEmpty(t.LinkId)
                                                                      && Math.Abs((t.When - l.Date).TotalDays) <= MatchDays && t.ImportKey != null);
                        Txn mine;
                        if (half != null)
                        {
                            var d = new TxnDraft { Kind = half.Amount < 0 ? TxnDraft.KindTransferOut : TxnDraft.KindTransferIn, Amount = Math.Abs(half.Amount), Date = half.When, Memo = half.Memo, Cleared = half.Cleared, OtherAccountId = a.Id };
                            var h = TxnEditor.Apply(b, other, d, half, true);
                            mine = b.FindTxn(h.LinkId);
                            mine.Date = Account.DateText(l.Date);
                        }
                        else
                        {
                            var d = new TxnDraft { Kind = l.Amount < 0 ? TxnDraft.KindTransferOut : TxnDraft.KindTransferIn, Amount = Math.Abs(l.Amount), Date = l.Date, Memo = l.Details, OtherAccountId = other.Id };
                            mine = TxnEditor.Apply(b, a, d, null, true);
                        }
                        mine.ImportKey = it.Key;
                        if (!l.Unsettled) { mine.Cleared = true; mine.ClearedOn = today; }
                        r.Transfers++;
                        break;
                    }
                    case ImportKind.New:
                    {
                        var d = new TxnDraft
                        {
                            Kind = l.Amount < 0 ? TxnDraft.KindOut : TxnDraft.KindIn, Payee = l.Description, Amount = Math.Abs(l.Amount),
                            Date = l.Date, Memo = l.Details, Category = it.Category ?? "", Cleared = !l.Unsettled
                        };
                        var t = TxnEditor.Apply(b, a, d, null, true);
                        if (!string.IsNullOrWhiteSpace(t.Category)) t.Category = Baskets.Ensure(b, t.Category);
                        t.ImportKey = it.Key;
                        r.Added++;
                        break;
                    }
                    case ImportKind.Ambiguous:
                        b.ImportQuestions.Add(new ImportQuestion
                        {
                            AccountId = a.Id, Date = Account.DateText(l.Date), Payee = l.Description, Memo = l.Details, Amount = l.Amount,
                            ImportKey = it.Key, Pending = l.Unsettled, CandidateIds = it.Candidates.Select(c => c.Id).ToList()
                        });
                        r.Questions++;
                        break;
                }
            }
            if (a.DataSource == "manual" || string.IsNullOrEmpty(a.DataSource)) b.FindAccount(a.Id).DataSource = "file";
            return r;
        }

        /// <summary>Answers a question: it's this entry (cleared), a new transaction, or left out.</summary>
        public static void Answer(Budget b, ImportQuestion q, string txnId, bool addNew)
        {
            var a = b.FindAccount(q.AccountId);
            if (txnId != null)
            {
                var t = b.FindTxn(txnId);
                if (t != null)
                {
                    t.ImportKey = q.ImportKey;
                    if (!q.Pending) { t.Cleared = true; t.ClearedOn = Account.DateText(Schedule.Today); }
                }
            }
            else if (addNew && a != null)
            {
                var d = new TxnDraft { Kind = q.Amount < 0 ? TxnDraft.KindOut : TxnDraft.KindIn, Payee = q.Payee, Amount = Math.Abs(q.Amount), Date = Account.ParseDate(q.Date), Memo = q.Memo, Cleared = !q.Pending };
                var t = TxnEditor.Apply(b, a, d, null, true);
                t.ImportKey = q.ImportKey;
            }
            else if (a != null)
            {
                // Left out: remember the line so importing the same statement again doesn't bring it back.
                if (a.ImportLeftOut == null) a.ImportLeftOut = new List<string>();
                a.ImportLeftOut.Add(q.ImportKey);
            }
            b.ImportQuestions.RemoveAll(x => x.Id == q.Id);
        }
    }
}
