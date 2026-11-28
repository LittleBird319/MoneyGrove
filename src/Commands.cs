// Money Grove - the list of every command and its key.
// The menus, the key handling and the shortcut list in help are all built from this one list,
// so the shortcut list can never fall out of date. (Changing keys in settings comes in a later stage.)

using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Windows.Forms;

namespace MoneyGrove
{
    public static class Areas
    {
        public const string Anywhere = "Anywhere";
        public const string Home = "Home screen";
        public const string Account = "Account screen";
        public const string Bills = "Bills and income screen";
        public const string Baskets = "Baskets screen";
        public const string Goals = "Goals screen";
        public const string Reports = "Reports screen";
    }

    public class Command
    {
        public string Id;
        public string MenuText;      // with & for the menu access key
        public string Help;          // what it does, in plain words
        public Keys Key;             // Keys.None when it has no shortcut
        public string Area = Areas.Anywhere;
        public Action Run;
        public Func<bool> Enabled = () => true;
        public ToolStripMenuItem MenuItem;

        public string KeyName { get { return Commands.KeyName(Key); } }
    }

    public class Commands
    {
        public readonly List<Command> All = new List<Command>();

        public Command Add(string id, string menuText, string help, Keys key, string area, Action run, Func<bool> enabled = null)
        {
            var c = new Command { Id = id, MenuText = menuText, Help = help, Key = key, Area = area, Run = run };
            if (enabled != null) c.Enabled = enabled;
            All.Add(c);
            return c;
        }

        public Command this[string id] { get { return All.First(c => c.Id == id); } }

        /// <summary>The command for a key on the current screen, if any.</summary>
        public Command Find(Keys key, string area)
        {
            if (key == Keys.None) return null;
            return All.FirstOrDefault(c => c.Key == key && c.Area == area && c.Enabled())
                ?? All.FirstOrDefault(c => c.Key == key && c.Area == Areas.Anywhere && c.Enabled());
        }

        public ToolStripMenuItem MenuItemFor(string id)
        {
            var c = this[id];
            var item = new ToolStripMenuItem(c.MenuText);
            if (c.Key != Keys.None) item.ShortcutKeyDisplayString = c.KeyName;
            item.Click += (s, e) => { if (c.Enabled()) c.Run(); };
            c.MenuItem = item;
            return item;
        }

        public void RefreshMenus()
        {
            foreach (var c in All) if (c.MenuItem != null) c.MenuItem.Enabled = c.Enabled();
        }

        public string ShortcutList(string currentArea)
        {
            var sb = new StringBuilder();
            var order = new List<string> { currentArea, Areas.Anywhere, Areas.Home, Areas.Account, Areas.Bills, Areas.Baskets, Areas.Goals }.Distinct();
            foreach (var area in order)
            {
                var keyed = All.Where(c => c.Area == area && c.Key != Keys.None).ToList();
                if (keyed.Count == 0) continue;
                sb.AppendLine(area == currentArea ? S.HelpKeysHere(area) : S.HelpKeysIn(area));
                foreach (var c in keyed) sb.AppendLine(c.KeyName + ": " + c.Help);
                sb.AppendLine();
            }
            return sb.ToString();
        }

        public static string KeyName(Keys k)
        {
            if (k == Keys.None) return "";
            var parts = new List<string>();
            if ((k & Keys.Control) != 0) parts.Add("Ctrl");
            if ((k & Keys.Alt) != 0) parts.Add("Alt");
            if ((k & Keys.Shift) != 0) parts.Add("Shift");
            Keys code = k & Keys.KeyCode;
            string name;
            switch (code)
            {
                case Keys.Return: name = "Enter"; break;
                case Keys.Escape: name = "Escape"; break;
                case Keys.Space: name = "Space"; break;
                case Keys.Delete: name = "Delete"; break;
                case Keys.Insert: name = "Insert"; break;
                case Keys.Oemcomma: name = "Comma"; break;
                default: name = code.ToString(); break;
            }
            parts.Add(name);
            return string.Join("+", parts);
        }
    }
}
