// Money Grove - dark colors, for people who find a bright screen hard to look at.
// By default Money Grove follows Windows: when Windows is set to dark for apps (Settings, Personalization, Colors),
// Money Grove's windows go dark too, and switch back when Windows does. It can also be set to always or never be dark.
// High contrast always wins: with a Windows high contrast theme on, the theme's own colors are used and nothing here applies.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace MoneyGrove
{
    public static class Theme
    {
        public const string FollowWindows = "", AlwaysDark = "dark", NeverDark = "light";

        /// <summary>The user's choice: FollowWindows, AlwaysDark or NeverDark.</summary>
        public static string Mode = FollowWindows;

        // Text on these backgrounds is well over 7 to 1; borders and the focus outline are over 3 to 1.
        public static readonly Color Back = Color.FromArgb(32, 32, 32);
        public static readonly Color Field = Color.FromArgb(18, 18, 18);
        public static readonly Color ButtonBack = Color.FromArgb(55, 55, 55);
        public static readonly Color Text = Color.FromArgb(240, 240, 240);
        public static readonly Color Border = Color.FromArgb(150, 150, 150);
        public static readonly Color Focus = Color.FromArgb(110, 180, 255);
        public static readonly Color MenuHover = Color.FromArgb(65, 65, 65);

        /// <summary>Whether Windows is set to dark for apps. False if it can't be told (older Windows, or not Windows).</summary>
        public static bool WindowsIsDark
        {
            get
            {
                try
                {
                    using (var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"))
                    {
                        var v = k == null ? null : k.GetValue("AppsUseLightTheme");
                        return v is int && (int)v == 0;
                    }
                }
                catch { return false; }
            }
        }

        public static bool HighContrast { get { return SystemInformation.HighContrast; } }

        /// <summary>Whether Money Grove is drawing in dark colors right now.</summary>
        public static bool IsDark
        {
            get
            {
                if (HighContrast) return false;
                if (Mode == AlwaysDark) return true;
                if (Mode == NeverDark) return false;
                return WindowsIsDark;
            }
        }

        static bool _listening;
        static bool _lastDark;

        /// <summary>Called when the colors change, so pictures can be drawn again.</summary>
        public static event Action Changed;

        /// <summary>Colors a window now and any controls added to it later; called from each window's constructor.</summary>
        public static void Attach(Form f)
        {
            if (!_listening)
            {
                _listening = true;
                _lastDark = IsDark;
                try { Microsoft.Win32.SystemEvents.UserPreferenceChanged += (s, e) => { if (e.Category == Microsoft.Win32.UserPreferenceCategory.General || e.Category == Microsoft.Win32.UserPreferenceCategory.Color) Refresh(); }; }
                catch { }
            }
            f.HandleCreated += (s, e) => { DarkTitleBar(f, IsDark); };
            f.ControlAdded += OnControlAdded;
            ApplyTo(f, IsDark);
        }

        /// <summary>Applies the current choice to every open window (after the setting changes, or Windows switches).</summary>
        public static void Refresh()
        {
            bool dark = IsDark;
            foreach (Form f in Application.OpenForms)
            {
                if (f.IsDisposed) continue;
                ApplyTo(f, dark);
                DarkTitleBar(f, dark);
                f.Invalidate(true);
            }
            if (dark != _lastDark) { _lastDark = dark; if (Changed != null) Changed(); }
        }

        static void OnControlAdded(object sender, ControlEventArgs e) { ApplyTo(e.Control, IsDark); }

        // The colors a control had before it was made dark, to put back when going light again.
        struct Original { public Color Back, Fore; public FlatStyle Flat; public bool HasFlat; public bool VisualBack; }
        static readonly Dictionary<Control, Original> _originals = new Dictionary<Control, Original>();

        public static void ApplyTo(Control c, bool dark)
        {
            if (c == null || c.IsDisposed) return;
            // The picture panel draws its own colors.
            if (c is GardenView) { c.Invalidate(); return; }
            if (!(c is Form))
            {
                c.ControlAdded -= OnControlAdded;
                c.ControlAdded += OnControlAdded;
            }
            if (dark) MakeDark(c); else MakeLight(c);
            foreach (Control child in c.Controls) ApplyTo(child, dark);
        }

        static void Remember(Control c)
        {
            if (_originals.ContainsKey(c)) return;
            var o = new Original { Back = c.BackColor, Fore = c.ForeColor };
            var b = c as ButtonBase;
            var combo = c as ComboBox;
            if (b != null) { o.Flat = b.FlatStyle; o.HasFlat = true; o.VisualBack = b.UseVisualStyleBackColor; }
            else if (combo != null) { o.Flat = combo.FlatStyle; o.HasFlat = true; }
            // Keep what was set explicitly; colors only inherited from the window are put back as "inherit".
            if (!IsSet(c, "BackColor")) o.Back = Color.Empty;
            if (!IsSet(c, "ForeColor")) o.Fore = Color.Empty;
            _originals[c] = o;
            c.Disposed += (s, e) => _originals.Remove(c);
        }

        static bool IsSet(Control c, string property)
        {
            try
            {
                var m = typeof(Control).GetMethod("ShouldSerialize" + property, System.Reflection.BindingFlags.Instance | System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Public);
                return m == null || (bool)m.Invoke(c, null);
            }
            catch { return true; }
        }

        static void MakeDark(Control c)
        {
            Remember(c);
            bool field = c is TextBoxBase || c is ListView || c is ListBox || c is ComboBox;
            c.BackColor = field ? Field : Back;
            c.ForeColor = Text;
            var b = c as Button;
            if (b != null)
            {
                b.FlatStyle = FlatStyle.Flat;
                b.UseVisualStyleBackColor = false;
                b.BackColor = ButtonBack;
                b.FlatAppearance.BorderColor = Border;
                b.FlatAppearance.BorderSize = 1;
                b.FlatAppearance.MouseOverBackColor = MenuHover;
                // A bright, thick outline shows which button has focus.
                b.Enter -= ButtonFocus; b.Enter += ButtonFocus;
                b.Leave -= ButtonUnfocus; b.Leave += ButtonUnfocus;
                if (b.Focused) ButtonFocus(b, EventArgs.Empty);
            }
            var cb = c as CheckBox;
            if (cb != null) { cb.FlatStyle = FlatStyle.Flat; cb.FlatAppearance.BorderColor = Border; }
            var rb = c as RadioButton;
            if (rb != null) rb.FlatStyle = FlatStyle.Flat;
            var combo = c as ComboBox;
            if (combo != null) combo.FlatStyle = FlatStyle.Flat;
            var page = c as TabPage;
            if (page != null) page.UseVisualStyleBackColor = false;
            var tabs = c as TabControl;
            if (tabs != null) { tabs.DrawMode = TabDrawMode.OwnerDrawFixed; tabs.DrawItem -= DrawTab; tabs.DrawItem += DrawTab; }
            var menu = c as MenuStrip;
            if (menu != null) { menu.Renderer = new ToolStripProfessionalRenderer(new DarkMenuColors()) { RoundedEdges = false }; ColorMenuItems(menu.Items, true); }
            DarkScrollBars(c, true);
        }

        static void MakeLight(Control c)
        {
            Original o;
            if (!_originals.TryGetValue(c, out o)) return;    // never made dark: nothing to undo
            c.BackColor = o.Back;
            c.ForeColor = o.Fore;
            var b = c as ButtonBase;
            if (b != null && o.HasFlat)
            {
                b.FlatStyle = o.Flat;
                b.UseVisualStyleBackColor = o.VisualBack;
                b.FlatAppearance.BorderSize = 1;
                var button = b as Button;
                if (button != null) { button.Enter -= ButtonFocus; button.Leave -= ButtonUnfocus; }
            }
            var combo = c as ComboBox;
            if (combo != null && o.HasFlat) combo.FlatStyle = o.Flat;
            var page = c as TabPage;
            if (page != null) page.UseVisualStyleBackColor = true;
            var tabs = c as TabControl;
            if (tabs != null) { tabs.DrawMode = TabDrawMode.Normal; tabs.DrawItem -= DrawTab; }
            var menu = c as MenuStrip;
            if (menu != null) { menu.RenderMode = ToolStripRenderMode.ManagerRenderMode; ColorMenuItems(menu.Items, false); }
            DarkScrollBars(c, false);
            _originals.Remove(c);
        }

        /// <summary>Dark tab headers: the chosen tab lighter, with a bright line under it when it has focus.</summary>
        static void DrawTab(object sender, DrawItemEventArgs e)
        {
            var tabs = (TabControl)sender;
            if (e.Index < 0 || e.Index >= tabs.TabPages.Count) return;
            bool chosen = e.Index == tabs.SelectedIndex;
            var r = e.Bounds;
            using (var back = new SolidBrush(chosen ? ButtonBack : Back)) e.Graphics.FillRectangle(back, r);
            using (var edge = new Pen(Border)) e.Graphics.DrawRectangle(edge, r.X, r.Y, r.Width - 1, r.Height - 1);
            TextRenderer.DrawText(e.Graphics, tabs.TabPages[e.Index].Text, tabs.Font, r, Text, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
            if (chosen && tabs.Focused)
                using (var focus = new Pen(Focus, 3)) e.Graphics.DrawLine(focus, r.X + 3, r.Bottom - 3, r.Right - 4, r.Bottom - 3);
        }

        static void ButtonFocus(object sender, EventArgs e)
        {
            var b = (Button)sender;
            if (!IsDark) return;
            b.FlatAppearance.BorderColor = Focus;
            b.FlatAppearance.BorderSize = 3;
        }

        static void ButtonUnfocus(object sender, EventArgs e)
        {
            var b = (Button)sender;
            b.FlatAppearance.BorderColor = Border;
            b.FlatAppearance.BorderSize = 1;
        }

        static void ColorMenuItems(ToolStripItemCollection items, bool dark)
        {
            foreach (ToolStripItem item in items)
            {
                item.ForeColor = dark ? Text : Color.Empty;
                item.BackColor = dark ? Back : Color.Empty;
                var m = item as ToolStripMenuItem;
                if (m == null) continue;
                m.DropDown.BackColor = dark ? Back : Color.Empty;
                ColorMenuItems(m.DropDownItems, dark);
            }
        }

        class DarkMenuColors : ProfessionalColorTable
        {
            public override Color MenuStripGradientBegin { get { return Back; } }
            public override Color MenuStripGradientEnd { get { return Back; } }
            public override Color ToolStripDropDownBackground { get { return Back; } }
            public override Color ImageMarginGradientBegin { get { return Back; } }
            public override Color ImageMarginGradientMiddle { get { return Back; } }
            public override Color ImageMarginGradientEnd { get { return Back; } }
            public override Color MenuItemSelected { get { return MenuHover; } }
            public override Color MenuItemSelectedGradientBegin { get { return MenuHover; } }
            public override Color MenuItemSelectedGradientEnd { get { return MenuHover; } }
            public override Color MenuItemPressedGradientBegin { get { return MenuHover; } }
            public override Color MenuItemPressedGradientMiddle { get { return MenuHover; } }
            public override Color MenuItemPressedGradientEnd { get { return MenuHover; } }
            public override Color MenuItemBorder { get { return Focus; } }
            public override Color MenuBorder { get { return Border; } }
            public override Color SeparatorDark { get { return Border; } }
            public override Color SeparatorLight { get { return Back; } }
            public override Color CheckBackground { get { return MenuHover; } }
            public override Color CheckSelectedBackground { get { return MenuHover; } }
            public override Color CheckPressedBackground { get { return MenuHover; } }
        }

        // ---- Windows parts that WinForms can't color: the title bar and scroll bars (Windows 10 from 2019, and Windows 11). ----

        static bool OnWindows { get { return Environment.OSVersion.Platform == PlatformID.Win32NT; } }

        [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);
        [DllImport("uxtheme.dll", CharSet = CharSet.Unicode)] static extern int SetWindowTheme(IntPtr hwnd, string app, string idList);
        [DllImport("user32.dll")] static extern IntPtr SendMessage(IntPtr hwnd, int msg, IntPtr w, IntPtr l);

        static void DarkTitleBar(Form f, bool dark)
        {
            if (!OnWindows || !f.IsHandleCreated) return;
            try
            {
                int on = dark ? 1 : 0;
                if (DwmSetWindowAttribute(f.Handle, 20, ref on, 4) != 0) DwmSetWindowAttribute(f.Handle, 19, ref on, 4);
            }
            catch { }
        }

        static void DarkScrollBars(Control c, bool dark)
        {
            if (!OnWindows) return;
            if (!(c is ListView || c is ListBox || c is TextBoxBase || c is ComboBox || c is ScrollableControl)) return;
            Action apply = () =>
            {
                try
                {
                    SetWindowTheme(c.Handle, dark ? "DarkMode_Explorer" : "Explorer", null);
                    if (c is ListView)
                    {
                        const int LVM_GETHEADER = 0x101F;
                        var header = SendMessage(c.Handle, LVM_GETHEADER, IntPtr.Zero, IntPtr.Zero);
                        if (header != IntPtr.Zero) SetWindowTheme(header, dark ? "DarkMode_ItemsView" : "ItemsView", null);
                    }
                    if (c is TextBoxBase || c is ComboBox) SetWindowTheme(c.Handle, dark ? "DarkMode_CFD" : null, null);
                }
                catch { }
            };
            if (c.IsHandleCreated) apply();
            else
            {
                EventHandler once = null;
                once = (s, e) => { c.HandleCreated -= once; if (IsDark == dark) apply(); };
                c.HandleCreated += once;
            }
        }
    }
}
