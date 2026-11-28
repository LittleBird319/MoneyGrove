using System;
using System.Collections.Generic;
using System.Drawing;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    /// <summary>
    /// The Reports screen: which report, which period (and the dates, or what to look for, when those apply),
    /// then the report itself as a table with column headings.
    /// </summary>
    public class ReportsView : UserControl
    {
        public readonly ComboBox ReportBox = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Width = 300 };
        public readonly ComboBox PeriodBox = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Width = 300 };
        public readonly DateBox From = new DateBox { Width = 300 };
        public readonly DateBox To = new DateBox { Width = 300 };
        public readonly TextBox Search = new TextBox { Width = 300 };
        public readonly ListView List = ListHelp.MakeList(S.ReportTableName);
        readonly Panel _top = new Panel { Dock = DockStyle.Top };
        readonly List<Tuple<Label, Control>> _rows = new List<Tuple<Label, Control>>();
        Budget _budget;
        bool _filling;

        public Report Current { get; private set; }
        public event Action Changed;

        public ReportsView()
        {
            Dock = DockStyle.Fill;
            foreach (var k in Reports.All) ReportBox.Items.Add(S.ReportName(k));
            foreach (var k in ReportPeriod.Kinds) PeriodBox.Items.Add(S.PeriodChoiceName(k));
            ReportBox.SelectedIndex = 0;
            PeriodBox.SelectedIndex = 0;
            AddRow(S.ReportLabel, ReportBox);
            AddRow(S.PeriodLabel, PeriodBox);
            AddRow(S.FromLabel, From);
            AddRow(S.ToLabel, To);
            AddRow(S.FindLabel, Search);
            List.Dock = DockStyle.Fill;
            Controls.Add(List);
            Controls.Add(_top);
            From.Value = Schedule.Today.AddMonths(-1);
            To.Value = Schedule.Today;
            ReportBox.SelectedIndexChanged += (s, e) => Refill();
            PeriodBox.SelectedIndexChanged += (s, e) => Refill();
            From.ValueChanged += (s, e) => Refill();
            To.ValueChanged += (s, e) => Refill();
            Search.TextChanged += (s, e) => Refill();
            Layout += (s, e) => Arrange();
        }

        void AddRow(string label, Control field)
        {
            var l = new Label { Text = label, AutoSize = true, UseMnemonic = true };
            field.AccessibleName = label.Replace("&", "").TrimEnd(':');
            _top.Controls.Add(l);
            _top.Controls.Add(field);
            _rows.Add(Tuple.Create(l, field));
        }

        string Kind { get { return Reports.All[Math.Max(0, ReportBox.SelectedIndex)]; } }
        string PeriodKind { get { return ReportPeriod.Kinds[Math.Max(0, PeriodBox.SelectedIndex)]; } }

        void Arrange()
        {
            bool custom = PeriodKind == ReportPeriod.Custom, find = Kind == Reports.Find, goals = Kind == Reports.GoalProgress;
            int y = 8, labelWidth = _rows.Max(r => r.Item1.PreferredWidth) + 12;
            foreach (var r in _rows)
            {
                bool show = r.Item2 == ReportBox || (r.Item2 == PeriodBox && !goals) || ((r.Item2 == From || r.Item2 == To) && custom && !goals) || (r.Item2 == Search && find);
                r.Item1.Visible = r.Item2.Visible = show;
                if (!show) continue;
                r.Item1.Location = new Point(8, y + 4);
                r.Item2.Location = new Point(8 + labelWidth, y);
                y += Math.Max(r.Item2.Height, r.Item1.Height) + 6;
            }
            _top.Height = y + 4;
        }

        public void Fill(Budget b)
        {
            _budget = b;
            Refill();
        }

        void Refill()
        {
            if (_budget == null || _filling) return;
            _filling = true;
            try
            {
                Arrange();
                var p = ReportPeriod.Make(PeriodKind, _budget, From.Value.Date, To.Value.Date);
                Current = Reports.Make(_budget, Kind, p, Search.Text);
                List.BeginUpdate();
                List.Items.Clear();
                List.Columns.Clear();
                foreach (var c in Current.Columns) List.Columns.Add(c, 120);
                if (Current.Columns.Count == 0) List.Columns.Add("", 300);
                if (Current.Rows.Count == 0)
                {
                    var item = new ListViewItem(Current.Empty ?? "");
                    for (int i = 1; i < List.Columns.Count; i++) item.SubItems.Add("");
                    List.Items.Add(item);
                }
                foreach (var row in Current.Rows)
                {
                    var item = new ListViewItem(row[0]);
                    for (int i = 1; i < row.Length; i++) item.SubItems.Add(row[i]);
                    List.Items.Add(item);
                }
                foreach (ColumnHeader c in List.Columns) c.Width = -2;   // fit the longer of heading and contents
                List.EndUpdate();
                if (List.Items.Count > 0) { List.Items[0].Selected = true; List.Items[0].Focused = true; }
            }
            finally { _filling = false; }
            if (Changed != null) Changed();
        }
    }
}
