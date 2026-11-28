// Money Grove - the two main screens: Home and an account's transactions.
// Both are plain list views the user arrows through. Enter opens, Escape goes back.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public enum HomeKind { Info, Account, Attention, Bill, BillsNote, Basket, Leftovers, ImportQuestion, AddAccount, RunSetup, OpenRecent, NewBudget, OpenOther, Practice, LeavePractice }

    public class HomeEntry
    {
        public HomeKind Kind;
        public string Id;          // account id, bill id (Bill), or file path for OpenRecent
        public string Key { get { return Kind + "|" + Id; } }
    }

    static class ListHelp
    {
        public static ListView MakeList(string name)
        {
            var lv = new ListView
            {
                View = View.Details, FullRowSelect = true, HideSelection = false, MultiSelect = false,
                Dock = DockStyle.Fill, AccessibleName = name, Font = SystemFonts.MessageBoxFont
            };
            return lv;
        }

        public static void Select(ListView lv, int index)
        {
            if (lv.Items.Count == 0) return;
            index = Math.Max(0, Math.Min(index, lv.Items.Count - 1));
            var item = lv.Items[index];
            item.Selected = true;
            item.Focused = true;
            item.EnsureVisible();
        }

        /// <summary>
        /// If the list already has these rows in this order (same keys), just updates their text and returns true.
        /// Rebuilding a list moves focus, and JAWS reads the row again; updating in place doesn't.
        /// </summary>
        public static bool UpdateInPlace(ListView lv, IList<string> keys, IList<string[]> texts, IList<object> tags, Func<ListViewItem, string> keyOf)
        {
            if (lv.Items.Count != keys.Count || keys.Count == 0) return false;
            for (int i = 0; i < keys.Count; i++) if (keyOf(lv.Items[i]) != keys[i]) return false;
            lv.BeginUpdate();
            for (int i = 0; i < keys.Count; i++)
            {
                var item = lv.Items[i];
                item.Tag = tags[i];
                var t = texts[i];
                for (int c = 0; c < t.Length && c < item.SubItems.Count; c++)
                    if (item.SubItems[c].Text != t[c]) item.SubItems[c].Text = t[c];
            }
            foreach (ColumnHeader h in lv.Columns) h.Width = -2;
            lv.EndUpdate();
            return true;
        }

        public static int Current(ListView lv)
        {
            if (lv.FocusedItem != null) return lv.FocusedItem.Index;
            if (lv.SelectedIndices.Count > 0) return lv.SelectedIndices[0];
            return 0;
        }
    }

    public class HomeView : UserControl
    {
        public readonly ListView List = ListHelp.MakeList(S.HomeListName);

        public HomeView()
        {
            Dock = DockStyle.Fill;
            List.HeaderStyle = ColumnHeaderStyle.None;
            List.ShowGroups = true;
            List.Columns.Add(S.HomeListName, 600);
            Controls.Add(List);
        }

        public HomeEntry Selected
        {
            get
            {
                var i = List.FocusedItem ?? (List.SelectedItems.Count > 0 ? List.SelectedItems[0] : null);
                return i == null ? null : i.Tag as HomeEntry;
            }
        }

        public void SelectAccount(string accountId)
        {
            foreach (ListViewItem i in List.Items)
            {
                var e = i.Tag as HomeEntry;
                if (e != null && e.Kind == HomeKind.Account && e.Id == accountId) { ListHelp.Select(List, i.Index); return; }
            }
        }

        /// <summary>A small picture beside each account: a pond, a tree, coins for cash, or a card for a credit card.</summary>
        void SetAccountIcons(Budget b)
        {
            PicturesState.SetIcons(List, tag =>
            {
                var e = tag as HomeEntry;
                if (b == null || e == null || e.Kind != HomeKind.Account) return null;
                var a = b.FindAccount(e.Id);
                return a == null ? null : Icons.ForAccount(b, a);
            });
        }

        /// <param name="selectId">Put the user on the row for this account or bill (one selection, so JAWS reads it once).</param>
        /// <param name="noSelection">
        /// When a budget opens: leave no row focused, so JAWS doesn't read a row's balance before the
        /// opening summary says it. The first arrow key lands on the first row.
        /// </param>
        public void Fill(Budget b, AppSettings app, string selectId = null, bool noSelection = false)
        {
            // Work out the rows first: (group, text, entry).
            var groups = new List<string>();
            var rows = new List<Tuple<int, string, HomeEntry>>();
            Action<int, string, HomeKind, string> add = (g, text, kind, id) => rows.Add(Tuple.Create(g, text, new HomeEntry { Kind = kind, Id = id }));
            if (b == null)
            {
                groups.Add(S.GroupStart);
                foreach (var p in app.Recent.Where(File.Exists))
                    add(0, S.OpenRecentItem(Path.GetFileNameWithoutExtension(p), Path.GetDirectoryName(p)), HomeKind.OpenRecent, p);
                add(0, S.NewBudgetItem, HomeKind.NewBudget, null);
                add(0, S.OpenOtherItem, HomeKind.OpenOther, null);
                add(0, S.PracticeItem, HomeKind.Practice, null);
            }
            else
            {
                groups.Add(S.GroupAccounts);
                groups.Add(S.GroupAttention);
                if (b.IsPractice) add(0, S.PracticeHomeItem, HomeKind.LeavePractice, null);
                var open = b.OpenAccounts().ToList();
                if (open.Count == 0)
                {
                    add(0, S.NoAccountsYetItem, HomeKind.Info, null);
                    add(0, S.RunSetupItem, HomeKind.RunSetup, null);
                    add(0, S.AddAccountItem, HomeKind.AddAccount, null);
                }
                else
                {
                    foreach (var a in ListOrder.SortAccounts(b, app.AccountSort, app.AccountSortReversed))
                    {
                        string row = S.AccountRow(a, Ledger.Total(b, a), Ledger.Cleared(b, a), Ledger.Projected(b, a), Ledger.LastLater(b, a));
                        if (PicturesState.Spoken && Trees.IsTree(b, a)) row += ", " + Trees.Describe(b, a);
                        else if (PicturesState.Spoken && Trees.IsPond(b, a)) row += ", " + Trees.DescribePond(b, a);
                        else if (PicturesState.Spoken && a.IsCredit) row += ", " + S.CardRowWords(GardenView.Owed(b, a), a.IsLoan, Ledger.IsPaidOff(b, a));
                        add(0, row, HomeKind.Account, a.Id);
                    }
                    if (open.Count > 1) add(0, S.AllAccountsRow(Money.Show(Ledger.AllAccountsTotal(b)), Ledger.HasCards(b), Ledger.OwedKinds(b)), HomeKind.Info, null);
                    add(0, S.AddAccountItem, HomeKind.AddAccount, null);
                }
                var att = Ledger.Attention(b);
                if (!att.Any(x => !x.IsBillsNote)) add(1, S.NothingNeedsAttention, HomeKind.Info, null);
                foreach (var x in att)
                {
                    if (x.IsBillsNote) add(1, x.Text, HomeKind.BillsNote, null);
                    else if (x.IsLeftovers) add(1, x.Text, HomeKind.Leftovers, "leftovers");
                    else if (x.ImportQuestionId != null) add(1, x.Text, HomeKind.ImportQuestion, x.ImportQuestionId);
                    else if (x.Urgency == 1 && x.RecurringId != null) add(1, x.Text, HomeKind.Bill, x.RecurringId);
                    else if (x.Basket != null) add(1, x.Text, HomeKind.Basket, x.Basket);
                    else add(1, x.Text, HomeKind.Attention, x.AccountId);
                }
            }

            // Same rows as before: just update the words, and leave the user where they are.
            bool sameGroups = List.Groups.Count == groups.Count && Enumerable.Range(0, groups.Count).All(g => List.Groups[g].Header == groups[g]);
            Func<ListViewItem, string> keyOf = it => (it.Group == null ? -1 : List.Groups.IndexOf(it.Group)) + "|" + ((HomeEntry)it.Tag).Key;
            if (!noSelection && sameGroups &&
                ListHelp.UpdateInPlace(List, rows.Select(r => r.Item1 + "|" + r.Item3.Key).ToList(), rows.Select(r => new[] { r.Item2 }).ToList(), rows.Select(r => (object)r.Item3).ToList(), keyOf))
            {
                if (selectId != null)
                {
                    int want = rows.FindIndex(r => r.Item3.Id == selectId);
                    if (want >= 0 && ListHelp.Current(List) != want) ListHelp.Select(List, want);
                }
                SetAccountIcons(b);
                return;
            }

            string keepKey = Selected == null ? null : Selected.Key;
            int keepIndex = ListHelp.Current(List);
            List.BeginUpdate();
            List.Items.Clear();
            List.Groups.Clear();
            var made = groups.Select(g => new ListViewGroup(g)).ToList();
            foreach (var g in made) List.Groups.Add(g);
            foreach (var r in rows) List.Items.Add(new ListViewItem(r.Item2, made[r.Item1]) { Tag = r.Item3 });
            SetAccountIcons(b);
            List.Columns[0].Width = -2;
            List.EndUpdate();

            if (noSelection)
            {
                foreach (ListViewItem it in List.SelectedItems.Cast<ListViewItem>().ToList()) it.Selected = false;
                try { List.FocusedItem = null; } catch { }
                return;
            }
            int found = selectId != null ? rows.FindIndex(r => r.Item3.Id == selectId) : -1;
            if (found < 0 && keepKey != null) found = rows.FindIndex(r => r.Item3.Key == keepKey);
            ListHelp.Select(List, found >= 0 ? found : keepIndex);
        }
    }

    public class RegisterView : UserControl
    {
        public readonly ListView List = ListHelp.MakeList(S.RegisterListName);
        public Account Account { get; private set; }
        /// <summary>The user's choices of order and columns.</summary>
        public AppSettings App = new AppSettings();
        List<string> _columns = new List<string>();

        public RegisterView()
        {
            Dock = DockStyle.Fill;
            SetColumns();   // the usual columns, put in before the list is shown
            Controls.Add(List);
        }

        /// <summary>Puts in the chosen columns, if they've changed. True when they did (so every row is rebuilt).</summary>
        bool SetColumns()
        {
            var want = RegisterColumns.Chosen(App);
            if (want.SequenceEqual(_columns)) return false;
            _columns = want;
            List.BeginUpdate();
            List.Items.Clear();
            List.Columns.Clear();
            foreach (var c in want) List.Columns.Add(S.RegisterColumnName(c), 120);
            List.EndUpdate();
            return true;
        }

        string CellFor(string column, Txn t, Account a, decimal balanceAfter)
        {
            switch (column)
            {
                case MoneyGrove.RegisterColumns.Payee: return string.IsNullOrEmpty(t.Payee) ? S.NoPayee : t.Payee;
                case MoneyGrove.RegisterColumns.Amount: return Money.Show(t.Amount);
                case MoneyGrove.RegisterColumns.Type:
                    var rec = PicturesState.Spoken ? Icons.Repeating(_budget, t) : null;
                    return rec == null ? S.TxnTypeName(t) : S.TxnTypeName(t) + ", " + S.RepeatsShort(rec);
                case MoneyGrove.RegisterColumns.Date: return Money.ShowDate(t.When);
                case MoneyGrove.RegisterColumns.Status: return t.Cleared ? S.StatusCleared : !Ledger.HasHappened(t) ? S.StatusLater : S.StatusNotCleared;
                case MoneyGrove.RegisterColumns.Category: return string.IsNullOrEmpty(t.Category) ? "" : t.Category;
                case MoneyGrove.RegisterColumns.Memo: return t.Memo ?? "";
                case MoneyGrove.RegisterColumns.Balance: return Money.Balance(a, balanceAfter, false);
                case MoneyGrove.RegisterColumns.EnteredBy: return t.EnteredBy ?? "";
            }
            return "";
        }

        public Txn Selected
        {
            get
            {
                var i = List.FocusedItem ?? (List.SelectedItems.Count > 0 ? List.SelectedItems[0] : null);
                return i == null ? null : i.Tag as Txn;
            }
        }

        Budget _budget;

        public void Fill(Budget b, Account a, string selectId)
        {
            _budget = b;
            bool sameAccount = Account != null && Account.Id == a.Id && !SetColumns();
            Account = a;
            // The balance after each one is worked out in date order, then the rows are put in the chosen order.
            var ordered = Ledger.InOrder(b, a);
            decimal running = a.StartingBalance;
            var after = new Dictionary<Txn, decimal>();
            foreach (var t in ordered) { running += t.Amount; after[t] = running; }
            var texts = new List<string[]>();
            var tags = new List<object>();
            var keys = new List<string>();
            foreach (var t in ListOrder.SortTxns(ordered, App.TxnSort, App.TxnSortReversed))
            {
                texts.Add(_columns.Select(c => CellFor(c, t, a, after[t])).ToArray());
                tags.Add(t);
                keys.Add(t.Id);
            }
            if (keys.Count == 0)
            {
                var empty = new string[_columns.Count];
                for (int i = 0; i < empty.Length; i++) empty[i] = i == 0 ? S.NoTransactionsYet : "";
                texts.Add(empty); tags.Add(null); keys.Add("");
            }

            // Same rows as before: update the words in place, so focus doesn't move and JAWS doesn't reread.
            if (sameAccount && ListHelp.UpdateInPlace(List, keys, texts, tags, it => it.Tag is Txn ? ((Txn)it.Tag).Id : ""))
            {
                if (selectId != null)
                {
                    int want = keys.IndexOf(selectId);
                    if (want >= 0 && ListHelp.Current(List) != want) ListHelp.Select(List, want);
                }
                PicturesState.SetIcons(List, t => t is Txn ? Icons.ForTxnWithBadges(b, (Txn)t) : null, true);
                return;
            }

            string keepId = selectId ?? (sameAccount && Selected != null ? Selected.Id : null);
            int keepIndex = sameAccount ? ListHelp.Current(List) : 0;
            List.BeginUpdate();
            List.Items.Clear();
            for (int i = 0; i < keys.Count; i++) List.Items.Add(new ListViewItem(texts[i]) { Tag = tags[i] });
            PicturesState.SetIcons(List, t => t is Txn ? Icons.ForTxnWithBadges(b, (Txn)t) : null, true);
            foreach (ColumnHeader c in List.Columns) c.Width = -2;
            List.EndUpdate();
            int found = keepId != null ? keys.IndexOf(keepId) : -1;
            ListHelp.Select(List, found >= 0 ? found : keepIndex);
        }
    }

    public class BillsView : UserControl
    {
        public readonly ListView List = ListHelp.MakeList(S.BillsListName);

        public BillsView()
        {
            Dock = DockStyle.Fill;
            foreach (var h in S.BillsColumns) List.Columns.Add(h, 120);
            Controls.Add(List);
        }

        public Recurring Selected
        {
            get
            {
                var i = List.FocusedItem ?? (List.SelectedItems.Count > 0 ? List.SelectedItems[0] : null);
                return i == null ? null : i.Tag as Recurring;
            }
        }

        public void Fill(Budget b, string selectId)
        {
            var texts = new List<string[]>();
            var tags = new List<object>();
            var keys = new List<string>();
            foreach (var r in Schedule.InOrder(b))
            {
                var acc = b.FindAccount(r.AccountId);
                var to = b.FindAccount(r.ToAccountId);
                string accText = acc == null ? "" : acc.Name;
                if (r.IsTransfer) accText += " to " + (to == null ? "" : to.Name);
                texts.Add(new[]
                {
                    r.Name,
                    (r.IsIncome ? "+" : "-") + S.RecAmount(r),
                    r.Paused ? "" : S.When(Schedule.Due(r)),
                    S.DueStateName(r),
                    accText,
                    S.RepeatsText(r),
                    S.LastPaymentText(Schedule.LastPayment(b, r))
                });
                tags.Add(r);
                keys.Add(r.Id);
            }
            if (keys.Count == 0) { texts.Add(new[] { S.NoBillsYet, "", "", "", "", "", "" }); tags.Add(null); keys.Add(""); }

            if (ListHelp.UpdateInPlace(List, keys, texts, tags, it => it.Tag is Recurring ? ((Recurring)it.Tag).Id : ""))
            {
                if (selectId != null)
                {
                    int want = keys.IndexOf(selectId);
                    if (want >= 0 && ListHelp.Current(List) != want) ListHelp.Select(List, want);
                }
                PicturesState.SetIcons(List, t => t is Recurring ? Icons.ForBillRow((Recurring)t) : null, 2);
                return;
            }

            string keepId = selectId ?? (Selected != null ? Selected.Id : null);
            int keepIndex = ListHelp.Current(List);
            List.BeginUpdate();
            List.Items.Clear();
            for (int i = 0; i < keys.Count; i++) List.Items.Add(new ListViewItem(texts[i]) { Tag = tags[i] });
            PicturesState.SetIcons(List, t => t is Recurring ? Icons.ForBillRow((Recurring)t) : null, 2);
            foreach (ColumnHeader c in List.Columns) c.Width = -2;
            List.EndUpdate();
            int found = keepId != null ? keys.IndexOf(keepId) : -1;
            ListHelp.Select(List, found >= 0 ? found : keepIndex);
        }
    }

    /// <summary>A row on the Baskets screen: a basket, or the "not in a basket yet" line.</summary>
    public class BasketRow
    {
        public string Basket;      // null for the "not in a basket" line
        public string Key;
    }

    public class BasketsView : UserControl
    {
        public readonly ListView List = ListHelp.MakeList(S.BasketsListName);
        public string Month = Baskets.ThisMonth;
        string _style = "?";

        public BasketsView()
        {
            Dock = DockStyle.Fill;
            Controls.Add(List);
        }

        public string SelectedBasket
        {
            get
            {
                var i = List.FocusedItem ?? (List.SelectedItems.Count > 0 ? List.SelectedItems[0] : null);
                var r = i == null ? null : i.Tag as BasketRow;
                return r == null ? null : r.Basket;
            }
        }

        public void Fill(Budget b, string selectBasket)
        {
            string style = Baskets.Style(b);
            if (style != _style)
            {
                // The columns depend on the budgeting style.
                _style = style;
                List.Items.Clear();
                List.Columns.Clear();
                foreach (var h in S.BasketColumns(style)) List.Columns.Add(h, 120);
            }
            var texts = new List<string[]>();
            var tags = new List<object>();
            var keys = new List<string>();
            if (style == BudgetStyles.Baskets && Month == Baskets.ThisMonth)
            {
                texts.Add(S.NotInBasketRow(Baskets.NotInABasket(b, Month), List.Columns.Count, Baskets.RipeningTotal(b, Month)));
                tags.Add(new BasketRow { Key = "|not in a basket" });
                keys.Add("|not in a basket");
            }
            // In the baskets style they're listed in the order they're filled.
            foreach (var c in style == BudgetStyles.Baskets ? Baskets.InFillOrder(b) : Baskets.All(b))
            {
                texts.Add(S.BasketRowTexts(b, c.Name, Month, style));
                tags.Add(new BasketRow { Basket = c.Name, Key = c.Name });
                keys.Add(c.Name);
            }
            if (Baskets.All(b).Count == 0) { texts.Add(S.Pad(new[] { S.NoBasketsYet }, List.Columns.Count)); tags.Add(new BasketRow { Key = "|none" }); keys.Add("|none"); }

            Func<object, string> basketPicture = t =>
            {
                var r = t as BasketRow;
                if (r == null) return null;
                if (r.Basket != null) return Icons.ForBasketRow(b, r.Basket, Month);
                return r.Key == "|not in a basket" ? IconArt.Coins + "|" : null;
            };
            if (ListHelp.UpdateInPlace(List, keys, texts, tags, it => ((BasketRow)it.Tag).Key))
            {
                if (selectBasket != null) { int want = keys.IndexOf(selectBasket); if (want >= 0 && ListHelp.Current(List) != want) ListHelp.Select(List, want); }
                PicturesState.SetIcons(List, basketPicture, 2);
                return;
            }
            string keep = selectBasket ?? SelectedBasket;
            int keepIndex = ListHelp.Current(List);
            List.BeginUpdate();
            List.Items.Clear();
            for (int i = 0; i < keys.Count; i++) List.Items.Add(new ListViewItem(texts[i]) { Tag = tags[i] });
            PicturesState.SetIcons(List, basketPicture, 2);
            foreach (ColumnHeader h in List.Columns) h.Width = -2;
            List.EndUpdate();
            int found = keep != null ? keys.IndexOf(keep) : -1;
            ListHelp.Select(List, found >= 0 ? found : keepIndex);
        }
    }

    /// <summary>A row on the Goals screen: a goal, or an account's money that isn't in a goal.</summary>
    public class GoalRow
    {
        public Goal Goal;
        public string AccountId;   // for the "not in a goal" line
    }

    public class GoalsView : UserControl
    {
        public readonly ListView List = ListHelp.MakeList(S.GoalsListName);

        public GoalsView()
        {
            Dock = DockStyle.Fill;
            foreach (var h in S.GoalColumns) List.Columns.Add(h, 120);
            Controls.Add(List);
        }

        public GoalRow SelectedRow
        {
            get
            {
                var i = List.FocusedItem ?? (List.SelectedItems.Count > 0 ? List.SelectedItems[0] : null);
                return i == null ? null : i.Tag as GoalRow;
            }
        }

        public Goal Selected { get { var r = SelectedRow; return r == null ? null : r.Goal; } }

        public void Fill(Budget b, string selectId)
        {
            var texts = new List<string[]>();
            var tags = new List<object>();
            var keys = new List<string>();
            foreach (var g in b.Goals.OrderBy(x => x.Name, StringComparer.CurrentCultureIgnoreCase))
            {
                texts.Add(S.GoalRowTexts(b, g));
                tags.Add(new GoalRow { Goal = g });
                keys.Add(g.Id);
            }
            foreach (var a in b.OpenAccounts().Where(x => Goals.SharedIn(b, x.Id).Count > 0))
            {
                texts.Add(S.NotInGoalRow(a, Goals.NotInAGoal(b, a), S.GoalColumns.Length));
                tags.Add(new GoalRow { AccountId = a.Id });
                keys.Add("|" + a.Id);
            }
            if (keys.Count == 0) { texts.Add(S.Pad(new[] { S.NoGoalsYet }, S.GoalColumns.Length)); tags.Add(new GoalRow()); keys.Add("|none"); }

            Func<ListViewItem, string> keyOf = it => { var r = (GoalRow)it.Tag; return r.Goal != null ? r.Goal.Id : r.AccountId != null ? "|" + r.AccountId : "|none"; };
            Func<object, string> goalPicture = t =>
            {
                var r = t as GoalRow;
                if (r == null) return null;
                if (r.Goal != null) return Icons.ForGoalRow(b, r.Goal);
                return r.AccountId != null ? IconArt.Coins + "|" : null;
            };
            if (ListHelp.UpdateInPlace(List, keys, texts, tags, keyOf))
            {
                if (selectId != null) { int want = keys.IndexOf(selectId); if (want >= 0 && ListHelp.Current(List) != want) ListHelp.Select(List, want); }
                PicturesState.SetIcons(List, goalPicture, 2);
                return;
            }
            var sel = SelectedRow;
            string keep = selectId ?? (sel == null ? null : sel.Goal != null ? sel.Goal.Id : sel.AccountId != null ? "|" + sel.AccountId : null);
            int keepIndex = ListHelp.Current(List);
            List.BeginUpdate();
            List.Items.Clear();
            for (int i = 0; i < keys.Count; i++) List.Items.Add(new ListViewItem(texts[i]) { Tag = tags[i] });
            PicturesState.SetIcons(List, goalPicture, 2);
            foreach (ColumnHeader h in List.Columns) h.Width = -2;
            List.EndUpdate();
            int found = keep != null ? keys.IndexOf(keep) : -1;
            ListHelp.Select(List, found >= 0 ? found : keepIndex);
        }
    }
}
