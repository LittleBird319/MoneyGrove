using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    /// <summary>
    /// The end-of-month offer: one form with the money that's free to move and, in the baskets style, what's left
    /// in the baskets. Keeping everything where it is is chosen to start with, so Done with no changes moves nothing.
    /// </summary>
    public class EndOfMonthDialog : DialogForm
    {
        public const int Keep = 0, ToGoal = 1, ToSavings = 2;

        readonly LeftoverFigures _f;
        readonly List<int> _options = new List<int>();     // what each "what to do" choice means

        readonly ComboBox _what1 = Combo(), _goal1 = Combo(), _savings1 = Combo();
        readonly TextBox _amount1 = new TextBox();
        readonly ComboBox _what2 = Combo(), _goal2 = Combo(), _savings2 = Combo();
        readonly CheckedListBox _baskets = new CheckedListBox { CheckOnClick = true, Height = 110, IntegralHeight = false };

        public int Choice1 = Keep, Choice2 = Keep;
        public LeftoverTarget Target1, Target2;
        public decimal Amount1;
        public List<KeyValuePair<string, decimal>> ChosenBaskets = new List<KeyValuePair<string, decimal>>();

        static ComboBox Combo() { return new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList }; }

        public EndOfMonthDialog(Budget b, LeftoverFigures f) : base(S.EomTitle(f.Month))
        {
            _f = f;
            _options.Add(Keep);
            if (f.Goals.Count > 0) _options.Add(ToGoal);
            if (f.SavingsAccounts.Count > 0) _options.Add(ToSavings);

            AddText(S.EomIntro(f.Month));
            bool freeSection = f.Free > 0;
            if (freeSection || f.SavedOnBills > 0) AddText(S.EomFreeText(f));
            if (freeSection)
            {
                Fill(_what1, false);
                AddRow(S.EomWhatLabel, _what1);
                AddRow(S.EomGoalLabel, _goal1);
                AddRow(S.EomSavingsLabel, _savings1);
                AddRow(S.EomAmountLabel, _amount1);
                _amount1.Text = Money.ForEditing(f.Free);
                _what1.SelectedIndexChanged += (s, e) => UpdateRows();
            }
            bool basketSection = f.BasketLeftovers.Count > 0;
            if (basketSection)
            {
                AddText(S.EomBasketsText(f));
                Fill(_what2, true);
                AddRow(S.EomBasketsWhatLabel, _what2);
                foreach (var kv in f.BasketLeftovers) _baskets.Items.Add(S.EomBasketItem(kv.Key, kv.Value), true);
                AddRow(S.EomWhichBasketsLabel, _baskets);
                AddRow(S.EomGoalLabel2, _goal2);
                AddRow(S.EomSavingsLabel2, _savings2);
                _what2.SelectedIndexChanged += (s, e) => UpdateRows();
            }
            foreach (var g in f.Goals) { _goal1.Items.Add(S.EomGoalItem(b, g)); _goal2.Items.Add(S.EomGoalItem(b, g)); }
            foreach (var a in f.SavingsAccounts) { _savings1.Items.Add(a.Name); _savings2.Items.Add(a.Name); }
            if (_goal1.Items.Count > 0) { _goal1.SelectedIndex = 0; _goal2.SelectedIndex = 0; }
            if (_savings1.Items.Count > 0) { _savings1.SelectedIndex = 0; _savings2.SelectedIndex = 0; }
            UpdateRows();

            var done = AddButton(S.EomDoneButton, DialogResult.None);
            var later = AddButton(S.EomLaterButton, DialogResult.Cancel);
            AcceptButton = done;
            CancelButton = later;
            done.Click += (s, e) => Finish();
            ActiveControl = freeSection ? (Control)_what1 : _what2;
        }

        void Fill(ComboBox c, bool baskets)
        {
            foreach (int o in _options) c.Items.Add(S.EomChoiceName(o, baskets));
            c.SelectedIndex = 0;
        }

        int Picked(ComboBox c) { return c.SelectedIndex < 0 ? Keep : _options[c.SelectedIndex]; }

        void UpdateRows()
        {
            int a = Picked(_what1), b = Picked(_what2);
            SetRowVisible(_goal1, a == ToGoal);
            SetRowVisible(_savings1, a == ToSavings);
            SetRowVisible(_amount1, a != Keep);
            SetRowVisible(_baskets, b != Keep);
            SetRowVisible(_goal2, b == ToGoal);
            SetRowVisible(_savings2, b == ToSavings);
        }

        LeftoverTarget TargetFrom(int choice, ComboBox goal, ComboBox savings)
        {
            if (choice == ToGoal) return new LeftoverTarget { Goal = _f.Goals[Math.Max(0, goal.SelectedIndex)] };
            if (choice == ToSavings) return new LeftoverTarget { Savings = _f.SavingsAccounts[Math.Max(0, savings.SelectedIndex)] };
            return null;
        }

        void Finish()
        {
            Choice1 = _f.Free > 0 ? Picked(_what1) : Keep;
            Choice2 = _f.BasketLeftovers.Count > 0 ? Picked(_what2) : Keep;
            if (Choice1 != Keep)
            {
                if (!Money.TryParse(_amount1.Text, out Amount1) || Amount1 <= 0) { Ui.Problem(this, S.NeedAmount); _amount1.Focus(); return; }
                if (Amount1 > _f.Free) { Ui.Problem(this, S.EomTooMuch(_f.Free)); _amount1.Focus(); return; }
                Target1 = TargetFrom(Choice1, _goal1, _savings1);
            }
            if (Choice2 != Keep)
            {
                ChosenBaskets = _f.BasketLeftovers.Where((kv, i) => _baskets.GetItemChecked(i)).ToList();
                if (ChosenBaskets.Count == 0) { Ui.Problem(this, S.EomNoBasketsChecked); _baskets.Focus(); return; }
                Target2 = TargetFrom(Choice2, _goal2, _savings2);
            }
            DialogResult = DialogResult.OK;
        }
    }
}
