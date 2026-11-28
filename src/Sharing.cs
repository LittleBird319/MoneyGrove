// Money Grove - sharing a budget, one person at a time (for example in a Dropbox folder both of you use).
//
// While a budget is open, Money Grove keeps a small "in use" note beside it ("Home.moneygrove.inuse"): who has it
// open, on which computer, since when, and the last time that computer was heard from (every two minutes). Someone
// else opening it waits: Money Grove says who has it, and opens it by itself as soon as it's closed. A note that hasn't
// been touched for fifteen minutes is from a computer that crashed or went to sleep with the budget open; then it asks
// whether to open it anyway.
//
// If both of you change the budget at once anyway (say one computer was offline), Dropbox keeps both, making a
// "conflicted copy". Money Grove finds those and offers to combine them: what's new in the copy is added, and anything
// changed in both is asked about.

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.Serialization;

namespace MoneyGrove
{
    [DataContract]
    public class InUseNote
    {
        [DataMember(Order = 1)] public string Name;
        [DataMember(Order = 2)] public string Computer;
        [DataMember(Order = 3)] public string Opened;
        [DataMember(Order = 4)] public string Seen;
        [DataMember(Order = 5)] public string Session;

        public DateTime SeenAt { get { DateTime d; return DateTime.TryParse(Seen, null, System.Globalization.DateTimeStyles.RoundtripKind, out d) ? d.ToLocalTime() : DateTime.MinValue; } }
        public DateTime OpenedAt { get { DateTime d; return DateTime.TryParse(Opened, null, System.Globalization.DateTimeStyles.RoundtripKind, out d) ? d.ToLocalTime() : DateTime.MinValue; } }
    }

    public static class InUse
    {
        public const int StaleMinutes = 15;
        /// <summary>This run of Money Grove: so two windows on one computer aren't mistaken for each other.</summary>
        public static readonly string ThisSession = Guid.NewGuid().ToString("N");

        public static string NotePath(string budgetPath) { return budgetPath + ".inuse"; }

        public static InUseNote Read(string budgetPath)
        {
            try
            {
                string p = NotePath(budgetPath);
                if (!File.Exists(p)) return null;
                return Storage.Deserialize<InUseNote>(File.ReadAllText(p));
            }
            catch { return null; }
        }

        /// <summary>Someone else has it open: a note that isn't ours and has been heard from lately.</summary>
        public static bool HeldByOther(InUseNote n, DateTime now)
        {
            return n != null && n.Session != ThisSession && (now - n.SeenAt).TotalMinutes < StaleMinutes;
        }

        /// <summary>A note left by a computer that stopped (crashed or went to sleep) with the budget open.</summary>
        public static bool Stale(InUseNote n, DateTime now)
        {
            return n != null && n.Session != ThisSession && (now - n.SeenAt).TotalMinutes >= StaleMinutes;
        }

        /// <summary>Writes (or refreshes) our note. Quietly does nothing where the folder can't be written.</summary>
        public static void Claim(string budgetPath, string name, string opened)
        {
            try
            {
                var n = new InUseNote
                {
                    Name = name, Computer = Environment.MachineName, Session = ThisSession,
                    Opened = opened ?? DateTime.UtcNow.ToString("o"), Seen = DateTime.UtcNow.ToString("o")
                };
                File.WriteAllText(NotePath(budgetPath), Storage.Serialize(n));
            }
            catch { }
        }

        /// <summary>Removes our note when we close the budget (never someone else's).</summary>
        public static void Release(string budgetPath)
        {
            try
            {
                var n = Read(budgetPath);
                if (n != null && n.Session == ThisSession) File.Delete(NotePath(budgetPath));
            }
            catch { }
        }

        /// <summary>The name to show for this computer: the one in Settings, or the Windows account's.</summary>
        public static string MyName(AppSettings app)
        {
            return string.IsNullOrWhiteSpace(app == null ? null : app.YourName) ? Environment.UserName : app.YourName.Trim();
        }
    }

