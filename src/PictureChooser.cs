// Money Grove - choosing a picture for a bill or a transaction: type what it's for and Money Grove finds the
// closest picture and says which it picked, or choose one from the list. Left alone, it's chosen from the name.

using System;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public class PictureChooser
    {
        readonly TextBox _find = new TextBox { AccessibleDescription = S.PictureFindHelp };
        readonly ComboBox _pick = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, AccessibleDescription = S.PictureListHelp };
        readonly string[] _ids = IconArt.Choosable.Select(p => p.Id).ToArray();
        readonly Func<string> _guess;
        bool _quiet;

        /// <param name="guess">The picture it would get from its name now, so the first choice can say which.</param>
        public PictureChooser(DialogForm form, string chosen, Func<string> guess)
        {
            _guess = guess;
            _pick.Items.Add(S.PictureAuto(_guess()));
            foreach (var id in _ids) _pick.Items.Add(S.IconName(id));
            int i = string.IsNullOrEmpty(chosen) ? -1 : Array.IndexOf(_ids, chosen);
            _pick.SelectedIndex = i < 0 ? 0 : i + 1;
            form.AddRow(S.PictureFindLabel, _find);
            form.AddRow(S.PictureListLabel, _pick);
            // Enter in the box finds a picture instead of saving the whole window.
            _find.KeyDown += (s, e) =>
            {
                if (e.KeyCode != Keys.Return || e.Modifiers != Keys.None) return;
                e.Handled = e.SuppressKeyPress = true;
                FindNow(true);
            };
            _find.Leave += (s, e) => FindNow(false);
            _pick.DropDown += (s, e) => RefreshAuto();
            _pick.Enter += (s, e) => RefreshAuto();
        }

        /// <summary>The picture chosen, or null when it's chosen from the name.</summary>
        public string Chosen { get { return _pick.SelectedIndex <= 0 ? null : _ids[_pick.SelectedIndex - 1]; } }

        /// <summary>Show or hide both rows (a transfer has its own picture).</summary>
        public void SetVisible(DialogForm form, bool visible)
        {
            form.SetRowVisible(_find, visible);
            form.SetRowVisible(_pick, visible);
        }

        /// <summary>Keeps the first choice saying which picture the name gives right now.</summary>
        public void RefreshAuto()
        {
            string text = S.PictureAuto(_guess());
            if ((string)_pick.Items[0] != text) _pick.Items[0] = text;
        }

        void FindNow(bool saySoAlways)
        {
            string typed = _find.Text.Trim();
            if (typed.Length == 0 || _quiet) return;
            string id = IconArt.Find(typed);
            if (id == null || Array.IndexOf(_ids, id) < 0)
            {
                if (saySoAlways) Speech.Say(S.PictureNotFound(typed), false);
                return;
            }
            int index = Array.IndexOf(_ids, id) + 1;
            bool changed = _pick.SelectedIndex != index;
            _pick.SelectedIndex = index;
            if (changed || saySoAlways) Speech.Say(S.PicturePicked(IconArt.Describe(id)), false);
        }
    }
}
