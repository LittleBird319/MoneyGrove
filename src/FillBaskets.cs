// Money Grove - filling baskets (baskets style). Money goes into a basket only when it's put there: usually when
// income comes in, Money Grove asks what to do with it. Fill the baskets back up to their usual amounts (in your
// fill order, until the money runs out), choose how much goes in each yourself, or leave it out of baskets for now.

using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public class FillBasketsDialog : DialogForm
    {
        readonly Budget _b;
        readonly string _month;
        readonly decimal _available;
        readonly RadioButton _refill = new RadioButton { AutoSize = true };
        readonly RadioButton _choose = new RadioButton { AutoSize = true, Text = S.FillChooseChoice };
        readonly RadioButton _leave = new RadioButton { AutoSize = true, Text = S.FillLeaveChoice };
        readonly TextBox _planText = new TextBox { Multiline = true, ReadOnly = true, Height = 110, Width = RowLayout.FieldWidth, ScrollBars = ScrollBars.Vertical, TabStop = true };
        readonly List<KeyValuePair<string, TextBox>> _boxes = new List<KeyValuePair<string, TextBox>>();
        readonly List<KeyValuePair<string, decimal>> _plan;

        /// <summary>What to put in each basket, when the window closes with OK. Empty: leave it out of baskets.</summary>
        public List<KeyValuePair<string, decimal>> Amounts { get; private set; }

        /// <param name="available">Money ready to put in baskets (not in a basket, less safety buffers).</param>
        /// <param name="notInBasket">Money not in a basket, as the Baskets screen says it.</param>
        public FillBasketsDialog(Budget b, string heading, decimal available, decimal notInBasket, string month) : base(S.FillTitle)
        {
            _b = b;
            _month = month;
            _available = Math.Max(0, available);
            _plan = Baskets.FillPlan(b, _available, month);
            decimal planned = _plan.Sum(p => p.Value);

            bool ripening = Baskets.IsRipening(b, month);
            AddText(heading + " " + S.FillReady(notInBasket, _available)
                + (ripening && Baskets.RipeningTotal(b, month) > 0 ? " " + S.RipeningInAll(Baskets.RipeningTotal(b, month)) : ""));
            _refill.Text = ripening ? S.RipeChoice(planned, _plan.Count(p => p.Value > 0)) : S.FillRefillChoice(planned, _plan.Count(p => p.Value > 0));
            bool anyToFill = planned > 0;
            _refill.Enabled = anyToFill;
            AddWide(_refill);
            _planText.Text = S.FillPlanText(b, _plan, _available, month);
            _planText.AccessibleName = S.FillPlanName;
            AddRow(S.FillPlanLabel, _planText);
            AddWide(_choose);
            foreach (var c in Baskets.InFillOrder(b))
            {
                var p = _plan.FirstOrDefault(x => Baskets.NamesEqual(x.Key, c.Name));
                var box = new TextBox { Width = 120, Text = p.Value > 0 ? Money.ForEditing(p.Value) : "", AccessibleDescription = S.FillBoxHelp(b, c.Name, month) };
                AddRow(S.FillBoxLabel(b, c.Name, month), box);
                _boxes.Add(new KeyValuePair<string, TextBox>(c.Name, box));
            }
            AddWide(_leave);

            (anyToFill ? _refill : _available > 0 ? _choose : _leave).Checked = true;
            _refill.CheckedChanged += (s, e) => ShowParts();
            _choose.CheckedChanged += (s, e) => ShowParts();
            _leave.CheckedChanged += (s, e) => ShowParts();

            var ok = AddButton(S.OkButton, DialogResult.None);
            var cancel = AddButton(S.FillLaterButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) => Finish();
            ShowParts();
            ActiveControl = _refill.Checked ? (Control)_refill : _choose.Checked ? _choose : _leave;
        }

        void ShowParts()
        {
            SetRowVisible(_planText, _refill.Checked);
            foreach (var p in _boxes) SetRowVisible(p.Value, _choose.Checked);
            Relayout();
        }

        void Finish()
        {
            if (_leave.Checked) { Amounts = new List<KeyValuePair<string, decimal>>(); DialogResult = DialogResult.OK; return; }
            if (_refill.Checked) { Amounts = _plan.Where(p => p.Value > 0).ToList(); DialogResult = DialogResult.OK; return; }
            var list = new List<KeyValuePair<string, decimal>>();
            foreach (var p in _boxes)
            {
                string t = p.Value.Text.Trim();
                if (t.Length == 0) continue;
                decimal amount;
                if (!Money.TryParse(t, out amount) || amount < 0) { Ui.Problem(this, S.FillBadAmount(p.Key)); p.Value.Focus(); return; }
                if (amount > 0) list.Add(new KeyValuePair<string, decimal>(p.Key, amount));
            }
            decimal total = list.Sum(p => p.Value);
            if (total > _available)
            {
                Ui.Problem(this, S.FillTooMuch(total, _available));
                return;
            }
            Amounts = list;
            DialogResult = DialogResult.OK;
        }
    }
}
