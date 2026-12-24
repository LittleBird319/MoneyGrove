// Money Grove - adding or changing an account.
// The fields live in AccountFields so the same form can be a dialog or a page of the setup window.

using System;
using System.Windows.Forms;

namespace MoneyGrove
{
    public class AccountFields
    {
        readonly TextBox _name = new TextBox();
        readonly ComboBox _type = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly TextBox _balance = new TextBox();
        readonly DateBox _asOf = new DateBox {  };
        readonly TextBox _limit = new TextBox();
        readonly TextBox _buffer = new TextBox();
        readonly TextBox _rate = new TextBox { AccessibleDescription = S.InterestRateHelp };
        readonly TextBox _monthly = new TextBox { AccessibleDescription = S.InterestMonthlyHelp };
        readonly Label _balanceLabel, _bufferLabel, _asOfLabel;
        readonly RowLayout _rows;
        readonly bool _isNew;
        /// <summary>A new account filled in from a statement or Money Talks file: its balance is the one just before the file's first transaction.</summary>
        readonly bool _fromFile;
        /// <summary>Adding a card or loan with no interest set, the reminder to add it was answered (so it isn't asked again).</summary>
        bool _rateReminded;

        /// <param name="isNew">Adding an account (account may be a draft filled in from a statement).</param>
        public AccountFields(RowLayout rows, Account account, bool? isNew = null)
        {
            _rows = rows;
            _isNew = isNew ?? account == null;
            _fromFile = _isNew && account != null;
            account = account ?? new Account();

            rows.AddRow(S.AccountNameLabel, _name);
            foreach (var t in AccountTypes.All) _type.Items.Add(S.AccountTypeName(t));
            rows.AddRow(S.AccountTypeLabel, _type);
            _balanceLabel = rows.AddRow(S.BalanceNowLabel, _balance);
            _asOfLabel = rows.AddRow(_fromFile ? S.FileStartDateLabel : S.AsOfLabel, _asOf);
            if (_fromFile) rows.AddText(S.FromFileExplanation(Account.ParseDate(account.StartingDate)));
            rows.AddRow(S.CreditLimitLabel, _limit);
            rows.AddRow(S.InterestRateLabel, _rate);
            rows.AddRow(S.InterestMonthlyLabel, _monthly);
            _bufferLabel = rows.AddRow(S.BufferLabel, _buffer);
            rows.AddText(S.BufferExplanation);

            _name.Text = account.Name;
            _type.SelectedIndex = Math.Max(0, Array.IndexOf(AccountTypes.All, account.Type));
            decimal start = account.IsCredit ? -account.StartingBalance : account.StartingBalance;
            // From a file, the balance is the one the file gave (or worked back from its ending balance): shown to check.
            _balance.Text = _isNew && !_fromFile ? "" : start.ToString("0.00");
            _asOf.Value = Account.ParseDate(account.StartingDate);
            _limit.Text = account.CreditLimit > 0 ? Money.ForEditing(account.CreditLimit) : "";
            _buffer.Text = (account.Buffer < 0 ? "-" : "") + Money.ForEditing(account.Buffer);
            _rate.Text = account.InterestRate > 0 ? account.InterestRate.ToString("0.###", System.Globalization.CultureInfo.CurrentCulture) : "";
            _monthly.Text = account.InterestMonthly > 0 ? Money.ForEditing(account.InterestMonthly) : "";
            _type.SelectedIndexChanged += (s, e) => UpdateLabels();
            UpdateLabels();
        }

        public Control First { get { return _name; } }

        string SelectedType { get { return AccountTypes.All[Math.Max(0, _type.SelectedIndex)]; } }

        void UpdateLabels()
        {
            bool owed = SelectedType == AccountTypes.CreditCard || SelectedType == AccountTypes.Loan;
            bool card = SelectedType == AccountTypes.CreditCard;
            _balanceLabel.Text = _fromFile ? (owed ? S.FileStartOwedLabel : S.FileStartBalanceLabel)
                : _isNew ? (owed ? S.OwedNowLabel : S.BalanceNowLabel) : (owed ? S.StartingOwedLabel : S.StartingBalanceLabel);
            _balance.AccessibleName = _balanceLabel.Text.Replace("&", "").TrimEnd(':');
            if (_fromFile) _balance.AccessibleDescription = S.FromFileBalanceHelp(_asOf.Value);
            _bufferLabel.Text = card ? S.BufferCreditLabel : S.BufferLabel;
            _buffer.AccessibleName = _bufferLabel.Text.Replace("&", "").TrimEnd(':');
            _rows.SetRowVisible(_limit, card);
            _rows.SetRowVisible(_rate, owed);
            _rows.SetRowVisible(_monthly, owed);
            _rows.SetRowVisible(_buffer, SelectedType != AccountTypes.Loan);   // a loan isn't spent from, so there's nothing to keep a cushion against
        }

        /// <summary>A yearly percent such as 24.99 or 24.99%. Empty is fine (no rate).</summary>
        static bool ReadRate(string text, out decimal value)
        {
            string t = (text ?? "").Trim().TrimEnd('%').Trim();
            value = 0;
            if (t.Length == 0) return true;
            return decimal.TryParse(t, System.Globalization.NumberStyles.Number, System.Globalization.CultureInfo.CurrentCulture, out value) && value >= 0 && value < 100;
        }

