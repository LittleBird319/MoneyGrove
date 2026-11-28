// Money Grove - entering or changing a transaction, and applying it to the budget.

using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    /// <summary>What the user filled in, before it is put into the budget.</summary>
    public class TxnDraft
    {
        public const string KindOut = "out", KindIn = "in", KindTransferOut = "transfer out", KindTransferIn = "transfer in", KindRefund = "refund";
        public static readonly string[] Kinds = { KindOut, KindIn, KindTransferOut, KindTransferIn, KindRefund };

        public string Kind = KindOut;
        public string Payee = "";
        public decimal Amount;              // always positive here
        public DateTime Date = Schedule.Today;
        public string Category = "";
        public string Memo = "";
        /// <summary>The picture chosen for it; null: chosen from the payee and category.</summary>
        public string Icon;
        /// <summary>For a payment to a card or loan: how much of it went to interest (0: none).</summary>
        public decimal Interest;
        /// <summary>The interest box was already filled in or cleared by you (so it isn't filled in with an estimate again).</summary>
        public bool InterestSet;
        /// <summary>Its sound already played, as the window closed.</summary>
        public bool SoundPlayed;
        /// <summary>Saved with the Repeats button: open how it repeats (or make it repeat) next.</summary>
        public bool OpenRepeat;
        public bool Cleared;
        public string OtherAccountId;
        /// <summary>The user said this repeats; a bill or income is set up from it after saving.</summary>
        public bool Repeats;

        public bool IsTransfer { get { return Kind == KindTransferOut || Kind == KindTransferIn; } }
        public decimal Signed { get { return (Kind == KindOut || Kind == KindTransferOut) ? -Amount : Amount; } }

        public static TxnDraft From(Budget b, Txn t)
        {
            var d = new TxnDraft
            {
                Payee = t.Payee, Amount = Math.Abs(t.Amount), Date = t.When, Category = t.Category ?? "",
                Memo = t.Memo ?? "", Cleared = t.Cleared, Icon = t.Icon
            };
            if (t.IsTransfer)
            {
                d.Kind = t.Amount < 0 ? KindTransferOut : KindTransferIn;
                var p = b.FindTxn(t.LinkId);
                d.OtherAccountId = p == null ? null : p.AccountId;
            }
            else if (t.Kind == TxnKinds.Refund) d.Kind = KindRefund;
            else d.Kind = t.Amount < 0 ? KindOut : KindIn;
            var paid = MoneyGrove.Interest.PaymentSide(b, t);
            var charge = paid == null ? null : MoneyGrove.Interest.ChargeFor(b, paid);
            if (charge != null) d.Interest = -charge.Amount;
            return d;
        }
    }

    public static class TxnEditor
    {
        /// <summary>The account money leaves, and the transaction it replaces there, for the overdraw check.</summary>
        public static OverdrawInfo Check(Budget b, Account account, TxnDraft d, Txn existing)
        {
            if (d.Kind == TxnDraft.KindTransferIn)
            {
                var from = b.FindAccount(d.OtherAccountId);
                Txn partner = existing == null ? null : b.FindTxn(existing.LinkId);
                return Ledger.CheckOverdraw(b, from, -d.Amount, partner != null && partner.AccountId == (from == null ? null : from.Id) ? partner : null, d.Date);
            }
            return Ledger.CheckOverdraw(b, account, d.Signed, existing, d.Date);
        }

        /// <summary>Puts the draft into the budget. For a transfer, the other side is kept in step when changeBoth is true.</summary>
        public static Txn Apply(Budget b, Account account, TxnDraft d, Txn existing, bool changeBoth)
        {
            Txn t = existing;
            if (t == null)
            {
                t = new Txn { AccountId = account.Id };
                b.Transactions.Add(t);
            }
            bool wasTransfer = t.IsTransfer;
            Txn partner = b.FindTxn(t.LinkId);

            if (d.Cleared && !t.Cleared) t.ClearedOn = Account.DateText(DateTime.Today);
            if (!d.Cleared) t.ClearedOn = null;
            t.Cleared = d.Cleared;
            t.Date = Account.DateText(d.Date.Date);
            t.Memo = (d.Memo ?? "").Trim();
            t.Icon = d.IsTransfer ? null : d.Icon;
            t.Amount = d.Signed;
            t.ChangedAt = Txn.Stamp();

            if (d.IsTransfer)
            {
                t.Kind = TxnKinds.Transfer;
                var other = b.FindAccount(d.OtherAccountId);
                if (wasTransfer && partner != null && !changeBoth)
                {
                    t.Payee = t.Amount < 0 ? S.TransferTo(other.Name) : S.TransferFrom(other.Name);
                }
                else
                {
                    if (partner != null && partner.AccountId != other.Id) { partner.Cleared = false; partner.ClearedOn = null; }
                    Ledger.MirrorTransfer(b, t, other);
                }
            }
            else
            {
                t.Kind = d.Kind == TxnDraft.KindRefund ? TxnKinds.Refund : (d.Signed < 0 ? TxnKinds.MoneyOut : TxnKinds.MoneyIn);
                t.Payee = (d.Payee ?? "").Trim();
                t.Category = Baskets.Ensure(b, d.Category);
                if (wasTransfer && partner != null)
                {
                    if (changeBoth) b.Transactions.Remove(partner);
                    else { partner.LinkId = null; partner.Kind = partner.Amount < 0 ? TxnKinds.MoneyOut : TxnKinds.MoneyIn; }
                }
                t.LinkId = null;
            }
            Interest.Sync(b, t, d.Interest);
            return t;
        }
    }

    public class TransactionDialog : DialogForm
    {
        /// <summary>What's wrong with the interest typed for a payment, or null when it's fine (empty is fine: none).</summary>
        public static string InterestProblem(string text, decimal payment)
        {
            if (string.IsNullOrWhiteSpace(text)) return null;
            decimal interest;
            if (!Money.TryParse(text, out interest) || interest < 0) return S.InterestBoxProblem;
            if (interest > payment) return S.InterestMoreThanPayment(payment);
            return null;
        }

        readonly ComboBox _kind = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly TextBox _payee = new TextBox();
        readonly ComboBox _other = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly TextBox _amount = new TextBox();
        readonly TextBox _interest = new TextBox();
        readonly DateBox _date = new DateBox {  };
        readonly ComboBox _category = new ComboBox { DropDownStyle = ComboBoxStyle.DropDown };
        readonly TextBox _memo = new TextBox();
        readonly CheckBox _cleared = new CheckBox { AutoSize = true };
        readonly ComboBox _happens = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        readonly bool _offerRepeat;
        readonly Label _otherLabel;

        readonly Budget _budget;
        readonly Account _account;
        readonly Txn _existing;
        readonly List<Account> _others;

        public TxnDraft Draft { get; private set; }
        PictureChooser _picture;
        /// <summary>The user chose "move money from another account first" at the overdraw prompt.</summary>
        public bool WantsMoveMoney;
        /// <summary>The user chose "go ahead" at the overdraw prompt.</summary>
        public bool AcceptedOverdraw;

        public TransactionDialog(Budget budget, Account account, Txn existing, TxnDraft draft, bool offerRepeat = false)
            : base(existing == null ? S.NewTransactionTitle(account.Name) : S.EditTransactionTitle(account.Name))
        {
            _offerRepeat = offerRepeat && existing == null;
            _budget = budget;
            _account = account;
            _existing = existing;
            _others = budget.OpenAccounts().Where(a => a.Id != account.Id).ToList();
            Draft = draft ?? (existing != null ? TxnDraft.From(budget, existing) : new TxnDraft());

            foreach (var k in TxnDraft.Kinds) _kind.Items.Add(S.DraftKindName(k, account));
            AddRow(S.KindLabel, _kind);
            AddRow(S.PayeeLabel, _payee);
            foreach (var a in _others) _other.Items.Add(a.Name);
            _otherLabel = AddRow(S.OtherAccountLabel, _other);
            AddRow(S.AmountLabel, _amount);
            // Paying a card or loan: how much of it went to interest (starts empty).
            AddRow(S.InterestBoxLabel, _interest);
            AddRow(S.DateLabel, _date);
            AddRow(S.CategoryLabel, _category);
            AddRow(S.MemoLabel, _memo);
            // A picture for it, for sighted users: only asked about when pictures are on.
            if (PicturesState.On)
                _picture = new PictureChooser(this, Draft.Icon, () => Icons.Guess(_payee.Text, _category.Text)
                    ?? (TxnDraft.Kinds[Math.Max(0, _kind.SelectedIndex)] == TxnDraft.KindIn ? Icons.In : TxnDraft.Kinds[Math.Max(0, _kind.SelectedIndex)] == TxnDraft.KindRefund ? IconArt.Refund : Icons.Out));
            _cleared.Text = S.ClearedCheck;
            AddWide(_cleared);
            // Changing a transaction: a way to its repeat settings (or to make it repeat).
            if (existing != null)
            {
                bool repeats = Schedule.RecurringOf(budget, existing) != null;
                var repeat = new Button { AutoSize = true, Text = repeats ? S.RepeatsButton : S.MakeRepeatButton, AccessibleDescription = repeats ? S.RepeatsButtonHelp : S.MakeRepeatButtonHelp };
                repeat.Click += (s, e) => { _openRepeat = true; Save(); if (DialogResult != DialogResult.OK) _openRepeat = false; };
                AddWide(repeat);
            }
            if (_offerRepeat)
            {
                _happens.Items.Add(S.HappensOnce);
                _happens.Items.Add(S.HappensRepeats);
                AddRow(S.HappensLabel, _happens);
            }

            var payees = new AutoCompleteStringCollection();
            payees.AddRange(Ledger.KnownPayees(budget).ToArray());
            _payee.AutoCompleteCustomSource = payees;
            _payee.AutoCompleteSource = AutoCompleteSource.CustomSource;
            _payee.AutoCompleteMode = AutoCompleteMode.Append;
            foreach (var c in Ledger.KnownCategories(budget)) _category.Items.Add(c);
            // No Windows auto-complete here: on an editable combo box it stops screen readers
            // from echoing typing and reading the text. Up and Down Arrow still go through the categories.

            // Fill in.
            _kind.SelectedIndex = Math.Max(0, Array.IndexOf(TxnDraft.Kinds, Draft.Kind));
            _payee.Text = Draft.IsTransfer ? "" : Draft.Payee;
            int oi = _others.FindIndex(a => a.Id == Draft.OtherAccountId);
            _other.SelectedIndex = oi >= 0 ? oi : (_others.Count > 0 ? 0 : -1);
            _amount.Text = Draft.Amount > 0 ? Money.ForEditing(Draft.Amount) : "";
            _interest.Text = Draft.Interest > 0 ? Money.ForEditing(Draft.Interest) : "";
            _date.Value = Draft.Date;
            _category.Text = Draft.Category;
            _memo.Text = Draft.Memo;
            _cleared.Checked = Draft.Cleared;
            if (_offerRepeat) _happens.SelectedIndex = Draft.Repeats ? 1 : 0;

            _kind.SelectedIndexChanged += (s, e) => UpdateFields();
            _date.ValueChanged += (s, e) => UpdateCleared();
            _other.SelectedIndexChanged += (s, e) => UpdateFields();
            _payee.Leave += (s, e) =>
            {
                if (_category.Text.Trim().Length == 0)
                {
                    var usual = Ledger.UsualCategory(_budget, _payee.Text);
                    if (usual != null) _category.Text = usual;
                }
            };
            UpdateFields();
            UpdateCleared();

            var ok = AddButton(S.SaveButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) => Save();
            // Start where it's most useful, set before the window opens so focus moves only once.
            ActiveControl = (existing == null && draft == null) ? (Control)_kind : _amount;
        }

        bool _openRepeat;

        string Kind { get { return TxnDraft.Kinds[Math.Max(0, _kind.SelectedIndex)]; } }

        void UpdateFields()
        {
            bool transfer = Kind == TxnDraft.KindTransferOut || Kind == TxnDraft.KindTransferIn;
            SetRowVisible(_payee, !transfer);
            SetRowVisible(_category, !transfer);
            SetRowVisible(_other, transfer);
            if (_picture != null) _picture.SetVisible(this, !transfer);
            _otherLabel.Text = Kind == TxnDraft.KindTransferIn ? S.FromAccountLabel : S.OtherAccountLabel;
            _other.AccessibleName = _otherLabel.Text.Replace("&", "").TrimEnd(':');
            var debt = DebtPaid;
            SetRowVisible(_interest, debt != null);
            decimal suggested = 0;
            if (debt != null && _existing == null && !Draft.InterestSet)
            {
                // A new payment to a card or loan with its rate (or monthly interest) set: fill in this month's estimate,
                // so interest isn't forgotten. Only while the box is empty or still shows what was filled in.
                suggested = Interest.Suggested(_budget, debt, _date.Value.Date);
                if (_interest.Text.Trim().Length == 0 || _interest.Text == _autoInterest)
                {
                    _autoInterest = suggested > 0 ? Money.ForEditing(suggested) : "";
                    _interest.Text = _autoInterest;
                }
            }
            if (debt != null) _interest.AccessibleDescription = S.InterestBoxHelp(debt, Interest.Estimate(_budget, debt), suggested > 0 && _interest.Text == _autoInterest);
        }

        /// <summary>The estimate last filled into the interest box (so changing the account can update it, but never what was typed).</summary>
        string _autoInterest = "";

        /// <summary>Something dated later hasn't happened, so it can't be cleared yet.</summary>
        bool DatedLater { get { return _date.Value.Date > Schedule.Today; } }

        void UpdateCleared()
        {
            bool later = DatedLater;
            if (later) _cleared.Checked = false;
            _cleared.Enabled = !later;
            _cleared.AccessibleDescription = later ? S.ClearedLaterHelp : null;
        }

        Account OtherAccount { get { return _other.SelectedIndex >= 0 && _other.SelectedIndex < _others.Count ? _others[_other.SelectedIndex] : null; } }

        /// <summary>The card or loan this pays, when it's a payment to one (so the interest box shows); otherwise null.</summary>
        Account DebtPaid
        {
            get
            {
                if (!Interest.IsPayment(_account, Kind, OtherAccount)) return null;
                return Kind == TxnDraft.KindTransferOut ? OtherAccount : _account;
            }
        }

        TxnDraft Read()
        {
            decimal amount;
            Money.TryParse(_amount.Text, out amount);
            var d = new TxnDraft
            {
                Kind = Kind, Payee = _payee.Text.Trim(), Amount = amount, Date = _date.Value.Date,
                Category = _category.Text.Trim(), Memo = _memo.Text.Trim(), Cleared = _cleared.Checked && !DatedLater, Icon = _picture == null ? Draft.Icon : _picture.Chosen,
                OtherAccountId = _other.SelectedIndex >= 0 && _other.SelectedIndex < _others.Count ? _others[_other.SelectedIndex].Id : null,
                Repeats = _offerRepeat && _happens.SelectedIndex == 1
            };
            decimal interest;
            if (DebtPaid != null && Money.TryParse(_interest.Text, out interest) && interest > 0) d.Interest = interest;
            d.InterestSet = DebtPaid != null;
            d.OpenRepeat = _openRepeat;
            return d;
        }

        void Save()
        {
            decimal amount;
            if (!Money.TryParse(_amount.Text, out amount) || amount == 0) { Ui.Problem(this, S.NeedAmount); _amount.Focus(); return; }
            var d = Read();
            if (d.IsTransfer && d.OtherAccountId == null) { Ui.Problem(this, _others.Count == 0 ? S.NoOtherAccounts : S.NeedOtherAccount); _kind.Focus(); return; }
            if (DebtPaid != null)
            {
                string problem = InterestProblem(_interest.Text, Math.Abs(amount));
                if (problem != null) { Ui.Problem(this, problem); _interest.Focus(); _interest.SelectAll(); return; }
            }
            Draft = d;

            var warn = TxnEditor.Check(_budget, _account, d, _existing);
            if (warn != null)
            {
                Sounds.Play(SoundId.Overdraw);
                int choice = ChoiceDialog.Ask(this, S.OverdrawTitle, S.OverdrawMessage(warn), S.OverdrawChoices, S.OverdrawDefault);
                switch (choice)
                {
                    case 0: AcceptedOverdraw = true; break;                 // go ahead
                    case 1: _amount.Focus(); _amount.SelectAll(); return;    // change the amount
                    case 2: WantsMoveMoney = true; DialogResult = DialogResult.Retry; return;
                    case 3: DialogResult = DialogResult.Cancel; return;      // wait, don't save
                    default: return;                                         // Escape: back to the form, nothing lost
                }
            }
            DialogResult = DialogResult.OK;
        }
    }
}
