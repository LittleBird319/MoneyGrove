// Money Grove - windows for baskets, categories and goals.

using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    /// <summary>Enter on a basket: how much to set aside (or the limit), and whether leftovers roll over.</summary>
    public class BasketDialog : DialogForm
    {
        readonly TextBox _amount = new TextBox();
        readonly CheckBox _rolls = new CheckBox { AutoSize = true };
        public decimal Amount;
        public bool RollsOver { get { return _rolls.Checked; } }

        public BasketDialog(Budget b, string basket, string month) : base(S.BasketDialogTitle(basket, month))
        {
            bool limits = Baskets.Style(b) == BudgetStyles.Limits;
            bool byHand = Baskets.FillsByHand(b, month);
            AddText(S.BasketDialogIntro(b, basket, month));
            AddRow(limits ? S.LimitLabel : byHand ? S.UsualLabel : S.SetAsideLabel, _amount);
            _amount.Text = Money.ForEditing(Baskets.SetAside(b, basket, month));
            _rolls.Text = byHand ? S.StaysCheck : S.RollsOverCheck;
            var cat = Baskets.Find(b, basket);
            _rolls.Checked = cat == null || !cat.ResetsEachMonth;
            AddWide(_rolls);
            var ok = AddButton(S.SaveButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) =>
            {
                string t = _amount.Text.Trim();
                if (t.Length == 0) { Amount = 0; DialogResult = DialogResult.OK; return; }
                if (!Money.TryParse(t, out Amount)) { Ui.Problem(this, S.NeedAmount); _amount.Focus(); return; }
                DialogResult = DialogResult.OK;
            };
            ActiveControl = _amount;
        }
    }

    /// <summary>Move money from one place to another (baskets, or goals in an account).</summary>
    public class MoveMoneyDialog : DialogForm
    {
        readonly ComboBox _from = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly ComboBox _to = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly TextBox _amount = new TextBox();
        public int From { get { return _from.SelectedIndex; } }
        public int To { get { return _to.SelectedIndex; } }
        public decimal Amount;

        public MoveMoneyDialog(string title, IList<string> places, int from, int to, decimal amount, Func<int, decimal> available = null) : base(title)
        {
            foreach (var p in places) { _from.Items.Add(p); _to.Items.Add(p); }
            AddRow(S.MoveFromLabel, _from);
            AddRow(S.MoveToLabel, _to);
            AddRow(S.AmountLabel, _amount);
            _from.SelectedIndex = Math.Max(0, Math.Min(places.Count - 1, from));
            _to.SelectedIndex = Math.Max(0, Math.Min(places.Count - 1, to));
            _amount.Text = amount > 0 ? Money.ForEditing(amount) : "";
            var ok = AddButton(S.MoveButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) =>
            {
                if (_from.SelectedIndex == _to.SelectedIndex) { Ui.Problem(this, S.MoveSamePlace); _to.Focus(); return; }
                if (!Money.TryParse(_amount.Text, out Amount) || Amount <= 0) { Ui.Problem(this, S.NeedAmount); _amount.Focus(); return; }
                if (available != null)
                {
                    decimal have = available(_from.SelectedIndex);
                    if (Amount > have) { Ui.Problem(this, S.MoveTooMuch(places[_from.SelectedIndex], have)); _amount.Focus(); return; }
                }
                DialogResult = DialogResult.OK;
            };
            ActiveControl = amount > 0 ? (Control)_from : _amount;
        }
    }

    /// <summary>Add or change a category.</summary>
    public class CategoryDialog : DialogForm
    {
        readonly TextBox _name = new TextBox();
        readonly ComboBox _parent = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly CheckBox _income = new CheckBox { AutoSize = true };
        readonly CheckBox _rolls = new CheckBox { AutoSize = true };
        readonly List<string> _parents;

        public CategoryDialog(Budget b, Category existing) : base(existing == null ? S.NewCategoryTitle : S.ChangeCategoryTitle(existing.Name))
        {
            _parents = b.Categories.Where(c => !c.IsSub && (existing == null || !string.Equals(c.Name, existing.Name, StringComparison.CurrentCultureIgnoreCase)))
                        .Select(c => c.Name).OrderBy(n => n, StringComparer.CurrentCultureIgnoreCase).ToList();
            AddRow(S.CategoryNameLabel, _name);
            _parent.Items.Add(S.NoParent);
            foreach (var p in _parents) _parent.Items.Add(p);
            AddRow(S.CategoryParentLabel, _parent);
            _income.Text = S.IncomeCheck;
            AddWide(_income);
            _rolls.Text = S.RollsOverCheck;
            AddWide(_rolls);
            AddText(S.CategoryHelp);

            string name = existing == null ? "" : existing.Name;
            string parent = existing != null && existing.IsSub ? existing.Parent : null;
            _name.Text = existing != null && existing.IsSub ? name.Substring(name.IndexOf(':') + 1).Trim() : name;
            int pi = parent == null ? -1 : _parents.FindIndex(p => string.Equals(p, parent, StringComparison.CurrentCultureIgnoreCase));
            _parent.SelectedIndex = pi + 1;
            _income.Checked = existing != null && existing.Income;
            _rolls.Checked = existing == null || !existing.ResetsEachMonth;
            _parent.SelectedIndexChanged += (s, e) => SetRowVisible(_rolls, _parent.SelectedIndex == 0);
            SetRowVisible(_rolls, _parent.SelectedIndex == 0);

            var ok = AddButton(S.SaveButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) =>
            {
                if (_name.Text.Trim().Length == 0 || _name.Text.Contains(":")) { Ui.Problem(this, S.NeedCategoryName); _name.Focus(); return; }
                DialogResult = DialogResult.OK;
            };
            ActiveControl = _name;
        }

        public string FullName { get { return _parent.SelectedIndex <= 0 ? _name.Text.Trim() : _parents[_parent.SelectedIndex - 1] + ": " + _name.Text.Trim(); } }
        public bool Income { get { return _income.Checked; } }
        public bool RollsOver { get { return _rolls.Checked; } }
    }

    /// <summary>Baskets, Categories: the list of categories, with add, change, merge, and hide or show.</summary>
    public class CategoriesDialog : DialogForm
    {
        readonly ListBox _list = new ListBox { Height = 260, IntegralHeight = false };
        readonly Func<Budget> _budget;
        readonly Action<string, Action> _do;
        List<Category> _shown = new List<Category>();

        public CategoriesDialog(Func<Budget> budget, Action<string, Action> change) : base(S.CategoriesTitle)
        {
            _budget = budget;
            _do = change;
            AddText(S.CategoriesIntro);
            AddRow(S.CategoriesListLabel, _list);
            _list.Width = RowLayout.FieldWidth + 100;
            var add = AddButton(S.AddCategoryButton, DialogResult.None);
            var edit = AddButton(S.ChangeCategoryButton, DialogResult.None);
            var merge = AddButton(S.MergeCategoryButton, DialogResult.None);
            var hide = AddButton(S.HideCategoryButton, DialogResult.None);
            var close = AddButton(S.CloseButton, DialogResult.Cancel);
            CancelButton = close;
            add.Click += (s, e) => Add();
            edit.Click += (s, e) => Change();
            merge.Click += (s, e) => Merge();
            hide.Click += (s, e) => HideOrShow();
            _list.KeyDown += (s, e) =>
            {
                if (e.KeyCode == Keys.Return) { Change(); e.Handled = e.SuppressKeyPress = true; }
                else if (e.KeyCode == Keys.Delete) { HideOrShow(); e.Handled = e.SuppressKeyPress = true; }
            };
            Fill(null);
            ActiveControl = _list;
        }

        Category Selected { get { return _list.SelectedIndex >= 0 && _list.SelectedIndex < _shown.Count ? _shown[_list.SelectedIndex] : null; } }

        void Fill(string select)
        {
            var b = _budget();
            _shown = b.Categories.OrderBy(c => c.Parent, StringComparer.CurrentCultureIgnoreCase).ThenBy(c => c.IsSub).ThenBy(c => c.Name, StringComparer.CurrentCultureIgnoreCase).ToList();
            string keep = select ?? (Selected == null ? null : Selected.Name);
            _list.BeginUpdate();
            _list.Items.Clear();
            foreach (var c in _shown) _list.Items.Add(S.CategoryListText(c));
            _list.EndUpdate();
            int i = keep == null ? 0 : _shown.FindIndex(c => string.Equals(c.Name, keep, StringComparison.CurrentCultureIgnoreCase));
            if (_list.Items.Count > 0) _list.SelectedIndex = Math.Max(0, i);
        }

        void Add()
        {
            using (var d = new CategoryDialog(_budget(), null))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                string name = d.FullName;
                bool income = d.Income, rolls = d.RollsOver;
                _do(S.UndoAddCategory(name), () =>
                {
                    var b = _budget();
                    string stored = Baskets.Ensure(b, name);
                    var c = Baskets.Find(b, stored);
                    c.Income = income;
                    c.ResetsEachMonth = !rolls;
                });
                Fill(name);
                Speech.Say(S.CategoryAdded(name));
            }
        }

        void Change()
        {
            var c = Selected;
            if (c == null) return;
            using (var d = new CategoryDialog(_budget(), c))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                string old = c.Name, name = d.FullName;
                bool income = d.Income, rolls = d.RollsOver;
                _do(S.UndoChangeCategory(old), () =>
                {
                    var b = _budget();
                    if (!string.Equals(old, name, StringComparison.CurrentCulture)) Baskets.Rename(b, old, name);
                    var x = Baskets.Find(b, name);
                    if (x != null) { x.Income = income; x.ResetsEachMonth = !rolls; }
                });
                Fill(name);
                Speech.Say(S.CategorySaved(name));
            }
        }

        void Merge()
        {
            var c = Selected;
            if (c == null) return;
            var b = _budget();
            var others = b.Categories.Where(x => !string.Equals(x.Name, c.Name, StringComparison.CurrentCultureIgnoreCase)).Select(x => x.Name)
                          .OrderBy(n => n, StringComparer.CurrentCultureIgnoreCase).ToList();
            if (others.Count == 0) return;
            int i = ChoiceDialog.Ask(this, S.MergeTitle(c.Name), S.MergeQuestion(c.Name), others, 0, false, S.MergeCategoryButton.Replace("&", "&"));
            if (i < 0) return;
            string from = c.Name, into = others[i];
            _do(S.UndoMergeCategory(from, into), () => Baskets.Rename(_budget(), from, into));
            Fill(into);
            Speech.Say(S.CategoryMerged(from, into));
        }

        void HideOrShow()
        {
            var c = Selected;
            if (c == null) return;
            string name = c.Name;
            bool hide = !c.Hidden;
            _do(hide ? S.UndoHideCategory(name) : S.UndoShowCategory(name), () => { var x = Baskets.Find(_budget(), name); if (x != null) x.Hidden = hide; });
            Fill(name);
            Speech.Say(hide ? S.CategoryHidden(name) : S.CategoryShown(name));
        }
    }

    /// <summary>Add or change a goal.</summary>
    public class GoalDialog : DialogForm
    {
        readonly ComboBox _kind = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly TextBox _name = new TextBox();
        readonly TextBox _target = new TextBox();
        readonly ComboBox _account = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly CheckBox _whole = new CheckBox { AutoSize = true };
        readonly CheckBox _hasDate = new CheckBox { AutoSize = true };
        readonly DateBox _date = new DateBox {  };
        readonly ComboBox _bill = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly Label _targetLabel;
        readonly List<Account> _accounts;
        readonly List<Recurring> _bills;
        readonly Budget _b;

        public GoalDialog(Budget b, Goal existing, Goal prefill) : base(existing == null ? S.NewGoalTitle : S.ChangeGoalTitle(existing.Name))
        {
            _b = b;
            _accounts = b.OpenAccounts().ToList();
            _bills = b.Recurring.Where(r => !r.IsIncome).OrderBy(r => r.Name, StringComparer.CurrentCultureIgnoreCase).ToList();
            var g = existing ?? prefill ?? new Goal();

            foreach (var k in GoalKinds.All) _kind.Items.Add(S.GoalKindName(k));
            AddRow(S.GoalKindLabel, _kind);
            AddRow(S.GoalNameLabel, _name);
            _targetLabel = AddRow(S.GoalTargetLabel, _target);
            foreach (var r in _bills) _bill.Items.Add(r.Name);
            AddRow(S.GoalBillLabel, _bill);
            foreach (var a in _accounts) _account.Items.Add(a.Name);
            AddRow(S.GoalAccountLabel, _account);
            _whole.Text = S.GoalWholeCheck;
            AddWide(_whole);
            _hasDate.Text = S.GoalHasDateCheck;
            AddWide(_hasDate);
            AddRow(S.GoalDateLabel, _date);

            _kind.SelectedIndex = Math.Max(0, Array.IndexOf(GoalKinds.All, g.Kind));
            _name.Text = g.Name;
            _target.Text = g.Target > 0 ? Money.ForEditing(g.Target) : "";
            int ai = _accounts.FindIndex(a => a.Id == g.AccountId);
            if (ai < 0) ai = _accounts.FindIndex(a => a.Type == AccountTypes.Savings);
            _account.SelectedIndex = Math.Max(0, ai);
            _whole.Checked = g.WholeAccount;
            _hasDate.Checked = !string.IsNullOrEmpty(g.TargetDate);
            _date.Value = string.IsNullOrEmpty(g.TargetDate) ? Schedule.Today.AddYears(1) : Account.ParseDate(g.TargetDate);
            int bi = _bills.FindIndex(r => r.Id == g.RecurringId);
            if (_bills.Count > 0) _bill.SelectedIndex = Math.Max(0, bi);

            _kind.SelectedIndexChanged += (s, e) => UpdateFields();
            _hasDate.CheckedChanged += (s, e) => UpdateFields();
            _bill.SelectedIndexChanged += (s, e) =>
            {
                if (Kind != GoalKinds.Bill || _bill.SelectedIndex < 0) return;
                var r = _bills[_bill.SelectedIndex];
                if (_name.Text.Trim().Length == 0) _name.Text = r.Name;
                if (_target.Text.Trim().Length == 0) _target.Text = Money.ForEditing(r.Amount);
                _hasDate.Checked = true;
                _date.Value = Schedule.Due(r);
            };
            UpdateFields();

            var ok = AddButton(S.SaveButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) => Save();
            ActiveControl = existing == null && prefill == null ? (Control)_kind : _target;
        }

        string Kind { get { return GoalKinds.All[Math.Max(0, _kind.SelectedIndex)]; } }

        void UpdateFields()
        {
            bool debt = Kind == GoalKinds.Debt, bill = Kind == GoalKinds.Bill;
            _targetLabel.Text = debt ? S.GoalDebtTargetLabel : S.GoalTargetLabel;
            _target.AccessibleName = _targetLabel.Text.Replace("&", "").TrimEnd(':');
            SetRowVisible(_bill, bill && _bills.Count > 0);
            SetRowVisible(_whole, !debt);
            SetRowVisible(_date, _hasDate.Checked);
            if (debt && _target.Text.Trim().Length == 0 && _account.SelectedIndex >= 0)
            {
                decimal owed = -Ledger.Total(_b, _accounts[_account.SelectedIndex]);
                if (owed > 0) _target.Text = Money.ForEditing(owed);
            }
        }

        void Save()
        {
            decimal target;
            if (_name.Text.Trim().Length == 0) { Ui.Problem(this, S.NeedGoalName); _name.Focus(); return; }
            if (!Money.TryParse(_target.Text, out target) || target == 0) { Ui.Problem(this, S.NeedGoalTarget); _target.Focus(); return; }
            if (_account.SelectedIndex < 0) { Ui.Problem(this, S.NeedRecAccount); _account.Focus(); return; }
            DialogResult = DialogResult.OK;
        }

        public void Apply(Goal g, bool isNew)
        {
            decimal target;
            Money.TryParse(_target.Text, out target);
            g.Kind = Kind;
            g.Name = _name.Text.Trim();
            g.Target = target;
            var acc = _accounts[_account.SelectedIndex];
            if (isNew || g.AccountId != acc.Id) g.StartOwed = Math.Max(0, -Ledger.Total(_b, acc));
            g.AccountId = acc.Id;
            g.WholeAccount = Kind != GoalKinds.Debt && _whole.Checked;
            g.TargetDate = _hasDate.Checked ? Account.DateText(_date.Value.Date) : null;
            g.RecurringId = Kind == GoalKinds.Bill && _bill.SelectedIndex >= 0 && _bill.SelectedIndex < _bills.Count ? _bills[_bill.SelectedIndex].Id : null;
        }
    }

    /// <summary>The goal calculator: how long it takes, or how much a month. Works with or without a goal.</summary>
    public class CalculatorDialog : DialogForm
    {
        readonly ComboBox _mode = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly TextBox _target = new TextBox();
        readonly TextBox _saved = new TextBox();
        readonly TextBox _monthly = new TextBox();
        readonly ComboBox _months = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly TextBox _rate = new TextBox();
        readonly TextBox _result = new TextBox { Multiline = true, ReadOnly = true, Height = 70 };

        public CalculatorDialog(Budget b, Goal start) : base(S.CalculatorTitle)
        {
            _mode.Items.Add(S.CalcHowLong);
            _mode.Items.Add(S.CalcHowMuch);
            AddRow(S.CalcModeLabel, _mode);
            AddRow(S.CalcTargetLabel, _target);
            AddRow(S.CalcSavedLabel, _saved);
            AddRow(S.CalcMonthlyLabel, _monthly);
            for (int i = 1; i <= 120; i++) _months.Items.Add(i.ToString());
            AddRow(S.CalcMonthsLabel, _months);
            AddRow(S.CalcRateLabel, _rate);
            AddRow(S.CalcResultLabel, _result);
            _result.Width = RowLayout.TextWidth - 120;
            _result.BackColor = System.Drawing.SystemColors.Window;

            _mode.SelectedIndex = 0;
            _months.SelectedIndex = 11;
            _saved.Text = "0.00";
            if (start != null)
            {
                _target.Text = Money.ForEditing(start.Target);
                _saved.Text = Money.ForEditing(Goals.Saved(b, start));
                int months;
                if (Goals.MonthlyToDate(b, start, out months) != null) { _mode.SelectedIndex = 1; _months.SelectedIndex = Math.Min(119, months - 1); }
            }
            _mode.SelectedIndexChanged += (s, e) => UpdateFields();
            UpdateFields();

            var work = AddButton(S.CalcWorkButton, DialogResult.None);
            var close = AddButton(S.CloseButton, DialogResult.Cancel);
            AcceptButton = work;
            CancelButton = close;
            work.Click += (s, e) => Work();
            ActiveControl = start == null ? (Control)_mode : _monthly;
        }

        void UpdateFields()
        {
            bool howLong = _mode.SelectedIndex == 0;
            SetRowVisible(_monthly, howLong);
            SetRowVisible(_months, !howLong);
        }

        static bool Read(TextBox t, bool allowEmpty, out decimal v)
        {
            v = 0;
            if (t.Text.Trim().Length == 0) return allowEmpty;
            return Money.TryParse(t.Text, out v);
        }

        void Work()
        {
            decimal target, saved, monthly = 0, rate;
            if (!Read(_target, false, out target) || target <= 0) { Ui.Problem(this, S.NeedGoalTarget); _target.Focus(); return; }
            if (!Read(_saved, true, out saved)) { Ui.Problem(this, S.NeedAmount); _saved.Focus(); return; }
            if (!Read(_rate, true, out rate)) { Ui.Problem(this, S.CalcRateProblem); _rate.Focus(); return; }
            string answer;
            if (_mode.SelectedIndex == 0)
            {
                if (!Read(_monthly, false, out monthly)) { Ui.Problem(this, S.NeedAmount); _monthly.Focus(); return; }
                answer = S.CalcHowLongAnswer(target, saved, monthly, Goals.MonthsToReach(target, saved, monthly, rate), rate > 0);
            }
            else
            {
                int months = _months.SelectedIndex + 1;
                answer = S.CalcHowMuchAnswer(target, saved, months, Goals.MonthlyNeeded(target, saved, months, rate), rate > 0);
            }
            _result.Text = answer;
            Speech.Say(answer);
        }
    }
}
