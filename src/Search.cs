// Money Grove - finding transactions (Ctrl+F) by name, date or amount, in one account or all of them.
// Every box that's filled in must match; empty boxes match anything. Enter on a result goes to that transaction.

using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public class SearchQuery
    {
        public string Text = "";          // found in the payee, memo or category
        public DateTime? From, To;        // inclusive; either may be missing
        public decimal? Min, Max;         // the size of the amount, money in or out alike; inclusive
        public string AccountId;          // null: every account, closed ones too

        public bool IsEmpty { get { return string.IsNullOrWhiteSpace(Text) && !From.HasValue && !To.HasValue && !Min.HasValue && !Max.HasValue; } }
    }

    public static class TransactionSearch
    {
        /// <summary>Transactions matching everything asked for, newest first.</summary>
        public static List<Txn> Find(Budget b, SearchQuery q)
        {
            if (q == null || q.IsEmpty) return new List<Txn>();
            string text = (q.Text ?? "").Trim();
            return b.Transactions.Where(t =>
            {
                if (q.AccountId != null && t.AccountId != q.AccountId) return false;
                if (text.Length > 0 && !(Has(t.Payee, text) || Has(t.Memo, text) || Has(t.Category, text))) return false;
                var when = t.When.Date;
                if (q.From.HasValue && when < q.From.Value.Date) return false;
                if (q.To.HasValue && when > q.To.Value.Date) return false;
                decimal size = Math.Abs(t.Amount);
                if (q.Min.HasValue && size < q.Min.Value) return false;
                if (q.Max.HasValue && size > q.Max.Value) return false;
                return true;
            }).OrderByDescending(t => t.Date, StringComparer.Ordinal).ThenByDescending(t => t.CreatedAt, StringComparer.Ordinal).ToList();
        }

        static bool Has(string s, string q) { return !string.IsNullOrEmpty(s) && s.IndexOf(q, StringComparison.CurrentCultureIgnoreCase) >= 0; }

        /// <summary>
        /// Reads what's typed in the amount box: one amount (12.50 finds exactly that), or a range written
        /// "10 to 20" or "10-20". Empty is fine (any amount). False when it can't be read.
        /// </summary>
        public static bool TryAmounts(string typed, out decimal? min, out decimal? max)
        {
            min = max = null;
            string s = (typed ?? "").Trim();
            if (s.Length == 0) return true;
            string[] parts = null;
            int to = s.IndexOf(" to ", StringComparison.OrdinalIgnoreCase);
            if (to > 0) parts = new[] { s.Substring(0, to), s.Substring(to + 4) };
            else
            {
                // A dash between two numbers is a range; a dash at the start is just a minus sign, which doesn't matter here.
                int dash = s.IndexOf('-', 1);
                if (dash > 0) parts = new[] { s.Substring(0, dash), s.Substring(dash + 1) };
            }
            decimal a, c;
            if (parts == null)
            {
                if (!Money.TryParse(s, out a)) return false;
                min = max = a;
                return true;
            }
            if (!Money.TryParse(parts[0], out a) || !Money.TryParse(parts[1], out c)) return false;
            min = Math.Min(a, c);
            max = Math.Max(a, c);
            return true;
        }

        /// <summary>
        /// Reads the two date boxes. A date alone in the first box means that one day; only the second box means
        /// up to that day. Empty boxes are fine. Returns the name of the box that can't be read, or null.
        /// </summary>
        public static string TryDates(string date, string through, DateTime today, bool dayFirst, out DateTime? from, out DateTime? to)
        {
            from = to = null;
            DateTime d;
            if (!string.IsNullOrWhiteSpace(date))
            {
                if (!DateBox.TryParse(date, today, dayFirst, out d)) return "date";
                from = to = d.Date;
            }
            if (!string.IsNullOrWhiteSpace(through))
            {
                if (!DateBox.TryParse(through, today, dayFirst, out d)) return "through";
                to = d.Date;
                if (from.HasValue && from.Value > to.Value) { var x = from; from = to; to = x; }
            }
            return null;
        }
    }

    /// <summary>Transactions, Find transactions: the boxes to search with, then the results as a list.</summary>
    public class FindDialog : DialogForm
    {
        readonly Budget _b;
        readonly TextBox _text = new TextBox { Width = RowLayout.FieldWidth, AccessibleDescription = S.FindTextHelp };
        readonly TextBox _date = new TextBox { Width = RowLayout.FieldWidth, AccessibleDescription = S.FindDateHelp };
        readonly TextBox _through = new TextBox { Width = RowLayout.FieldWidth, AccessibleDescription = S.FindThroughHelp };
        readonly TextBox _amount = new TextBox { Width = RowLayout.FieldWidth, AccessibleDescription = S.FindAmountHelp };
        readonly ComboBox _account = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Width = RowLayout.FieldWidth };
        readonly ListView _results = ListHelp.MakeList(S.FindResultsName);
        readonly Button _search, _go;
        readonly List<Account> _accounts;
        List<Txn> _found = new List<Txn>();

        /// <summary>The transaction chosen to go to, when the window closes with OK.</summary>
        public Txn Chosen { get; private set; }

        public FindDialog(Budget b, string accountId) : base(S.FindTitle)
        {
            _b = b;
            AddRow(S.FindTextLabel, _text);
            AddRow(S.FindDateLabel, _date);
            AddRow(S.FindThroughLabel, _through);
            AddRow(S.FindAmountLabel, _amount);
            _accounts = b.Accounts.OrderBy(a => a.Closed).ToList();
            _account.Items.Add(S.FindAllAccounts);
            foreach (var a in _accounts) _account.Items.Add(a.Closed ? S.FindClosedAccount(a.Name) : a.Name);
            int i = _accounts.FindIndex(a => a.Id == accountId);
            _account.SelectedIndex = i < 0 ? 0 : i + 1;
            AddRow(S.FindAccountLabel, _account);

            _results.Dock = DockStyle.None;
            _results.Size = new System.Drawing.Size(RowLayout.FieldWidth + 360, 220);
            foreach (var c in new[] { S.ColDate, S.ColAccount, S.ColPayee, S.ColAmount, S.ColCategory, S.ColMemo, S.ColCleared }) _results.Columns.Add(c, 100);
            AddRow(S.FindResultsLabel, _results);
            _results.KeyDown += (s, e) => { if (e.KeyCode == Keys.Return && e.Modifiers == Keys.None) { e.Handled = e.SuppressKeyPress = true; Go(); } };
            _results.MouseDoubleClick += (s, e) => Go();
            _results.SelectedIndexChanged += (s, e) => _go.Enabled = SelectedTxn() != null;

            _search = AddButton(S.FindSearchButton, DialogResult.None);
            _go = AddButton(S.FindGoButton, DialogResult.None);
            var close = AddButton(S.CloseButton, DialogResult.Cancel);
            _search.Click += (s, e) => Search();
            _go.Click += (s, e) => Go();
            _go.Enabled = false;
            AcceptButton = _search;
            CancelButton = close;
            ActiveControl = _text;
        }

        Txn SelectedTxn()
        {
            if (_results.SelectedItems.Count == 0) return null;
            return _results.SelectedItems[0].Tag as Txn;
        }

        void Search()
        {
            decimal? min, max;
            if (!TransactionSearch.TryAmounts(_amount.Text, out min, out max))
            {
                Ui.Problem(this, S.FindAmountUnreadable(_amount.Text.Trim()));
                _amount.Focus();
                return;
            }
            DateTime? from, to;
            string bad = TransactionSearch.TryDates(_date.Text, _through.Text, Schedule.Today, DateBox.DayFirst, out from, out to);
            if (bad != null)
            {
                var box = bad == "date" ? _date : _through;
                Ui.Problem(this, S.FindDateUnreadable(box.Text.Trim()));
                box.Focus();
                return;
            }
            var q = new SearchQuery
            {
                Text = _text.Text, From = from, To = to, Min = min, Max = max,
                AccountId = _account.SelectedIndex > 0 ? _accounts[_account.SelectedIndex - 1].Id : null
            };
            if (q.IsEmpty)
            {
                Ui.Info(this, S.FindTypeSomethingBox);
                _text.Focus();
                return;
            }
            _found = TransactionSearch.Find(_b, q);
            _results.BeginUpdate();
            _results.Items.Clear();
            foreach (var t in _found)
            {
                var a = _b.FindAccount(t.AccountId);
                var item = new ListViewItem(new[] { Money.ShowDate(t.When), a == null ? "" : a.Name, t.Payee, Money.Show(t.Amount), t.Category ?? "", t.Memo ?? "", t.Cleared ? S.Yes : S.No }) { Tag = t };
                _results.Items.Add(item);
            }
            if (_found.Count == 0) _results.Items.Add(new ListViewItem(S.FindNoneFound));
            foreach (ColumnHeader c in _results.Columns) c.Width = -2;
            _results.EndUpdate();
            // Say how many were found, then move to the list so the first result is read.
            Speech.Say(_found.Count == 0 ? S.FindNoneFound : S.FindFoundCount(_found.Count), false);
            if (_found.Count > 0)
            {
                AcceptButton = null;   // Enter in the results goes to the transaction
                _results.Focus();
                ListHelp.Select(_results, 0);
            }
            _go.Enabled = SelectedTxn() != null;
        }

        protected override bool ProcessDialogKey(Keys keyData)
        {
            // Back in a search box, Enter searches again.
            if (keyData == Keys.Return && !_results.Focused && !(ActiveControl is Button)) { Search(); return true; }
            return base.ProcessDialogKey(keyData);
        }

        void Go()
        {
            var t = SelectedTxn();
            if (t == null) return;
            Chosen = t;
            DialogResult = DialogResult.OK;
        }
    }
}
