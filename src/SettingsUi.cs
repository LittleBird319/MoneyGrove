// Money Grove - one window holding every setting, in tabs.
// Ctrl+Tab and Ctrl+Shift+Tab move between tabs. Each field has a one-line description that screen readers read with it.
// Nothing changes until Save; budget settings are then one step that Ctrl+Z undoes.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public class SettingsDialog : DialogForm
    {
        readonly Budget _b;
        readonly TabControl _tabs = new TabControl();
        readonly List<Tuple<TabPage, Panel, RowLayout>> _pages = new List<Tuple<TabPage, Panel, RowLayout>>();

        // Accounts
        static readonly string[] OpeningModes = { OpeningSpeech.Combination, OpeningSpeech.AllTotal, OpeningSpeech.MainAccount };
        readonly ComboBox _opening = List(), _mainAccount = List(), _lookAhead = List(), _openTo = List();
        readonly CheckBox _noteEnteredBy = new CheckBox { Text = S.SetNoteEnteredBy, AutoSize = true, AccessibleDescription = S.SetNoteEnteredByHelp };
        readonly TextBox _yourName = new TextBox { Width = 260, AccessibleDescription = S.SetYourNameHelp };
        readonly CheckBox _countIncome = Check(S.SetCountIncome, S.SetCountIncomeHelp);
        List<Account> _open = new List<Account>();
        // Budget
        readonly ComboBox _style = List(), _coverFrom = List(), _remind = List(), _treeGrowth = List();
        readonly CheckBox _yearlyGoal = Check(S.SetYearlyGoal, S.SetYearlyGoalHelp);
        readonly CheckBox _holidays = Check(S.SetHolidays, S.SetHolidaysHelp);
        readonly ComboBox _fillWay = List(), _pastWhatsIn = List();
        readonly CheckBox _ripeFirst = Check(S.SetRipeFirst, S.SetRipeFirstHelp);
        List<string> _baskets = new List<string>();
        // Starting and reports
        readonly CheckBox _startup = Check(S.MenuOpenAtStartup, S.HelpOpenAtStartup);
        readonly CheckBox _autoSummary = Check(S.MenuAutoSummary, S.HelpAutoSummary);
        readonly CheckBox _updates = Check(S.MenuCheckAtStart, S.SetUpdatesHelp);
        readonly CheckBox _manyCopies = Check(S.SetManyCopies, S.SetManyCopiesHelp);
        // Sounds and speech
        readonly CheckBox _sounds = Check(S.MenuSoundsOn, S.HelpSoundsOn);
        readonly CheckBox _alt = Check(S.MenuAltSounds, S.HelpAltSounds);
        readonly ComboBox _voiceMode = List(), _voiceName = List(), _voiceRate = List(), _voiceVolume = List(), _backupVoice = List();
        readonly Button _tryVoice = new Button { Text = S.TryVoiceButton, AutoSize = true, AccessibleDescription = S.TryVoiceHelp };
        List<string> _voices = new List<string>();
        readonly Button _chooseSounds = new Button { Text = S.SetChooseSounds, AutoSize = true, AccessibleDescription = S.HelpChooseSounds };
        readonly CheckBox _speakPictures = Check(S.MenuSpeakPictures, S.HelpSpeakPictures);
        readonly ComboBox _soundWords = List();
        List<string> _soundsOff, _soundVolumes = new List<string>();
        // Pictures
        readonly CheckBox _pictures = Check(S.MenuShowPictures, S.HelpShowPictures);
        readonly CheckBox _larger = Check(S.MenuLargerPictures, S.HelpLargerPictures);
        readonly ComboBox _dark = List();
        readonly CheckBox _motion = Check(S.MenuMotion, S.HelpMotion);
        readonly CheckBox _bird = Check(S.MenuBird, S.HelpBird);
        readonly TextBox _birdName = new TextBox { AccessibleDescription = S.HelpBirdName };
        readonly CheckBox _treeNumbers = Check(S.MenuTreeNumbers, S.HelpTreeNumbers);
        // Files
        readonly TextBox _folder = new TextBox { Width = RowLayout.FieldWidth + 120, AccessibleDescription = S.SetFolderHelp };
        readonly Button _browse = new Button { Text = S.SetBrowseFolder, AutoSize = true };

        static ComboBox List() { return new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList }; }
        static CheckBox Check(string text, string help) { return new CheckBox { Text = text, AutoSize = true, AccessibleDescription = help }; }

        /// <param name="budget">The open budget, or null: then only the settings for Money Grove itself are shown.</param>
        public SettingsDialog(AppSettings app, Budget budget) : base(S.SettingsTitle)
        {
            _b = budget;
            _tabs.AccessibleName = S.SettingsTitle;
            if (_b == null) AddText(S.SettingsNoBudget);

            if (_b != null)
            {
                var rows = Page(S.TabAccounts);
                _open = _b.OpenAccounts().ToList();
                foreach (var t in new[] { S.OpeningCombination, S.OpeningAllTotal, S.OpeningMain }) _opening.Items.Add(t);
                _opening.SelectedIndex = Math.Max(0, Array.IndexOf(OpeningModes, _b.Settings.OpeningSpeech));
                _opening.AccessibleDescription = S.SetOpeningHelp;
                _opening.Width = 440;
                rows.AddRow(S.SetOpening, _opening);
                foreach (var a in _open) _mainAccount.Items.Add(a.Name);
                if (_open.Count > 0) _mainAccount.SelectedIndex = Math.Max(0, _open.FindIndex(a => a.Id == _b.Settings.MainAccountId));
                _mainAccount.AccessibleDescription = S.SetMainAccountHelp;
                rows.AddRow(S.SetMainAccount, _mainAccount);
                _openTo.Items.Add(S.OpenToAutomatic);
                _openTo.Items.Add(S.OpenToHomeChoice);
                foreach (var a in _open) _openTo.Items.Add(a.Name);
                string to = _b.Settings.OpenTo;
                int ai = _open.FindIndex(a => a.Id == to);
                _openTo.SelectedIndex = to == BudgetSettings.OpenToHome ? 1 : ai >= 0 ? ai + 2 : 0;
                _openTo.AccessibleDescription = S.SetOpenToHelp;
                _openTo.Width = 440;
                rows.AddRow(S.SetOpenTo, _openTo);
                _noteEnteredBy.Checked = _b.Settings.NoteEnteredBy;
                rows.AddWide(_noteEnteredBy);
                for (int d = 2; d <= 7; d++) _lookAhead.Items.Add(S.DaysChoice(d));
                _lookAhead.SelectedIndex = Math.Max(0, Math.Min(5, _b.Settings.LookAheadDays - 2));
                _lookAhead.AccessibleDescription = S.SetLookAheadHelp;
                rows.AddRow(S.SetLookAhead, _lookAhead);
                _countIncome.Checked = _b.Settings.CountExpectedIncome;
                rows.AddWide(_countIncome);
                _opening.SelectedIndexChanged += (s, e) => UpdateEnabled();

                rows = Page(S.TabBudget);
                foreach (var t in S.StyleChoices) _style.Items.Add(t);
                _style.SelectedIndex = Math.Max(0, Array.IndexOf(S.StyleValues, Baskets.Style(_b)));
                _style.AccessibleDescription = S.HelpStyle;
                rows.AddRow(S.SetStyle, _style);
                _baskets = Baskets.All(_b).Where(c => !c.Income).Select(c => c.Name).ToList();
                foreach (var n in _baskets) _coverFrom.Items.Add(n);
                _coverFrom.Items.Add(S.DontCoverChoice);
                int cover = _baskets.FindIndex(n => Baskets.NamesEqual(n, _b.Settings.CoverFrom ?? ""));
                _coverFrom.SelectedIndex = _b.Settings.NoAutoCover || cover < 0 ? _baskets.Count : cover;
                _coverFrom.AccessibleDescription = S.SetCoverHelp;
                rows.AddRow(S.SetCover, _coverFrom);
                foreach (var t in S.FillWayChoices) _fillWay.Items.Add(t);
                _fillWay.SelectedIndex = _b.Settings.FillRightAway ? 1 : 0;
                _fillWay.AccessibleDescription = S.SetFillWayHelp;
                rows.AddRow(S.SetFillWay, _fillWay);
                foreach (var t in S.PastWhatsInChoices) _pastWhatsIn.Items.Add(t);
                _pastWhatsIn.SelectedIndex = _b.Settings.ShortWhenUnripe ? 1 : 0;
                _pastWhatsIn.AccessibleDescription = S.SetPastWhatsInHelp;
                rows.AddRow(S.SetPastWhatsIn, _pastWhatsIn);
                _ripeFirst.Checked = !_b.Settings.NoRipeFirst;
                rows.AddWide(_ripeFirst);
                _fillWay.SelectedIndexChanged += (s, e) => UpdateEnabled();
                for (int d = 0; d <= 30; d++) _remind.Items.Add(d.ToString());
                _remind.SelectedIndex = Math.Max(0, Math.Min(30, _b.Settings.DefaultRemindDays));
                _remind.AccessibleDescription = S.SetRemindHelp;
                rows.AddRow(S.SetRemind, _remind);
                _yearlyGoal.Checked = !_b.Settings.NoYearlyBillGoalOffer;
                rows.AddWide(_yearlyGoal);
                _holidays.Checked = _b.Settings.UsesBankHolidays;
                rows.AddWide(_holidays);
                _treeGrowth.Items.Add(S.SetGrowthMilestones);
                _treeGrowth.Items.Add(S.SetGrowthFromStart);
                _treeGrowth.SelectedIndex = _b.Settings.TreeGrowth == "growth" ? 1 : 0;
                _treeGrowth.AccessibleDescription = S.HelpGrowthStyle;
                rows.AddRow(S.SetGrowth, _treeGrowth);
                _style.SelectedIndexChanged += (s, e) => UpdateEnabled();
            }

            var r = Page(S.TabStarting);
            _startup.Checked = app.Startup == AppSettings.StartupLast;
            r.AddWide(_startup);
            _autoSummary.Checked = app.ReportSummaryAuto;
            r.AddWide(_autoSummary);
            if (Updater.Enabled) { _updates.Checked = app.CheckUpdatesAtStart; r.AddWide(_updates); }
            _manyCopies.Checked = app.AllowManyCopies;
            r.AddWide(_manyCopies);

            r = Page(S.TabSounds);
            _sounds.Checked = !app.SoundsMuted;
            r.AddWide(_sounds);
            _alt.Checked = app.AltSounds;
            r.AddWide(_alt);
            _soundsOff = new List<string>(app.SoundsOff ?? new List<string>());
            _soundVolumes = new List<string>(app.SoundVolumes ?? new List<string>());
            r.AddWide(_chooseSounds);
            _chooseSounds.Click += (s, e) => ChooseSounds();
            foreach (var t in S.SoundWordsChoices) _soundWords.Items.Add(t);
            _soundWords.SelectedIndex = Math.Max(0, Array.IndexOf(S.SoundWordsValues, app.SoundWords ?? S.SoundWordsAll));
            _soundWords.AccessibleDescription = S.SetSoundWordsHelp;
            r.AddRow(S.SetSoundWords, _soundWords);
            _speakPictures.Checked = !app.PicturesSilent;
            r.AddWide(_speakPictures);
            foreach (var t in S.VoiceModeChoices) _voiceMode.Items.Add(t);
            _voiceMode.SelectedIndex = Math.Max(0, Array.IndexOf(VoiceModes.All, app.VoiceMode ?? ""));
            _voiceMode.AccessibleDescription = S.SetVoiceModeHelp;
            _voiceMode.Width = 440;
            r.AddRow(S.SetVoiceMode, _voiceMode);
            _voices = Voice.Names();
            _voiceName.Items.Add(S.WindowsDefaultVoice);
            foreach (var n in _voices) _voiceName.Items.Add(n);
            int vi = _voices.IndexOf(app.VoiceName ?? "");
            _voiceName.SelectedIndex = vi >= 0 ? vi + 1 : 0;
            _voiceName.AccessibleDescription = _voices.Count == 0 ? S.NoVoicesHelp : S.SetVoiceNameHelp;
            _voiceName.Width = 440;
            r.AddRow(S.SetVoiceName, _voiceName);
            _backupVoice.Items.Add(S.WindowsDefaultVoice);
            foreach (var n in _voices) _backupVoice.Items.Add(n);
            int bi = _voices.IndexOf(app.BackupVoiceName ?? "");
            _backupVoice.SelectedIndex = bi >= 0 ? bi + 1 : 0;
            _backupVoice.AccessibleDescription = S.SetBackupVoiceHelp;
            _backupVoice.Width = 440;
            r.AddRow(S.SetBackupVoice, _backupVoice);
            for (int i = -10; i <= 10; i++) _voiceRate.Items.Add(S.RateChoice(i));
            _voiceRate.SelectedIndex = Math.Max(-10, Math.Min(10, app.VoiceRate)) + 10;
            _voiceRate.AccessibleDescription = S.SetVoiceRateHelp;
            r.AddRow(S.SetVoiceRate, _voiceRate);
            for (int i = 10; i <= 100; i += 10) _voiceVolume.Items.Add(S.VolumeChoice(i));
            _voiceVolume.SelectedIndex = Math.Max(0, Math.Min(9, app.VoiceVolume / 10 - 1));
            _voiceVolume.AccessibleDescription = S.SetVoiceVolumeHelp;
            r.AddRow(S.SetVoiceVolume, _voiceVolume);
            r.AddWide(_tryVoice);
            _tryVoice.Click += (s, e) =>
            {
                var probe = new AppSettings();
                ApplyVoice(probe);
                Voice.Apply(probe);
                Voice.Speak(S.TryVoiceSample, true, true);
            };

            r = Page(S.TabPictures);
            _pictures.Checked = !app.PicturesOff;
            r.AddWide(_pictures);
            _larger.Checked = app.LargerPictures;
            r.AddWide(_larger);
            foreach (var t in S.DarkModeChoices) _dark.Items.Add(t);
            _dark.SelectedIndex = Math.Max(0, Array.IndexOf(S.DarkModeValues, app.DarkMode ?? Theme.FollowWindows));
            _dark.AccessibleDescription = S.HelpDarkMode;
            r.AddRow(S.SetDark, _dark);
            _motion.Checked = !app.MotionOff;
            r.AddWide(_motion);
            _bird.Checked = !app.BirdOff;
            r.AddWide(_bird);
            _birdName.Text = app.BirdName ?? "";
            r.AddRow(S.SetBirdName, _birdName);
            _treeNumbers.Checked = app.TreeNumbersOnly;
            r.AddWide(_treeNumbers);

            r = Page(S.TabFiles);
            _folder.Text = string.IsNullOrEmpty(app.DataFolder) ? Storage.DefaultDataFolder : app.DataFolder;
            r.AddRow(S.SetFolder, _folder);
            r.AddWide(_browse);
            _browse.Click += (s, e) => BrowseFolder();
            _yourName.Text = app.YourName ?? "";
            r.AddRow(S.SetYourName, _yourName);

            AddWide(_tabs);
            var save = AddButton(S.SaveButton, DialogResult.None);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = save;
            CancelButton = cancel;
            save.Click += (s, e) => { if (CheckEntries()) DialogResult = DialogResult.OK; };
            UpdateEnabled();
            ActiveControl = _tabs;
        }

        RowLayout Page(string title)
        {
            var page = new TabPage(title) { UseVisualStyleBackColor = true };
            var panel = new Panel { Location = new Point(8, 8) };
            page.Controls.Add(panel);
            _tabs.TabPages.Add(page);
            var rows = new RowLayout(panel);
            _pages.Add(Tuple.Create(page, panel, rows));
            return rows;
        }

        protected override void OnLoad(EventArgs e)
        {
            // Size the tabs to fit the biggest page, before the window lays itself out.
            int w = 0, h = 0;
            foreach (var p in _pages)
            {
                var end = p.Item3.Arrange(0, 0);
                p.Item2.Size = new Size(end.Width + 4, end.Height);
                w = Math.Max(w, end.Width + 24);
                h = Math.Max(h, end.Height + 24);
            }
            _tabs.Size = new Size(w + 8, h + _tabs.ItemSize.Height + 16);
            base.OnLoad(e);
        }

        void UpdateEnabled()
        {
            if (_b == null) return;
            _mainAccount.Enabled = _opening.SelectedIndex == 2 && _open.Count > 0;
            _coverFrom.Enabled = _style.SelectedIndex >= 0 && S.StyleValues[_style.SelectedIndex] == BudgetStyles.Baskets && _baskets.Count > 0;
            bool baskets = _style.SelectedIndex >= 0 && S.StyleValues[_style.SelectedIndex] == BudgetStyles.Baskets;
            _fillWay.Enabled = baskets;
            _pastWhatsIn.Enabled = baskets && _fillWay.SelectedIndex == 0;
            _ripeFirst.Enabled = baskets;
        }

        void ChooseSounds()
        {
            var temp = new AppSettings { AltSounds = _alt.Checked, SoundsOff = new List<string>(_soundsOff), SoundVolumes = new List<string>(_soundVolumes) };
            using (var d = new SoundsDialog(temp))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                d.Apply(temp);
                _alt.Checked = temp.AltSounds;
                _soundsOff = temp.SoundsOff;
                _soundVolumes = temp.SoundVolumes;
            }
        }

        void ApplyVoice(AppSettings app)
        {
            app.VoiceMode = VoiceModes.All[Math.Max(0, _voiceMode.SelectedIndex)];
            app.VoiceName = _voiceName.SelectedIndex > 0 ? _voices[_voiceName.SelectedIndex - 1] : null;
            app.BackupVoiceName = _backupVoice.SelectedIndex > 0 ? _voices[_backupVoice.SelectedIndex - 1] : null;
            app.VoiceRate = Math.Max(0, _voiceRate.SelectedIndex) - 10;
            app.VoiceVolume = (Math.Max(0, _voiceVolume.SelectedIndex) + 1) * 10;
        }

        void BrowseFolder()
        {
            using (var d = new FolderBrowserDialog { Description = S.SetFolderHelp, SelectedPath = Directory.Exists(_folder.Text) ? _folder.Text : Storage.DefaultDataFolder })
            {
                if (d.ShowDialog(this) == DialogResult.OK) _folder.Text = d.SelectedPath;
            }
            _folder.Focus();
        }

        bool CheckEntries()
        {
            string folder = _folder.Text.Trim();
            if (folder.Length == 0 || !Directory.Exists(folder))
            {
                Ui.Problem(this, S.SetFolderMissing(folder));
                _tabs.SelectedTab = _pages.Last().Item1;
                _folder.Focus();
                return false;
            }
            return true;
        }

        /// <summary>The budgeting style chosen, for this computer.</summary>
        public string ChosenStyle { get { return _b == null ? null : S.StyleValues[Math.Max(0, _style.SelectedIndex)]; } }

        /// <summary>Puts the choices for Money Grove itself into the app settings (the caller saves them).</summary>
        public void ApplyApp(AppSettings app)
        {
            app.Startup = _startup.Checked ? AppSettings.StartupLast : AppSettings.StartupNothing;
            app.YourName = string.IsNullOrWhiteSpace(_yourName.Text) ? null : _yourName.Text.Trim();
            app.ReportSummaryAuto = _autoSummary.Checked;
            if (Updater.Enabled) app.CheckUpdatesAtStart = _updates.Checked;
            app.AllowManyCopies = _manyCopies.Checked;
            app.SoundsMuted = !_sounds.Checked;
            app.AltSounds = _alt.Checked;
            app.SoundsOff = new List<string>(_soundsOff);
            app.SoundVolumes = new List<string>(_soundVolumes);
            ApplyVoice(app);
            app.PicturesSilent = !_speakPictures.Checked;
            app.SoundWords = S.SoundWordsValues[Math.Max(0, _soundWords.SelectedIndex)];
            app.PicturesOff = !_pictures.Checked;
            app.LargerPictures = _larger.Checked;
            app.DarkMode = S.DarkModeValues[Math.Max(0, _dark.SelectedIndex)];
            app.MotionOff = !_motion.Checked;
            app.BirdOff = !_bird.Checked;
            app.BirdName = _birdName.Text.Trim();
            app.TreeNumbersOnly = _treeNumbers.Checked;
            app.DataFolder = _folder.Text.Trim();
        }

        /// <summary>Whether any budget setting differs from what's saved.</summary>
        public bool BudgetChanged
        {
            get
            {
                if (_b == null) return false;
                var copy = new BudgetSettings();
                CopySettings(_b.Settings, copy);
                ApplyBudget(copy);
                return copy.OpeningSpeech != _b.Settings.OpeningSpeech || copy.OpenTo != _b.Settings.OpenTo || copy.NoteEnteredBy != _b.Settings.NoteEnteredBy || copy.MainAccountId != _b.Settings.MainAccountId
                    || copy.LookAheadDays != _b.Settings.LookAheadDays || copy.CountExpectedIncome != _b.Settings.CountExpectedIncome
                    || copy.CoverFrom != _b.Settings.CoverFrom
                    || copy.NoAutoCover != _b.Settings.NoAutoCover || copy.DefaultRemindDays != _b.Settings.DefaultRemindDays
                    || copy.NoYearlyBillGoalOffer != _b.Settings.NoYearlyBillGoalOffer || copy.TreeGrowth != _b.Settings.TreeGrowth
                    || copy.UsesBankHolidays != _b.Settings.UsesBankHolidays
                    || copy.FillRightAway != _b.Settings.FillRightAway || copy.ShortWhenUnripe != _b.Settings.ShortWhenUnripe
                    || copy.NoRipeFirst != _b.Settings.NoRipeFirst;
            }
        }

        static void CopySettings(BudgetSettings from, BudgetSettings to)
        {
            to.OpeningSpeech = from.OpeningSpeech; to.MainAccountId = from.MainAccountId; to.LookAheadDays = from.LookAheadDays;
            to.CountExpectedIncome = from.CountExpectedIncome; to.BudgetStyle = from.BudgetStyle; to.CoverFrom = from.CoverFrom;
            to.NoAutoCover = from.NoAutoCover; to.DefaultRemindDays = from.DefaultRemindDays; to.NoYearlyBillGoalOffer = from.NoYearlyBillGoalOffer;
            to.TreeGrowth = from.TreeGrowth; to.BankHolidays = from.BankHolidays; to.OpenTo = from.OpenTo; to.NoteEnteredBy = from.NoteEnteredBy;
            to.FillRightAway = from.FillRightAway; to.ShortWhenUnripe = from.ShortWhenUnripe; to.NoRipeFirst = from.NoRipeFirst;
        }

        /// <summary>Puts the budget choices into a budget's settings (call inside an undoable change).</summary>
        public void ApplyBudget(BudgetSettings s)
        {
            if (_b == null) return;
            string mode = OpeningModes[Math.Max(0, _opening.SelectedIndex)];
            if (mode == OpeningSpeech.MainAccount && _open.Count == 0) mode = OpeningSpeech.Combination;
            s.OpeningSpeech = mode;
            if (mode == OpeningSpeech.MainAccount) s.MainAccountId = _open[Math.Max(0, _mainAccount.SelectedIndex)].Id;
            int oi = Math.Max(0, _openTo.SelectedIndex);
            s.OpenTo = oi == 0 ? null : oi == 1 ? BudgetSettings.OpenToHome : _open[oi - 2].Id;
            s.NoteEnteredBy = _noteEnteredBy.Checked;
            s.LookAheadDays = Math.Max(0, _lookAhead.SelectedIndex) + 2;
            s.CountExpectedIncome = _countIncome.Checked;
            // The style is this computer's choice (see ChosenStyle); the budget only takes it when it has none yet.
            if (_coverFrom.Enabled)
            {
                int i = _coverFrom.SelectedIndex;
                if (i >= 0 && i < _baskets.Count) { s.CoverFrom = _baskets[i]; s.NoAutoCover = false; }
                else s.NoAutoCover = true;
            }
            s.DefaultRemindDays = Math.Max(0, _remind.SelectedIndex);
            s.NoYearlyBillGoalOffer = !_yearlyGoal.Checked;
            s.TreeGrowth = _treeGrowth.SelectedIndex == 1 ? "growth" : null;
            s.BankHolidays = _holidays.Checked;
            s.FillRightAway = _fillWay.SelectedIndex == 1;
            s.ShortWhenUnripe = _pastWhatsIn.SelectedIndex == 1;
            s.NoRipeFirst = !_ripeFirst.Checked;
        }
    }
}