    // ------------------------------------------------------------------ Dropbox conflicted copies

    /// <summary>Something in a conflicted copy that the budget doesn't have, or has differently.</summary>
    public class MergeItem
    {
        public string Kind;          // transaction, bill, account, goal
        public string Id;
        public bool Changed;         // in both, but different (otherwise: only in the copy)
        public bool UseCopy;         // the choice: take the copy's (for new ones: add it)
        public string Said;          // how it's spoken and shown
        public object FromCopy, InBudget;
    }

    public static class Conflicts
    {
        /// <summary>Dropbox's conflicted copies of a budget: "Home (Pat's conflicted copy 2026-11-25).moneygrove".</summary>
        public static List<string> Find(string budgetPath)
        {
            try
            {
                string dir = Path.GetDirectoryName(budgetPath);
                string name = Path.GetFileNameWithoutExtension(budgetPath);
                if (string.IsNullOrEmpty(dir) || !Directory.Exists(dir)) return new List<string>();
                return Directory.GetFiles(dir, name + " (*" + Storage.Extension)
                                .Where(f => Path.GetFileName(f).IndexOf("conflicted copy", StringComparison.OrdinalIgnoreCase) >= 0)
                                .OrderBy(f => File.GetLastWriteTime(f)).ToList();
            }
            catch { return new List<string>(); }
        }

        /// <summary>Who made a conflicted copy, from its name ("Pat's conflicted copy" gives "Pat"), or null.</summary>
        public static string Who(string copyPath)
        {
            string n = Path.GetFileNameWithoutExtension(copyPath);
            int open = n.LastIndexOf('(');
            int at = n.IndexOf("'s conflicted copy", StringComparison.OrdinalIgnoreCase);
            if (open < 0 || at <= open) return null;
            return n.Substring(open + 1, at - open - 1).Trim();
        }

        /// <summary>What the copy has that the budget doesn't, or has differently.</summary>
        public static List<MergeItem> Compare(Budget budget, Budget copy)
        {
            var items = new List<MergeItem>();
            foreach (var a in copy.Accounts)
            {
                var mine = budget.FindAccount(a.Id);
                if (mine == null) items.Add(new MergeItem { Kind = "account", Id = a.Id, UseCopy = true, FromCopy = a, Said = S.MergeNewAccount(a) });
                else if (Storage.Serialize(mine) != Storage.Serialize(a)) items.Add(new MergeItem { Kind = "account", Id = a.Id, Changed = true, FromCopy = a, InBudget = mine, Said = S.MergeChangedAccount(a) });
            }
            foreach (var t in copy.Transactions)
            {
                var mine = budget.FindTxn(t.Id);
                if (mine == null)
                {
                    // An interest charge or the other half of a transfer comes with its transaction, not on its own.
                    items.Add(new MergeItem { Kind = "transaction", Id = t.Id, UseCopy = true, FromCopy = t, Said = S.MergeNewTxn(copy, t) });
                }
                else if (Storage.Serialize(mine) != Storage.Serialize(t))
                {
                    bool copyNewer = string.CompareOrdinal(t.ChangedAt ?? "", mine.ChangedAt ?? "") > 0;
                    items.Add(new MergeItem { Kind = "transaction", Id = t.Id, Changed = true, UseCopy = copyNewer, FromCopy = t, InBudget = mine, Said = S.MergeChangedTxn(copy, t, mine) });
                }
            }
            foreach (var r in copy.Recurring)
            {
                var mine = budget.FindRecurring(r.Id);
                if (mine == null) items.Add(new MergeItem { Kind = "bill", Id = r.Id, UseCopy = true, FromCopy = r, Said = S.MergeNewRec(r) });
                else if (Storage.Serialize(mine) != Storage.Serialize(r)) items.Add(new MergeItem { Kind = "bill", Id = r.Id, Changed = true, FromCopy = r, InBudget = mine, Said = S.MergeChangedRec(r) });
            }
            foreach (var g in copy.Goals)
            {
                var mine = budget.Goals.FirstOrDefault(x => x.Id == g.Id);
                if (mine == null) items.Add(new MergeItem { Kind = "goal", Id = g.Id, UseCopy = true, FromCopy = g, Said = S.MergeNewGoal(g) });
                else if (Storage.Serialize(mine) != Storage.Serialize(g)) items.Add(new MergeItem { Kind = "goal", Id = g.Id, Changed = true, FromCopy = g, InBudget = mine, Said = S.MergeChangedGoal(g) });
            }
            return items;
        }