        static bool ReadSigned(string text, out decimal value)
        {
            string t = (text ?? "").Trim();
            bool negative = t.StartsWith("-") || (t.StartsWith("(") && t.EndsWith(")"));
            if (t.Length == 0) { value = 0; return true; }
            if (!Money.TryParse(t, out value)) return false;
            if (negative) value = -value;
            return true;
        }

        /// <summary>Checks the answers; says what's wrong and puts focus there if something is.</summary>
        public bool Validate(IWin32Window owner)
        {
            if (_name.Text.Trim().Length == 0) { Ui.Problem(owner, S.NeedAccountName); _name.Focus(); return false; }
            decimal bal, limit, buffer;
            if (!ReadSigned(_balance.Text, out bal)) { Ui.Problem(owner, S.CouldNotReadAmount(_balanceLabel.Text.Replace("&", "").TrimEnd(':'))); _balance.Focus(); return false; }
            bool credit = SelectedType == AccountTypes.CreditCard;
            if (credit && _limit.Text.Trim().Length > 0 && !Money.TryParse(_limit.Text, out limit)) { Ui.Problem(owner, S.CouldNotReadAmount(S.CreditLimitLabel.Replace("&", "").TrimEnd(':'))); _limit.Focus(); return false; }
            if (!ReadSigned(_buffer.Text, out buffer)) { Ui.Problem(owner, S.CouldNotReadAmount(_bufferLabel.Text.Replace("&", "").TrimEnd(':'))); _buffer.Focus(); return false; }
            decimal rate, monthly;
            if (_rate.Visible && !ReadRate(_rate.Text, out rate)) { Ui.Problem(owner, S.InterestRateProblem); _rate.Focus(); return false; }
            if (_monthly.Visible && _monthly.Text.Trim().Length > 0 && (!Money.TryParse(_monthly.Text, out monthly) || monthly < 0)) { Ui.Problem(owner, S.CouldNotReadAmount(S.InterestMonthlyLabel.Replace("&", "").TrimEnd(':'))); _monthly.Focus(); return false; }
            // A new card or loan with no interest set: a gentle reminder, since interest is easy to forget about.
            if (_isNew && !_rateReminded && _rate.Visible && _rate.Text.Trim().Length == 0 && _monthly.Text.Trim().Length == 0)
            {
                bool loan = SelectedType == AccountTypes.Loan;
                int pick = ChoiceDialog.Ask(owner, S.RateReminderTitle, S.RateReminderQuestion(_name.Text.Trim(), loan), S.RateReminderChoices, 0);
                if (pick < 0) return false;                       // Escape: back to the form
                _rateReminded = true;
                if (pick == 0) { _rate.Focus(); return false; }   // add it now: straight to the rate box
            }
            return true;
        }

        /// <summary>Copies the answers onto an account (the original, or a new one).</summary>
        public Account Apply(Account target)
        {
            decimal bal, limit = 0, buffer;
            ReadSigned(_balance.Text, out bal);
            ReadSigned(_buffer.Text, out buffer);
            bool credit = SelectedType == AccountTypes.CreditCard;
            bool owed = credit || SelectedType == AccountTypes.Loan;
            if (credit) Money.TryParse(_limit.Text, out limit);
            target.Name = _name.Text.Trim();
            target.Type = SelectedType;
            target.StartingBalance = owed ? -bal : bal;   // owed is stored as negative
            target.StartingDate = Account.DateText(_asOf.Value.Date);
            target.CreditLimit = credit ? limit : 0;
            decimal rate = 0, monthly = 0;
            if (owed) { ReadRate(_rate.Text, out rate); if (_monthly.Text.Trim().Length > 0) Money.TryParse(_monthly.Text, out monthly); }
            target.InterestRate = rate;
            target.InterestMonthly = Math.Max(0, monthly);
            target.Buffer = SelectedType == AccountTypes.Loan ? 0 : buffer;
            return target;
        }
    }

    public class AccountDialog : DialogForm
    {
        readonly AccountFields _fields;

        /// <param name="account">The account to change, or null for a new one.</param>
        /// <param name="account">The account to change, or null for a new one.</param>
        /// <param name="isNew">Adding one, from a draft filled in from a statement.</param>
        public AccountDialog(string title, Account account, bool isNew) : base(title)
        {
            _fields = new AccountFields(Rows, account, isNew);
            var ok = AddButton(isNew ? S.AddAccountButton : S.SaveButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) => { if (_fields.Validate(this)) DialogResult = DialogResult.OK; };
            ActiveControl = _fields.First;
        }

        public AccountDialog(string title, Account account) : base(title)
        {
            _fields = new AccountFields(Rows, account);
            var ok = AddButton(account == null ? S.AddAccountButton : S.SaveButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) => { if (_fields.Validate(this)) DialogResult = DialogResult.OK; };
            ActiveControl = _fields.First;
        }

        public Account Apply(Account target) { return _fields.Apply(target); }
    }
}
