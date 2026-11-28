// Money Grove - building blocks for dialogs.
// Only standard Windows controls are used. Every field has a visible label with an Alt access key,
// placed just before it in tab order and also set as its accessible name, so screen readers name each field.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    /// <summary>
    /// The accessibility object for a window: no name of its own. JAWS already says a window's title
    /// once when the window opens; when the window also carried the title as its name, JAWS said it twice.
    /// </summary>
    public class QuietWindowAccessible : Control.ControlAccessibleObject
    {
        public QuietWindowAccessible(Control owner) : base(owner) { }
        public override string Name { get { return null; } set { } }
    }

    /// <summary>
    /// Lays out labeled fields top to bottom inside any container: labels on the left, fields on the right.
    /// Used by dialogs and by the pages of the setup window.
    /// </summary>
    public class RowLayout
    {
        public const int FieldWidth = 300;
        public const int TextWidth = 520;
        const int Gap = 8;

        class Row { public Label Label; public Control Field; public bool Wide; public bool Hidden; }
        readonly List<Row> _rows = new List<Row>();
        readonly Control _host;
        /// <summary>Called when a row is shown or hidden, so the owner can lay out again.</summary>
        public Action Changed;

        public RowLayout(Control host) { _host = host; }

        static string NoMnemonic(string s) { return s.Replace("&&", "\u0001").Replace("&", "").Replace("\u0001", "&"); }

        /// <summary>A labeled field. Returns the label so it can be renamed along with the field.</summary>
        public Label AddRow(string labelText, Control field)
        {
            var label = new Label { Text = labelText, AutoSize = true, UseMnemonic = true };
            field.AccessibleName = NoMnemonic(labelText).TrimEnd(':');
            if (field.Width < FieldWidth && !(field is CheckBox)) field.Width = FieldWidth;
            _host.Controls.Add(label);
            _host.Controls.Add(field);
            _rows.Add(new Row { Label = label, Field = field });
            return label;
        }

        /// <summary>A control that spans the whole width, such as a check box or a paragraph of text.</summary>
        public void AddWide(Control c)
        {
            _host.Controls.Add(c);
            _rows.Add(new Row { Field = c, Wide = true });
        }

        public Label AddText(string text)
        {
            var l = new Label { Text = text, AutoSize = false, UseMnemonic = false };
            AddWide(l);
            _texts.Add(l);
            return l;
        }

        readonly HashSet<Label> _texts = new HashSet<Label>();
        /// <summary>Is this label words at the top of the window (from AddText), not a field's label?</summary>
        public bool IsText(Label l) { return _texts.Contains(l); }

        public void SetRowVisible(Control field, bool visible)
        {
            foreach (var r in _rows) if (r.Field == field) r.Hidden = !visible;
            if (Changed != null) Changed();
        }

        /// <summary>The first field that can take focus, for when a page opens.</summary>
        public Control FirstFocusable()
        {
            foreach (var r in _rows)
            {
                if (r.Hidden) continue;
                var flow = r.Field as FlowLayoutPanel;
                if (flow != null)
                {
                    foreach (Control c in flow.Controls) { var rb = c as RadioButton; if (rb != null && rb.Checked) return rb; }
                    if (flow.Controls.Count > 0) return flow.Controls[0];
                    continue;
                }
                if (r.Field is Label || r.Field is QuestionText) continue;
                return r.Field;
            }
            return null;
        }

        /// <summary>Places every visible row starting at (left, top). Returns the right and bottom edges used.</summary>
        public Size Arrange(int left, int top)
        {
            var font = _host.Font;
            int labelCol = 0;
            foreach (var r in _rows)
                if (r.Label != null && !r.Hidden) labelCol = Math.Max(labelCol, r.Label.PreferredSize.Width);
            int y = top, right = left + TextWidth;
            foreach (var r in _rows)
            {
                r.Field.Visible = !r.Hidden;
                if (r.Label != null) r.Label.Visible = !r.Hidden;
                if (r.Hidden) continue;
                if (r.Wide)
                {
                    var group = r.Field as GroupBox;
                    if (group != null && group.Controls.Count > 0)
                    {
                        var inner = group.Controls[0];
                        inner.Location = new Point(10, font.Height + 8);
                        group.Size = new Size(Math.Max(TextWidth, inner.PreferredSize.Width + 20), inner.Location.Y + inner.PreferredSize.Height + 10);
                    }
                    var text = r.Field as Label;
                    if (text != null && !text.AutoSize)
                    {
                        var m = TextRenderer.MeasureText(text.Text, font, new Size(TextWidth, 0), TextFormatFlags.WordBreak);
                        text.Size = new Size(TextWidth, m.Height + 4);
                    }
                    var q = r.Field as QuestionText;
                    if (q != null)
                    {
                        var m = TextRenderer.MeasureText(q.Question, font, new Size(TextWidth, 0), TextFormatFlags.WordBreak);
                        q.Size = new Size(TextWidth, m.Height + 4);
                    }
                    r.Field.Location = new Point(left, y);
                    var size = r.Field.AutoSize ? r.Field.PreferredSize : r.Field.Size;
                    if (r.Field.AutoSize) r.Field.Size = size;
                    right = Math.Max(right, left + size.Width);
                    y += size.Height + Gap;
                }
                else
                {
                    int h = Math.Max(r.Field.Height, r.Label.PreferredSize.Height);
                    r.Label.Location = new Point(left, y + (h - r.Label.PreferredSize.Height) / 2);
                    r.Field.Location = new Point(left + labelCol + 12, y + (h - r.Field.Height) / 2);
                    right = Math.Max(right, r.Field.Right);
                    y += h + Gap;
                }
            }
            return new Size(right, y);
        }
    }

    public class DialogForm : Form
    {
        public const int FieldWidth = RowLayout.FieldWidth;
        public const int TextWidth = RowLayout.TextWidth;
        const int Gap = 8, Edge = 14;

        public readonly RowLayout Rows;
        readonly List<Button> _buttons = new List<Button>();

        public DialogForm(string title)
        {
            Text = title;
            Font = SystemFonts.MessageBoxFont;
            AutoScaleMode = AutoScaleMode.None;
            FormBorderStyle = FormBorderStyle.FixedDialog;
            StartPosition = FormStartPosition.CenterParent;
            MaximizeBox = false;
            MinimizeBox = false;
            ShowInTaskbar = false;
            Rows = new RowLayout(this);
            Rows.Changed = () => { if (IsHandleCreated) Relayout(); };
            Load += (s, e) => Relayout();
            Theme.Attach(this);
        }

        protected override AccessibleObject CreateAccessibilityInstance() { return new QuietWindowAccessible(this); }

        /// <summary>A typed date that can't be read stops the window closing with OK, and says why.</summary>
        protected override void OnFormClosing(FormClosingEventArgs e)
        {
            if (DialogResult == DialogResult.OK && !Ui.DatesOk(this, this)) { e.Cancel = true; DialogResult = DialogResult.None; return; }
            // The sound for what's about to happen plays now, while the window is still open: once it closes, the
            // screen reader starts reading where focus lands, and would talk over the sound.
            if (DialogResult == DialogResult.OK && SoundsOnOk != null && !PlayedOnOk)
            {
                foreach (var id in SoundsOnOk() ?? new SoundId[0]) { Sounds.Play(id); PlayedOnOk = true; }
            }
            base.OnFormClosing(e);
        }

        /// <summary>Sounds to play as the window closes with OK, before it goes away (see OnFormClosing).</summary>
        public Func<IEnumerable<SoundId>> SoundsOnOk;
        /// <summary>A sound was played as the window closed, so it isn't played again afterwards.</summary>
        public bool PlayedOnOk;

        public Label AddRow(string labelText, Control field) { return Rows.AddRow(labelText, field); }
        public void AddWide(Control c) { Rows.AddWide(c); }
        public Label AddText(string text) { return Rows.AddText(text); }
        public void SetRowVisible(Control field, bool visible) { Rows.SetRowVisible(field, visible); }

        public Button AddButton(string text, DialogResult result)
        {
            var b = new Button { Text = text, DialogResult = result, AutoSize = true, MinimumSize = new Size(90, 0) };
            Controls.Add(b);
            _buttons.Add(b);
            return b;
        }

        /// <summary>Places every visible row top to bottom, then the buttons at the bottom right.</summary>
        public void Relayout()
        {
            SuspendLayout();
            var end = Rows.Arrange(Edge, Edge);
            int right = end.Width, y = end.Height + Gap;
            int x = right, bh = 0;
            for (int i = _buttons.Count - 1; i >= 0; i--)
            {
                var b = _buttons[i];
                var sz = b.PreferredSize;
                b.Size = new Size(Math.Max(90, sz.Width), sz.Height);
                x -= b.Width;
                b.Location = new Point(x, y);
                x -= Gap;
                bh = Math.Max(bh, b.Height);
            }
            ClientSize = new Size(right + Edge, y + bh + Edge);
            ResumeLayout();
        }
    }

    /// <summary>
    /// A question with a list of choices (radio buttons), added to a RowLayout.
    /// The question is drawn on screen but given to screen readers only once, as the name of the group that
    /// holds the choices. In the setup window the page itself is that group, so no second group is made.
    /// </summary>
    public class ChoiceFields
    {
        readonly List<RadioButton> _radios = new List<RadioButton>();
        public readonly GroupBox Group;      // null when the caller supplies the group (setup pages)

        public ChoiceFields(RowLayout rows, string question, IList<string> choices, int defaultIndex, bool ownGroup)
        {
            rows.AddWide(new QuestionText(question));
            var flow = new FlowLayoutPanel { FlowDirection = FlowDirection.TopDown, AutoSize = true, AutoSizeMode = AutoSizeMode.GrowAndShrink, WrapContents = false };
            for (int i = 0; i < choices.Count; i++)
            {
                var r = new RadioButton { Text = choices[i], AutoSize = true, UseMnemonic = false, Checked = i == defaultIndex, Margin = new Padding(3) };
                _radios.Add(r);
                flow.Controls.Add(r);
            }
            if (_radios.Count > 0 && !_radios.Exists(r => r.Checked)) _radios[0].Checked = true;
            if (ownGroup)
            {
                Group = new GroupBox { Text = S.ChoicesGroup, AccessibleName = question };
                Group.Controls.Add(flow);
                rows.AddWide(Group);
            }
            else rows.AddWide(flow);
        }

        public int Choice { get { return _radios.FindIndex(r => r.Checked); } }
        public RadioButton Selected { get { return _radios.Find(r => r.Checked); } }
    }

    /// <summary>A question with choices in its own window. Returns the choice number, Cancelled or WentBack.</summary>
    public class ChoiceDialog : DialogForm
    {
        public const int Cancelled = -1;
        public const int WentBack = -2;
        readonly ChoiceFields _fields;
        public int Choice = Cancelled;

        public ChoiceDialog(string title, string question, IList<string> choices, int defaultIndex, bool showBack, string okText)
            : base(title)
        {
            _fields = new ChoiceFields(Rows, question, choices, defaultIndex, true);
            if (showBack)
            {
                var back = AddButton(S.BackButton, DialogResult.None);
                back.Click += (s, e) => { Choice = WentBack; DialogResult = DialogResult.Retry; };
            }
            var ok = AddButton(okText ?? S.OkButton, DialogResult.OK);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ok.Click += (s, e) => { Choice = _fields.Choice; };
            // Only move focus if Windows didn't already put it on the chosen answer; moving it again made JAWS repeat it.
            Shown += (s, e) => { var start = _fields.Selected; if (start != null && !start.Focused) start.Focus(); };
        }

        public static int Ask(IWin32Window owner, string title, string question, IList<string> choices, int defaultIndex, bool showBack = false, string okText = null)
        {
            using (var d = new ChoiceDialog(title, question, choices, defaultIndex, showBack, okText))
            {
                var r = d.ShowDialog(owner);
                if (d.Choice == WentBack) return WentBack;
                if (r != DialogResult.OK) return Cancelled;
                return d.Choice;
            }
        }
    }

    /// <summary>One page of the setup window.</summary>
    public class WizardPage
    {
        public string Title;                 // shown as the window title and the page heading
        public string GroupName;             // what screen readers hear on entering the page (defaults to Title)
        public Action<RowLayout> Build;
        public Func<Control> FocusOn;        // optional: the control to start on
        public Func<bool> Validate;          // optional: false keeps the page open
        public Func<WizardPage> Next;        // the next page, or null to finish
        public bool CanGoBack = true;
        public bool ForgetEarlierPages;      // after this page, Back can't go to the pages before it
        public string NextText;
    }

    /// <summary>
    /// Setup as one window whose pages change, instead of one window per step.
    /// Each page is a group whose name is its step and question, so JAWS says them once as focus moves in.
    /// </summary>
    public class WizardForm : Form
    {
        const int Edge = 14, Gap = 8;
        GroupBox _group;
        readonly Button _back = new Button { Text = S.BackButton, AutoSize = true, MinimumSize = new Size(90, 0) };
        readonly Button _next = new Button { Text = S.NextButton, AutoSize = true, MinimumSize = new Size(90, 0) };
        readonly Button _cancel = new Button { Text = S.CancelButton, AutoSize = true, MinimumSize = new Size(90, 0), DialogResult = DialogResult.Cancel };
        readonly Stack<WizardPage> _history = new Stack<WizardPage>();
        readonly string _suffix;
        WizardPage _page;
        RowLayout _rows;
        public bool Finished;

        public WizardForm(WizardPage first, string titleSuffix)
        {
            _suffix = titleSuffix;
            Font = SystemFonts.MessageBoxFont;
            AutoScaleMode = AutoScaleMode.None;
            FormBorderStyle = FormBorderStyle.FixedDialog;
            StartPosition = FormStartPosition.CenterParent;
            MaximizeBox = false;
            MinimizeBox = false;
            ShowInTaskbar = false;
            Controls.Add(_back);
            Controls.Add(_next);
            Controls.Add(_cancel);
            AcceptButton = _next;
            CancelButton = _cancel;
            _back.Click += (s, e) => GoBack();
            _next.Click += (s, e) => GoNext();
            Load += (s, e) => ShowPage(first, false);
            Theme.Attach(this);
        }

        protected override AccessibleObject CreateAccessibilityInstance() { return new QuietWindowAccessible(this); }

        void ShowPage(WizardPage page, bool moveFocus)
        {
            SuspendLayout();
            var old = _group;
            _page = page;
            _group = new GroupBox { Text = page.Title, AccessibleName = page.GroupName ?? page.Title, Location = new Point(Edge, Edge) };
            var inner = new Panel { Location = new Point(10, Font.Height + 10) };
            _group.Controls.Add(inner);
            _rows = new RowLayout(inner);
            _rows.Changed = () => { if (IsHandleCreated) Arrange(); };
            page.Build(_rows);
            // Put the page first in tab order, before the buttons.
            Controls.Add(_group);
            Controls.SetChildIndex(_group, 0);
            _group.TabIndex = 0;
            _back.TabIndex = 1; _next.TabIndex = 2; _cancel.TabIndex = 3;
            // The window title stays the same on every page. JAWS reads a window's title when the window comes into view
            // (and was reading it twice), so the step is said only through the page's name as focus moves onto it.
            Text = _suffix;
            _back.Enabled = _history.Count > 0 && page.CanGoBack;
            _next.Text = page.NextText ?? S.NextButton;
            Arrange();
            ResumeLayout();
            var target = (page.FocusOn != null ? page.FocusOn() : null) ?? _rows.FirstFocusable();
            // Move focus onto the new page BEFORE the old page is removed. Removing the control that had focus
            // first made Windows hand focus to the Home window for a moment, and JAWS read Home in between steps.
            if (target != null)
            {
                if (moveFocus && IsHandleCreated) target.Focus();
                else ActiveControl = target;
            }
            if (old != null) { Controls.Remove(old); old.Dispose(); }
        }

        void Arrange()
        {
            var inner = _group.Controls[0];
            var end = _rows.Arrange(0, 0);
            inner.Size = new Size(end.Width + 4, end.Height);
            _group.Size = new Size(inner.Right + 10, inner.Bottom + 8);
            int y = _group.Bottom + Gap * 2, x = _group.Right;
            foreach (var b in new[] { _cancel, _next, _back })
            {
                var sz = b.PreferredSize;
                b.Size = new Size(Math.Max(90, sz.Width), sz.Height);
                x -= b.Width;
                b.Location = new Point(x, y);
                x -= Gap;
            }
            ClientSize = new Size(_group.Right + Edge, _next.Bottom + Edge);
        }

        void GoNext()
        {
            if (!Ui.DatesOk(this, _group)) return;
            if (_page.Validate != null && !_page.Validate()) return;
            var next = _page.Next != null ? _page.Next() : null;
            if (next == null) { Finished = true; DialogResult = DialogResult.OK; return; }
            if (_page.ForgetEarlierPages) _history.Clear();
            else _history.Push(_page);
            ShowPage(next, true);
        }

        void GoBack()
        {
            if (_history.Count == 0) return;
            ShowPage(_history.Pop(), true);
        }
    }

    /// <summary>
    /// Text that is drawn on screen but is not a separate item for screen readers.
    /// Used where the same words are already the name of the control that gets focus,
    /// so JAWS doesn't read them twice.
    /// </summary>
    public class QuestionText : Control
    {
        public readonly string Question;

        public QuestionText(string question)
        {
            Question = question;
            TabStop = false;
            SetStyle(ControlStyles.Selectable, false);
            SetStyle(ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            TextRenderer.DrawText(e.Graphics, Question, Font, ClientRectangle, ForeColor, TextFormatFlags.WordBreak | TextFormatFlags.Left | TextFormatFlags.Top);
        }

        protected override AccessibleObject CreateAccessibilityInstance()
        {
            return new Silent(this);
        }

        class Silent : ControlAccessibleObject
        {
            public Silent(Control owner) : base(owner) { }
            public override string Name { get { return null; } set { } }
            public override AccessibleStates State { get { return AccessibleStates.Invisible; } }
        }
    }

    public static class Ui
    {
        public static void Info(IWin32Window owner, string text)
        {
            if (SelfVoicing.Active) { OwnMessage(owner, text, false, true); return; }
            MessageBox.Show(owner, text, S.AppName, MessageBoxButtons.OK, MessageBoxIcon.Information);
        }

        public static void Problem(IWin32Window owner, string text)
        {
            if (SelfVoicing.Active) { OwnMessage(owner, text, false, true); return; }
            MessageBox.Show(owner, text, S.AppName, MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }

        /// <summary>
        /// While Money Grove speaks for itself, messages are its own windows rather than Windows message boxes, so it
        /// can read them and follow focus in them. Returns true for OK or Yes.
        /// </summary>
        static bool OwnMessage(IWin32Window owner, string text, bool yesNo, bool defaultYes)
        {
            using (var d = new DialogForm(S.AppName))
            {
                d.AddText(text);
                var first = d.AddButton(yesNo ? S.YesButton : S.OkButton, yesNo ? DialogResult.Yes : DialogResult.OK);
                Button second = yesNo ? d.AddButton(S.NoButton, DialogResult.No) : null;
                d.AcceptButton = yesNo && !defaultYes ? second : first;
                d.CancelButton = yesNo ? second : first;
                d.ActiveControl = yesNo && !defaultYes ? second : first;
                var r = d.ShowDialog(owner);
                return r == DialogResult.OK || r == DialogResult.Yes;
            }
        }

        /// <summary>Checks every date field inside a window; shows a problem and goes to the first one that can't be read.</summary>
        public static bool DatesOk(IWin32Window owner, Control within)
        {
            foreach (var box in AllControls(within).OfType<DateBox>())
            {
                if (!box.Visible || !box.Enabled) continue;
                if (box.Commit()) continue;
                Problem(owner, S.DateProblem(box.Text));
                box.Focus();
                box.SelectAll();
                return false;
            }
            return true;
        }

        public static IEnumerable<Control> AllControls(Control c)
        {
            foreach (Control child in c.Controls)
            {
                yield return child;
                foreach (var g in AllControls(child)) yield return g;
            }
        }

        public static bool YesNo(IWin32Window owner, string text, bool defaultYes)
        {
            if (SelfVoicing.Active) return OwnMessage(owner, text, true, defaultYes);
            return MessageBox.Show(owner, text, S.AppName, MessageBoxButtons.YesNo, MessageBoxIcon.Question,
                defaultYes ? MessageBoxDefaultButton.Button1 : MessageBoxDefaultButton.Button2) == DialogResult.Yes;
        }
    }

    /// <summary>Help: plain text the user can arrow through, read-only.</summary>
    public class HelpForm : Form
    {
        public HelpForm(string text, string title = null)
        {
            Text = title ?? S.HelpTitle;
            Font = SystemFonts.MessageBoxFont;
            AutoScaleMode = AutoScaleMode.Dpi;
            StartPosition = FormStartPosition.CenterParent;
            ShowInTaskbar = false;
            Size = new Size(720, 560);
            KeyPreview = true;
            var box = new TextBox
            {
                Multiline = true, ReadOnly = true, ScrollBars = ScrollBars.Vertical, Dock = DockStyle.Fill,
                Text = text.Replace("\r\n", "\n").Replace("\n", "\r\n"), AccessibleName = title ?? S.HelpTitle,
                BackColor = SystemColors.Window, ForeColor = SystemColors.WindowText
            };
            var close = new Button { Text = S.CloseButton, Dock = DockStyle.Bottom, DialogResult = DialogResult.Cancel, Height = 32 };
            Controls.Add(box);
            Controls.Add(close);
            CancelButton = close;
            Theme.Attach(this);
            Shown += (s, e) => { box.Focus(); box.SelectionStart = 0; box.SelectionLength = 0; box.ScrollToCaret(); };
        }

        protected override AccessibleObject CreateAccessibilityInstance() { return new QuietWindowAccessible(this); }
    }
}
