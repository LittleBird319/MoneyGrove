using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    /// <summary>
    /// The review step before an import is applied: what the statement says, whether it adds up, how it was read,
    /// and one checkable line per transaction saying what will happen to it.
    /// </summary>
    public class ImportReviewDialog : DialogForm
    {
        readonly Budget _budget;
        readonly Account _account;
        readonly Func<bool, bool, Statement> _read;
        readonly Func<bool> _changeColumns;
        readonly Label _summary, _counts;
        bool _unsignedOut, _dayFirst;
        readonly CheckedListBox _list = new CheckedListBox { CheckOnClick = true, Height = 260, Width = 620, IntegralHeight = false, HorizontalScrollbar = true };
        List<ImportItem> _shown = new List<ImportItem>();
        bool _filling;

        public Statement Statement { get; private set; }
        public List<ImportItem> Items { get; private set; }
        public bool UnsignedIsOut { get { return _unsignedOut; } }
        public bool DayFirst { get { return _dayFirst; } }

        public ImportReviewDialog(Budget b, Account a, Func<bool, bool, Statement> read, Statement first, Func<bool> changeColumns = null) : base(S.ImportTitle(a.Name))
        {
            _budget = b; _account = a; _read = read; _changeColumns = changeColumns;
            Statement = first;
            _summary = AddText("");
            _unsignedOut = first.UnsignedIsOut;
            _dayFirst = first.DayFirst;
            _counts = AddText("");
            AddRow(S.ImportListLabel, _list);
            _list.ItemCheck += (s, e) => { if (!_filling && e.Index < _shown.Count) _shown[e.Index].Include = e.NewValue == CheckState.Checked; };

            // Money Grove works out how to read the file by itself. If something came out wrong, this fixes it in plain words.
            var wrong = AddButton(S.SomethingWrongButton, DialogResult.None);
            wrong.Click += (s, e) => SomethingWrong();
            var ok = AddButton(S.ImportButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) =>
            {
                if (!Items.Any(i => i.Include && i.Kind != ImportKind.AlreadyImported)) { Ui.Problem(this, S.ImportNothingChecked); return; }
                DialogResult = DialogResult.OK;
            };
            Fill();
            ActiveControl = _list;
        }

        void SomethingWrong()
        {
            var choices = new List<string>();
            var actions = new List<Func<bool>>();
            if (Statement.HasUnsigned) { choices.Add(S.WrongInOut); actions.Add(() => { _unsignedOut = !_unsignedOut; return true; }); }
            if (Statement.HasNumericDates) { choices.Add(S.WrongDates); actions.Add(() => { _dayFirst = !_dayFirst; return true; }); }
            if (_changeColumns != null) { choices.Add(S.WrongColumns); actions.Add(_changeColumns); }
            if (choices.Count == 0) { Ui.Info(this, S.WrongNothingToFix); return; }
            int i = ChoiceDialog.Ask(this, S.SomethingWrongTitle, S.SomethingWrongQuestion, choices, 0);
            if (i < 0) return;
            if (actions[i]()) Reread();
            _list.Focus();
        }

        void Reread()
        {
            try { Statement = _read(UnsignedIsOut, DayFirst); }
            catch (PdfReadException ex) { Ui.Problem(this, ex.Message); return; }
            Fill();
            Speech.Say(_summary.Text);
        }

        void Fill()
        {
            Items = Importer.Plan(_budget, _account, Statement);
            _summary.Text = S.ImportSummary(Statement, _account);
            _counts.Text = S.ImportCounts(Items);
            _filling = true;
            _list.BeginUpdate();
            _list.Items.Clear();
            _shown = Items.Where(i => i.Kind != ImportKind.AlreadyImported).ToList();
            foreach (var it in _shown) _list.Items.Add(S.ImportItemText(_budget, _account, it), it.Include);
            if (_shown.Count == 0) _list.Items.Add(S.ImportAllDone, false);
            _list.EndUpdate();
            if (_list.Items.Count > 0) _list.SelectedIndex = 0;
            _filling = false;
            Relayout();
        }
    }

    /// <summary>
    /// Which column of a CSV file holds what. Money Grove fills in its best guess from the headings and values;
    /// each choice lists the columns with an example from the file. Saved for the account.
    /// </summary>
    public class CsvColumnsDialog : DialogForm
    {
        readonly List<List<string>> _rows;
        readonly ComboBox _start = Combo();
        readonly ComboBox _date = Combo(), _desc = Combo(), _amount = Combo(), _out = Combo(), _in = Combo(), _type = Combo(), _memo = Combo(), _cat = Combo();
        readonly CheckBox _comma = new CheckBox { AutoSize = true };
        public CsvMap Map;

        static ComboBox Combo() { return new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Width = 420 }; }

        public CsvColumnsDialog(List<List<string>> rows, CsvMap guess) : base(S.CsvColumnsTitle)
        {
            _rows = rows;
            AddText(S.CsvColumnsIntro);
            for (int i = 1; i <= Math.Min(rows.Count, 25); i++) _start.Items.Add(S.CsvStartRow(i, i <= rows.Count ? rows[i - 1] : null));
            AddRow(S.CsvStartLabel, _start);
            AddRow(S.CsvDateLabel, _date);
            AddRow(S.CsvDescLabel, _desc);
            AddRow(S.CsvAmountLabel, _amount);
            AddRow(S.CsvOutLabel, _out);
            AddRow(S.CsvInLabel, _in);
            AddRow(S.CsvTypeLabel, _type);
            AddRow(S.CsvMemoLabel, _memo);
            AddRow(S.CsvCategoryLabel, _cat);
            _comma.Text = S.CsvCommaCheck;
            AddWide(_comma);
            _start.SelectedIndex = Math.Max(0, Math.Min(_start.Items.Count - 1, guess.HeaderRow + 1));
            FillColumns(guess);
            _comma.Checked = guess.CommaDecimal;
            _start.SelectedIndexChanged += (s, e) => FillColumns(Current());
            _amount.SelectedIndexChanged += (s, e) => UpdateRows();
            var ok = AddButton(S.OkButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) =>
            {
                var m = Current();
                if (m.Date < 0 || (m.Amount < 0 && m.Out < 0 && m.In < 0)) { Ui.Problem(this, S.CsvNeedColumns); _date.Focus(); return; }
                Map = m;
                DialogResult = DialogResult.OK;
            };
            ActiveControl = _date;
        }

        int Columns { get { return _rows.Count == 0 ? 0 : _rows.Max(r => r.Count); } }

        void FillColumns(CsvMap m)
        {
            int dataRow = _start.SelectedIndex;          // the row index where data starts
            var heads = dataRow > 0 ? _rows[dataRow - 1] : null;
            var example = dataRow < _rows.Count ? _rows[dataRow] : new List<string>();
            var names = new List<string> { S.CsvNone };
            for (int i = 0; i < Columns; i++)
                names.Add(S.CsvColumn(i + 1, heads != null && i < heads.Count ? heads[i] : null, i < example.Count ? example[i] : null));
            foreach (var pair in new[] { Tuple.Create(_date, m.Date), Tuple.Create(_desc, m.Description), Tuple.Create(_amount, m.Amount), Tuple.Create(_out, m.Out),
                                         Tuple.Create(_in, m.In), Tuple.Create(_type, m.Type), Tuple.Create(_memo, m.Memo), Tuple.Create(_cat, m.Category) })
            {
                pair.Item1.Items.Clear();
                pair.Item1.Items.AddRange(names.ToArray());
                pair.Item1.SelectedIndex = Math.Max(0, Math.Min(names.Count - 1, pair.Item2 + 1));
            }
            UpdateRows();
        }

        void UpdateRows()
        {
            bool oneColumn = _amount.SelectedIndex > 0;
            SetRowVisible(_out, !oneColumn);
            SetRowVisible(_in, !oneColumn);
        }

        CsvMap Current()
        {
            return new CsvMap
            {
                HeaderRow = _start.SelectedIndex - 1,
                Date = _date.SelectedIndex - 1, Description = _desc.SelectedIndex - 1, Amount = _amount.SelectedIndex - 1,
                Out = _amount.SelectedIndex > 0 ? -1 : _out.SelectedIndex - 1, In = _amount.SelectedIndex > 0 ? -1 : _in.SelectedIndex - 1,
                Type = _type.SelectedIndex - 1, Memo = _memo.SelectedIndex - 1, Category = _cat.SelectedIndex - 1, CommaDecimal = _comma.Checked
            };
        }
    }
}
