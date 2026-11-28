// Money Grove - quick settings: speech and sounds (Ctrl+Alt+S) and pictures (Ctrl+Alt+P), from anywhere.
// Unlike the full Settings window, each change takes effect the moment it's made, so it can be heard or seen
// straight away. Close keeps the changes; Cancel (or Escape) puts everything back the way it was.

using System;
using System.Collections.Generic;
using System.Windows.Forms;

namespace MoneyGrove
{
    public class QuickSettingsDialog : DialogForm
    {
        public const string SoundsAndSpeech = "sounds", Pictures = "pictures";

        readonly AppSettings _app;
        readonly AppSettings _before;
        readonly Action _applied;
        bool _loading = true;

        /// <param name="applied">Called after every change, to save the settings and bring the window up to date.</param>
        public QuickSettingsDialog(AppSettings app, string which, Action applied) : base(which == Pictures ? S.QuickPicturesTitle : S.QuickSoundsTitle)
        {
            _app = app;
            _applied = applied;
            _before = Snapshot(app);
            AddText(S.QuickSettingsIntro);

            Control first;
            if (which == Pictures)
            {
                first = Box(S.MenuShowPictures, S.HelpShowPictures, !app.PicturesOff, v => _app.PicturesOff = !v);
                Box(S.MenuLargerPictures, S.HelpLargerPictures, app.LargerPictures, v => _app.LargerPictures = v);
                var dark = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, AccessibleDescription = S.HelpDarkMode };
                foreach (var t in S.DarkModeChoices) dark.Items.Add(t);
                dark.SelectedIndex = Math.Max(0, Array.IndexOf(S.DarkModeValues, app.DarkMode ?? Theme.FollowWindows));
                dark.SelectedIndexChanged += (s, e) => Change(() => _app.DarkMode = S.DarkModeValues[Math.Max(0, dark.SelectedIndex)]);
                AddRow(S.SetDark, dark);
                Box(S.MenuMotion, S.HelpMotion, !app.MotionOff, v => _app.MotionOff = !v);
                Box(S.MenuBird, S.HelpBird, !app.BirdOff, v => _app.BirdOff = !v);
                var name = new TextBox { Text = app.BirdName ?? "", AccessibleDescription = S.HelpBirdName };
                name.Leave += (s, e) => { if ((name.Text.Trim()) != (_app.BirdName ?? "")) Change(() => _app.BirdName = name.Text.Trim()); };
                FormClosing += (s, e) => { if (DialogResult != DialogResult.Cancel && name.Text.Trim() != (_app.BirdName ?? "")) Change(() => _app.BirdName = name.Text.Trim()); };
                AddRow(S.SetBirdName, name);
                Box(S.MenuTreeNumbers, S.HelpTreeNumbers, app.TreeNumbersOnly, v => _app.TreeNumbersOnly = v);
                Box(S.MenuSpeakPictures, S.HelpSpeakPictures, !app.PicturesSilent, v => _app.PicturesSilent = !v);
            }
            else
            {
                first = Box(S.MenuSoundsOn, S.HelpSoundsOn, !app.SoundsMuted, v =>
                {
                    _app.SoundsMuted = !v;
                    if (v) Sounds.Play(SoundId.BirdChirp);
                });
                CheckBox alt = null;
                alt = Box(S.MenuAltSounds, S.HelpAltSounds, app.AltSounds, v =>
                {
                    _app.AltSounds = v;
                    Sounds.Play(SoundId.BirdChirp);   // a taste of the set just chosen (silent if sounds are off)
                });
                var choose = new Button { Text = S.SetChooseSounds, AutoSize = true, AccessibleDescription = S.HelpChooseSounds };
                choose.Click += (s, e) =>
                {
                    using (var d = new SoundsDialog(_app))
                    {
                        if (d.ShowDialog(this) != DialogResult.OK) return;
                        Change(() => d.Apply(_app));
                        _loading = true;
                        alt.Checked = _app.AltSounds;
                        _loading = false;
                    }
                };
                AddWide(choose);
                var words = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, AccessibleDescription = S.SetSoundWordsHelp };
                foreach (var t in S.SoundWordsChoices) words.Items.Add(t);
                words.SelectedIndex = Math.Max(0, Array.IndexOf(S.SoundWordsValues, app.SoundWords ?? S.SoundWordsAll));
                words.SelectedIndexChanged += (s, e) => Change(() => _app.SoundWords = S.SoundWordsValues[Math.Max(0, words.SelectedIndex)]);
                AddRow(S.SetSoundWords, words);
                Box(S.MenuSpeakPictures, S.HelpSpeakPictures, !app.PicturesSilent, v => _app.PicturesSilent = !v);
                Box(S.MenuAutoSummary, S.HelpAutoSummary, app.ReportSummaryAuto, v => _app.ReportSummaryAuto = v);
            }

            var close = AddButton(S.CloseButton, DialogResult.OK);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = close;
            CancelButton = cancel;
            ActiveControl = first;
            _loading = false;
        }

        CheckBox Box(string text, string help, bool on, Action<bool> set)
        {
            var box = new CheckBox { Text = text, AutoSize = true, Checked = on, AccessibleDescription = help };
            box.CheckedChanged += (s, e) => Change(() => set(box.Checked));
            AddWide(box);
            return box;
        }

        void Change(Action change)
        {
            if (_loading) return;
            change();
            _applied();
        }

        /// <summary>Whether anything differs from how things were when the window opened.</summary>
        public bool Changed { get { return !Same(_before, _app); } }

        /// <summary>Puts back every setting this window can change, as it was when the window opened.</summary>
        public void Revert()
        {
            Copy(_before, _app);
            _applied();
        }

        static AppSettings Snapshot(AppSettings a)
        {
            var c = new AppSettings();
            Copy(a, c);
            return c;
        }

        static void Copy(AppSettings from, AppSettings to)
        {
            to.SoundsMuted = from.SoundsMuted; to.AltSounds = from.AltSounds; to.SoundsOff = new List<string>(from.SoundsOff ?? new List<string>()); to.SoundVolumes = new List<string>(from.SoundVolumes ?? new List<string>());
            to.PicturesSilent = from.PicturesSilent; to.ReportSummaryAuto = from.ReportSummaryAuto; to.SoundWords = from.SoundWords;
            to.PicturesOff = from.PicturesOff; to.LargerPictures = from.LargerPictures; to.DarkMode = from.DarkMode;
            to.MotionOff = from.MotionOff; to.BirdOff = from.BirdOff; to.BirdName = from.BirdName; to.TreeNumbersOnly = from.TreeNumbersOnly;
        }

        static bool Same(AppSettings a, AppSettings b)
        {
            return a.SoundsMuted == b.SoundsMuted && a.AltSounds == b.AltSounds && string.Join("|", a.SoundsOff) == string.Join("|", b.SoundsOff) && string.Join("|", a.SoundVolumes) == string.Join("|", b.SoundVolumes)
                && a.PicturesSilent == b.PicturesSilent && a.ReportSummaryAuto == b.ReportSummaryAuto && (a.SoundWords ?? "") == (b.SoundWords ?? "") && a.PicturesOff == b.PicturesOff
                && a.LargerPictures == b.LargerPictures && a.DarkMode == b.DarkMode && a.MotionOff == b.MotionOff && a.BirdOff == b.BirdOff
                && (a.BirdName ?? "") == (b.BirdName ?? "") && a.TreeNumbersOnly == b.TreeNumbersOnly;
        }
    }
}
