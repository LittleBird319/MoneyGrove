// Money Grove - the windows for a budget's password: asking for it when a locked budget opens, and setting,
// changing or removing it (File, Password).

using System;
using System.Windows.Forms;

namespace MoneyGrove
{
    public static class PasswordUi
    {
        static TextBox PasswordBox() { return new TextBox { UseSystemPasswordChar = true, Width = 320 }; }

        /// <summary>Asks for the password to open a locked budget. Returns null for Cancel.</summary>
        public static string AskToOpen(IWin32Window owner, string fileName, bool wrong, string hint, bool canRemember, out bool remember)
        {
            remember = false;
            using (var d = new DialogForm(S.PasswordOpenTitle))
            {
                d.AddText(S.PasswordOpenText(fileName, wrong, hint));
                var box = PasswordBox();
                d.AddRow(S.PasswordLabel, box);
                var keep = new CheckBox { Text = S.RememberPasswordCheck, AutoSize = true, AccessibleDescription = S.RememberPasswordHelp };
                if (canRemember) d.AddWide(keep);
                var ok = d.AddButton(S.OpenButton, DialogResult.None);
                var cancel = d.AddButton(S.CancelButton, DialogResult.Cancel);
                d.AcceptButton = ok; d.CancelButton = cancel;
                ok.Click += (s, e) => { if (box.Text.Length == 0) { Ui.Problem(d, S.NeedPassword); box.Focus(); return; } d.DialogResult = DialogResult.OK; };
                d.ActiveControl = box;
                if (d.ShowDialog(owner) != DialogResult.OK) return null;
                remember = canRemember && keep.Checked;
                return box.Text;
            }
        }

        public class NewPassword
        {
            public string Current, Password, Hint;
            public bool Remember;
        }

        /// <summary>Setting a password, or changing one (askCurrent). Null for Cancel.</summary>
        public static NewPassword AskNew(IWin32Window owner, bool changing, string hint, bool remembered, Func<string, bool> currentIsRight)
        {
            using (var d = new DialogForm(changing ? S.PasswordChangeTitle : S.PasswordSetTitle))
            {
                d.AddText(S.PasswordSetIntro);
                TextBox current = null;
                if (changing) { current = PasswordBox(); d.AddRow(S.CurrentPasswordLabel, current); }
                var pw = PasswordBox();
                var again = PasswordBox();
                var hintBox = new TextBox { Width = 320, Text = hint ?? "", AccessibleDescription = S.HintHelp };
                d.AddRow(S.NewPasswordLabel, pw);
                d.AddRow(S.PasswordAgainLabel, again);
                d.AddRow(S.HintLabel, hintBox);
                var keep = new CheckBox { Text = S.RememberPasswordCheck, AutoSize = true, Checked = remembered, AccessibleDescription = S.RememberPasswordHelp };
                d.AddWide(keep);
                var ok = d.AddButton(changing ? S.ChangePasswordButton : S.SetPasswordButton, DialogResult.None);
                var cancel = d.AddButton(S.CancelButton, DialogResult.Cancel);
                d.AcceptButton = ok; d.CancelButton = cancel;
                ok.Click += (s, e) =>
                {
                    if (current != null && !currentIsRight(current.Text)) { Ui.Problem(d, S.WrongPassword); current.Focus(); current.SelectAll(); return; }
                    string problem = Problem(pw.Text, again.Text, hintBox.Text);
                    if (problem != null) { Ui.Problem(d, problem); pw.Focus(); pw.SelectAll(); return; }
                    d.DialogResult = DialogResult.OK;
                };
                d.ActiveControl = (Control)current ?? pw;
                if (d.ShowDialog(owner) != DialogResult.OK) return null;
                return new NewPassword { Current = current == null ? null : current.Text, Password = pw.Text, Hint = hintBox.Text.Trim(), Remember = keep.Checked };
            }
        }

        /// <summary>What's wrong with a new password, or null.</summary>
        public static string Problem(string password, string again, string hint)
        {
            if (string.IsNullOrEmpty(password)) return S.NeedPassword;
            if (password.Length < 4) return S.PasswordTooShort;
            if (password != again) return S.PasswordsDiffer;
            if (!string.IsNullOrWhiteSpace(hint) && hint.IndexOf(password, StringComparison.OrdinalIgnoreCase) >= 0) return S.HintHasPassword;
            return null;
        }

        /// <summary>Asks for the current password (to remove it, or remember it). Null for Cancel.</summary>
        public static string AskCurrent(IWin32Window owner, string title, string text, Func<string, bool> isRight)
        {
            using (var d = new DialogForm(title))
            {
                d.AddText(text);
                var box = PasswordBox();
                d.AddRow(S.CurrentPasswordLabel, box);
                var ok = d.AddButton(S.OkButton, DialogResult.None);
                var cancel = d.AddButton(S.CancelButton, DialogResult.Cancel);
                d.AcceptButton = ok; d.CancelButton = cancel;
                ok.Click += (s, e) => { if (!isRight(box.Text)) { Ui.Problem(d, S.WrongPassword); box.Focus(); box.SelectAll(); return; } d.DialogResult = DialogResult.OK; };
                d.ActiveControl = box;
                return d.ShowDialog(owner) == DialogResult.OK ? box.Text : null;
            }
        }
    }
}
