// Money Grove - first run and the Setup assistant, as one window whose pages change.
// First run always asks where to keep the files, then offers to set up now or later.
// Setup never erases anything and can be run again from the File menu.

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public partial class MainForm
    {
        enum SetupEnd { Finished, Postponed, Stopped }
        SetupEnd _setupEnd;

        void FirstRun()
        {
            var folderPage = FolderPage();
            if (!RunWizard(folderPage))
            {
                // Closed before choosing a folder: nothing was set up, so Money Grove closes.
                if (!App.FirstRunDone) { Close(); return; }
            }
        }

        /// <summary>After a new budget is created: offer to set it up now or later.</summary>
        void AskSetupNowOrLater()
        {
            RunWizard(NowOrLaterPage());
        }

        void RunSetupAssistant()
        {
            if (Session == null) return;
            RunWizard(AccountsStartPage());
        }

        /// <returns>false if the window was closed with Cancel or Escape.</returns>
        bool RunWizard(WizardPage first)
        {
            _setupEnd = SetupEnd.Stopped;
            bool done;
            using (var w = new WizardForm(first, S.SetupWindowSuffix))
            {
                w.ShowDialog(this);
                done = w.Finished;
            }
            if (Session == null) return done;
            if (!done) _setupEnd = SetupEnd.Stopped;
            ShowHome(null, true);
            if (_setupEnd == SetupEnd.Finished) SpeakSummarySoon("");
            else if (_setupEnd == SetupEnd.Postponed) SpeakSoon(S.SetupPostponed);
            else SpeakSoon(S.SetupStopped);
            return done;
        }

        static string Step(int n, string name) { return S.StepTitle(n, 4, name); }

        WizardPage ChoicePage(string title, string question, IList<string> choices, int defaultIndex, Func<int, WizardPage> next)
        {
            ChoiceFields fields = null;
            return new WizardPage
            {
                Title = title,
                GroupName = title + ". " + question,
                Build = rows => fields = new ChoiceFields(rows, question, choices, defaultIndex, false),
                Next = () => next(fields.Choice)
            };
        }

        // ----- first run: the folder -----

        WizardPage FolderPage()
        {
            TextBox path = null;
            return new WizardPage
            {
                Title = S.FolderTitle,
                GroupName = S.FolderTitle + ". " + S.Welcome,
                CanGoBack = false,
                ForgetEarlierPages = true,
                Build = rows =>
                {
                    rows.AddWide(new QuestionText(S.Welcome));
                    path = new TextBox { Text = App.DataFolder ?? Storage.DefaultDataFolder, Width = RowLayout.FieldWidth + 120 };
                    rows.AddRow(S.FolderLabel, path);
                    var browse = new Button { Text = S.BrowseButton, AutoSize = true };
                    browse.Click += (s, e) =>
                    {
                        using (var f = new FolderBrowserDialog { Description = S.FolderBrowseDescription, ShowNewFolderButton = true })
                        {
                            if (Directory.Exists(path.Text.Trim())) f.SelectedPath = path.Text.Trim();
                            if (f.ShowDialog(this) == DialogResult.OK) { path.Text = f.SelectedPath; path.Focus(); }
                        }
                    };
                    rows.AddWide(browse);
                },
                FocusOn = () => path,
                Validate = () =>
                {
                    string folder = path.Text.Trim();
                    try
                    {
                        if (folder.Length == 0) throw new IOException(S.FolderEmpty);
                        Directory.CreateDirectory(folder);
                        string file = Path.Combine(folder, S.DefaultBudgetFileName);
                        if (!File.Exists(file)) CreateBudgetFile(file);
                        App.DataFolder = folder;
                        App.FirstRunDone = true;
                        Storage.SaveAppSettings(App);
                        return OpenBudget(file, false);
                    }
                    catch (Exception ex)
                    {
                        Ui.Problem(this, S.FolderProblem(ex.Message));
                        path.Focus();
                        return false;
                    }
                },
                Next = NowOrLaterPage
            };
        }

        WizardPage NowOrLaterPage()
        {
            var page = ChoicePage(S.SetupTitleShort, S.SetupNowOrLater, new[] { S.SetupNow, S.SetupLater }, 0,
                choice => { if (choice == 1) { _setupEnd = SetupEnd.Postponed; return null; } return AccountsStartPage(); });
            page.CanGoBack = false;
            return page;
        }

        // ----- step 1: accounts -----

        WizardPage AccountsStartPage()
        {
            return B.OpenAccounts().Any() ? MoreAccountsPage() : FirstAccountWayPage();
        }

        /// <summary>The first account: typed in, or brought in from a Money Talks file with all its transactions.</summary>
        WizardPage FirstAccountWayPage()
        {
            return ChoicePage(Step(1, S.StepFirstAccount), S.FirstAccountHow, new[] { S.FirstAccountTyped, S.FirstAccountFromFile }, 0, choice =>
            {
                if (choice == 0) return AccountPage(S.StepFirstAccount);
                // The file picker, the account form and the review open over setup; cancelling comes back here.
                if (!ImportStatement(Form.ActiveForm, true)) return FirstAccountWayPage();
                var more = MoreAccountsPage();
                more.ForgetEarlierPages = true;   // the account is in; going back mustn't bring it in twice
                return more;
            });
        }

        WizardPage AccountPage(string stepName)
        {
            AccountFields fields = null;
            return new WizardPage
            {
                Title = Step(1, stepName),
                Build = rows => fields = new AccountFields(rows, null),
                FocusOn = () => fields.First,
                Validate = () => fields.Validate(this),
                ForgetEarlierPages = true,   // the account is added; going back mustn't add it twice
                Next = () =>
                {
                    var a = fields.Apply(new Account());
                    Do(S.UndoAddAccount(a.Name), () => B.Accounts.Add(a));
                    return MoreAccountsPage();
                }
            };
        }

        WizardPage MoreAccountsPage()
        {
            var names = B.OpenAccounts().Select(x => x.Name).ToList();
            return ChoicePage(Step(1, S.StepMoreAccounts), S.MoreAccountsQuestion(names), new[] { S.NoMoreAccounts, S.AddAnotherAccount, S.AnotherFromFile }, 0, choice =>
            {
                if (choice == 1) return AccountPage(S.StepAnotherAccount);
                if (choice == 2)
                {
                    ImportStatement(Form.ActiveForm, true);
                    var more = MoreAccountsPage();
                    more.ForgetEarlierPages = true;
                    return more;
                }
                return OpeningPage();
            });
        }

        // ----- step 2: what to say at opening -----

        WizardPage OpeningPage()
        {
            var modes = new[] { OpeningSpeech.Combination, OpeningSpeech.AllTotal, OpeningSpeech.MainAccount };
            var labels = new[] { S.OpeningCombination, S.OpeningAllTotal, S.OpeningMain };
            int current = Math.Max(0, Array.IndexOf(modes, B.Settings.OpeningSpeech));
            return ChoicePage(Step(2, S.StepOpening), S.OpeningQuestion, labels, current, choice =>
            {
                string mode = modes[Math.Max(0, choice)];
                if (mode == OpeningSpeech.MainAccount) return MainAccountPage();
                Do(S.UndoSetting, () => B.Settings.OpeningSpeech = mode);
                return LookAheadPage();
            });
        }

        WizardPage MainAccountPage()
        {
            var open = B.OpenAccounts().ToList();
            int cur = Math.Max(0, open.FindIndex(a => a.Id == B.Settings.MainAccountId));
            return ChoicePage(Step(2, S.StepOpening), S.WhichMainAccount, open.Select(a => a.Name).ToList(), cur, choice =>
            {
                string id = open[Math.Max(0, choice)].Id;
                Do(S.UndoSetting, () => { B.Settings.OpeningSpeech = OpeningSpeech.MainAccount; B.Settings.MainAccountId = id; });
                return LookAheadPage();
            });
        }

        // ----- step 3: looking ahead -----

        WizardPage LookAheadPage()
        {
            var labels = Enumerable.Range(2, 6).Select(n => S.DaysChoice(n)).ToList();
            return ChoicePage(Step(3, S.StepLookAhead), S.LookAheadQuestion, labels, Math.Max(0, Math.Min(5, B.Settings.LookAheadDays - 2)), choice =>
            {
                int days = Math.Max(0, choice) + 2;
                Do(S.UndoSetting, () => B.Settings.LookAheadDays = days);
                return StylePage();
            });
        }

        // ----- step 4: budgeting style -----

        WizardPage StylePage()
        {
            int current = Math.Max(0, Array.IndexOf(S.StyleValues, B.Settings.BudgetStyle ?? ""));
            if (string.IsNullOrEmpty(B.Settings.BudgetStyle)) current = S.StyleValues.Length - 1;
            return ChoicePage(Step(4, S.StepStyle), S.StyleQuestion, S.StyleChoices, current, choice =>
            {
                string style = S.StyleValues[Math.Max(0, choice)];
                Do(S.UndoStyle, () => B.Settings.BudgetStyle = style);
                AppSettings.LocalSet(App.StyleByBudget, B.Id, string.IsNullOrEmpty(style) ? null : style);
                Storage.SaveAppSettings(App);
                return DonePage();
            });
        }

        // ----- done: read back the choices -----

        WizardPage DonePage()
        {
            TextBox box = null;
            return new WizardPage
            {
                Title = S.SetupDoneTitle,
                GroupName = S.SetupDoneGroup,
                NextText = S.FinishButton,
                Build = rows =>
                {
                    box = new TextBox
                    {
                        Multiline = true, ReadOnly = true, ScrollBars = ScrollBars.Vertical, Width = RowLayout.TextWidth, Height = 170,
                        Text = S.SetupWrapUp(B).Replace("\r\n", "\n").Replace("\n", "\r\n"),
                        BackColor = System.Drawing.SystemColors.Window, ForeColor = System.Drawing.SystemColors.WindowText
                    };
                    rows.AddRow(S.YourChoicesLabel, box);
                    // Start at the top with nothing selected, so JAWS reads the first line rather than "selected" and all of it.
                    box.Enter += (s, e) => box.BeginInvoke((Action)(() => { box.SelectionStart = 0; box.SelectionLength = 0; }));
                },
                FocusOn = () => box,
                Next = () =>
                {
                    Do(S.UndoSetup, () => B.Settings.SetupFinished = true);
                    _setupEnd = SetupEnd.Finished;
                    return null;
                }
            };
        }
    }
}