        /// <summary>Puts the chosen items from the copy into the budget.</summary>
        public static int Apply(Budget budget, Budget copy, IEnumerable<MergeItem> items)
        {
            int n = 0;
            foreach (var it in items.Where(i => i.UseCopy))
            {
                switch (it.Kind)
                {
                    case "account":
                        budget.Accounts.RemoveAll(a => a.Id == it.Id); budget.Accounts.Add((Account)it.FromCopy); break;
                    case "transaction":
                        budget.Transactions.RemoveAll(t => t.Id == it.Id); budget.Transactions.Add((Txn)it.FromCopy);
                        // The copy's money put in baskets from it comes along.
                        foreach (var f in copy.BasketFills.Where(f => f.TxnId == it.Id))
                            if (!budget.BasketFills.Any(x => x.TxnId == f.TxnId && x.Basket == f.Basket && x.Month == f.Month)) budget.BasketFills.Add(f);
                        break;
                    case "bill":
                        budget.Recurring.RemoveAll(r => r.Id == it.Id); budget.Recurring.Add((Recurring)it.FromCopy); break;
                    case "goal":
                        budget.Goals.RemoveAll(g => g.Id == it.Id); budget.Goals.Add((Goal)it.FromCopy); break;
                }
                n++;
            }
            // Categories and baskets the copy has that the budget doesn't.
            foreach (var c in copy.Categories)
                if (!budget.Categories.Any(x => string.Equals(x.Name, c.Name, StringComparison.CurrentCultureIgnoreCase))) budget.Categories.Add(c);
            budget.FixUp();
            return n;
        }
    }
}

namespace MoneyGrove
{
    /// <summary>Choosing what to take from a conflicted copy: a list with a check box for each thing.</summary>
    public static class MergeDialog
    {
        public static bool Choose(System.Windows.Forms.IWin32Window owner, string who, List<MergeItem> items)
        {
            using (var d = new DialogForm(S.CombineTitle))
            {
                d.AddText(S.MergeIntro(who, items.Count(i => !i.Changed), items.Count(i => i.Changed)));
                var list = new System.Windows.Forms.ListView
                {
                    View = System.Windows.Forms.View.Details, CheckBoxes = true, FullRowSelect = true, HideSelection = false,
                    Width = 680, Height = 300, AccessibleName = S.MergeListName, AccessibleDescription = S.MergeListHelp, MultiSelect = false
                };
                list.Columns.Add(S.MergeColumn, 640);
                foreach (var it in items) list.Items.Add(new System.Windows.Forms.ListViewItem(it.Said) { Checked = it.UseCopy, Tag = it });
                if (list.Items.Count > 0) { list.Items[0].Selected = true; list.Items[0].Focused = true; }
                d.AddWide(list);
                var ok = d.AddButton(S.CombineButton, System.Windows.Forms.DialogResult.OK);
                var cancel = d.AddButton(S.NotNowButton, System.Windows.Forms.DialogResult.Cancel);
                d.AcceptButton = ok; d.CancelButton = cancel;
                d.ActiveControl = list;
                if (d.ShowDialog(owner) != System.Windows.Forms.DialogResult.OK) return false;
                foreach (System.Windows.Forms.ListViewItem li in list.Items) ((MergeItem)li.Tag).UseCopy = li.Checked;
                return true;
            }
        }
    }
}
