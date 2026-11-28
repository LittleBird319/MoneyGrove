// Money Grove - adding or changing a bill, income or repeating transfer.

using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public class BillDialog : DialogForm
    {
        static readonly string[] KindsOrder = { RecKinds.Bill, RecKinds.Income, RecKinds.Transfer };

        readonly ComboBox _kind = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly TextBox _name = new TextBox();
        readonly TextBox _amount = new TextBox();
        readonly CheckBox _varies = new CheckBox { AutoSize = true };
        readonly Button _suggest = new Button { AutoSize = true };
        readonly ComboBox _account = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly ComboBox _to = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly ComboBox _category = new ComboBox { DropDownStyle = ComboBoxStyle.DropDown };
        readonly ComboBox _frequency = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly DateBox _date = new DateBox {  };
        // Plain lists of numbers rather than spin boxes: JAWS said a spin box's name twice.
        readonly ComboBox _firstDay = NumberList(1, 31);
        readonly ComboBox _secondDay = NumberList(1, 31);
        readonly CheckBox _lastDay = new CheckBox { AutoSize = true };
        readonly CheckBox _firstOfMonth = new CheckBox { AutoSize = true };
        // The last-day box is only offered for twice a month, or to an item that already uses it.
        readonly bool _offerLastDay;
        bool _settingDate;
        readonly ComboBox _every = NumberList(1, 365);
        readonly ComboBox _unit = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly ComboBox _weekend = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly ComboBox _remind = NumberList(0, 30);
        readonly ComboBox _early = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, AccessibleDescription = S.RecEarlyHelp };

        static ComboBox NumberList(int from, int to)
        {
            var c = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Tag = from };
            for (int i = from; i <= to; i++) c.Items.Add(i.ToString());
            return c;
        }

        static int Num(ComboBox c) { return (int)c.Tag + Math.Max(0, c.SelectedIndex); }
        static void SetNum(ComboBox c, int value) { c.SelectedIndex = Math.Max(0, Math.Min(c.Items.Count - 1, value - (int)c.Tag)); }
        readonly CheckBox _autopay = new CheckBox { AutoSize = true };
        PictureChooser _picture;
        readonly Label _accountLabel;

        readonly Budget _budget;
        readonly List<Account> _accounts;
        readonly Recurring _original;

        /// <param name="fromTransaction">Making a transaction just saved repeat: says so, and starts at how often.</param>
        public BillDialog(Budget budget, Recurring existing, Recurring prefill, bool fromTransaction = false)
            : base(existing == null ? (fromTransaction && prefill != null ? S.RepeatTitle(prefill.Name) : S.NewRecTitle) : S.EditRecTitle(existing.Name))
        {
            if (fromTransaction) AddText(S.RepeatIntro);
            _budget = budget;
            _original = existing;
            _accounts = budget.OpenAccounts().ToList();
            var r = existing ?? prefill ?? new Recurring { RemindDays = budget.Settings.DefaultRemindDays };
            _offerLastDay = r.LastDayOfMonth && r.Frequency != Frequencies.TwiceAMonth;

            foreach (var k in KindsOrder) _kind.Items.Add(S.RecKindName(k));
            AddRow(S.RecKindLabel, _kind);
            AddRow(S.RecNameLabel, _name);
            AddRow(S.RecAmountLabel, _amount);
            _varies.Text = S.RecVariesCheck;
            AddWide(_varies);
            _suggest.Text = S.SuggestButton;
            AddWide(_suggest);
            foreach (var a in _accounts) { _account.Items.Add(a.Name); _to.Items.Add(a.Name); }
            _accountLabel = AddRow(S.RecAccountBillLabel, _account);
            AddRow(S.RecToLabel, _to);
            foreach (var c in Ledger.KnownCategories(budget)) _category.Items.Add(c);
            // No Windows auto-complete here: on an editable combo box it stops screen readers
            // from echoing typing and reading the text. Up and Down Arrow still go through the categories.
            AddRow(S.RecCategoryLabel, _category);
            foreach (var f in Frequencies.All) _frequency.Items.Add(S.FrequencyName(f));
            AddRow(S.RecFrequencyLabel, _frequency);
            AddRow(S.RecFirstDateLabel, _date);
            AddRow(S.RecEveryLabel, _every);
            foreach (var u in S.Units) _unit.Items.Add(S.UnitName(u));
            AddRow(S.RecUnitLabel, _unit);
            AddRow(S.RecFirstDayLabel, _firstDay);
            AddRow(S.RecSecondDayLabel, _secondDay);
            _firstOfMonth.Text = S.RecFirstOfMonthCheck;
            AddWide(_firstOfMonth);
            _lastDay.Text = S.RecLastDayCheck;
            AddWide(_lastDay);
            foreach (var w in WeekendRules.All) _weekend.Items.Add(S.WeekendName(w));
            AddRow(S.RecWeekendLabel, _weekend);
            for (int d = 0; d <= Schedule.MaxEarlyDays; d++) _early.Items.Add(S.EarlyChoice(d));
            AddRow(S.RecEarlyLabel, _early);
            AddRow(S.RecRemindLabel, _remind);
            // The small picture beside the bill, for sighted users: only asked about when pictures are on.
            if (PicturesState.On)
                _picture = new PictureChooser(this, r.Icon, () => Kind == RecKinds.Transfer ? Icons.Transfer
                    : Icons.Guess(_name.Text, _category.Text) ?? (Kind == RecKinds.Income ? IconArt.Paycheck : Icons.Other));
            _autopay.Text = S.RecAutopayCheck;
            AddWide(_autopay);

            // Fill in.
            _kind.SelectedIndex = Math.Max(0, Array.IndexOf(KindsOrder, r.Kind));
            _name.Text = r.Name;
            _amount.Text = r.Amount > 0 ? Money.ForEditing(existing != null ? r.NextAmount : r.Amount) : "";
            _varies.Checked = r.AmountVaries;
            int ai = _accounts.FindIndex(a => a.Id == r.AccountId);
            _account.SelectedIndex = ai >= 0 ? ai : (_accounts.Count > 0 ? 0 : -1);
            int ti = _accounts.FindIndex(a => a.Id == r.ToAccountId);
            _to.SelectedIndex = ti >= 0 ? ti : (_accounts.Count > 1 ? (_account.SelectedIndex == 0 ? 1 : 0) : -1);
            _category.Text = r.Category ?? "";
            _frequency.SelectedIndex = Math.Max(0, Array.IndexOf(Frequencies.All, r.Frequency));
            _date.Value = string.IsNullOrEmpty(r.NextScheduled) ? Schedule.Today : Schedule.Due(r);
            SetNum(_every, r.CustomEvery);
            _unit.SelectedIndex = Math.Max(0, Array.IndexOf(S.Units, r.CustomUnit));
            SetNum(_firstDay, r.DayOfMonth > 0 ? r.DayOfMonth : _date.Value.Day);
            SetNum(_secondDay, r.SecondDay > 0 ? r.SecondDay : 15);
            _lastDay.Checked = r.LastDayOfMonth;
            _firstOfMonth.Checked = !r.LastDayOfMonth && r.Frequency != Frequencies.TwiceAMonth && !string.IsNullOrEmpty(r.NextScheduled) && Schedule.Scheduled(r).Day == 1;
            _weekend.SelectedIndex = Math.Max(0, Array.IndexOf(WeekendRules.All, r.Weekend));
            _early.SelectedIndex = Math.Max(0, Math.Min(Schedule.MaxEarlyDays, r.EarlyDays));
            SetNum(_remind, r.RemindDays);
            _autopay.Checked = r.Autopay;

            _kind.SelectedIndexChanged += (s, e) => UpdateFields();
            _frequency.SelectedIndexChanged += (s, e) => UpdateFields();
            _unit.SelectedIndexChanged += (s, e) => UpdateFields();
            _varies.CheckedChanged += (s, e) => UpdateFields();
            _lastDay.CheckedChanged += (s, e) => { if (_lastDay.Checked && Frequency != Frequencies.TwiceAMonth) _firstOfMonth.Checked = false; UpdateFields(); };
            _firstOfMonth.CheckedChanged += (s, e) =>
            {
                if (!_firstOfMonth.Checked) return;
                _lastDay.Checked = false;
                // The 1st of this month, or of next month if that has already gone by.
                var d = _date.Value.Date;
                var first = new DateTime(d.Year, d.Month, 1);
                if (first < Schedule.Today) first = first.AddMonths(1);
                _settingDate = true;
                _date.Value = first;
                _settingDate = false;
            };
            _date.ValueChanged += (s, e) => { if (!_settingDate && _firstOfMonth.Checked && _date.Value.Day != 1) _firstOfMonth.Checked = false; };
            _suggest.Click += (s, e) => Suggest();
            UpdateFields();

            var ok = AddButton(S.SaveButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) => Save();
            // Start where it's most useful, set before the window opens so focus moves only once.
            // Making a transaction repeat: it's all filled in, so start at how often it happens.
            ActiveControl = fromTransaction ? (Control)_frequency : (existing == null && prefill == null) ? (Control)_kind : _amount;
            if (fromTransaction) _frequency.AccessibleDescription = S.RepeatIntro;
        }

        string Kind { get { return KindsOrder[Math.Max(0, _kind.SelectedIndex)]; } }
        string Frequency { get { return Frequencies.All[Math.Max(0, _frequency.SelectedIndex)]; } }

        void UpdateFields()
        {
            string k = Kind, f = Frequency;
            bool transfer = k == RecKinds.Transfer, income = k == RecKinds.Income;
            _accountLabel.Text = transfer ? S.RecAccountTransferLabel : income ? S.RecAccountIncomeLabel : S.RecAccountBillLabel;
            _account.AccessibleName = _accountLabel.Text.Replace("&", "").TrimEnd(':');
            SetRowVisible(_suggest, _varies.Checked);
            SetRowVisible(_to, transfer);
            SetRowVisible(_category, !transfer);
            SetRowVisible(_autopay, !income);
            SetRowVisible(_early, !transfer);
            bool custom = f == Frequencies.Custom;
            bool months = f == Frequencies.Monthly || f == Frequencies.Yearly || (custom && S.Units[Math.Max(0, _unit.SelectedIndex)] == "months");
            bool twice = f == Frequencies.TwiceAMonth;
            SetRowVisible(_every, custom);
            SetRowVisible(_unit, custom);
            SetRowVisible(_firstDay, twice);
            SetRowVisible(_secondDay, twice && !_lastDay.Checked);
            SetRowVisible(_lastDay, twice || (months && (_offerLastDay || _lastDay.Checked)));
            SetRowVisible(_firstOfMonth, months);
            _lastDay.Text = twice ? S.RecSecondIsLastCheck : S.RecLastDayCheck;
        }

        void Suggest()
        {
            var probe = new Recurring { Id = _original == null ? null : _original.Id, Kind = Kind, Name = _name.Text.Trim() };
            int n;
            var est = Schedule.SuggestEstimate(_budget, probe, out n);
            if (est == null) { Speech.Say(S.NothingToSuggest); Ui.Info(this, S.NothingToSuggest); return; }
            _amount.Text = Money.ForEditing(est.Value);
            _amount.Focus();
            _amount.SelectAll();
            Speech.Say(S.Suggested(Money.Plain(est.Value), n));
        }

        void Save()
        {
            if (_name.Text.Trim().Length == 0) { Ui.Problem(this, S.NeedRecName); _name.Focus(); return; }
            decimal amount;
            if (!Money.TryParse(_amount.Text, out amount) || amount == 0) { Ui.Problem(this, S.NeedRecAmount); _amount.Focus(); return; }
            if (_account.SelectedIndex < 0) { Ui.Problem(this, S.NeedRecAccount); _account.Focus(); return; }
            if (Kind == RecKinds.Transfer && (_to.SelectedIndex < 0 || _to.SelectedIndex == _account.SelectedIndex)) { Ui.Problem(this, S.NeedRecToAccount); _to.Focus(); return; }
            DialogResult = DialogResult.OK;
        }

        public decimal EnteredAmount { get { decimal a; Money.TryParse(_amount.Text, out a); return a; } }
        public DateTime EnteredDate { get { return _date.Value.Date; } }
        /// <summary>"Use the first day of the month" is checked.</summary>
        public bool FirstOfMonth { get { return _firstOfMonth.Checked && _firstOfMonth.Visible; } }

        /// <summary>Copies everything except the amount and next date onto the item.</summary>
        public void ApplyDetails(Recurring r)
        {
            r.Kind = Kind;
            r.Name = _name.Text.Trim();
            r.AmountVaries = _varies.Checked;
            r.AccountId = _accounts[_account.SelectedIndex].Id;
            r.ToAccountId = Kind == RecKinds.Transfer ? _accounts[_to.SelectedIndex].Id : null;
            r.Category = Kind == RecKinds.Transfer ? "" : _category.Text.Trim();
            r.Frequency = Frequency;
            r.CustomEvery = Num(_every);
            r.CustomUnit = S.Units[Math.Max(0, _unit.SelectedIndex)];
            r.SecondDay = Num(_secondDay);
            r.LastDayOfMonth = _lastDay.Checked && !(_firstOfMonth.Checked && Frequency != Frequencies.TwiceAMonth);
            r.Weekend = WeekendRules.All[Math.Max(0, _weekend.SelectedIndex)];
            r.EarlyDays = Kind == RecKinds.Transfer ? 0 : Math.Max(0, _early.SelectedIndex);
            r.RemindDays = Num(_remind);
            r.Autopay = Kind != RecKinds.Income && _autopay.Checked;
            if (_picture != null) r.Icon = _picture.Chosen;
            if (Frequency == Frequencies.TwiceAMonth) r.DayOfMonth = Num(_firstDay);
            else r.DayOfMonth = 0;   // taken from the next date by Schedule.Start
        }

        /// <summary>Did the schedule itself (how it repeats) change, as opposed to just this time's date?</summary>
        public bool ScheduleChanged(Recurring r)
        {
            return r.Frequency != Frequency || r.CustomEvery != Num(_every) || r.CustomUnit != S.Units[Math.Max(0, _unit.SelectedIndex)]
                || r.LastDayOfMonth != _lastDay.Checked || r.Weekend != WeekendRules.All[Math.Max(0, _weekend.SelectedIndex)]
                || (Frequency == Frequencies.TwiceAMonth && (r.DayOfMonth != Num(_firstDay) || r.SecondDay != Num(_secondDay)));
        }
    }
}
