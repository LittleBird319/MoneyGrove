// Money Grove - View, Columns: which columns the account screen shows, and in what order.
// A list of every column with a check box: Space shows or hides one, and Move up and Move down
// (or Alt+Up and Alt+Down in the list) change the order. The first column is the one read first.

using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public class ColumnsDialog : DialogForm
    {
        readonly CheckedListBox _list = new CheckedListBox { CheckOnClick = true, IntegralHeight = false, Height = 190, Width = RowLayout.FieldWidth, AccessibleDescription = S.ColumnsListHelp };
        readonly List<string> _ids = new List<string>();

        /// <summary>The columns chosen, in order.</summary>
        public List<string> Columns { get; private set; }

        public ColumnsDialog(List<string> chosen) : base(S.ColumnsTitle)
        {
            AddText(S.ColumnsIntro);
            Fill(chosen);
            AddRow(S.ColumnsListLabel, _list);
            var up = new Button { Text = S.ColumnsUp, AutoSize = true };
            var down = new Button { Text = S.ColumnsDown, AutoSize = true };
            var reset = new Button { Text = S.ColumnsDefault, AutoSize = true, AccessibleDescription = S.ColumnsDefaultHelp };
            up.Click += (s, e) => Move(-1, true);
            down.Click += (s, e) => Move(1, true);
            reset.Click += (s, e) => { Fill(RegisterColumns.Default.ToList()); _list.Focus(); Speech.Say(S.ColumnsBackToDefault); };
            AddWide(up);
            AddWide(down);
            AddWide(reset);
            _list.KeyDown += (s, e) =>
            {
                if (e.Alt && (e.KeyCode == Keys.Up || e.KeyCode == Keys.Down))
                {
                    e.Handled = e.SuppressKeyPress = true;
                    Move(e.KeyCode == Keys.Up ? -1 : 1, false);
                }
            };
            var ok = AddButton(S.OkButton, DialogResult.OK);
            AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            FormClosing += (s, e) =>
            {
                if (DialogResult != DialogResult.OK) return;
                var cols = Enumerable.Range(0, _ids.Count).Where(i => _list.GetItemChecked(i)).Select(i => _ids[i]).ToList();
                if (cols.Count == 0)
                {
                    Ui.Problem(this, S.ColumnsNeedOne);
                    e.Cancel = true;
                    _list.Focus();
                    return;
                }
                Columns = cols;
            };
            ActiveControl = _list;
        }

        void Fill(List<string> chosen)
        {
            _ids.Clear();
            _ids.AddRange(chosen);
            _ids.AddRange(RegisterColumns.All.Where(c => !chosen.Contains(c)));
            _list.Items.Clear();
            for (int i = 0; i < _ids.Count; i++) _list.Items.Add(S.RegisterColumnName(_ids[i]), chosen.Contains(_ids[i]));
            if (_list.Items.Count > 0) _list.SelectedIndex = 0;
        }

        void Move(int direction, bool fromButton)
        {
            int i = _list.SelectedIndex;
            int j = i + direction;
            if (i < 0) return;
            if (j < 0 || j >= _ids.Count) { Speech.Say(direction < 0 ? S.ColumnsAlreadyFirst : S.ColumnsAlreadyLast); return; }
            bool ci = _list.GetItemChecked(i), cj = _list.GetItemChecked(j);
            var id = _ids[i]; _ids[i] = _ids[j]; _ids[j] = id;
            _list.Items[i] = S.RegisterColumnName(_ids[i]);
            _list.Items[j] = S.RegisterColumnName(_ids[j]);
            _list.SetItemChecked(i, cj);
            _list.SetItemChecked(j, ci);
            _list.SelectedIndex = j;
            if (fromButton) _list.Focus();
            Speech.Say(S.ColumnsMoved(S.RegisterColumnName(id), j + 1, _ids.Count), false);
        }
    }
}
