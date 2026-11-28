// Money Grove - its own voice. When the screen reader misbehaves (or isn't there), Money Grove can speak for itself
// with a Windows voice: everything it would say, and everything a screen reader would read in its windows (the
// window that opens, the field you move to and its value, the row you arrow to, what you type, the menus).
//
// Speak with (Settings, Sounds and speech): the screen reader (the default), Money Grove's own voice, or its own
// voice whenever no screen reader is running. Ctrl+Alt+V switches between the screen reader and the own voice from
// anywhere, even in the middle of a form. Ctrl stops the voice; Ctrl+Alt+F says where you are again.
//
// The voice is a Windows voice, reached through SAPI: the classic voices and the newer ones Narrator uses.

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace MoneyGrove
{
    public static class VoiceModes
    {
        public const string ScreenReader = "", Own = "own", Auto = "auto";
        public static readonly string[] All = { ScreenReader, Own, Auto };
    }

    /// <summary>A Windows voice, through SAPI. Everything fails quietly where there's no SAPI (Money Grove carries on).</summary>
    public static class Voice
    {
        const string OneCore = @"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices";
        const int Async = 1, Purge = 2, PurgeOnly = 2;

        static object _voice;
        static bool _tried;
        static string _voiceName;
        static DateTime _messageAt = DateTime.MinValue;

        /// <summary>Everything spoken, for tests (the last 50).</summary>
        public static readonly List<string> Log = new List<string>();

        static object Engine()
        {
            if (_voice != null || _tried) return _voice;
            _tried = true;
            try
            {
                var t = Type.GetTypeFromProgID("SAPI.SpVoice");
                if (t != null) _voice = Activator.CreateInstance(t);
            }
            catch { _voice = null; }
            return _voice;
        }

        static object Call(object o, string name, params object[] args)
        {
            return o.GetType().InvokeMember(name, BindingFlags.InvokeMethod, null, o, args);
        }
        static object Get(object o, string name, params object[] args)
        {
            return o.GetType().InvokeMember(name, BindingFlags.GetProperty, null, o, args);
        }
        static void Set(object o, string name, object value)
        {
            o.GetType().InvokeMember(name, BindingFlags.SetProperty, null, o, new[] { value });
        }

        public static bool Available { get { return Engine() != null; } }

        /// <summary>The voice tokens: the classic SAPI voices, then the newer ones (as Narrator has them).</summary>
        static List<KeyValuePair<string, object>> _tokens;
        static DateTime _tokensAt;

        /// <summary>The voices, looked up at most once a minute (speaking happens on every key while typing).</summary>
        static List<KeyValuePair<string, object>> Tokens()
        {
            if (_tokens != null && (DateTime.Now - _tokensAt).TotalSeconds < 60) return _tokens;
            _tokens = FindTokens();
            _tokensAt = DateTime.Now;
            return _tokens;
        }

        static List<KeyValuePair<string, object>> FindTokens()
        {
            var list = new List<KeyValuePair<string, object>>();
            var v = Engine();
            if (v == null) return list;
            Action<object> addAll = tokens =>
            {
                int n = (int)Get(tokens, "Count");
                for (int i = 0; i < n; i++)
                {
                    var tok = Call(tokens, "Item", i);
                    string name = (string)Call(tok, "GetDescription", 0);
                    if (!list.Any(x => x.Key == name)) list.Add(new KeyValuePair<string, object>(name, tok));
                }
            };
            try { addAll(Call(v, "GetVoices", "", "")); } catch { }
            try
            {
                var catType = Type.GetTypeFromProgID("SAPI.SpObjectTokenCategory");
                if (catType != null)
                {
                    var cat = Activator.CreateInstance(catType);
                    Call(cat, "SetId", OneCore, false);
                    addAll(Call(cat, "EnumerateTokens", "", ""));
                }
            }
            catch { }
            return list;
        }

        /// <summary>The names of the voices on this computer.</summary>
        public static List<string> Names() { return Tokens().Select(t => t.Key).ToList(); }

        /// <summary>Uses the settings: which voice, how fast (-10 to 10) and how loud (0 to 100).</summary>
        public static void Apply(AppSettings app)
        {
            if (app == null) return;
            _wanted = app.VoiceName ?? "";
            _backup = app.BackupVoiceName ?? "";
            _wantedFailedAt = DateTime.MinValue;
            _usingBackup = false;
            var v = Engine();
            if (v == null) return;
            try
            {
                Set(v, "Rate", Math.Max(-10, Math.Min(10, app.VoiceRate)));
                Set(v, "Volume", Math.Max(0, Math.Min(100, app.VoiceVolume)));
            }
            catch { }
            _voiceName = null;
            _ui = System.Threading.SynchronizationContext.Current ?? _ui;
            Choose(false);
            if (IsOnline(_wanted)) StartNetCheck();
        }

        // ----- the backup voice -----

        static string _wanted = "", _backup = "";
        static bool _usingBackup;
        static DateTime _wantedFailedAt = DateTime.MinValue;
        static volatile bool _netUp = true;
        static System.Threading.Timer _netTimer;
        static System.Threading.SynchronizationContext _ui;

        /// <summary>Remembers the window thread, so a change found in the background can be announced on it.</summary>
        public static void KnowUiThread() { if (_ui == null) _ui = System.Threading.SynchronizationContext.Current; }

        /// <summary>Voices that need the internet say so in their names ("Microsoft Aria Online").</summary>
        public static bool IsOnline(string name) { return (name ?? "").IndexOf("Online", StringComparison.OrdinalIgnoreCase) >= 0; }

        /// <summary>
        /// Which voice to speak with: the chosen one, unless it's missing, needs the internet while it's down, or failed
        /// in the last minute; then the backup ("" is Windows' default voice).
        /// </summary>
        public static string Pick(string wanted, bool wantedExists, bool netUp, bool failedRecently, string backup)
        {
            if (string.IsNullOrEmpty(wanted)) return "";
            bool ok = wantedExists && !failedRecently && (!IsOnline(wanted) || netUp);
            return ok ? wanted : (backup ?? "");
        }

        /// <summary>Sets the voice to the one that should speak now; says so once when it changes to or from the backup.</summary>
        static bool Choose(bool announce)
        {
            var v = Engine();
            if (v == null) return false;
            bool said = false;
            var tokens = Tokens();
            bool exists = string.IsNullOrEmpty(_wanted) || tokens.Any(t => t.Key == _wanted);
            bool failed = (DateTime.Now - _wantedFailedAt).TotalSeconds < 60;
            string target = Pick(_wanted, exists, _netUp, failed, _backup);
            bool backup = !string.IsNullOrEmpty(_wanted) && target != _wanted;
            if (target != _voiceName)
            {
                try
                {
                    if (target.Length == 0)
                    {
                        var all = Call(v, "GetVoices", "", "");
                        if ((int)Get(all, "Count") > 0) Set(v, "Voice", Call(all, "Item", 0));
                    }
                    else
                    {
                        var tok = tokens.FirstOrDefault(t => t.Key == target);
                        if (tok.Value != null) Set(v, "Voice", tok.Value);
                    }
                    _voiceName = target;
                }
                catch { }
            }
            if (announce && backup != _usingBackup)
            {
                // A sound first, so the change is noticed even if the words are cut off by Ctrl or typing.
                Sounds.Play(backup ? SoundId.VoiceBackup : SoundId.VoiceBack);
                string notice = backup ? S.UsingBackupVoice(_wanted, !_netUp && IsOnline(_wanted)) : S.VoiceIsBack(_wanted);
                try { Call(v, "Speak", notice, Async | Purge); said = true; } catch { }
            }
            _usingBackup = backup;
            return said;
        }

        /// <summary>For an online voice: checks every half minute whether the internet can be reached.</summary>
        static void StartNetCheck()
        {
            if (_netTimer != null) return;
            _netTimer = new System.Threading.Timer(_ =>
            {
                bool up = false;
                try
                {
                    using (var c = new System.Net.Sockets.TcpClient())
                    {
                        var r = c.BeginConnect("speech.platform.bing.com", 443, null, null);
                        up = r.AsyncWaitHandle.WaitOne(3000) && c.Connected;
                    }
                }
                catch { up = false; }
                bool changed = up != _netUp;
                _netUp = up;
                // The moment it changes, while Money Grove's own voice is on: switch and say so straight away,
                // not only the next time something is spoken.
                if (changed && _ui != null && SelfVoicing.Active) _ui.Post(__ => Choose(true), null);
            }, null, 0, 30000);
        }

        /// <summary>Is the voice still talking?</summary>
        public static bool Speaking
        {
            get
            {
                var v = Engine();
                if (v == null) return false;
                try { return (int)Get(Get(v, "Status"), "RunningState") == 2; } catch { return false; }
            }
        }

        /// <summary>
        /// Says something. A message (something Money Grove tells you) cuts off whatever was being said when interrupt
        /// is true. Reading the screen (a field, a row) waits for a message that has only just started, so moving
        /// focus right after saving doesn't cut off "Saved".
        /// </summary>
        public static void Speak(string text, bool interrupt, bool message)
        {
            if (string.IsNullOrWhiteSpace(text)) return;
            lock (Log) { Log.Add(text); if (Log.Count > 50) Log.RemoveAt(0); }
            if (message) _messageAt = DateTime.Now;
            else if (interrupt && (DateTime.Now - _messageAt).TotalMilliseconds < 2500 && Speaking) interrupt = false;
            var v = Engine();
            if (v == null) return;
            if (Choose(true)) interrupt = false;   // the notice about the backup voice was just started: don't cut it off
            try { Call(v, "Speak", text, Async | (interrupt ? Purge : 0)); }
            catch
            {
                // The voice couldn't speak: try again with the backup voice, and give the chosen one a minute's rest.
                if (_voiceName == _wanted && !string.IsNullOrEmpty(_wanted))
                {
                    _wantedFailedAt = DateTime.Now;
                    Choose(true);
                    try { Call(v, "Speak", text, Async); } catch { }
                }
            }
        }

        public static void Stop()
        {
            var v = Engine();
            if (v == null) return;
            try { Call(v, "Speak", "", Async | PurgeOnly); } catch { }
        }
    }

    /// <summary>Is a screen reader running? (JAWS, NVDA or Narrator, or anything that tells Windows it's one.)</summary>
    public static class ScreenReaders
    {
        [DllImport("user32.dll")] static extern bool SystemParametersInfo(int action, int param, ref bool value, int ini);
        const int SPI_GETSCREENREADER = 0x0046;

        public static bool Running()
        {
            try
            {
                foreach (var name in new[] { "jfw", "nvda", "Narrator" })
                    if (Process.GetProcessesByName(name).Length > 0) return true;
            }
            catch { }
            try { bool on = false; if (SystemParametersInfo(SPI_GETSCREENREADER, 0, ref on, 0) && on) return true; } catch { }
            return false;
        }
    }

    /// <summary>
    /// Money Grove reading its own windows aloud, while its own voice is on. It watches which window and control have
    /// focus (and the row, choice or check box state within it) and says what changed, echoes typing, and reads menus.
    /// </summary>
    public static class SelfVoicing
    {
        static AppSettings _app;
        static Timer _timer;
        static int _ticks;
        static bool _screenReader = true;
        static bool _active;

        /// <summary>Is Money Grove speaking for itself right now?</summary>
        public static bool Active { get { return _active; } }

        /// <summary>For tests: turn it on without settings or a timer.</summary>
        public static void ForTests(bool on) { _active = on; }

        public static void Start(AppSettings app)
        {
            _app = app;
            _screenReader = ScreenReaders.Running();
            _active = Decide();
            Voice.Apply(app);
            Application.AddMessageFilter(new KeyWatcher());
            _timer = new Timer { Interval = 80 };
            _timer.Tick += (s, e) => Tick();
            _timer.Start();
        }

        static bool Decide()
        {
            if (_app == null) return _active;
            string mode = _app.VoiceMode ?? VoiceModes.ScreenReader;
            return mode == VoiceModes.Own || (mode == VoiceModes.Auto && !_screenReader);
        }

        /// <summary>After the settings change: on or off, with the new voice.</summary>
        public static void SettingsChanged()
        {
            Voice.Apply(_app);
            bool was = _active;
            _active = Decide();
            if (_active && !was) { Forget(); Voice.Speak(S.OwnVoiceOn, true, true); }
        }

        /// <summary>Ctrl+Alt+V: switch between the screen reader and Money Grove's own voice.</summary>
        public static void Toggle()
        {
            if (_app == null) return;
            bool turnOn = !_active;
            _app.VoiceMode = turnOn ? VoiceModes.Own : VoiceModes.ScreenReader;
            Storage.SaveAppSettings(_app);
            _active = turnOn;
            if (turnOn) { Forget(); Voice.Apply(_app); Voice.Speak(S.OwnVoiceOn, true, true); Later(SayFocus); }
            else { Voice.Stop(); Speech.Say(S.OwnVoiceOff); }
        }

        static void Later(Action a)
        {
            var f = Current();
            if (f != null && f.IsHandleCreated) f.BeginInvoke(a);
        }

        // ------------------------------------------------------------------ watching focus

        static Form _form;
        static Control _focus;
        static string _value, _group, _title;
        static ToolStripItem _menuItem;
        static bool _inMenu;

        static void Forget() { _form = null; _focus = null; _value = null; _group = null; _menuItem = null; }

        static void Tick()
        {
            Voice.KnowUiThread();
            // Every couple of seconds, in "when no screen reader" mode: has one started or stopped?
            if (++_ticks % 25 == 0 && _app != null && (_app.VoiceMode ?? "") == VoiceModes.Auto)
            {
                bool running = ScreenReaders.Running();
                if (running != _screenReader)
                {
                    _screenReader = running;
                    bool was = _active;
                    _active = Decide();
                    if (_active && !was) { Forget(); Voice.Speak(S.ScreenReaderGone, true, true); }
                    else if (!_active && was) { Voice.Stop(); Speech.Say(S.ScreenReaderBack); }
                }
            }
            if (!_active) return;
            try { Watch(); } catch { }
        }

        /// <summary>The window you're in: the active one, or the one holding the focus.</summary>
        static Form Current()
        {
            return Form.ActiveForm ?? Application.OpenForms.Cast<Form>().LastOrDefault(f => f.Visible && f.ContainsFocus);
        }

        static void Watch()
        {
            var form = Current();
            if (form == null) return;

            // Menus: the item you're on.
            var item = SelectedMenuItem(form);
            if (item != null)
            {
                if (item != _menuItem) { _menuItem = item; Voice.Speak(S.MenuItemSaid(item), true, false); }
                _inMenu = true;
                return;
            }
            if (_inMenu) { _inMenu = false; _menuItem = null; _focus = null; }   // menu closed: say where you are again

            string title = null;
            if (form != _form)
            {
                _form = form;
                _title = form.Text;
                _focus = null;
                _group = null;
                Voice.Speak(FormText(form), true, false);
            }
            else if (form.Text != _title)
            {
                // The same window showing another screen (Home, an account, Bills): say which, with the focus.
                _title = form.Text;
                title = StripApp(form.Text);
            }
            var c = Focused(form);
            if (c == null) { if (title != null) Voice.Speak(title, true, false); return; }
            if (title != null) _focus = null;
            if (c != _focus)
            {
                bool first = _focus == null && _value == null;
                _focus = c;
                _value = ValueOf(c);
                string group = GroupOf(c);
                string said = Describe(c);
                if (group != null && group != _group) said = group + ". " + said;
                if (title != null) said = title + ". " + said;
                _group = group;
                Voice.Speak(said, !first, false);
                return;
            }
            // Same control: has what's in it changed (the row, the choice, the check box)?
            string v = ValueOf(c);
            if (v != _value)
            {
                _value = v;
                if (!(c is TextBoxBase)) Voice.Speak(ChangeSaid(c), true, false);
            }
        }

        /// <summary>Says where you are again (Ctrl+Alt+F).</summary>
        public static void SayFocus()
        {
            var form = Current();
            if (form == null) return;
            var c = Focused(form);
            Voice.Speak(StripApp(form.Text) + (c == null ? "" : ". " + Describe(c)), true, false);
        }

        static Control Focused(Form form)
        {
            Control c = form.ActiveControl;
            while (c is ContainerControl && ((ContainerControl)c).ActiveControl != null) c = ((ContainerControl)c).ActiveControl;
            return c;
        }

        static string StripApp(string title)
        {
            string t = title ?? "";
            const string tail = " - Money Grove";
            return t.EndsWith(tail, StringComparison.Ordinal) ? t.Substring(0, t.Length - tail.Length) : t;
        }

        /// <summary>A window's title, and the words at its top (the question it asks, or its message).</summary>
        public static string FormText(Form form)
        {
            var parts = new List<string> { StripApp(form.Text) };
            foreach (var c in All(form))
            {
                if (!c.Visible) continue;
                if (c is QuestionText) parts.Add(((QuestionText)c).Question);
                else if (c is Label && !(c.Tag is string && (string)c.Tag == "field") && IsDialogText(form, (Label)c)) parts.Add(c.Text);
            }
            return string.Join(". ", parts.Where(p => !string.IsNullOrWhiteSpace(p)));
        }

        /// <summary>Words at the top of a dialog (from AddText), as opposed to a field's label.</summary>
        static bool IsDialogText(Form form, Label l)
        {
            var d = form as DialogForm;
            return d != null && d.Rows.IsText(l);
        }

        static IEnumerable<Control> All(Control p)
        {
            foreach (Control c in p.Controls) { yield return c; foreach (var x in All(c)) yield return x; }
        }

        static string GroupOf(Control c)
        {
            for (var p = c.Parent; p != null; p = p.Parent)
                if (p is GroupBox) return string.IsNullOrEmpty(p.AccessibleName) ? NoAmp(p.Text) : p.AccessibleName;
            return null;
        }

        static string NoAmp(string s) { return (s ?? "").Replace("&&", "\u0001").Replace("&", "").Replace("\u0001", "&"); }

        static string NameOf(Control c)
        {
            if (!string.IsNullOrEmpty(c.AccessibleName)) return c.AccessibleName;
            if (c is ButtonBase) return NoAmp(c.Text);
            return "";
        }

        /// <summary>What a control is, as a screen reader would say it: name, kind, value, state, then its help.</summary>
        public static string Describe(Control c)
        {
            string name = NameOf(c);
            string kind, value = "";
            if (c is CheckBox) { kind = S.RoleCheck; value = ((CheckBox)c).Checked ? S.StateChecked : S.StateNotChecked; }
            else if (c is RadioButton) { kind = S.RoleRadio; value = (((RadioButton)c).Checked ? S.StateChecked : S.StateNotChecked) + ", " + PositionAmong((RadioButton)c); }
            else if (c is ButtonBase) kind = S.RoleButton;
            else if (c is ComboBox) { var cb = (ComboBox)c; kind = S.RoleCombo; value = ComboSaid(cb); }
            else if (c is ListView) { kind = S.RoleList; value = ListSaid((ListView)c, true); }
            else if (c is ListBox) { var lb = (ListBox)c; kind = S.RoleList; value = lb.SelectedIndex < 0 ? S.NothingSelected : lb.Text + ", " + S.Of(lb.SelectedIndex + 1, lb.Items.Count); }
            else if (c is TabControl) { var tc = (TabControl)c; kind = S.RoleTab; value = tc.SelectedTab == null ? "" : tc.SelectedTab.Text + ", " + S.Of(tc.SelectedIndex + 1, tc.TabCount); }
            else if (c is TextBoxBase)
            {
                var tb = (TextBoxBase)c;
                bool readOnly = tb.ReadOnly;
                kind = readOnly ? S.RoleReadOnly : S.RoleEdit;
                if (tb is TextBox && ((TextBox)tb).UseSystemPasswordChar) value = S.PasswordField;
                else if (tb.Multiline && readOnly) value = LineAt(tb);
                else value = tb.Text.Length == 0 ? S.Blank : tb.Text;
            }
            else kind = "";
            if (!c.Enabled) value = (value.Length > 0 ? value + ", " : "") + S.StateUnavailable;
            var parts = new[] { name, kind, value, c.AccessibleDescription }.Where(p => !string.IsNullOrWhiteSpace(p));
            return string.Join(", ", parts);
        }

        static string PositionAmong(RadioButton r)
        {
            var all = r.Parent == null ? new List<RadioButton> { r } : r.Parent.Controls.OfType<RadioButton>().ToList();
            return S.Of(all.IndexOf(r) + 1, all.Count);
        }

        static string ComboSaid(ComboBox cb)
        {
            string text = cb.Text;
            if (cb.SelectedIndex >= 0) return text + ", " + S.Of(cb.SelectedIndex + 1, cb.Items.Count);
            return text.Length == 0 ? S.Blank : text;
        }

        static ListViewItem FocusedItem(ListView lv)
        {
            return lv.FocusedItem ?? (lv.SelectedItems.Count > 0 ? lv.SelectedItems[0] : null);
        }

        /// <summary>The row you're on: all its columns, its place in the list, and (when it changes) its group.</summary>
        static string ListSaid(ListView lv, bool withGroup)
        {
            if (lv.Items.Count == 0) return S.ListEmpty;
            var it = FocusedItem(lv);
            if (it == null) return S.Of(0, lv.Items.Count) == "" ? "" : S.NothingSelected + ", " + S.ItemsCount(lv.Items.Count);
            var cols = new List<string>();
            foreach (ListViewItem.ListViewSubItem sub in it.SubItems) if (!string.IsNullOrWhiteSpace(sub.Text)) cols.Add(sub.Text);
            string said = string.Join(", ", cols);
            if (lv.CheckBoxes) said += ", " + (it.Checked ? S.StateChecked : S.StateNotChecked);
            said += ", " + S.Of(it.Index + 1, lv.Items.Count);
            if (withGroup && it.Group != null) said = it.Group.Header + ". " + said;
            return said;
        }

        static string _lastListGroup;

        /// <summary>What to say when the value changes in the same control (a new row, choice or state).</summary>
        static string ChangeSaid(Control c)
        {
            if (c is CheckBox) return ((CheckBox)c).Checked ? S.StateChecked : S.StateNotChecked;
            if (c is RadioButton) return ((RadioButton)c).Checked ? S.StateChecked : S.StateNotChecked;
            if (c is ComboBox) return ComboSaid((ComboBox)c);
            if (c is ListView)
            {
                var lv = (ListView)c;
                var it = FocusedItem(lv);
                string g = it == null || it.Group == null ? null : it.Group.Header;
                bool newGroup = g != null && g != _lastListGroup;
                _lastListGroup = g;
                return ListSaid(lv, newGroup);
            }
            if (c is TabControl || c is ListBox) return Describe(c);
            return ValueOf(c);
        }

        static string ValueOf(Control c)
        {
            if (c is CheckBox) return ((CheckBox)c).Checked.ToString();
            if (c is RadioButton) return ((RadioButton)c).Checked.ToString();
            if (c is ComboBox) return ((ComboBox)c).SelectedIndex + "|" + c.Text;
            if (c is ListView)
            {
                var lv = (ListView)c;
                var it = FocusedItem(lv);
                return it == null ? "-" : it.Index + "|" + it.Text + "|" + it.Checked + "|" + lv.Items.Count;
            }
            if (c is ListBox) return ((ListBox)c).SelectedIndex.ToString();
            if (c is TabControl) return ((TabControl)c).SelectedIndex.ToString();
            if (c is TextBoxBase) return c.Text;
            return "";
        }

        static string LineAt(TextBoxBase tb)
        {
            if (tb.Text.Length == 0) return S.Blank;
            int line = tb.GetLineFromCharIndex(tb.SelectionStart);
            var lines = tb.Lines;
            return line >= 0 && line < lines.Length ? (lines[line].Trim().Length == 0 ? S.Blank : lines[line]) : "";
        }

        // ------------------------------------------------------------------ menus

        static ToolStripItem SelectedMenuItem(Form form)
        {
            var strip = form.MainMenuStrip;
            if (strip == null) return null;
            ToolStripItem found = null;
            foreach (ToolStripItem top in strip.Items)
            {
                var mi = top as ToolStripMenuItem;
                if (mi == null) continue;
                if (mi.DropDown.Visible)
                {
                    var inner = SelectedIn(mi);
                    if (inner != null) return inner;
                    if (mi.Selected) found = mi;
                }
                else if (mi.Selected && (strip.Focused || mi.Pressed || strip.ContainsFocus)) found = mi;
            }
            return found;
        }

        static ToolStripItem SelectedIn(ToolStripMenuItem parent)
        {
            foreach (ToolStripItem it in parent.DropDownItems)
            {
                var mi = it as ToolStripMenuItem;
                if (mi != null && mi.DropDown.Visible)
                {
                    var inner = SelectedIn(mi);
                    if (inner != null) return inner;
                }
                if (it.Selected && it.Available) return it;
            }
            return null;
        }

        // ------------------------------------------------------------------ keys: echo, stop, switch

        const int WM_KEYDOWN = 0x100, WM_SYSKEYDOWN = 0x104, WM_CHAR = 0x102;

        class KeyWatcher : IMessageFilter
        {
            public bool PreFilterMessage(ref Message m)
            {
                if (m.Msg != WM_KEYDOWN && m.Msg != WM_SYSKEYDOWN && m.Msg != WM_CHAR) return false;
                try
                {
                    if (m.Msg == WM_CHAR) { if (_active) EchoChar((char)(long)m.WParam, Control.FromChildHandle(m.HWnd)); return false; }
                    var key = (Keys)(int)(long)m.WParam & Keys.KeyCode;
                    var mods = Control.ModifierKeys;
                    if (mods == (Keys.Control | Keys.Alt) && key == Keys.V) { Toggle(); return true; }
                    if (!_active) return false;
                    if (mods == (Keys.Control | Keys.Alt) && key == Keys.F) { SayFocus(); return true; }
                    if (key == Keys.ControlKey) { Voice.Stop(); return false; }
                    var c = Control.FromChildHandle(m.HWnd);
                    var tb = c as TextBoxBase ?? (c != null ? c.Parent as TextBoxBase : null);
                    if (tb != null && mods == Keys.None) Caret(key, tb);
                }
                catch { }
                return false;
            }
        }

        static void EchoChar(char ch, Control c)
        {
            if (!(c is TextBoxBase) && !(c is ComboBox) && !(c != null && c.Parent is ComboBox)) return;
            if (ch < ' ') return;   // Enter, Backspace and the like are said elsewhere (or not at all)
            Voice.Speak(IsPassword(c) ? S.StarSaid : S.CharSaid(ch), true, false);
            _value = null;          // the text changed: don't treat it as a new value later
            if (c != null) { var top = c.Parent is ComboBox ? c.Parent : c; _value = ValueOf(top); }
        }

        /// <summary>Moving in a text box: the letter or line you land on; Backspace: the letter removed.</summary>
        static bool IsPassword(Control c) { var t = c as TextBox; return t != null && (t.UseSystemPasswordChar || t.PasswordChar != '\0'); }

        static void Caret(Keys key, TextBoxBase tb)
        {
            if (IsPassword(tb)) { if (key == Keys.Back) Voice.Speak(S.DeletedSaid(S.StarSaid), true, false); return; }   // never say a password
            if (key == Keys.Back)
            {
                int at = tb.SelectionStart;
                if (tb.SelectionLength > 0) Voice.Speak(S.DeletedSaid(tb.SelectedText), true, false);
                else if (at > 0) Voice.Speak(S.DeletedSaid(tb.Text.Substring(at - 1, 1)), true, false);
                return;
            }
            bool lineMove = tb.Multiline && (key == Keys.Up || key == Keys.Down || key == Keys.PageUp || key == Keys.PageDown);
            bool charMove = key == Keys.Left || key == Keys.Right || key == Keys.Home || key == Keys.End || key == Keys.Delete;
            if (!lineMove && !charMove) return;
            tb.BeginInvoke((Action)(() =>
            {
                if (lineMove) { Voice.Speak(LineAt(tb), true, false); return; }
                int at = tb.SelectionStart;
                Voice.Speak(at >= tb.Text.Length ? S.Blank : S.CharSaid(tb.Text[at]), true, false);
                _value = ValueOf(tb);
            }));
        }
    }
}
