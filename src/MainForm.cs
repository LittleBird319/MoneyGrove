// Money Grove - the main window: menus, keys, and moving between Home and an account.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public partial class MainForm : Form
    {
        public AppSettings App;
        BudgetSession _session;
        /// <summary>The open budget. Changing it lets go of the old one's "in use" note, so others can open it.</summary>
        public BudgetSession Session
        {
            get { return _session; }
            set
            {
                if (_session != null && (value == null || value.Path != _session.Path)) InUse.Release(_session.Path);
                _session = value;
            }
        }
        readonly HomeView _home = new HomeView();
        readonly RegisterView _register = new RegisterView();
        readonly BillsView _bills = new BillsView();
        readonly BasketsView _baskets = new BasketsView();
        readonly GoalsView _goals = new GoalsView();
        readonly ReportsView _reports = new ReportsView();
        readonly GardenView _garden = new GardenView { Dock = DockStyle.Top, Font = SystemFonts.MessageBoxFont };
        // The picture panel scrolls when the pictures are taller than the window.
        readonly Panel _gardenHost = new Panel { Dock = DockStyle.Right, Width = 300, AutoScroll = true, TabStop = false };
        WebBrowser _printer;
        readonly Label _status = new Label();
        readonly MenuStrip _menu = new MenuStrip();
        readonly Commands _cmds = new Commands();
        string _area = Areas.Home;
        string _registerAccountId;

        Budget B { get { return Session == null ? null : Session.Budget; } }

        public MainForm(AppSettings app)
        {
            App = app;
            _register.App = app;
            Text = S.AppName;
            Font = SystemFonts.MessageBoxFont;
            AutoScaleMode = AutoScaleMode.Dpi;
            Size = new Size(900, 600);
            StartPosition = FormStartPosition.CenterScreen;
            KeyPreview = false;

            _status.Dock = DockStyle.Bottom;
            _status.AutoSize = false;
            _status.Height = Font.Height * 3 + 16;
            _status.Padding = new Padding(6);
            _status.BorderStyle = BorderStyle.Fixed3D;
            _status.AccessibleName = S.StatusName;
            _status.UseMnemonic = false;
            _status.TabStop = false;
            Speech.Attach(_status);

            var host = new Panel { Dock = DockStyle.Fill };
            _register.Visible = false;
            _bills.Visible = false;
            _baskets.Visible = false;
            _goals.Visible = false;
            host.Controls.Add(_home);
            host.Controls.Add(_register);
            host.Controls.Add(_bills);
            host.Controls.Add(_baskets);
            host.Controls.Add(_goals);
            host.Controls.Add(_reports);
            _reports.Visible = false;
            _gardenHost.Controls.Add(_garden);
            host.Controls.Add(_gardenHost);   // last, so it's laid out first and the screens fill what's left
            _gardenHost.Visible = false;
            PicturesState.On = !App.PicturesOff;
            PicturesState.Speak = !App.PicturesSilent;
            _garden.Visible = true;
            // Sharing: waiting for a budget someone else has open, and keeping our "in use" note fresh.
            BudgetSession.WhoAmI = () => InUse.MyName(App);
            Baskets.MyStyle = bud => bud == null ? null : AppSettings.LocalGet(App.StyleByBudget, bud.Id);
            int sharingTicks = 0;
            var sharingTimer = new Timer { Interval = 10000 };
            sharingTimer.Tick += (s, e) => { try { SharingTick(++sharingTicks); } catch { } };
            sharingTimer.Start();
            // Past midnight while open: entries dated today start counting.
            var dayTimer = new Timer { Interval = 60000 };
            dayTimer.Tick += (s, e) =>
            {
                if (Schedule.Today == _dayShown || !HasBudget()) return;
                _dayShown = Schedule.Today;
                NoticeArrivals();
                RefreshCurrent();
            };
            dayTimer.Start();
            // With summaries spoken automatically, say the new report's summary once the choices settle.
            var summaryTimer = new Timer { Interval = 900 };
            summaryTimer.Tick += (s, e) =>
            {
                summaryTimer.Stop();
                if (_area == Areas.Reports && App.ReportSummaryAuto && _reports.Current != null) Speech.Say(_reports.Current.Summary, false);
            };
            _reports.Changed += () => { if (_area == Areas.Reports && App.ReportSummaryAuto) { summaryTimer.Stop(); summaryTimer.Start(); } };

            Controls.Add(host);
            Controls.Add(_status);
            Controls.Add(_menu);
            MainMenuStrip = _menu;

            BuildCommands();
            // After any command, put focus back on the list the user is working in.
            foreach (var cmd in _cmds.All)
            {
                var inner = cmd.Run;
                cmd.Run = () =>
                {
                    _commandDepth++;
                    try { inner(); }
                    finally { _commandDepth--; }
                    if (!IsDisposed) FocusList();
                    // Income that came in during the command: ask where it goes, now the command is done.
                    if (_commandDepth == 0 && !IsDisposed) OfferPendingFills();
                };
            }
            BuildMenu();
            Theme.Attach(this);
            Theme.Changed += () => { if (!IsDisposed && IsHandleCreated) BeginInvoke((Action)(() => { try { if (B != null) RefreshCurrent(); UpdateGarden(); } catch { } })); };

            // Enter is handled through the command list; a mouse double-click opens too.
            _home.List.MouseDoubleClick += (s, e) => { if (_cmds["open"].Enabled()) _cmds["open"].Run(); };
            _register.List.MouseDoubleClick += (s, e) => { if (_cmds["edit"].Enabled()) _cmds["edit"].Run(); };
            _bills.List.MouseDoubleClick += (s, e) => { if (_cmds["editrec"].Enabled()) _cmds["editrec"].Run(); };
            _baskets.List.MouseDoubleClick += (s, e) => { if (_cmds["setamount"].Enabled()) _cmds["setamount"].Run(); };
            _goals.List.MouseDoubleClick += (s, e) => { if (_cmds["editgoal"].Enabled()) _cmds["editgoal"].Run(); };
            _menu.MenuActivate += (s, e) => _cmds.RefreshMenus();

            Shown += (s, e) => Startup();
            FormClosing += (s, e) => OnClosingApp();
        }

        // ---------------------------------------------------------------- commands

        bool HasBudget() { return Session != null; }
        bool OnAccount() { return _area == Areas.Account && CurrentRegisterAccount() != null; }
        bool HasTxn() { return OnAccount() && _register.Selected != null; }

        void BuildCommands()
        {
            var c = _cmds;
            // File
            c.Add("newbudget", S.MenuNewBudget, S.HelpNewBudget, Keys.None, Areas.Anywhere, NewBudget);
            c.Add("openbudget", S.MenuOpenBudget, S.HelpOpenBudget, Keys.Control | Keys.O, Areas.Anywhere, OpenBudgetDialog);
            c.Add("save", S.MenuSave, S.HelpSave, Keys.Control | Keys.S, Areas.Anywhere, SaveAndBackup, HasBudget);
            c.Add("restore", S.MenuRestore, S.HelpRestore, Keys.None, Areas.Anywhere, RestoreBackup, HasBudget);
            c.Add("settings", S.MenuSettings, S.HelpSettings, Keys.Control | Keys.Shift | Keys.S, Areas.Anywhere, OpenSettings);
            c.Add("quicksounds", S.MenuQuickSounds, S.HelpQuickSounds, Keys.Control | Keys.Alt | Keys.S, Areas.Anywhere, () => QuickSettings(QuickSettingsDialog.SoundsAndSpeech));
            c.Add("ownvoice", S.MenuOwnVoice, S.HelpOwnVoice, Keys.Control | Keys.Alt | Keys.V, Areas.Anywhere, SelfVoicing.Toggle);
            c.Add("sayfocus", S.MenuSayFocus, S.HelpSayFocus, Keys.Control | Keys.Alt | Keys.F, Areas.Anywhere, SelfVoicing.SayFocus, () => SelfVoicing.Active);
            c.Add("quickpictures", S.MenuQuickPictures, S.HelpQuickPictures, Keys.Control | Keys.Alt | Keys.P, Areas.Anywhere, () => QuickSettings(QuickSettingsDialog.Pictures));
            c.Add("setup", S.MenuSetup, S.HelpSetup, Keys.None, Areas.Anywhere, () => RunSetupAssistant(), HasBudget);
            c.Add("startup", S.MenuOpenAtStartup, S.HelpOpenAtStartup, Keys.None, Areas.Anywhere, ToggleStartup);
            c.Add("password", S.MenuPassword, S.HelpPassword, Keys.None, Areas.Anywhere, ManagePassword, () => HasBudget() && !B.IsPractice);
            c.Add("practice", S.MenuPractice, S.HelpPractice, Keys.None, Areas.Anywhere, OpenPractice, () => !HasBudget() || !B.IsPractice);
            c.Add("leavepractice", S.MenuLeavePractice, S.HelpLeavePractice, Keys.None, Areas.Anywhere, LeavePractice, () => HasBudget() && B.IsPractice);
            c.Add("restartpractice", S.MenuRestartPractice, S.HelpRestartPractice, Keys.None, Areas.Anywhere, RestartPractice, () => HasBudget() && B.IsPractice);
            c.Add("closebudget", S.MenuCloseBudget, S.HelpCloseBudget, Keys.None, Areas.Anywhere, CloseBudget, HasBudget);
            c.Add("exit", S.MenuExit, S.HelpExit, Keys.None, Areas.Anywhere, Close);
            // Edit
            c.Add("undo", S.MenuUndo, S.HelpUndo, Keys.Control | Keys.Z, Areas.Anywhere, Undo, () => HasBudget() && Session.CanUndo);
            c.Add("redo", S.MenuRedo, S.HelpRedo, Keys.Control | Keys.Y, Areas.Anywhere, Redo, () => HasBudget() && Session.CanRedo);
            // Accounts
            c.Add("open", S.MenuOpen, S.HelpOpen, Keys.Return, Areas.Home, OpenSelected, () => _area == Areas.Home);
            c.Add("home", S.MenuBackHome, S.HelpBackHome, Keys.Escape, Areas.Anywhere, () => ShowHome(_area == Areas.Account ? _registerAccountId : null), () => _area != Areas.Home);
            c.Add("addaccount", S.MenuAddAccount, S.HelpAddAccount, Keys.Control | Keys.Shift | Keys.A, Areas.Anywhere, AddAccountAsk, HasBudget);
            c.Add("editaccount", S.MenuEditAccount, S.HelpEditAccount, Keys.Alt | Keys.Return, Areas.Anywhere, EditAccount, () => ContextAccount(false) != null);
            c.Add("closeaccount", S.MenuCloseAccount, S.HelpCloseAccount, Keys.None, Areas.Anywhere, CloseAccount, () => ContextAccount(false) != null);
            c.Add("deleteaccount", S.MenuDeleteAccount, S.HelpDeleteAccount, Keys.None, Areas.Anywhere, DeleteAccount, () => HasBudget() && B.Accounts.Any());
            c.Add("closedaccounts", S.MenuClosedAccounts, S.HelpClosedAccounts, Keys.None, Areas.Anywhere, ClosedAccounts, HasBudget);
            // Transactions
            c.Add("new", S.MenuNewTxn, S.HelpNewTxn, Keys.N, Areas.Anywhere, NewTransaction, () => HasBudget() && B.OpenAccounts().Any());
            c.Add("edit", S.MenuEditTxn, S.HelpEditTxn, Keys.Return, Areas.Account, EditTransaction, HasTxn);
            c.Add("clear", S.MenuClear, S.HelpClear, Keys.Space, Areas.Account, ToggleCleared, HasTxn);
            c.Add("delete", S.MenuDelete, S.HelpDelete, Keys.Delete, Areas.Account, DeleteTransaction, HasTxn);
            c.Add("details", S.MenuDetails, S.HelpDetails, Keys.D, Areas.Anywhere, SpeakDetails, HasBudget);
            c.Add("find", S.MenuFindTxns, S.HelpFindTxns, Keys.Control | Keys.F, Areas.Anywhere, FindTransactions, () => HasBudget() && B.Transactions.Any());
            c.Add("import", S.MenuImport, S.HelpImport, Keys.Control | Keys.I, Areas.Anywhere, () => ImportStatement(), HasBudget);
            c.Add("makerepeat", S.MenuMakeRepeat, S.HelpMakeRepeat, Keys.None, Areas.Account, () => MakeRepeatFrom(_register.Selected), HasTxn);
            // Bills
            c.Add("bills", S.MenuBillsScreen, S.HelpBillsScreen, Keys.B, Areas.Anywhere, () => ShowBills(null), () => HasBudget() && _area != Areas.Bills);
            c.Add("newrec", S.MenuNewRec, S.HelpNewRec, Keys.N, Areas.Bills, () => NewRecurring(null), () => HasBudget() && B.OpenAccounts().Any());
            c.Add("editrec", S.MenuEditRec, S.HelpEditRec, Keys.Return, Areas.Bills, EditRecurring, () => _area == Areas.Bills && _bills.Selected != null);
            c.Add("paid", S.MenuMarkPaid, S.HelpMarkPaid, Keys.P, Areas.Anywhere, MarkPaid, () => ContextRecurring() != null);
            c.Add("billclear", S.MenuBillClear, S.HelpBillClear, Keys.Space, Areas.Bills, ToggleBillCleared, () => _area == Areas.Bills && _bills.Selected != null);
            c.Add("skip", S.MenuSkip, S.HelpSkip, Keys.K, Areas.Anywhere, SkipOnce, () => ContextRecurring() != null);
            c.Add("postpone", S.MenuPostpone, S.HelpPostpone, Keys.L, Areas.Anywhere, PostponeOnce, () => ContextRecurring() != null);
            c.Add("pause", S.MenuPause, S.HelpPause, Keys.None, Areas.Anywhere, PauseOrResume, () => ContextRecurring() != null);
            c.Add("endrec", S.MenuEndRec, S.HelpEndRec, Keys.Delete, Areas.Bills, EndRecurring, () => _area == Areas.Bills && _bills.Selected != null);
            c.Add("dismissnote", S.MenuDismissNote, S.NoBillsYetNote, Keys.Delete, Areas.Home, DismissBillsNote, () => _area == Areas.Home && _home.Selected != null && _home.Selected.Kind == HomeKind.BillsNote);
            // Speak
            c.Add("total", S.MenuSayTotal, S.HelpSayTotal, Keys.T, Areas.Anywhere, () => SpeakBalance(false), HasBudget);
            c.Add("cleared", S.MenuSayCleared, S.HelpSayCleared, Keys.C, Areas.Anywhere, () => SpeakBalance(true), HasBudget);
            c.Add("all", S.MenuSayAll, S.HelpSayAll, Keys.A, Areas.Anywhere, SpeakAll, HasBudget);
            c.Add("quick", S.MenuQuickStatus, S.HelpQuickStatus, Keys.Q, Areas.Anywhere, QuickStatus, HasBudget);
            c.Add("summary", S.MenuSummary, S.HelpSummary, Keys.S, Areas.Anywhere, () => Speech.Say(Ledger.OpeningSummary(B)), HasBudget);
            // Baskets
            c.Add("baskets", S.MenuBasketsScreen, S.HelpBasketsScreen, Keys.F, Areas.Anywhere, () => ShowBaskets(null, Baskets.ThisMonth), () => HasBudget() && _area != Areas.Baskets);
            c.Add("setamount", S.MenuSetAmount, S.HelpSetAmount, Keys.Return, Areas.Baskets, SetBasketAmount, () => _area == Areas.Baskets && _baskets.SelectedBasket != null && Baskets.UsesPlans(B));
            c.Add("movebasket", S.MenuMoveBasket, S.HelpMoveBasket, Keys.M, Areas.Baskets, () => MoveBetweenBaskets(null), () => _area == Areas.Baskets && Baskets.UsesPlans(B));
            c.Add("prevmonth", S.MenuPrevMonth, S.HelpPrevMonth, Keys.PageUp, Areas.Baskets, () => ChangeMonth(-1), () => _area == Areas.Baskets);
            c.Add("nextmonth", S.MenuNextMonth, S.HelpNextMonth, Keys.PageDown, Areas.Baskets, () => ChangeMonth(1), () => _area == Areas.Baskets);
            c.Add("style", S.MenuStyle, S.HelpStyle, Keys.None, Areas.Anywhere, ChooseStyle, HasBudget);
            c.Add("categories", S.MenuCategories, S.HelpCategories, Keys.None, Areas.Anywhere, ManageCategories, HasBudget);
            c.Add("fillbaskets", S.MenuFillBaskets, S.HelpFillBaskets, Keys.Control | Keys.Shift | Keys.F, Areas.Anywhere, () => FillBaskets(null, null), () => HasBudget() && Baskets.Style(B) == BudgetStyles.Baskets && Baskets.All(B).Count > 0);
            c.Add("basketup", S.MenuBasketUp, S.HelpBasketUp, Keys.Control | Keys.Shift | Keys.Up, Areas.Baskets, () => MoveBasketInOrder(-1), CanMoveBasket);
            c.Add("basketdown", S.MenuBasketDown, S.HelpBasketDown, Keys.Control | Keys.Shift | Keys.Down, Areas.Baskets, () => MoveBasketInOrder(1), CanMoveBasket);
            c.Add("coverfrom", S.MenuCoverFrom, S.HelpCoverFrom, Keys.None, Areas.Anywhere, ChooseCoverFrom, HasBudget);
            c.Add("covernow", S.MenuCoverNow, S.HelpCoverNow, Keys.None, Areas.Anywhere, CoverAllNow, HasBudget);
            // Goals
            c.Add("reports", S.MenuReportsScreen, S.HelpReportsScreen, Keys.R, Areas.Anywhere, ShowReports, () => HasBudget() && _area != Areas.Reports);
            c.Add("reportsummary", S.MenuReportSummary, S.HelpReportSummary, Keys.S, Areas.Reports, () => Speech.Say(_reports.Current == null ? "" : _reports.Current.Summary), () => _area == Areas.Reports);
            c.Add("savereport", S.MenuSaveReport, S.HelpSaveReport, Keys.None, Areas.Reports, SaveReport, () => _area == Areas.Reports);
            c.Add("printreport", S.MenuPrintReport, S.HelpPrintReport, Keys.None, Areas.Reports, PrintReport, () => _area == Areas.Reports);
            c.Add("autosummary", S.MenuAutoSummary, S.HelpAutoSummary, Keys.None, Areas.Anywhere, ToggleAutoSummary);
            c.Add("pictures", S.MenuShowPictures, S.HelpShowPictures, Keys.None, Areas.Anywhere, TogglePictures);
            c.Add("speakpictures", S.MenuSpeakPictures, S.HelpSpeakPictures, Keys.None, Areas.Anywhere, () => { ToggleSetting(() => App.PicturesSilent, v => App.PicturesSilent = v, ""); Speech.Say(S.OnOff(S.MenuSpeakPictures.Replace("&", ""), !App.PicturesSilent)); });
            c.Add("motion", S.MenuMotion, S.HelpMotion, Keys.None, Areas.Anywhere, () => { ToggleSetting(() => App.MotionOff, v => App.MotionOff = v, ""); Speech.Say(S.OnOff(S.MenuMotion.Replace("&", ""), !App.MotionOff)); });
            c.Add("bird", S.MenuBird, S.HelpBird, Keys.None, Areas.Anywhere, () => { ToggleSetting(() => App.BirdOff, v => App.BirdOff = v, ""); Speech.Say(S.OnOff(S.MenuBird.Replace("&", ""), !App.BirdOff)); });
            c.Add("largerpictures", S.MenuLargerPictures, S.HelpLargerPictures, Keys.None, Areas.Anywhere, () => { ToggleSetting(() => App.LargerPictures, v => App.LargerPictures = v, ""); Speech.Say(S.OnOff(S.MenuLargerPictures.Replace("&", ""), App.LargerPictures)); });
            c.Add("describepicture", S.MenuDescribePicture, S.HelpDescribePicture, Keys.W, Areas.Anywhere, () => Speech.Say(App.PicturesOff ? S.PicturesOffSaid : _garden.DescribeNow(B, App)), HasBudget);
            c.Add("darkmode", S.MenuDarkMode, S.HelpDarkMode, Keys.None, Areas.Anywhere, ChooseDarkMode);
            c.Add("birdname", S.MenuBirdName, S.HelpBirdName, Keys.None, Areas.Anywhere, NameBird);
            c.Add("treenumbers", S.MenuTreeNumbers, S.HelpTreeNumbers, Keys.None, Areas.Anywhere, () => { ToggleSetting(() => App.TreeNumbersOnly, v => App.TreeNumbersOnly = v, ""); Speech.Say(S.OnOff(S.MenuTreeNumbers.Replace("&", ""), App.TreeNumbersOnly)); });
            c.Add("growing", S.MenuGrowing, S.HelpGrowing, Keys.None, Areas.Anywhere, ToggleGrowing, HasBudget);
            c.Add("milestones", S.MenuMilestones, S.HelpMilestones, Keys.None, Areas.Anywhere, EditMilestones, HasBudget);
            c.Add("growthstyle", S.MenuGrowthStyle, S.HelpGrowthStyle, Keys.None, Areas.Anywhere, ToggleGrowthStyle, HasBudget);
            c.Add("goals", S.MenuGoalsScreen, S.HelpGoalsScreen, Keys.G, Areas.Anywhere, () => ShowGoals(null), () => HasBudget() && _area != Areas.Goals);
            c.Add("newgoal", S.MenuNewGoal, S.HelpNewGoal, Keys.N, Areas.Goals, () => NewGoal(null), () => HasBudget() && B.OpenAccounts().Any());
            c.Add("editgoal", S.MenuEditGoal, S.HelpEditGoal, Keys.Return, Areas.Goals, EditGoal, () => _area == Areas.Goals && _goals.Selected != null);
            c.Add("movegoal", S.MenuMoveGoal, S.HelpMoveGoal, Keys.M, Areas.Goals, MoveBetweenGoals, () => _area == Areas.Goals);
            c.Add("endgoal", S.MenuEndGoal, S.HelpEndGoal, Keys.Delete, Areas.Goals, EndGoal, () => _area == Areas.Goals && _goals.Selected != null);
            c.Add("calculator", S.MenuCalculator, S.HelpCalculator, Keys.X, Areas.Anywhere, OpenCalculator, HasBudget);
            c.Add("leftovers", S.MenuLeftovers, S.HelpLeftovers, Keys.None, Areas.Anywhere, OpenLeftovers, () => HasBudget() && B.OpenAccounts().Any());
            c.Add("skipleftovers", S.MenuSkipLeftovers, S.HelpLeftovers, Keys.Delete, Areas.Home, SkipLeftovers, () => _area == Areas.Home && _home.Selected != null && _home.Selected.Kind == HomeKind.Leftovers);
            // Sounds
            c.Add("soundson", S.MenuSoundsOn, S.HelpSoundsOn, Keys.None, Areas.Anywhere, ToggleSounds);
            c.Add("altsounds", S.MenuAltSounds, S.HelpAltSounds, Keys.None, Areas.Anywhere, ToggleAltSounds);
            c.Add("choosesounds", S.MenuChooseSounds, S.HelpChooseSounds, Keys.None, Areas.Anywhere, ChooseSounds);
            // View: the order of transactions and accounts, and the account screen's columns
            foreach (var k in TxnSorts.All)
            {
                var key = k;
                c.Add("tsort-" + key, S.MenuTxnSort(key), S.HelpTxnSort, Keys.None, Areas.Anywhere, () => SetTxnSort(key, App.TxnSortReversed));
            }
            c.Add("tsortreverse", S.MenuReverseTxns, S.HelpReverseTxns, Keys.Control | Keys.Shift | Keys.R, Areas.Anywhere, () => SetTxnSort(App.TxnSort, !App.TxnSortReversed));
            foreach (var k in AccountSorts.All)
            {
                var key = k;
                c.Add("asort-" + key, S.MenuAccountSort(key), S.HelpAccountSort, Keys.None, Areas.Anywhere, () => SetAccountSort(key, App.AccountSortReversed));
            }
            c.Add("asortreverse", S.MenuReverseAccounts, S.HelpReverseAccounts, Keys.None, Areas.Anywhere, () => SetAccountSort(App.AccountSort, !App.AccountSortReversed));
            c.Add("accountup", S.MenuAccountUp, S.HelpAccountUp, Keys.Control | Keys.Shift | Keys.Up, Areas.Home, () => MoveAccount(-1), CanMoveAccount);
            c.Add("accountdown", S.MenuAccountDown, S.HelpAccountDown, Keys.Control | Keys.Shift | Keys.Down, Areas.Home, () => MoveAccount(1), CanMoveAccount);
            c.Add("columns", S.MenuColumns, S.HelpColumns, Keys.Control | Keys.Shift | Keys.C, Areas.Anywhere, ChooseColumns);
            // Help
            c.Add("help", S.MenuHelp, S.HelpHelp, Keys.F1, Areas.Anywhere, ShowHelp);
            c.Add("readme", S.MenuReadMe, S.HelpReadMe, Keys.F2, Areas.Anywhere, ShowReadMe);
            c.Add("whatsnew", S.MenuWhatsNew, S.HelpWhatsNew, Keys.F3, Areas.Anywhere, () => { if (OpenHelpPage("whats-new")) return; using (var h = new HelpForm(S.WhatsNewText, S.WhatsNewTitle)) h.ShowDialog(this); });
            c.Add("checkupdates", S.MenuCheckUpdates, S.HelpCheckUpdates, Keys.None, Areas.Anywhere, () => CheckForUpdates(true), () => !_checking);
            c.Add("autoupdates", S.MenuCheckAtStart, S.HelpCheckAtStart, Keys.None, Areas.Anywhere, ToggleUpdateCheck);
            c.Add("soundcheck", S.MenuSoundCheck, S.HelpSoundCheck, Keys.None, Areas.Anywhere, () =>
            {
                string report = Sounds.CheckReport();
                try { Clipboard.SetText(report); } catch { }
                using (var h = new HelpForm(S.SoundCheckIntro + "\r\n\r\n" + report.Replace("\n", "\r\n").Replace("\r\r", "\r"), S.SoundCheckTitle)) h.ShowDialog(this);
            });
            c.Add("about", S.MenuAbout, S.HelpAbout, Keys.None, Areas.Anywhere, () => Ui.Info(this, S.AboutText));
        }

        void BuildMenu()
        {
            Func<string, string[], ToolStripMenuItem> menu = (text, ids) =>
            {
                var m = new ToolStripMenuItem(text);
                foreach (var id in ids)
                {
                    if (id == "-") m.DropDownItems.Add(new ToolStripSeparator());
                    else m.DropDownItems.Add(_cmds.MenuItemFor(id));
                }
                _menu.Items.Add(m);
                return m;
            };
            menu(S.MenuFile, new[] { "newbudget", "openbudget", "save", "restore", "password", "-", "practice", "leavepractice", "restartpractice", "-", "settings", "setup", "startup", "-", "closebudget", "exit" });
            menu(S.MenuEdit, new[] { "undo", "redo" });
            menu(S.MenuAccounts, new[] { "open", "home", "-", "addaccount", "editaccount", "closeaccount", "closedaccounts", "-", "deleteaccount" });
            menu(S.MenuTransactions, new[] { "new", "edit", "clear", "delete", "details", "-", "find", "-", "makerepeat", "-", "import" });
            menu(S.MenuBills, new[] { "bills", "newrec", "editrec", "-", "paid", "billclear", "skip", "postpone", "pause", "endrec" });
            menu(S.MenuBaskets, new[] { "baskets", "setamount", "fillbaskets", "movebasket", "basketup", "basketdown", "-", "prevmonth", "nextmonth", "-", "style", "categories", "-", "coverfrom", "covernow" });
            menu(S.MenuGoals, new[] { "goals", "newgoal", "editgoal", "movegoal", "endgoal", "-", "calculator", "leftovers" });
            menu(S.MenuPictures, new[] { "describepicture", "-", "quickpictures", "-", "pictures", "largerpictures", "darkmode", "speakpictures", "motion", "bird", "birdname", "treenumbers", "-", "growing", "milestones", "growthstyle" });
            menu(S.MenuReports, new[] { "reports", "reportsummary", "-", "savereport", "printreport", "-", "autosummary" });
            menu(S.MenuView, TxnSorts.All.Select(k => "tsort-" + k).Concat(new[] { "tsortreverse", "-" })
                .Concat(AccountSorts.All.Select(k => "asort-" + k)).Concat(new[] { "asortreverse", "accountup", "accountdown", "-", "columns" }).ToArray());
            menu(S.MenuSpeak, new[] { "total", "cleared", "all", "quick", "summary", "-", "ownvoice", "sayfocus" });
            menu(S.MenuSounds, new[] { "quicksounds", "-", "soundson", "altsounds", "-", "choosesounds" });
            menu(S.MenuHelpTop, Updater.Enabled ? new[] { "help", "readme", "whatsnew", "soundcheck", "-", "checkupdates", "autoupdates", "-", "about" } : new[] { "help", "readme", "whatsnew", "soundcheck", "-", "about" });
            var startup = _cmds["startup"].MenuItem;
            startup.Checked = App.Startup == AppSettings.StartupLast;
            _cmds["soundson"].MenuItem.Checked = !App.SoundsMuted;
            UpdateViewChecks();
            _cmds["autosummary"].MenuItem.Checked = App.ReportSummaryAuto;
            _cmds["pictures"].MenuItem.Checked = !App.PicturesOff;
            _cmds["speakpictures"].MenuItem.Checked = !App.PicturesSilent;
            _cmds["motion"].MenuItem.Checked = !App.MotionOff;
            _cmds["bird"].MenuItem.Checked = !App.BirdOff;
            _cmds["treenumbers"].MenuItem.Checked = App.TreeNumbersOnly;
            _cmds["largerpictures"].MenuItem.Checked = App.LargerPictures;
            _cmds["altsounds"].MenuItem.Checked = App.AltSounds;
            if (Updater.Enabled) _cmds["autoupdates"].MenuItem.Checked = App.CheckUpdatesAtStart;
        }

        protected override bool ProcessCmdKey(ref Message msg, Keys keyData)
        {
            const int WM_KEYDOWN = 0x100, WM_SYSKEYDOWN = 0x104;
            if (msg.Msg != WM_KEYDOWN && msg.Msg != WM_SYSKEYDOWN) return base.ProcessCmdKey(ref msg, keyData);
            bool listFocused = _home.List.Focused || _register.List.Focused || _bills.List.Focused || _baskets.List.Focused || _goals.List.Focused || _reports.List.Focused;
            // After a budget opens nothing is selected; the first arrow key goes to the first row.
            // Windows' own list already does this (and reads the row once), so this is only for other systems.
            if (Environment.OSVersion.Platform != PlatformID.Win32NT && _home.List.Focused && _home.List.SelectedItems.Count == 0 && _home.List.Items.Count > 0 &&
                (keyData == Keys.Down || keyData == Keys.Up || keyData == Keys.Home || keyData == Keys.End))
            {
                ListHelp.Select(_home.List, keyData == Keys.End ? _home.List.Items.Count - 1 : 0);
                return true;
            }
            Keys code = keyData & Keys.KeyCode;
            bool plain = (keyData & (Keys.Control | Keys.Alt)) == 0 && !(code >= Keys.F1 && code <= Keys.F24);
            if (!plain || listFocused)
            {
                var cmd = _cmds.Find(keyData, _area);
                if (cmd != null)
                {
                    cmd.Run();
                    return true;
                }
            }
            return base.ProcessCmdKey(ref msg, keyData);
        }

        // ---------------------------------------------------------------- startup, open, close

        void Startup()
        {
            bool updated = App.FirstRunDone && App.LastVersion != null && App.LastVersion != Program.VersionNumber;
            App.LastVersion = Program.VersionNumber;
            Storage.SaveAppSettings(App);
            StartupOpen();
            if (updated) SpeakSoon(S.UpdatedTo(Program.VersionNumber), 2500);
            if (Updater.Enabled && App.FirstRunDone && App.CheckUpdatesAtStart) CheckForUpdates(false);
        }

        void StartupOpen()
        {
            _home.Fill(null, App);
            Text = S.Title(S.ScreenHome, null);
            if (!App.FirstRunDone)
            {
                FirstRun();
                return;
            }
            if (App.Startup == AppSettings.StartupLast && !string.IsNullOrEmpty(App.LastBudget))
            {
                if (File.Exists(App.LastBudget)) { OpenBudget(App.LastBudget); return; }
                Speech.Say(S.LastBudgetMissing(App.LastBudget), false);
            }
            else Speech.Say(S.WelcomeBackNoBudget, false);
            _home.List.Focus();
        }

        /// <param name="speakSummary">false when setup follows straight away and speaks its own summary at the end.</param>
        public bool OpenBudget(string path, bool speakSummary = true)
        {
            _waitingFor = null;
            // Shared budgets: one person at a time.
            var note = InUse.Read(path);
            if (InUse.HeldByOther(note, DateTime.Now))
            {
                StartWaiting(path, note);
                return false;
            }
            if (InUse.Stale(note, DateTime.Now) && !Ui.YesNo(this, S.InUseStale(note.Name, note.Computer, note.SeenAt), false)) return false;
            Budget b;
            LockKey key;
            try { b = Storage.LoadBudget(path, (id, tries) => AskPassword(path, id, tries), out key); }
            catch (BudgetFileException ex) { Ui.Problem(this, ex.Message); return false; }
            catch (PasswordCancelledException) { return false; }
            if (Session != null) Session.SaveWithBackup();
            bool upgraded = false;
            if (b.FormatVersion < Budget.CurrentFormatVersion)
            {
                // A newer Money Grove stores more. Keep a copy of the file as it was before saving it the new way.
                try { Storage.MakeBackup(path); } catch (Exception ex) { Ui.Problem(this, S.BackupFailed(ex.Message)); return false; }
                b.FormatVersion = Budget.CurrentFormatVersion;
                try { Storage.SaveBudget(path, b, key); } catch (Exception ex) { Ui.Problem(this, S.SaveFailed(ex.Message)); return false; }
                upgraded = true;
            }
            Session = new BudgetSession(b, path) { Key = key };
            if (!b.IsPractice)
            {
                _openedAt = DateTime.UtcNow.ToString("o");
                InUse.Claim(path, InUse.MyName(App), _openedAt);
                BeginInvoke((Action)(() => OfferConflicts(false)));
            }
            RememberIfAsked();
            Schedule.BankHolidays = b.Settings.UsesBankHolidays;
            Session.Changed += (s, e) => { RefreshCurrent(); NoteSaveState(); };
            // The practice budget is never the one to open next time, or in the recent list.
            if (!b.IsPractice) { App.RememberRecent(path); Storage.SaveAppSettings(App); }
            // Open where Settings says: an account, or Home. (On Home the opening summary says the balances, so no
            // row is focused yet; otherwise JAWS reads a balance twice.)
            _dayShown = Schedule.Today;
            NoticeArrivals();
            var startIn = Ledger.StartAccount(b);
            if (startIn != null) ShowAccount(startIn, null);
            else ShowHome(null, true);
            if (speakSummary) SpeakSummarySoon((b.IsPractice ? S.PracticeOpened + " " : "") + (upgraded ? S.FormatUpgraded + " " : ""));
            return true;
        }

        void SpeakSoon(string text) { SpeakSoon(text, 700); }

        /// <summary>
        /// The opening summary, after a short pause. If something needs attention, one cue sound plays first:
        /// the overdraw sound if an account could go below its buffer, otherwise the bill bell if a bill is due.
        /// </summary>
        void SpeakSummarySoon(string prefix)
        {
            var t = new Timer { Interval = 700 };
            t.Tick += (s, e) =>
            {
                t.Stop(); t.Dispose();
                if (B == null) return;
                var att = Ledger.Attention(B);
                if (att.Any(i => i.Urgency == 0)) Sounds.Play(SoundId.Overdraw);
                else if (att.Any(i => i.Urgency == 1 && B.FindRecurring(i.RecurringId) != null && !B.FindRecurring(i.RecurringId).IsIncome)) Sounds.Play(SoundId.BillDue);
                Speech.Say(prefix + Ledger.OpeningSummary(B), false);
            };
            t.Start();
        }

        /// <summary>Money going out (not a transfer) is fruit the bird carries to a basket: the soft pluck plays after the money sound.</summary>
        static bool CarriesFruitToBasket(TxnDraft d)
        {
            return !d.IsTransfer && d.Kind != TxnDraft.KindRefund && d.Signed < 0;
        }

        static SoundId SoundForDraft(TxnDraft d)
        {
            if (d.IsTransfer) return SoundId.Transfer;
            return d.Signed < 0 ? SoundId.MoneyOut : SoundId.MoneyIn;
        }

        void SpeakSoon(string text, int ms)
        {
            var t = new Timer { Interval = ms };
            t.Tick += (s, e) => { t.Stop(); t.Dispose(); Speech.Say(text, false); };
            t.Start();
        }

        void OpenBudgetDialog()
        {
            using (var d = new OpenFileDialog { Title = S.OpenBudgetTitle, Filter = S.FileFilter, InitialDirectory = DataFolder() })
            {
                if (d.ShowDialog(this) == DialogResult.OK) OpenBudget(d.FileName);
            }
        }

        string DataFolder()
        {
            string f = App.DataFolder;
            if (string.IsNullOrEmpty(f) || !Directory.Exists(f)) f = Storage.DefaultDataFolder;
            return f;
        }

        void NewBudget()
        {
            using (var d = new SaveFileDialog { Title = S.NewBudgetTitle, Filter = S.FileFilter, InitialDirectory = DataFolder(), FileName = S.DefaultBudgetFileName, OverwritePrompt = true })
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                CreateBudgetFile(d.FileName);
                OpenBudget(d.FileName, false);
                AskSetupNowOrLater();
            }
        }

        public void CreateBudgetFile(string path)
        {
            var b = new Budget { Name = Path.GetFileNameWithoutExtension(path) };
            b.FixUp();
            Storage.SaveBudget(path, b);
        }

        // ---------------------------------------------------------------- sharing a budget

        string _openedAt;
        string _waitingFor;
        readonly HashSet<string> _conflictsDeclined = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        /// <summary>Someone else has the budget open: say who, and open it by itself once they close it.</summary>
        void StartWaiting(string path, InUseNote note)
        {
            _waitingFor = path;
            Ui.Info(this, S.InUseWait(Path.GetFileNameWithoutExtension(path), note.Name, note.Computer, note.OpenedAt));
        }

        /// <summary>Every 10 seconds: is the budget being waited for free yet? Every 2 minutes: our note is refreshed, and conflicted copies looked for.</summary>
        void SharingTick(int tick)
        {
            if (_waitingFor != null)
            {
                var n = InUse.Read(_waitingFor);
                if (!InUse.HeldByOther(n, DateTime.Now))
                {
                    string path = _waitingFor;
                    _waitingFor = null;
                    Sounds.Play(SoundId.Startup);
                    Speech.Say(S.InUseFree(Path.GetFileNameWithoutExtension(path)), true);
                    if (Session != null) { Session.SaveWithBackup(); Session = null; }
                    OpenBudget(path);
                }
            }
            if (tick % 12 == 0 && HasBudget() && !B.IsPractice)
            {
                InUse.Claim(Session.Path, InUse.MyName(App), _openedAt);
                OfferConflicts(true);
            }
        }

        /// <summary>Dropbox made a conflicted copy (both changed it at once): offer to combine it.</summary>
        void OfferConflicts(bool quietIfNone)
        {
            if (!HasBudget() || B.IsPractice || _commandDepth > 0 || !Visible) return;
            foreach (var copy in Conflicts.Find(Session.Path))
            {
                if (_conflictsDeclined.Contains(copy)) continue;
                string who = Conflicts.Who(copy);
                if (!Ui.YesNo(this, S.ConflictFound(who, File.GetLastWriteTime(copy)), true)) { _conflictsDeclined.Add(copy); continue; }
                CombineConflict(copy, who);
            }
        }

        void CombineConflict(string copyPath, string who)
        {
            Budget copy;
            LockKey ignored;
            try { copy = Storage.LoadBudget(copyPath, (id, tries) => AskPassword(copyPath, id, tries, false), out ignored, Session.Key); }
            catch (BudgetFileException ex) { Ui.Problem(this, ex.Message); _conflictsDeclined.Add(copyPath); return; }
            catch (PasswordCancelledException) { _conflictsDeclined.Add(copyPath); return; }
            var items = Conflicts.Compare(B, copy);
            if (items.Count > 0)
            {
                if (!MergeDialog.Choose(this, who, items)) { _conflictsDeclined.Add(copyPath); return; }
                int n = 0;
                Do(S.UndoCombine, () => { n = Conflicts.Apply(B, copy, items); });
                Speech.Say(S.Combined(n, who));
            }
            else Speech.Say(S.ConflictNothingNew);
            // The copy goes with the backups, so it's out of the way but can still be restored.
            try
            {
                string folder = Storage.BackupFolder(Session.Path);
                Directory.CreateDirectory(folder);
                string target = Path.Combine(folder, Path.GetFileName(copyPath));
                if (File.Exists(target)) File.Delete(target);
                File.Move(copyPath, target);
            }
            catch { _conflictsDeclined.Add(copyPath); }
        }

        // ---------------------------------------------------------------- the budget's password

        /// <summary>
        /// The password for a locked budget: the one remembered on this computer (first try only), otherwise asked for,
        /// with the hint on this computer after a wrong try. Null: Cancel.
        /// </summary>
        string AskPassword(string path, string budgetId, int tries, bool offerRemember = true)
        {
            if (tries == 0)
            {
                string saved = AppSettings.LocalGet(App.SavedPasswords, budgetId);
                string pw = saved == null ? null : Lock.Unprotect(saved);
                if (pw != null) { _rememberAsked = false; return pw; }
            }
            // A remembered password that didn't work: it's out of date, so forget it.
            if (tries == 1 && AppSettings.LocalGet(App.SavedPasswords, budgetId) != null)
            {
                AppSettings.LocalSet(App.SavedPasswords, budgetId, null);
                Storage.SaveAppSettings(App);
                tries = 0;
            }
            string hint = tries > 0 ? AppSettings.LocalGet(App.PasswordHints, budgetId) : null;
            bool remember;
            string typed = PasswordUi.AskToOpen(this, Path.GetFileNameWithoutExtension(path), tries > 0, hint, offerRemember, out remember);
            if (typed != null && remember)
            {
                // Remembered once it's known to be right: see RememberIfAsked after opening.
                _rememberAsked = true; _rememberFor = budgetId; _rememberPassword = typed;
            }
            else _rememberAsked = false;
            return typed;
        }

        bool _rememberAsked;
        string _rememberFor, _rememberPassword;

        /// <summary>After a locked budget opened with "Remember the password on this computer" checked.</summary>
        void RememberIfAsked()
        {
            if (!_rememberAsked || Session == null || Session.Key == null) return;
            _rememberAsked = false;
            try
            {
                AppSettings.LocalSet(App.SavedPasswords, _rememberFor, Lock.Protect(_rememberPassword));
                Storage.SaveAppSettings(App);
            }
            catch { }
            _rememberPassword = null;
        }

        /// <summary>Is this the open budget's current password?</summary>
        bool IsCurrentPassword(string password)
        {
            if (Session == null || Session.Key == null) return false;
            try { return Lock.Fits(File.ReadAllBytes(Session.Path), Lock.KeyFor(File.ReadAllBytes(Session.Path), password)); }
            catch { return false; }
        }

        /// <summary>File, Password: set one, or change, remove, or update its hint and remembering.</summary>
        void ManagePassword()
        {
            if (!HasBudget() || B.IsPractice) return;
            string id = B.Id;
            string hint = AppSettings.LocalGet(App.PasswordHints, id);
            bool remembered = AppSettings.LocalGet(App.SavedPasswords, id) != null;
            if (Session.Key == null)
            {
                var np = PasswordUi.AskNew(this, false, hint, false, null);
                if (np == null) return;
                ApplyNewPassword(np, null);
                return;
            }
            var choices = new[] { S.PasswordChangeChoice, S.PasswordRemoveChoice, remembered ? S.PasswordForgetChoice : S.PasswordRememberChoice };
            int pick = ChoiceDialog.Ask(this, S.PasswordTitle, S.PasswordManageQuestion(remembered), choices, 0);
            if (pick == 0)
            {
                var np = PasswordUi.AskNew(this, true, hint, remembered, IsCurrentPassword);
                if (np != null) ApplyNewPassword(np, Session.Key);
            }
            else if (pick == 1)
            {
                if (PasswordUi.AskCurrent(this, S.PasswordRemoveTitle, S.PasswordRemoveText, IsCurrentPassword) == null) return;
                var old = Session.Key;
                Session.Key = null;
                if (!Session.Save()) { Session.Key = old; Ui.Problem(this, Session.LastError); return; }
                int skipped = Storage.RelockBackups(Session.Path, old, null, id);
                AppSettings.LocalSet(App.PasswordHints, id, null);
                AppSettings.LocalSet(App.SavedPasswords, id, null);
                Storage.SaveAppSettings(App);
                Speech.Say(S.PasswordRemoved + (skipped > 0 ? " " + S.BackupsNotChanged(skipped) : ""));
            }
            else if (pick == 2 && remembered)
            {
                AppSettings.LocalSet(App.SavedPasswords, id, null);
                Storage.SaveAppSettings(App);
                Speech.Say(S.PasswordForgotten);
            }
            else if (pick == 2)
            {
                string pw = PasswordUi.AskCurrent(this, S.PasswordRememberTitle, S.RememberPasswordHelp, IsCurrentPassword);
                if (pw == null) return;
                try { AppSettings.LocalSet(App.SavedPasswords, id, Lock.Protect(pw)); Storage.SaveAppSettings(App); Speech.Say(S.PasswordRemembered); }
                catch (Exception ex) { Ui.Problem(this, S.SaveFailed(ex.Message)); }
            }
        }

        void ApplyNewPassword(PasswordUi.NewPassword np, LockKey old)
        {
            string id = B.Id;
            LockKey key;
            try { key = Lock.NewKey(np.Password); }
            catch (Exception ex) { Ui.Problem(this, S.SaveFailed(ex.Message)); return; }
            Session.Key = key;
            if (!Session.Save()) { Session.Key = old; Ui.Problem(this, Session.LastError); return; }
            // Backups get the same lock, so none is left open (or opens with the old password).
            int skipped = Storage.RelockBackups(Session.Path, old, key, id);
            AppSettings.LocalSet(App.PasswordHints, id, string.IsNullOrWhiteSpace(np.Hint) ? null : np.Hint);
            try { AppSettings.LocalSet(App.SavedPasswords, id, np.Remember ? Lock.Protect(np.Password) : null); } catch { }
            Storage.SaveAppSettings(App);
            Speech.Say((old == null ? S.PasswordSet : S.PasswordChanged) + (skipped > 0 ? " " + S.BackupsNotChanged(skipped) : ""));
        }

        // ---------------------------------------------------------------- the practice budget

        /// <summary>The real budget that was open before the practice one, to go back to.</summary>
        string _beforePractice;

        void OpenPractice()
        {
            string path = Practice.FilePath;
            if (File.Exists(path))
            {
                int pick = ChoiceDialog.Ask(this, S.PracticeTitle, S.PracticeAgainQuestion, S.PracticeAgainChoices, 0);
                if (pick < 0) return;
                if (pick == 1) path = MakePractice();
            }
            else path = MakePractice();
            if (path == null) return;
            if (HasBudget() && !B.IsPractice) _beforePractice = Session.Path;
            OpenBudget(path);
        }

        string MakePractice()
        {
            try { return Practice.CreateFresh(); }
            catch (Exception ex) { Ui.Problem(this, S.SaveFailed(ex.Message)); return null; }
        }

        void RestartPractice()
        {
            if (!HasBudget() || !B.IsPractice) return;
            if (!Ui.YesNo(this, S.PracticeRestartQuestion, true)) return;
            Session.Save();
            Session = null;
            string path = MakePractice();
            if (path != null) OpenBudget(path);
        }

        void LeavePractice()
        {
            if (!HasBudget() || !B.IsPractice) return;
            Session.Save();
            Session = null;
            string back = _beforePractice ?? App.LastBudget;
            _beforePractice = null;
            if (!string.IsNullOrEmpty(back) && File.Exists(back) && OpenBudget(back, false))
            {
                Speech.Say(S.PracticeLeftTo(B.Name), true);
                return;
            }
            ShowHome(null);
            Speech.Say(S.PracticeLeft);
        }

        void CloseBudget()
        {
            if (Session == null) return;
            if (!Session.SaveWithBackup() && Session.LastError != null) Ui.Problem(this, Session.LastError);
            Session = null;
            ShowHome(null);
            Speech.Say(S.BudgetClosed);
        }

        void OnClosingApp()
        {
            if (Session != null) { Session.SaveWithBackup(); InUse.Release(Session.Path); }
            Storage.SaveAppSettings(App);
        }

        void SaveAndBackup()
        {
            if (Session.SaveWithBackup())
            {
                bool wasTrouble = _garden.SaveTrouble;
                NoteSaveState();
                _garden.Settle();
                string info = wasTrouble ? S.SaveWorksAgain : "";
                if (PicturesState.Spoken && !App.BirdOff) info = (info + " " + S.BirdSettled(App.BirdName)).Trim();
                SoundAndWords(SoundId.Saved, S.SavedAndBackedUp, info);
            }
            else
            {
                NoteSaveState();
                Ui.Problem(this, Session.LastError);
            }
        }

        /// <summary>
        /// After any save: when one fails, the gentle warning sound (once, until saving works again) and the loose
        /// twig in the picture; when saving works again, the nest is mended.
        /// </summary>
        void NoteSaveState()
        {
            bool bad = Session != null && Session.LastError != null;
            if (bad && !_garden.SaveTrouble) Sounds.Play(SoundId.SaveFailed);
            _garden.SaveTrouble = bad;
        }

        /// <summary>
        /// A sound, then words: all of them, only the ones the sound doesn't already say, or none, as chosen in
        /// Settings. When the sound won't be heard (sounds off), everything is said.
        /// </summary>
        void SoundAndWords(SoundId id, string echo, string info, bool played = false)
        {
            bool heard = Sounds.IsOn(id);
            if (!played) Sounds.Play(id);
            string mode = heard ? App.SoundWords ?? S.SoundWordsAll : S.SoundWordsAll;
            string text = mode == S.SoundWordsNone ? "" : mode == S.SoundWordsBrief ? info : (echo + " " + info);
            if (!string.IsNullOrWhiteSpace(text)) Speech.Say(text.Trim());
        }

        /// <summary>Words after a sound that's already played: unless Settings says not to speak for features with sounds.</summary>
        void WordsAfterSound(SoundId id, string text)
        {
            bool heard = Sounds.IsOn(id);
            if (heard && App.SoundWords == S.SoundWordsNone) return;
            Speech.Say(text);
        }

        void ToggleSounds()
        {
            App.SoundsMuted = !App.SoundsMuted;
            _cmds["soundson"].MenuItem.Checked = !App.SoundsMuted;
            Storage.SaveAppSettings(App);
            Speech.Say(App.SoundsMuted ? S.SoundsOffSaid : S.SoundsOnSaid);
        }

        void ToggleAltSounds()
        {
            App.AltSounds = !App.AltSounds;
            _cmds["altsounds"].MenuItem.Checked = App.AltSounds;
            Storage.SaveAppSettings(App);
            Sounds.PlayThenSay(SoundId.MoneyIn, App.AltSounds ? S.AltSoundsOnSaid : S.AltSoundsOffSaid);
        }

        void ChooseSounds()
        {
            using (var d = new SoundsDialog(App))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                d.Apply(App);
                _cmds["altsounds"].MenuItem.Checked = App.AltSounds;
                Storage.SaveAppSettings(App);
                Speech.Say(S.SoundsSaved);
            }
        }

        void ToggleStartup()
        {
            App.Startup = App.Startup == AppSettings.StartupLast ? AppSettings.StartupNothing : AppSettings.StartupLast;
            _cmds["startup"].MenuItem.Checked = App.Startup == AppSettings.StartupLast;
            Storage.SaveAppSettings(App);
            Speech.Say(App.Startup == AppSettings.StartupLast ? S.StartupOn : S.StartupOff);
        }

        void RestoreBackup()
        {
            var list = Storage.ListBackups(Session.Path);
            if (list.Count == 0) { Ui.Info(this, S.NoBackups); return; }
            var names = list.Select(f => S.BackupItem(File.GetLastWriteTime(f))).ToList();
            int i = ChoiceDialog.Ask(this, S.RestoreTitle, S.RestoreQuestion, names, 0, false, S.RestoreButton);
            if (i < 0) return;
            if (!Ui.YesNo(this, S.RestoreConfirm(names[i]), false)) return;
            Budget restored;
            LockKey ignored;
            try { restored = Storage.LoadBudget(list[i], (id, tries) => AskPassword(list[i], id, tries, false), out ignored, Session.Key); }
            catch (BudgetFileException ex) { Ui.Problem(this, ex.Message); return; }
            catch (PasswordCancelledException) { return; }
            // A restored backup keeps the budget's current password (or none).
            Session.SaveWithBackup();
            Session.ReplaceWith(restored);
            ShowHome(null);
            Speech.Say(S.Restored(names[i]));
        }

        // ---------------------------------------------------------------- screens

        void ShowHome(string selectAccountId, bool opening = false)
        {
            _area = Areas.Home;
            HideAllBut(_home);
            _home.Fill(B, App, selectAccountId, opening && B != null && B.OpenAccounts().Any());
            Text = S.Title(S.ScreenHome, B == null ? null : B.Name);
            FocusIfActive(_home.List);
        }

        void ShowAccount(Account a, string selectTxnId)
        {
            _area = Areas.Account;
            _registerAccountId = a.Id;
            HideAllBut(_register);
            _register.Fill(B, a, selectTxnId);
            Text = S.Title(a.Name, B.Name);
            FocusIfActive(_register.List);
        }

        void HideAllBut(Control shown)
        {
            foreach (Control v in new Control[] { _home, _register, _bills, _baskets, _goals, _reports }) if (v != shown) v.Visible = false;
            shown.Visible = true;
            UpdateGarden();
        }

        void ShowBaskets(string selectBasket, string month)
        {
            _area = Areas.Baskets;
            HideAllBut(_baskets);
            _baskets.Month = month;
            _baskets.Fill(B, selectBasket);
            Text = S.Title(S.ScreenBaskets(month), B.Name);
            FocusIfActive(_baskets.List);
            if (!Baskets.UsesPlans(B)) Speech.Say(S.UndecidedOrTracking(Baskets.Style(B)), false);
        }

        void ShowReports()
        {
            _area = Areas.Reports;
            HideAllBut(_reports);
            _reports.Fill(B);
            Text = S.Title(S.ScreenReports, B.Name);
            FocusIfActive(_reports.ReportBox);
            if (App.ReportSummaryAuto && _reports.Current != null) Speech.Say(_reports.Current.Summary, false);
        }

        void SaveReport()
        {
            var r = _reports.Current;
            if (r == null) return;
            using (var dlg = new SaveFileDialog { Filter = S.SaveReportFilter, FileName = (r.Title + " " + r.Period).Replace("/", "-").Replace(":", ""), AddExtension = true, OverwritePrompt = true })
            {
                if (dlg.ShowDialog(this) != DialogResult.OK) return;
                try
                {
                    bool csv = dlg.FilterIndex == 2 || dlg.FileName.EndsWith(".csv", StringComparison.OrdinalIgnoreCase);
                    System.IO.File.WriteAllText(dlg.FileName, csv ? Reports.Csv(r) : Reports.Html(r), new System.Text.UTF8Encoding(true));
                    Speech.Say(S.ReportSaved(System.IO.Path.GetFileName(dlg.FileName)));
                }
                catch (Exception ex) when (ex is System.IO.IOException || ex is UnauthorizedAccessException) { Ui.Problem(this, ex.Message); }
            }
        }

        void PrintReport()
        {
            var r = _reports.Current;
            if (r == null) return;
            try
            {
                if (_printer == null)
                {
                    _printer = new WebBrowser { ScriptErrorsSuppressed = true, Visible = false, Size = new Size(1, 1) };
                    Controls.Add(_printer);
                    _printer.DocumentCompleted += (s, e) =>
                    {
                        try { _printer.ShowPrintDialog(); }
                        catch (Exception ex) { Ui.Problem(this, S.PrintFailed(ex.Message)); }
                    };
                }
                _printer.DocumentText = Reports.Html(r);
            }
            catch (Exception ex) { Ui.Problem(this, S.PrintFailed(ex.Message)); }
        }

        void ToggleAutoSummary()
        {
            App.ReportSummaryAuto = !App.ReportSummaryAuto;
            Storage.SaveAppSettings(App);
            _cmds["autosummary"].MenuItem.Checked = App.ReportSummaryAuto;
            Speech.Say(App.ReportSummaryAuto ? S.AutoSummaryOn : S.AutoSummaryOff);
        }

        void ShowGoals(string selectId)
        {
            _area = Areas.Goals;
            HideAllBut(_goals);
            _goals.Fill(B, selectId);
            Text = S.Title(S.ScreenGoals, B.Name);
            FocusIfActive(_goals.List);
        }

        void ShowBills(string selectId)
        {
            _area = Areas.Bills;
            HideAllBut(_bills);
            _bills.Fill(B, selectId);
            Text = S.Title(S.ScreenBills, B.Name);
            FocusIfActive(_bills.List);
        }

        /// <summary>Moves focus only when this window is the one in use, so a setup or other window open on top keeps focus.</summary>
        void FocusIfActive(Control c)
        {
            if (c.Focused) return;
            foreach (Form f in Application.OpenForms)
                if (f != this && f.Visible && f.Modal) return;   // setup or a dialog is open on top: leave its focus alone
            c.Focus();
        }

        /// <summary>The id of the row next to the selected one, to land on after it's deleted.</summary>
        static string NeighborId(ListView lv)
        {
            int i = ListHelp.Current(lv);
            Func<int, string> idAt = k =>
            {
                if (k < 0 || k >= lv.Items.Count) return null;
                var tag = lv.Items[k].Tag;
                return tag is Txn ? ((Txn)tag).Id : tag is Recurring ? ((Recurring)tag).Id : null;
            };
            return idAt(i + 1) ?? idAt(i - 1);
        }

        void FocusList()
        {
            var list = _area == Areas.Account ? _register.List : _area == Areas.Bills ? _bills.List
                     : _area == Areas.Baskets ? _baskets.List : _area == Areas.Goals ? _goals.List : _area == Areas.Reports ? _reports.List : _home.List;
            if (list.Visible) FocusIfActive(list);
        }

        Account CurrentRegisterAccount()
        {
            if (B == null || _registerAccountId == null) return null;
            var a = B.FindAccount(_registerAccountId);
            return a == null || a.Closed ? null : a;
        }

        void RefreshCurrent()
        {
            if (B != null) Schedule.BankHolidays = B.Settings.UsesBankHolidays;
            if (_area == Areas.Account)
            {
                var a = CurrentRegisterAccount();
                if (a == null) ShowHome(null);
                else { _register.Fill(B, a, _selectAfterChange); Text = S.Title(a.Name, B.Name); }
            }
            else if (_area == Areas.Bills) _bills.Fill(B, _selectAfterChange);
            else if (_area == Areas.Baskets) { _baskets.Fill(B, _selectAfterChange); Text = S.Title(S.ScreenBaskets(_baskets.Month), B.Name); }
            else if (_area == Areas.Goals) _goals.Fill(B, _selectAfterChange);
            else if (_area == Areas.Reports) _reports.Fill(B);
            else _home.Fill(B, App, _selectAfterChange);
            _selectAfterChange = null;
            UpdateGarden();
        }

        /// <summary>The account the user is working with: the open account screen, or the selected account on Home.</summary>
        Account ContextAccount(bool allowOnlyOne)
        {
            if (B == null) return null;
            if (_area == Areas.Account) return CurrentRegisterAccount();
            if (_area == Areas.Bills)
            {
                var r = _bills.Selected;
                var ra = r == null ? null : B.FindAccount(r.AccountId);
                if (ra != null && !ra.Closed) return ra;
                if (!allowOnlyOne) return null;
                var only = B.OpenAccounts().ToList();
                return only.Count == 1 ? only[0] : null;
            }
            var e = _home.Selected;
            if (e != null && (e.Kind == HomeKind.Account || e.Kind == HomeKind.Attention))
            {
                var a = B.FindAccount(e.Id);
                if (a != null && !a.Closed) return a;
            }
            if (allowOnlyOne)
            {
                var open = B.OpenAccounts().ToList();
                if (open.Count == 1) return open[0];
            }
            return null;
        }

        Account AskWhichAccount(string question)
        {
            var open = B.OpenAccounts().ToList();
            if (open.Count == 0) return null;
            if (open.Count == 1) return open[0];
            int i = ChoiceDialog.Ask(this, S.AppName, question, open.Select(a => a.Name).ToList(), 0);
            return i >= 0 ? open[i] : null;
        }

        string FirstAccountId()
        {
            var a = B == null ? null : B.OpenAccounts().FirstOrDefault();
            return a == null ? null : a.Id;
        }

        void OpenSelected()
        {
            var e = _home.Selected;
            if (e == null) return;
            switch (e.Kind)
            {
                case HomeKind.Account:
                case HomeKind.Attention:
                    var a = B.FindAccount(e.Id);
                    if (a != null) ShowAccount(a, null);
                    break;
                case HomeKind.Bill: ShowBills(e.Id); break;
                case HomeKind.BillsNote: ShowBills(null); break;
                case HomeKind.Basket: ShowBaskets(e.Id, Baskets.ThisMonth); break;
                case HomeKind.Leftovers: OpenLeftovers(); break;
                case HomeKind.ImportQuestion: AnswerImportQuestion(e.Id); break;
                case HomeKind.AddAccount: AddAccountAsk(); break;
                case HomeKind.RunSetup: RunSetupAssistant(); break;
                case HomeKind.OpenRecent: OpenBudget(e.Id); break;
                case HomeKind.NewBudget: NewBudget(); break;
                case HomeKind.Practice: OpenPractice(); break;
                case HomeKind.LeavePractice: LeavePractice(); break;
                case HomeKind.OpenOther: OpenBudgetDialog(); break;
                default: Speech.Say(_home.List.FocusedItem == null ? "" : _home.List.FocusedItem.Text); break;
            }
        }

        /// <summary>The row to put the user on after the next change (a transaction, bill or account id).</summary>
        string _selectAfterChange;

        int _commandDepth;
        readonly List<string> _pendingFills = new List<string>();

        void Do(string description, Action change, string selectAfter = null)
        {
            if (selectAfter != null) _selectAfterChange = selectAfter;
            // Notice income that this change brings in, to ask where it goes once the command is done.
            var txnsBefore = new HashSet<string>(B.Transactions.Select(t => t.Id));
            var asking = change;
            change = () =>
            {
                asking();
                foreach (var t in B.Transactions)
                {
                    if (txnsBefore.Contains(t.Id)) continue;
                    if (Baskets.AsksWhereItGoes(B, t)) _pendingFills.Add(t.Id);
                }
            };
            var reachedBefore = Goals.ReachedIds(B);
            var owedBefore = OwedNow();
            var inner = change;
            change = () =>
            {
                inner();
                Celebrate(reachedBefore, owedBefore);
            };
            if (!Session.Change(description, change) && Session.LastError != null) Ui.Problem(this, Session.LastError);
        }

        Dictionary<string, decimal> OwedNow()
        {
            return B.OpenAccounts().Where(x => x.IsCredit).ToDictionary(x => x.Id, x => Ledger.Total(B, x));
        }

        /// <summary>Goals reached, cards or loans paid off, and trees grown since the state given: their sounds and words.</summary>
        void Celebrate(HashSet<string> reachedBefore, Dictionary<string, decimal> owedBefore)
        {
            {
                // The moment a goal is reached: the warm flourish, then a short message after whatever is said next.
                var newly = B.Goals.Where(g => !reachedBefore.Contains(g.Id) && Goals.IsReached(B, g)).ToList();
                // A card or loan just paid off: the same flourish (unless its own payoff goal is already being announced).
                var paidOff = B.OpenAccounts().Where(x => x.IsCredit && owedBefore.ContainsKey(x.Id) && owedBefore[x.Id] < 0 && Ledger.Total(B, x) >= 0
                    && Ledger.WorthCelebrating(B, x) && !newly.Any(g => g.AccountId == x.Id)).ToList();
                if (paidOff.Count > 0)
                    Speech.QueueSoundAfterNext(SoundId.GoalReached, string.Join(" ", paidOff.Select(x => S.PaidOffSaid(x.Name, App.BirdName, PicturesState.Spoken && !App.BirdOff && !App.PicturesOff))));
                // Trees grow a stage, and never go back one.
                var grew = Trees.Update(B);
                if (newly.Count > 0) Speech.QueueSoundAfterNext(SoundId.GoalReached, string.Join(" ", newly.Select(S.GoalReachedSaid)));
                // A tree grew: the leaf rustle always (it's the sound for it), and its words when pictures are spoken.
                if (grew.Count > 0)
                    Speech.QueueSoundAfterNext(SoundId.LeafRustle, PicturesState.Spoken ? string.Join(" ", grew.Select(a => S.TreeGrew(a, a.TreeStage))) : "");
            }
        }

        /// <summary>
        /// A new day: entries dated later whose day has come now count. Celebrate what they bring about (a goal
        /// reached, a card paid off, a tree grown) and ask where income goes, just as if they'd been entered today.
        /// Runs when a budget opens, and when the date changes while Money Grove is open.
        /// </summary>
        void NoticeArrivals()
        {
            if (!HasBudget()) return;
            var today = Schedule.Today;
            string last = B.Settings.ArrivalsCheckedThrough;
            if (string.IsNullOrEmpty(last))
            {
                B.Settings.ArrivalsCheckedThrough = Account.DateText(today);
                Session.Save();
                return;
            }
            DateTime since = Account.ParseDate(last);
            if (since >= today) return;
            var arrived = Ledger.Arrived(B, since);
            B.Settings.ArrivalsCheckedThrough = Account.DateText(today);
            if (arrived.Count > 0)
            {
                var reachedBefore = Schedule.AsOf(since, () => Goals.ReachedIds(B));
                var owedBefore = Schedule.AsOf(since, OwedNow);
                Celebrate(reachedBefore, owedBefore);
                foreach (var t in arrived) if (Baskets.AsksWhereItGoes(B, t)) _pendingFills.Add(t.Id);
                RefreshCurrent();
            }
            Session.Save();
            if (_commandDepth == 0 && _pendingFills.Count > 0) BeginInvoke((Action)OfferPendingFills);
        }

        DateTime _dayShown = Schedule.Today;

        void Undo()
        {
            string checkedThrough = B == null ? null : B.Settings.ArrivalsCheckedThrough;
            string what = Session.Undo();
            KeepArrivalsChecked(checkedThrough);
            if (what != null) Speech.Say(S.Undid(what));
        }

        void Redo()
        {
            string checkedThrough = B == null ? null : B.Settings.ArrivalsCheckedThrough;
            string what = Session.Redo();
            KeepArrivalsChecked(checkedThrough);
            if (what != null) Speech.Say(S.Redid(what));
        }

        /// <summary>
        /// Undo puts the budget back as it was, but days already noticed stay noticed: otherwise undoing something
        /// from yesterday would announce today's arrivals a second time.
        /// </summary>
        void KeepArrivalsChecked(string checkedThrough)
        {
            if (B == null || string.IsNullOrEmpty(checkedThrough)) return;
            string now = B.Settings.ArrivalsCheckedThrough;
            if (string.IsNullOrEmpty(now) || string.CompareOrdinal(now, checkedThrough) < 0)
            {
                B.Settings.ArrivalsCheckedThrough = checkedThrough;
                Session.Save();
            }
        }

        // ---------------------------------------------------------------- accounts

        /// <summary>Asks whether to type the account in or bring it in from a statement or file, then adds it.</summary>
        void AddAccountAsk()
        {
            int how = ChoiceDialog.Ask(this, S.AddAccountTitle, S.AddAccountHow, new[] { S.FirstAccountTyped, S.FirstAccountFromFile }, 0);
            if (how < 0) return;
            if (how == 0) AddAccount(null);
            else ImportStatement(this, true);
        }

        public Account AddAccount(string title)
        {
            using (var d = new AccountDialog(title ?? S.AddAccountTitle, null))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return null;
                var a = d.Apply(new Account());
                Do(S.UndoAddAccount(a.Name), () => B.Accounts.Add(a), a.Id);
                Speech.Say(S.AccountAdded(a.Name, Money.Balance(a, a.StartingBalance, true)));
                return a;
            }
        }

        void EditAccount()
        {
            var a = ContextAccount(false);
            if (a == null) return;
            using (var d = new AccountDialog(S.EditAccountTitle(a.Name), a))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                string id = a.Id;
                Do(S.UndoEditAccount(a.Name), () => d.Apply(B.FindAccount(id)));
                Speech.Say(S.AccountSaved(B.FindAccount(id).Name));
            }
        }

        void CloseAccount()
        {
            var a = ContextAccount(false);
            if (a == null) return;
            string id = a.Id;
            decimal total = Ledger.Total(B, a);
            if (total != 0)
            {
                bool hasOthers = B.OpenAccounts().Any(x => x.Id != id);
                var choices = new List<string>();
                if (hasOthers) choices.Add(S.CloseMoveIt);
                choices.Add(S.CloseRecordWithdrawn);
                choices.Add(S.CloseAnyway);
                int i = ChoiceDialog.Ask(this, S.CloseAccountTitle(a.Name), S.CloseMoneyLeft(a, total), choices, 0);
                if (i < 0) return;
                string pick = choices[i];
                if (pick == S.CloseMoveIt)
                {
                    var draft = new TxnDraft { Kind = total > 0 ? TxnDraft.KindTransferOut : TxnDraft.KindTransferIn, Amount = Math.Abs(total), Memo = S.ClosingMemo };
                    if (!EditTransactionLoop(a, null, draft)) return;
                }
                else if (pick == S.CloseRecordWithdrawn)
                {
                    Do(S.UndoRecordWithdrawn, () => B.Transactions.Add(new Txn
                    {
                        AccountId = id, Amount = -total, Kind = total > 0 ? TxnKinds.MoneyOut : TxnKinds.MoneyIn,
                        Payee = S.ClosingPayee, Cleared = true, ClearedOn = Account.DateText(DateTime.Today)
                    }));
                }
            }
            a = B.FindAccount(id);
            int waiting = Ledger.UnclearedCount(B, a);
            if (waiting > 0)
            {
                int i = ChoiceDialog.Ask(this, S.CloseAccountTitle(a.Name), S.CloseUncleared(waiting), new[] { S.CloseClearAll, S.CloseLeaveUncleared }, 1);
                if (i < 0) return;
                if (i == 0) Sounds.Play(SoundId.Cleared);
                if (i == 0) Do(S.UndoClearAll, () => { foreach (var t in Ledger.Of(B, B.FindAccount(id)).Where(t => !t.Cleared)) { t.Cleared = true; t.ClearedOn = Account.DateText(DateTime.Today); } });
            }
            // Bills, income and transfers that use this account.
            foreach (var rid in B.Recurring.Where(x => x.AccountId == id || x.ToAccountId == id).Select(x => x.Id).ToList())
            {
                var rec = B.FindRecurring(rid);
                var others = B.OpenAccounts().Where(x => x.Id != id && x.Id != (rec.AccountId == id ? rec.ToAccountId : rec.AccountId)).ToList();
                var options = new List<string> { S.CloseRecPause };
                if (others.Count > 0) options.Add(S.CloseRecOther);
                options.Add(S.CloseRecEnd);
                int pick = ChoiceDialog.Ask(this, S.CloseAccountTitle(a.Name), S.CloseRecQuestion(rec, a.Name), options, 0);
                if (pick < 0) return;
                string choice = options[pick];
                if (choice == S.CloseRecPause) Do(S.UndoPause, () => B.FindRecurring(rid).Paused = true);
                else if (choice == S.CloseRecEnd) Do(S.UndoEndRec, () => B.Recurring.Remove(B.FindRecurring(rid)));
                else
                {
                    int w = ChoiceDialog.Ask(this, S.CloseAccountTitle(a.Name), S.WhichAccountFor(rec.Name), others.Select(x => x.Name).ToList(), 0);
                    if (w < 0) { Do(S.UndoPause, () => B.FindRecurring(rid).Paused = true); continue; }
                    string newId = others[w].Id;
                    Do(S.UndoRecAccount, () =>
                    {
                        var x = B.FindRecurring(rid);
                        if (x.AccountId == id) x.AccountId = newId; else x.ToAccountId = newId;
                    });
                }
            }
            a = B.FindAccount(id);
            string name = a.Name;
            Do(S.UndoCloseAccount(name), () => B.FindAccount(id).Closed = true);
            ShowHome(null);
            Speech.Say(S.AccountClosed(name));
        }

        void DeleteAccount()
        {
            var a = ContextAccount(false);
            if (a == null)
            {
                var all = B.Accounts.OrderBy(x => x.Closed).ToList();
                int i = ChoiceDialog.Ask(this, S.DeleteAccountTitle, S.DeleteWhichAccount, all.Select(x => x.Closed ? S.ClosedName(x.Name) : x.Name).ToList(), 0);
                if (i < 0) return;
                a = all[i];
            }
            var sum = AccountTools.Summary(B, a.Id);
            if (!Ui.YesNo(this, S.DeleteAccountQuestion(a.Name, sum.Transactions, sum.Recurring, sum.Goals, sum.Transfers, a.Closed), false)) return;
            string id = a.Id, name = a.Name;
            Do(S.UndoDeleteAccount(name), () => AccountTools.Delete(B, id));
            ShowHome(null);
            Speech.Say(S.AccountDeleted(name));
        }

        void ClosedAccounts()
        {
            var closed = B.Accounts.Where(x => x.Closed).ToList();
            if (closed.Count == 0) { Ui.Info(this, S.NoClosedAccounts); return; }
            int i = ChoiceDialog.Ask(this, S.ClosedAccountsTitle, S.ClosedAccountsQuestion, closed.Select(x => x.Name).ToList(), 0, false, S.ReopenButton);
            if (i < 0) return;
            string id = closed[i].Id, name = closed[i].Name;
            Do(S.UndoReopen(name), () => B.FindAccount(id).Closed = false);
            ShowHome(id);
            Speech.Say(S.AccountReopened(name));
        }

        // ---------------------------------------------------------------- transactions

        void NewTransaction()
        {
            var a = ContextAccount(true) ?? AskWhichAccount(S.WhichAccountQuestion);
            if (a == null) return;
            EditTransactionLoop(a, null, null);
        }

        void EditTransaction()
        {
            var t = _register.Selected;
            var a = CurrentRegisterAccount();
            if (t == null || a == null) return;
            EditTransactionLoop(a, t, null);
        }

        /// <summary>
        /// Shows the transaction form until the user saves or cancels, handling "move money from another account first"
        /// along the way. Returns what the user entered, or null if cancelled.
        /// </summary>
        TxnDraft AskForTransaction(string accountId, string existingId, TxnDraft draft, bool offerRepeat, out bool acceptedOverdraw)
        {
            acceptedOverdraw = false;
            while (true)
            {
                var account = B.FindAccount(accountId);
                var existing = B.FindTxn(existingId);
                using (var d = new TransactionDialog(B, account, existing, draft, offerRepeat))
                {
                    // Its sounds play as the window closes, before the screen reader moves on to the list.
                    bool wasCleared = existing != null && existing.Cleared, adding = existing == null;
                    d.SoundsOnOk = () =>
                    {
                        var ids = new List<SoundId>();
                        if (d.Draft.Cleared && !wasCleared) ids.Add(SoundId.Cleared);
                        if (adding) ids.Add(SoundForDraft(d.Draft));
                        if (adding && CarriesFruitToBasket(d.Draft)) ids.Add(SoundId.FruitPluck);   // the bird carries the fruit to its basket
                        return ids;
                    };
                    var r = d.ShowDialog(this);
                    draft = d.Draft;
                    draft.SoundPlayed = d.PlayedOnOk;
                    if (d.WantsMoveMoney)
                    {
                        // Money is short in the account the money leaves; bring some in, then come back to this form.
                        var shortAccount = draft.Kind == TxnDraft.KindTransferIn ? B.FindAccount(draft.OtherAccountId) : account;
                        var info = TxnEditor.Check(B, account, draft, existing);
                        var move = new TxnDraft { Kind = TxnDraft.KindTransferIn, Amount = info == null ? 0 : Math.Ceiling(info.Shortfall * 100) / 100 };
                        var donor = B.OpenAccounts().FirstOrDefault(x => x.Id != shortAccount.Id && x.Id != draft.OtherAccountId)
                                    ?? B.OpenAccounts().FirstOrDefault(x => x.Id != shortAccount.Id);
                        if (donor == null) { Ui.Info(this, S.NoOtherAccounts); continue; }
                        move.OtherAccountId = donor.Id;
                        EditTransactionLoop(shortAccount, null, move);
                        continue;
                    }
                    if (r != DialogResult.OK) return null;
                    acceptedOverdraw = d.AcceptedOverdraw;
                    return d.Draft;
                }
            }
        }

        /// <summary>Shows the transaction form until it is saved or cancelled. Returns true when saved.</summary>
        bool EditTransactionLoop(Account account, Txn existing, TxnDraft draft)
        {
            string accountId = account.Id, existingId = existing == null ? null : existing.Id;
            bool overdraw;
            var dr = AskForTransaction(accountId, existingId, draft, existing == null, out overdraw);
            if (dr == null) return false;
            existing = B.FindTxn(existingId);
            bool wasCleared = existing != null && existing.Cleared;

            // New money into or out of a savings account that holds goals: which goal is it for?
            string goalHere = null, goalThere = null;
            if (existing == null)
            {
                goalHere = AskWhichGoal(B.FindAccount(accountId), dr.Signed > 0, null);
                var otherAcc = dr.IsTransfer ? B.FindAccount(dr.OtherAccountId) : null;
                if (otherAcc != null) goalThere = AskWhichGoal(otherAcc, dr.Signed < 0, null);
            }

            bool both = true;
            var partner = existing == null ? null : B.FindTxn(existing.LinkId);
            if (existing != null && existing.IsTransfer && partner != null)
            {
                var otherAcc = B.FindAccount(partner.AccountId);
                both = Ui.YesNo(this, S.ChangeBothSides(otherAcc == null ? "" : otherAcc.Name), true);
            }
            Txn saved = null;
            Do(existing == null ? S.UndoAddTxn : S.UndoEditTxn, () =>
            {
                saved = TxnEditor.Apply(B, B.FindAccount(accountId), dr, B.FindTxn(existingId), both);
                if (goalHere != null) saved.GoalId = goalHere.Length == 0 ? null : goalHere;
                var otherSide = B.FindTxn(saved.LinkId);
                if (goalThere != null && otherSide != null) otherSide.GoalId = goalThere.Length == 0 ? null : goalThere;
                _selectAfterChange = _area == Areas.Account ? saved.Id : accountId;
            });
            if (saved == null) return false;
            var acc = B.FindAccount(accountId);
            string said = S.TxnSavedInfo(acc.Name, Money.Balance(acc, Ledger.Total(B, acc), true));
            var savedNow = B.FindTxn(saved.Id);
            if (savedNow != null && !Ledger.HasHappened(savedNow)) said = S.SavedForLater(savedNow.When) + " " + said;
            said += S.ProjectedSaid(acc, Ledger.Projected(B, acc), Ledger.LastLater(B, acc), Ledger.Total(B, acc));
            said += InterestSplit(B.FindTxn(saved.Id));
            if (existing == null) BirdFor(B.FindTxn(saved.Id));
            if (existing == null && !dr.IsTransfer && dr.Signed < 0 && !string.IsNullOrWhiteSpace(dr.Category))
            {
                string cover = CoverShortfall(Baskets.TopLevel(dr.Category), Baskets.MonthKey(dr.Date), true);
                if (cover.Length > 0) said += " " + cover;
            }
            if (!dr.IsTransfer && Baskets.UsesPlans(B) && !string.IsNullOrWhiteSpace(dr.Category) && Baskets.MonthKey(dr.Date) == Baskets.ThisMonth)
            {
                string basket = Baskets.TopLevel(dr.Category);
                decimal over = Baskets.Shortfall(B, basket, Baskets.ThisMonth);
                if (over > 0 && Baskets.HasPlan(B, basket, Baskets.ThisMonth)) said += " " + S.NowOverPlan(basket, over);
            }
            // Saved as already cleared (the bank already shows it): the water drop first, then the money sound.
            bool clearedNow = dr.Cleared && !wasCleared;
            if (clearedNow && !dr.SoundPlayed) Sounds.Play(SoundId.Cleared);
            if (existing == null) SoundAndWords(SoundForDraft(dr), S.TxnSavedEcho(true), said, dr.SoundPlayed);   // a sound when money moves, not for edits
            else Speech.Say(S.TxnSavedEcho(false) + " " + said);
            if (dr.Repeats) MakeRepeatFrom(B.FindTxn(saved.Id));
            else if (dr.OpenRepeat)
            {
                // The Repeats button: on to how it repeats, or make it repeat.
                var t = B.FindTxn(saved.Id);
                var rec = Schedule.RecurringOf(B, t);
                if (rec != null) EditRecurring(rec); else MakeRepeatFrom(t);
            }
            return true;
        }

        /// <summary>For a payment with interest: " Of your $250 payment, $50 went to interest... Visa total balance ...". Otherwise "".</summary>
        string InterestSplit(Txn saved)
        {
            var pay = Interest.PaymentSide(B, saved);
            var charge = Interest.ChargeFor(B, pay);
            if (charge == null) return "";
            var debt = B.FindAccount(pay.AccountId);
            if (debt == null) return "";
            return " " + S.InterestSplitSaid(debt.Name, pay.Amount, -charge.Amount, Money.Balance(debt, Ledger.Total(B, debt), true));
        }

        // ---------------------------------------------------------------- bills and income

        Recurring ContextRecurring()
        {
            if (B == null) return null;
            if (_area == Areas.Bills) return _bills.Selected;
            if (_area == Areas.Home)
            {
                var e = _home.Selected;
                if (e != null && e.Kind == HomeKind.Bill) return B.FindRecurring(e.Id);
            }
            return null;
        }


        void NewRecurring(Recurring prefill, string linkTxnId = null)
        {
            using (var d = new BillDialog(B, null, prefill, linkTxnId != null))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                var r = new Recurring();
                d.ApplyDetails(r);
                r.Amount = d.EnteredAmount;
                var start = ConfirmSoonFirst(d, r, linkTxnId != null);
                if (start == null) return;
                Schedule.Start(r, start.Value);
                // A date that has already gone by is usually the last time it was paid, not one still owed.
                if (Schedule.Due(r) < Schedule.Today)
                {
                    var next = new Recurring { Frequency = r.Frequency, DayOfMonth = r.DayOfMonth, SecondDay = r.SecondDay, LastDayOfMonth = r.LastDayOfMonth,
                                               CustomEvery = r.CustomEvery, CustomUnit = r.CustomUnit, Weekend = r.Weekend, EarlyDays = r.EarlyDays, NextScheduled = r.NextScheduled };
                    for (int guard = 0; guard < 1000 && Schedule.Due(next) < Schedule.Today; guard++) Schedule.Advance(next);
                    int pick = ChoiceDialog.Ask(this, S.PastDateTitle, S.PastDateQuestion(r, d.EnteredDate),
                        new[] { S.PastDateDone(r, Schedule.Due(next)), S.PastDateOwed(r) }, 0);
                    if (pick < 0) return;
                    if (pick == 0) r.NextScheduled = next.NextScheduled;
                }
                // Its sound first, before the list changes and the screen reader reads it.
                var addedSound = r.IsIncome ? SoundId.IncomeAdded : SoundId.BillAdded;
                Sounds.Play(addedSound);
                Do(S.UndoAddRec, () =>
                {
                    r.Category = Baskets.Ensure(B, r.Category);
                    B.Recurring.Add(r);
                    var t = B.FindTxn(linkTxnId);
                    if (t != null) { t.RecurringId = r.Id; t.OccurrenceDate = t.Date; }
                }, _area == Areas.Bills ? r.Id : null);   // from a transaction: stay on it
                WordsAfterSound(addedSound, S.RecAdded(B.FindRecurring(r.Id)));
                OfferGoalForBill(B.FindRecurring(r.Id));
            }
        }

        /// <summary>
        /// "Use the first day of the month" picked a 1st that's only days away: check that's wanted, or start the time
        /// after. Easy to miss when you've just paid this month's (made it from a transaction, say). Null: cancelled.
        /// </summary>
        DateTime? ConfirmSoonFirst(BillDialog d, Recurring details, bool justPaid)
        {
            DateTime date = d.EnteredDate;
            int days = (date - Schedule.Today).Days;
            if (!d.FirstOfMonth || date.Day != 1 || days < 0 || days > SoonFirstDays) return date;
            var later = new Recurring { Frequency = details.Frequency, DayOfMonth = details.DayOfMonth, SecondDay = details.SecondDay, LastDayOfMonth = details.LastDayOfMonth,
                                        CustomEvery = details.CustomEvery, CustomUnit = details.CustomUnit, Weekend = WeekendRules.AsIs };
            Schedule.Start(later, date);
            Schedule.Advance(later);
            DateTime after = Schedule.Scheduled(later);
            if (after <= date) return date;
            int pick = ChoiceDialog.Ask(this, S.SoonFirstTitle, S.SoonFirstQuestion(details, date, days),
                new[] { S.SoonFirstKeep(date), S.SoonFirstLater(after) }, justPaid ? 1 : 0);
            if (pick < 0) return null;
            return pick == 0 ? date : after;
        }

        /// <summary>How close the 1st has to be for "Use the first day of the month" to check it's wanted.</summary>
        const int SoonFirstDays = 10;

        void EditRecurring() { EditRecurring(_bills.Selected); }

        void EditRecurring(Recurring r)
        {
            if (r == null) return;
            string id = r.Id;
            using (var d = new BillDialog(B, r, null))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                bool amountChanged = d.EnteredAmount != r.NextAmount;
                bool dateChanged = d.EnteredDate != Schedule.Due(r);
                bool restart = d.ScheduleChanged(r);
                bool thisTimeOnly = false;
                if (!restart && (amountChanged || dateChanged))
                {
                    int i = ChoiceDialog.Ask(this, S.EditRecTitle(r.Name), S.ThisTimeOrFromNow, new[] { S.ThisTimeOnly, S.FromNowOn }, 0);
                    if (i < 0) return;
                    thisTimeOnly = i == 0;
                }
                decimal amount = d.EnteredAmount;
                DateTime date = d.EnteredDate;
                if (dateChanged)
                {
                    var probe = new Recurring();
                    d.ApplyDetails(probe);
                    var start = ConfirmSoonFirst(d, probe, false);
                    if (start == null) return;
                    date = start.Value;
                }
                Do(S.UndoEditRec, () =>
                {
                    var x = B.FindRecurring(id);
                    int oldDay = x.DayOfMonth;
                    d.ApplyDetails(x);
                    if (restart)
                    {
                        x.Amount = amount;
                        Schedule.Start(x, date);
                    }
                    else
                    {
                        if (x.Frequency != Frequencies.TwiceAMonth) x.DayOfMonth = oldDay;
                        if (thisTimeOnly)
                        {
                            if (amountChanged) x.NextAmountOverride = amount;
                            if (dateChanged) x.NextDateOverride = Account.DateText(date);
                        }
                        else
                        {
                            if (amountChanged) { x.Amount = amount; x.NextAmountOverride = null; }
                            if (dateChanged) Schedule.Start(x, date);
                        }
                    }
                }, _area == Areas.Bills ? id : null);
                Speech.Say(S.RecSaved(B.FindRecurring(id).Name));
            }
        }

        /// <summary>
        /// P: marks the bill paid (or the income received), as a transaction waiting to clear.
        /// Pressing P again takes that payment back, as long as it hasn't cleared and the next one isn't due yet.
        /// </summary>
        void MarkPaid()
        {
            var r = ContextRecurring();
            if (r == null) { Speech.Say(S.ChooseBillFirst); return; }
            string id = r.Id;

            var undoable = Schedule.PaymentToTakeBack(B, r);
            if (undoable != null)
            {
                string txnId = undoable.Id;
                Do(S.UndoTakeBack, () => Schedule.TakeBack(B, B.FindRecurring(id), B.FindTxn(txnId)), id);
                var back = B.FindRecurring(id);
                var ba = B.FindAccount(back.AccountId);
                Speech.Say(S.TakenBack(back, ba == null ? "" : ba.Name, ba == null ? "" : Money.Balance(ba, Ledger.Total(B, ba), true)));
                return;
            }

            var acc = B.FindAccount(r.AccountId);
            if (acc == null || acc.Closed || (r.IsTransfer && (B.FindAccount(r.ToAccountId) == null || B.FindAccount(r.ToAccountId).Closed)))
            {
                Ui.Problem(this, S.NoRecAccount(r.Name));
                return;
            }
            decimal amount = r.NextAmount;
            // A payment to a card or loan always asks: the amount, and how much of it went to interest (empty: none).
            var debt = r.IsTransfer ? B.FindAccount(r.ToAccountId) : null;
            if (debt != null && !debt.IsCredit) debt = null;
            // With a rate (or monthly interest) set, this month's estimate is filled in, so interest isn't forgotten.
            decimal interest = debt == null ? 0 : Interest.Suggested(B, debt, Schedule.Today);
            // A bill whose amount changes asks only for this time's amount, filled in with the estimate.
            if (r.AmountVaries || debt != null)
            {
                decimal? typed = AskAmount(r, amount, debt, ref interest);
                if (typed == null) return;
                amount = typed.Value;
            }
            // A bill with a goal: offer to bring the saved money over to pay it.
            string said = "";
            var billGoal = r.IsIncome ? null : B.Goals.FirstOrDefault(g => g.RecurringId == r.Id && g.Kind == GoalKinds.Bill);
            var goalAcc = billGoal == null ? null : B.FindAccount(billGoal.AccountId);
            if (billGoal != null && goalAcc != null && !goalAcc.Closed && goalAcc.Id != acc.Id)
            {
                decimal inGoal = Goals.Saved(B, billGoal);
                if (inGoal > 0)
                {
                    decimal move = Math.Min(inGoal, amount);
                    int pick = ChoiceDialog.Ask(this, S.AmountPromptTitle(r), S.PayFromGoalQuestion(billGoal, inGoal, goalAcc.Name, acc.Name),
                                                new[] { S.PayFromGoalYes(move, goalAcc.Name), S.PayFromGoalNo(acc.Name) }, 0);
                    if (pick < 0) return;
                    if (pick == 0)
                    {
                        string gid = billGoal.Id, from = goalAcc.Id, to = acc.Id;
                        Do(S.UndoMoveGoal, () =>
                        {
                            var t = TxnEditor.Apply(B, B.FindAccount(from), new TxnDraft { Kind = TxnDraft.KindTransferOut, Amount = move, OtherAccountId = to, Memo = S.FromGoalMemo }, null, true);
                            if (Goals.IsShared(B.FindGoal(gid))) t.GoalId = gid;
                        });
                        said = S.BasketMovedPlain(move, goalAcc.Name, acc.Name) + " ";
                        acc = B.FindAccount(acc.Id);
                    }
                }
            }
            // A repeating transfer into a savings account with goals: which goal does it go to?
            string transferGoal = null;
            if (r.IsTransfer)
            {
                var into = B.FindAccount(r.ToAccountId);
                if (into != null) transferGoal = AskWhichGoal(into, true, r.GoalId);
            }

            if (!r.IsIncome)
            {
                // Same overdraw check as entering a transaction by hand.
                while (true)
                {
                    var info = Ledger.CheckOverdraw(B, acc, -amount, null);
                    if (info == null) break;
                    Sounds.Play(SoundId.Overdraw);
                    int choice = ChoiceDialog.Ask(this, S.OverdrawTitle, S.OverdrawMessage(info), S.OverdrawChoices, S.OverdrawDefault);
                    if (choice == 0) break;
                    if (choice == 1)
                    {
                        decimal? typed = AskAmount(r, amount, debt, ref interest);
                        if (typed == null) return;
                        amount = typed.Value;
                        continue;
                    }
                    if (choice == 2)
                    {
                        var donor = B.OpenAccounts().FirstOrDefault(x => x.Id != acc.Id && x.Id != r.ToAccountId) ?? B.OpenAccounts().FirstOrDefault(x => x.Id != acc.Id);
                        if (donor == null) { Ui.Info(this, S.NoOtherAccounts); return; }
                        EditTransactionLoop(acc, null, new TxnDraft { Kind = TxnDraft.KindTransferIn, Amount = Math.Ceiling(info.Shortfall * 100) / 100, OtherAccountId = donor.Id });
                        acc = B.FindAccount(acc.Id);
                        continue;
                    }
                    return;
                }
            }
            // The sound first, before the list changes and the screen reader starts reading it.
            var paySound = r.IsIncome ? SoundId.MoneyIn : r.IsTransfer ? SoundId.Transfer : SoundId.MoneyOut;
            Sounds.Play(paySound);
            if (!r.IsIncome && !r.IsTransfer) Sounds.Play(SoundId.FruitPluck);   // the bird carries the fruit to its basket
            Do(S.UndoMarkPaid, () =>
            {
                var rec = B.FindRecurring(id);
                var t = Schedule.MarkPaid(B, rec, amount, Schedule.Today, "");
                if (interest > 0) Interest.AddTo(B, t, interest);
                if (transferGoal != null)
                {
                    var partner = B.FindTxn(t.LinkId);
                    if (partner != null) partner.GoalId = transferGoal.Length == 0 ? null : transferGoal;
                    rec.GoalId = transferGoal.Length == 0 ? null : transferGoal;
                }
                // The goal for this bill starts over for the next one.
                foreach (var g in B.Goals.Where(x => x.RecurringId == id && x.Kind == GoalKinds.Bill))
                {
                    g.TargetDate = Account.DateText(Schedule.Due(rec));
                    g.Target = rec.Amount;
                }
            }, id);
            var a2 = B.FindAccount(acc.Id);
            var paid = B.FindRecurring(id);
            BirdFor(B.Transactions.Where(t => t.RecurringId == id && (!t.IsTransfer || t.Amount < 0)).OrderByDescending(t => t.CreatedAt, StringComparer.Ordinal).FirstOrDefault());
            string covered = paid.IsBill && !string.IsNullOrWhiteSpace(paid.Category) ? CoverShortfall(Baskets.TopLevel(paid.Category), Baskets.ThisMonth, true) : "";
            SoundAndWords(paySound,
                S.MarkedPaidEcho(paid, amount),
                said + S.MarkedPaidInfo(paid, a2.Name, Money.Balance(a2, Ledger.Total(B, a2), true)) + (covered.Length > 0 ? " " + covered : "")
                + InterestSplit(B.Transactions.Where(t => t.RecurringId == id).OrderByDescending(t => t.CreatedAt, StringComparer.Ordinal).FirstOrDefault()),
                true);   // its sound already played above
        }

        /// <summary>
        /// A small window with just the amount (and, paying a card or loan, how much went to interest). Returns null if cancelled.
        /// </summary>
        decimal? AskAmount(Recurring r, decimal start, Account debt, ref decimal interest)
        {
            using (var d = new DialogForm(S.AmountPromptTitle(r)))
            {
                var box = new TextBox { Text = Money.ForEditing(start) };
                d.AddRow(S.AmountLabel, box);
                TextBox interestBox = null;
                if (debt != null)
                {
                    bool estimated = interest > 0 && interest == Interest.Suggested(B, debt, Schedule.Today);
                    interestBox = new TextBox { Text = interest > 0 ? Money.ForEditing(interest) : "", AccessibleDescription = S.InterestBoxHelp(debt, Interest.Estimate(B, debt), estimated) };
                    d.AddRow(S.InterestBoxLabel, interestBox);
                }
                var ok = d.AddButton(r.IsIncome ? S.MarkReceivedButton : S.MarkPaidButton, DialogResult.None);
                var cancel = d.AddButton(S.CancelButton, DialogResult.Cancel);
                d.AcceptButton = ok;
                d.CancelButton = cancel;
                decimal result = 0;
                ok.Click += (s, e) =>
                {
                    if (!Money.TryParse(box.Text, out result) || result == 0) { Ui.Problem(d, S.NeedAmount); box.Focus(); box.SelectAll(); return; }
                    if (interestBox != null)
                    {
                        string problem = TransactionDialog.InterestProblem(interestBox.Text, Math.Abs(result));
                        if (problem != null) { Ui.Problem(d, problem); interestBox.Focus(); interestBox.SelectAll(); return; }
                    }
                    d.DialogResult = DialogResult.OK;
                };
                d.ActiveControl = box;
                if (d.ShowDialog(this) != DialogResult.OK) return null;
                decimal typedInterest = 0;
                if (interestBox != null && Money.TryParse(interestBox.Text, out typedInterest) && typedInterest > 0) interest = typedInterest;
                else if (interestBox != null) interest = 0;
                return result;
            }
        }

        /// <summary>Space on the Bills screen: marks the selected bill's last payment cleared, or not cleared.</summary>
        void ToggleBillCleared()
        {
            var r = _bills.Selected;
            if (r == null) return;
            var t = Schedule.LastPayment(B, r);
            if (t == null) { Speech.Say(S.NoPaymentToClear(r.Name)); return; }
            string txnId = t.Id, id = r.Id;
            bool nowCleared = !t.Cleared;
            if (nowCleared) Sounds.Play(SoundId.Cleared);   // before the list changes and is read
            Do(nowCleared ? S.UndoClear : S.UndoUnclear, () =>
            {
                var x = B.FindTxn(txnId);
                x.Cleared = nowCleared;
                x.ClearedOn = nowCleared ? Account.DateText(DateTime.Today) : null;
                x.ChangedAt = Txn.Stamp();
            }, id);
            var a = B.FindAccount(t.AccountId);
            string info = S.ClearedBalanceInfo(a == null ? "" : a.Name, a == null ? "" : Money.Balance(a, Ledger.Cleared(B, a), true));
            if (nowCleared) SoundAndWords(SoundId.Cleared, S.PaymentClearedEcho(r.Name, true), info, true);
            else Speech.Say(S.PaymentClearedEcho(r.Name, false) + " " + info);
        }

        void SkipOnce()
        {
            var r = ContextRecurring();
            if (r == null) return;
            string id = r.Id;
            var was = Schedule.Due(r);
            Do(S.UndoSkip, () => Schedule.Advance(B.FindRecurring(id)), id);
            Speech.Say(S.Skipped(B.FindRecurring(id), was));
        }

        void PostponeOnce()
        {
            var r = ContextRecurring();
            if (r == null) return;
            string id = r.Id;
            using (var d = new DialogForm(S.EditRecTitle(r.Name)))
            {
                d.AddText(S.PostponeQuestion(r));
                var picker = new DateBox { Value = Schedule.Due(r) };
                d.AddRow(S.PostponeDateLabel, picker);
                var ok = d.AddButton(S.SaveButton, DialogResult.OK);
                var cancel = d.AddButton(S.CancelButton, DialogResult.Cancel);
                d.AcceptButton = ok;
                d.CancelButton = cancel;
                d.ActiveControl = picker;
                if (d.ShowDialog(this) != DialogResult.OK) return;
                var when = picker.Value.Date;
                Do(S.UndoPostpone, () => B.FindRecurring(id).NextDateOverride = Account.DateText(when), id);
            }
            Speech.Say(S.Postponed(B.FindRecurring(id)));
        }

        void PauseOrResume()
        {
            var r = ContextRecurring();
            if (r == null) return;
            string id = r.Id;
            bool pausing = !r.Paused;
            Do(S.UndoPause, () =>
            {
                var x = B.FindRecurring(id);
                x.Paused = pausing;
                // Resuming: occurrences that went by while paused are not owed.
                if (!pausing) for (int g = 0; g < 400 && Schedule.Due(x) < Schedule.Today; g++) Schedule.Advance(x);
            }, id);
            var y = B.FindRecurring(id);
            Speech.Say(pausing ? S.PausedSaid(y.Name) : S.ResumedSaid(y));
        }

        void EndRecurring()
        {
            var r = _bills.Selected;
            if (r == null) return;
            if (!Ui.YesNo(this, S.EndRecQuestion(r.Name), false)) return;
            string id = r.Id, name = r.Name;
            Do(S.UndoEndRec, () => B.Recurring.Remove(B.FindRecurring(id)), NeighborId(_bills.List));
            Speech.Say(S.RecEnded(name));
        }

        void DismissBillsNote()
        {
            Do(S.UndoDismissNote, () => B.Settings.BillsNoteDismissed = true);
            Speech.Say(S.BillsNoteDismissed);
        }

        /// <summary>Sets up a bill, income or repeating transfer from a transaction, starting with the next occurrence.</summary>
        void MakeRepeatFrom(Txn t)
        {
            if (t == null) return;
            var r = new Recurring { RemindDays = B.Settings.DefaultRemindDays, Name = t.Payee, Amount = Math.Abs(t.Amount), Category = t.Category ?? "" };
            var partner = B.FindTxn(t.LinkId);
            if (t.IsTransfer && partner != null)
            {
                r.Kind = RecKinds.Transfer;
                r.AccountId = t.Amount < 0 ? t.AccountId : partner.AccountId;
                r.ToAccountId = t.Amount < 0 ? partner.AccountId : t.AccountId;
                var to = B.FindAccount(r.ToAccountId);
                r.Name = S.TransferTo(to == null ? "" : to.Name);
            }
            else
            {
                r.Kind = t.Amount < 0 ? RecKinds.Bill : RecKinds.Income;
                r.AccountId = t.AccountId;
            }
            Schedule.Start(r, t.When);
            Schedule.Advance(r);
            NewRecurring(r, t.Id);
        }

        void ToggleCleared()
        {
            var t = _register.Selected;
            if (t == null) return;
            string id = t.Id;
            bool nowCleared = !t.Cleared;
            if (nowCleared && !Ledger.HasHappened(t)) { Speech.Say(S.CantClearLater(t.When)); return; }
            if (nowCleared) Sounds.Play(SoundId.Cleared);   // before the list changes and is read
            Do(nowCleared ? S.UndoClear : S.UndoUnclear, () =>
            {
                var x = B.FindTxn(id);
                x.Cleared = nowCleared;
                x.ClearedOn = nowCleared ? Account.DateText(DateTime.Today) : null;
                x.ChangedAt = Txn.Stamp();
            });
            var a = CurrentRegisterAccount();
            string info = S.ClearedBalanceInfo(null, Money.Balance(a, Ledger.Cleared(B, a), true));
            if (nowCleared) SoundAndWords(SoundId.Cleared, S.ClearedEcho(true), info, true);
            else Speech.Say(S.ClearedEcho(false) + " " + info);
        }

        void DeleteTransaction()
        {
            var t = _register.Selected;
            if (t == null) return;
            string id = t.Id;
            bool both = true;
            var partner = B.FindTxn(t.LinkId);
            if (t.IsTransfer && partner != null)
            {
                var other = B.FindAccount(partner.AccountId);
                both = Ui.YesNo(this, S.DeleteBothSides(other == null ? "" : other.Name), true);
            }
            Do(S.UndoDeleteTxn, () => Ledger.RemoveTxn(B, B.FindTxn(id), both), NeighborId(_register.List));
            var a = CurrentRegisterAccount();
            Speech.Say(S.Deleted(Money.Balance(a, Ledger.Total(B, a), true)));
        }


        // ---------------------------------------------------------------- baskets

        void ChangeMonth(int delta)
        {
            _baskets.Month = Baskets.Shift(_baskets.Month, delta);
            _baskets.Fill(B, null);
            Text = S.Title(S.ScreenBaskets(_baskets.Month), B.Name);
            Speech.Say(S.MonthSaid(_baskets.Month, 0));
        }

        void SetBasketAmount()
        {
            string basket = _baskets.SelectedBasket;
            if (basket == null) { Speech.Say(S.ChooseBasketFirst); return; }
            string month = _baskets.Month;
            decimal over = Baskets.Shortfall(B, basket, month);
            if (over > 0 && Baskets.HasPlan(B, basket, month))
            {
                if (Baskets.FillsByHand(B, month) && month == Baskets.ThisMonth)
                {
                    decimal free = Baskets.ReadyToFill(B, month);
                    int k = ChoiceDialog.Ask(this, S.OverPlanTitle, S.OverPlanQuestion(basket, over), S.OverPlanChoicesByHand(free), 0);
                    if (k == 0) { MoveBetweenBaskets(basket, over); return; }
                    if (k == 1)
                    {
                        decimal put = Math.Min(over, free);
                        if (put <= 0) { Ui.Info(this, S.NothingNotInABasket); return; }
                        string bk = basket;
                        Sounds.Play(SoundId.FruitPluck);
                        Do(S.UndoFill, () => Baskets.Fill(B, new[] { new KeyValuePair<string, decimal>(bk, put) }, month, null));
                        WordsAfterSound(SoundId.FruitPluck, S.FillDone(new List<KeyValuePair<string, decimal>> { new KeyValuePair<string, decimal>(bk, put) }, Baskets.NotInABasket(B, month)));
                        return;
                    }
                    if (k != 2) return;
                }
                else
                {
                    int i = ChoiceDialog.Ask(this, S.OverPlanTitle, S.OverPlanQuestion(basket, over), S.OverPlanChoices, 0);
                    if (i == 0) { MoveBetweenBaskets(basket, over); return; }
                    if (i != 1) return;
                }
            }
            using (var d = new BasketDialog(B, basket, month))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                decimal amount = d.Amount;
                bool rolls = d.RollsOver;
                Do(S.UndoSetAmount(basket), () =>
                {
                    Baskets.SetAmount(B, basket, month, amount);
                    var c = Baskets.Find(B, basket);
                    if (c != null) c.ResetsEachMonth = !rolls;
                }, basket);
                Speech.Say((Baskets.FillsByHand(B, month) ? S.BasketUsualSaid(basket, amount) : S.BasketAmountSaid(basket, amount, month, Baskets.Style(B) == BudgetStyles.Limits)) + " " + S.BasketSaid(B, basket, month));
            }
        }

        void MoveBetweenBaskets(string to, decimal amount = 0)
        {
            var names = Baskets.All(B).Select(c => c.Name).ToList();
            if (names.Count < 2) { Ui.Info(this, S.NeedTwoBaskets); return; }
            string month = _baskets.Month;
            to = to ?? _baskets.SelectedBasket ?? names[0];
            int toIndex = Math.Max(0, names.FindIndex(n => n == to));
            // Start from the basket with the most left, other than the one receiving.
            int fromIndex = Enumerable.Range(0, names.Count).Where(i => i != toIndex).OrderByDescending(i => Baskets.Left(B, names[i], month)).First();
            using (var d = new MoveMoneyDialog(S.MoveBasketTitle, names, fromIndex, toIndex, amount, i => Math.Max(0, Baskets.Left(B, names[i], month))))
            {
                d.SoundsOnOk = () => new[] { SoundId.FruitPluck };
                if (d.ShowDialog(this) != DialogResult.OK) return;
                string from = names[d.From], into = names[d.To];
                decimal how = d.Amount;
                Do(S.UndoMoveBasket, () => B.BasketMoves.Add(new BasketMove { Month = month, From = from, To = into, Amount = how }), into);
                if (!d.PlayedOnOk) Sounds.Play(SoundId.FruitPluck);
                WordsAfterSound(SoundId.FruitPluck, S.BasketMoved(how, from, into, month) + " " + S.BasketSaid(B, into, month));
            }
        }

        void OpenSettings()
        {
            var budget = HasBudget() ? B : null;
            using (var d = new SettingsDialog(App, budget))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                bool budgetChanged = d.BudgetChanged;
                d.ApplyApp(App);
                SelfVoicing.SettingsChanged();
                Theme.Mode = App.DarkMode ?? Theme.FollowWindows;
                PicturesState.On = !App.PicturesOff;
                Storage.SaveAppSettings(App);
                _cmds["startup"].MenuItem.Checked = App.Startup == AppSettings.StartupLast;
                _cmds["soundson"].MenuItem.Checked = !App.SoundsMuted;
                _cmds["altsounds"].MenuItem.Checked = App.AltSounds;
                _cmds["autosummary"].MenuItem.Checked = App.ReportSummaryAuto;
                if (Updater.Enabled) _cmds["autoupdates"].MenuItem.Checked = App.CheckUpdatesAtStart;
                if (budgetChanged) Do(S.UndoSettings, () => d.ApplyBudget(B.Settings));
                if (budget != null && d.ChosenStyle != Baskets.Style(B)) SetMyStyle(d.ChosenStyle);
                if (budget != null) _cmds["growthstyle"].MenuItem.Checked = B.Settings.TreeGrowth == "growth";
                SavePictureSettings();
                Theme.Refresh();
                RefreshCurrent();
                Speech.Say(budgetChanged ? S.SettingsSavedUndo : S.SettingsSaved);
            }
        }

        void ChooseDarkMode()
        {
            int current = Math.Max(0, Array.IndexOf(S.DarkModeValues, App.DarkMode ?? Theme.FollowWindows));
            int i = ChoiceDialog.Ask(this, S.DarkModeTitle, S.DarkModeQuestion, S.DarkModeChoices, current);
            if (i < 0) return;
            App.DarkMode = S.DarkModeValues[i];
            Theme.Mode = App.DarkMode;
            Storage.SaveAppSettings(App);
            Theme.Refresh();
            Speech.Say(S.DarkModeSaid(Theme.Mode, Theme.IsDark, Theme.HighContrast));
        }

        void ChooseStyle()
        {
            int current = Math.Max(0, Array.IndexOf(S.StyleValues, Baskets.Style(B)));
            int i = ChoiceDialog.Ask(this, S.StyleTitle, S.StyleQuestion, S.StyleChoices, current);
            if (i < 0) return;
            string style = S.StyleValues[i];
            SetMyStyle(style);
            Speech.Say(S.StyleSaid(style));
        }

        /// <summary>
        /// The budgeting style for this budget on this computer. Someone else using the budget keeps their own. A budget
        /// with no style yet also takes it as its own, as the starting point for anyone else who opens it.
        /// </summary>
        void SetMyStyle(string style)
        {
            AppSettings.LocalSet(App.StyleByBudget, B.Id, string.IsNullOrEmpty(style) ? null : style);
            Storage.SaveAppSettings(App);
            if (string.IsNullOrEmpty(B.Settings.BudgetStyle) && !string.IsNullOrEmpty(style)) Do(S.UndoStyle, () => B.Settings.BudgetStyle = style);
            else RefreshCurrent();
        }

        /// <summary>
        /// Baskets style: when a payment leaves a basket below zero, move the rest in from the covering basket
        /// (asking which one the first time). Returns what to say, or "".
        /// </summary>
        string CoverShortfall(string basket, string month, bool askIfUnset)
        {
            if (Baskets.Style(B) != BudgetStyles.Baskets) return "";
            if (Baskets.Find(B, basket) == null || Baskets.Find(B, basket).Income) return "";
            var said = new List<string>();
            // Ripe fruit first: money that isn't in a basket (keeping safety buffers) covers spending past what's in it.
            if (Baskets.FillsByHand(B, month) && month == Baskets.ThisMonth && !B.Settings.NoRipeFirst)
            {
                decimal put = Math.Min(Baskets.PastWhatsIn(B, basket, month), Baskets.ReadyToFill(B, month));
                if (put > 0)
                {
                    string bk = Baskets.Find(B, basket).Name;
                    Do(S.UndoRipeCover, () => Baskets.Fill(B, new[] { new KeyValuePair<string, decimal>(bk, put) }, month, null));
                    said.Add(S.RipeCovered(bk, put));
                }
            }
            // Then unripe fruit: past what's in it, the rest comes out of its ripening money (unless set to call it short).
            if (Baskets.IsRipening(B, month) && !B.Settings.ShortWhenUnripe)
            {
                decimal past = Baskets.PastWhatsIn(B, basket, month), promised = Baskets.Promised(B, basket, month);
                if (past > 0 && promised > 0) said.Add(S.FromRipening(Baskets.Find(B, basket).Name, Math.Min(past, promised), Baskets.Ripening(B, basket, month)));
            }
            if (!B.Settings.NoAutoCover)
            {
                string moved = CoverFromBasket(basket, month, askIfUnset);
                if (moved.Length > 0) said.Add(moved);
            }
            return string.Join(" ", said);
        }

        string CoverFromBasket(string basket, string month, bool askIfUnset)
        {
            decimal short_ = Baskets.Shortfall(B, basket, month);
            if (short_ <= 0) return "";
            string from = Baskets.Find(B, B.Settings.CoverFrom ?? "") != null ? Baskets.Find(B, B.Settings.CoverFrom).Name : null;
            if (from == null)
            {
                if (!askIfUnset) return "";
                from = ChooseCoverBasket(basket, month);
                if (from == null) return "";
            }
            if (Baskets.NamesEqual(from, basket)) return "";
            decimal available = Math.Max(0, Baskets.Left(B, from, month) - Baskets.ExpectedCounted(B, from, month));
            decimal move = Math.Min(short_, available);
            if (move <= 0) return S.CoverNothing(basket, from, short_);
            string f = from;
            Do(S.UndoCover(basket), () => B.BasketMoves.Add(new BasketMove { Month = month, From = f, To = basket, Amount = move }));
            return move == short_ ? S.Covered(basket, move, from) : S.CoveredPart(basket, move, from, short_ - move);
        }

        /// <summary>Asks which basket covers shortfalls. Returns its name, or null for none (and remembers that).</summary>
        string ChooseCoverBasket(string shortBasket, string month)
        {
            var names = Baskets.All(B).Where(c => shortBasket == null || !Baskets.NamesEqual(c.Name, shortBasket))
                                      .OrderByDescending(c => Baskets.Left(B, c.Name, month)).Select(c => c.Name).ToList();
            if (names.Count == 0) return null;
            var choices = new List<string>(names) { S.DontCoverChoice };
            int current = B.Settings.NoAutoCover ? names.Count : Math.Max(0, names.FindIndex(n => Baskets.NamesEqual(n, B.Settings.CoverFrom ?? "")));
            int i = ChoiceDialog.Ask(this, S.CoverTitle, shortBasket == null ? S.CoverQuestionMenu : S.CoverQuestion(shortBasket), choices, current);
            if (i < 0) return null;
            if (i == names.Count)
            {
                Do(S.UndoSetting, () => { B.Settings.NoAutoCover = true; });
                return null;
            }
            string pick = names[i];
            Do(S.UndoSetting, () => { B.Settings.CoverFrom = pick; B.Settings.NoAutoCover = false; });
            return pick;
        }

        void ChooseCoverFrom()
        {
            string pick = ChooseCoverBasket(null, _area == Areas.Baskets ? _baskets.Month : Baskets.ThisMonth);
            Speech.Say(pick != null ? S.CoverFromSaid(pick) : B.Settings.NoAutoCover ? S.CoverOffSaid : "");
        }

        void CoverAllNow()
        {
            if (Baskets.Style(B) != BudgetStyles.Baskets) { Ui.Info(this, S.CoverOnlyBaskets); return; }
            string month = _area == Areas.Baskets ? _baskets.Month : Baskets.ThisMonth;
            if (B.Settings.NoAutoCover || Baskets.Find(B, B.Settings.CoverFrom ?? "") == null)
                if (ChooseCoverBasket(null, month) == null) return;
            var parts = new List<string>();
            foreach (var c in Baskets.All(B).ToList())
            {
                string said = CoverShortfall(c.Name, month, false);
                if (said.Length > 0) parts.Add(said);
            }
            Speech.Say(parts.Count == 0 ? S.NothingShort(month) : string.Join(" ", parts));
        }

        // ---------------------------------------------------------------- pictures

        void UpdateGarden()
        {
            bool show = !App.PicturesOff && B != null && B.OpenAccounts().Any();
            if (_gardenHost.Visible != show) _gardenHost.Visible = show;
            SizeGarden();
            if (show) _garden.Display(B, App);
        }

        /// <summary>The picture panel grows with the text size and Larger pictures, up to just under half the window.</summary>
        void SizeGarden()
        {
            int want = Math.Max(160, Math.Min(_garden.WantedWidth(App) + SystemInformation.VerticalScrollBarWidth, (int)(ClientSize.Width * 0.48)));
            if (_gardenHost.Width != want) _gardenHost.Width = want;
            _garden.FitHeight();
        }

        protected override void OnResize(EventArgs e)
        {
            base.OnResize(e);
            if (_gardenHost != null && _gardenHost.Visible) SizeGarden();
        }

        /// <summary>The bird's trip for a transaction: fruit to its basket, a drop between accounts, or fruit home to the account.</summary>
        void BirdFor(Txn t)
        {
            if (t == null || App.PicturesOff || App.BirdOff) return;
            string said;
            if (t.IsTransfer)
            {
                var partner = B.FindTxn(t.LinkId);
                if (partner == null) return;
                string from = t.Amount < 0 ? t.AccountId : partner.AccountId, to = t.Amount < 0 ? partner.AccountId : t.AccountId;
                _garden.Trip(from, to, null, true);
                said = S.BirdDrop(App.BirdName, B.FindAccount(from).Name, B.FindAccount(to).Name);
            }
            else if (t.Amount < 0)
            {
                string basket = string.IsNullOrWhiteSpace(t.Category) ? S.NoCategory : Baskets.TopLevel(t.Category);
                _garden.Trip(t.AccountId, null, basket, false);
                said = S.BirdFruitTo(App.BirdName, basket);
            }
            else
            {
                _garden.Trip(null, t.AccountId, null, false);
                said = S.BirdFruitHome(App.BirdName, B.FindAccount(t.AccountId).Name);
            }
            if (PicturesState.Spoken) Speech.AddAfterNext(said);
        }

        void TogglePictures()
        {
            App.PicturesOff = !App.PicturesOff;
            PicturesState.On = !App.PicturesOff;
            SavePictureSettings();
            RefreshCurrent();
            Speech.Say(S.PicturesSaid(!App.PicturesOff));
        }

        void SavePictureSettings()
        {
            Storage.SaveAppSettings(App);
            PicturesState.Speak = !App.PicturesSilent;
            _cmds["pictures"].MenuItem.Checked = !App.PicturesOff;
            _cmds["speakpictures"].MenuItem.Checked = !App.PicturesSilent;
            _cmds["motion"].MenuItem.Checked = !App.MotionOff;
            _cmds["bird"].MenuItem.Checked = !App.BirdOff;
            _cmds["treenumbers"].MenuItem.Checked = App.TreeNumbersOnly;
            _cmds["largerpictures"].MenuItem.Checked = App.LargerPictures;
            UpdateGarden();
        }

        void ToggleSetting(Func<bool> get, Action<bool> set, string name)
        {
            set(!get());
            SavePictureSettings();
            if (_area == Areas.Home) RefreshCurrent();
        }

        void NameBird()
        {
            using (var d = new DialogForm(S.BirdNameTitle))
            {
                var box = new TextBox { Text = App.BirdName ?? "" };
                d.AddRow(S.BirdNameLabel, box);
                var ok = d.AddButton(S.OkButton, DialogResult.OK);
                var cancel = d.AddButton(S.CancelButton, DialogResult.Cancel);
                d.AcceptButton = ok; d.CancelButton = cancel; d.ActiveControl = box;
                if (d.ShowDialog(this) != DialogResult.OK) return;
                App.BirdName = box.Text.Trim();
                SavePictureSettings();
                Speech.Say(S.BirdNamed(App.BirdName));
            }
        }

        Account SelectedAccountForPictures()
        {
            if (_area == Areas.Account) return CurrentRegisterAccount();
            if (_area == Areas.Home && _home.Selected != null && _home.Selected.Kind == HomeKind.Account) return B.FindAccount(_home.Selected.Id);
            return null;
        }

        void ToggleGrowing()
        {
            var a = SelectedAccountForPictures();
            if (a == null) { Ui.Info(this, S.ChooseAccountForPictures); return; }
            string id = a.Id;
            bool on = !a.Growing;
            Do(S.UndoSetting, () => B.FindAccount(id).Growing = on, _area == Areas.Home ? id : null);
            Speech.Say(S.GrowingSaid(B.FindAccount(id), on));
        }

        void ToggleGrowthStyle()
        {
            string style = B.Settings.TreeGrowth == "growth" ? null : "growth";
            Do(S.UndoSetting, () => B.Settings.TreeGrowth = style);
            _cmds["growthstyle"].MenuItem.Checked = style == "growth";
            Speech.Say(S.OnOff(S.MenuGrowthStyle.Replace("&", ""), style == "growth"));
        }

        void EditMilestones()
        {
            var a = SelectedAccountForPictures();
            if (a == null) { Ui.Info(this, S.ChooseAccountForPictures); return; }
            if (B.Goals.Any(g => g.AccountId == a.Id && g.Kind != GoalKinds.Bill && g.Target > 0)) { Ui.Info(this, S.MilestonesHaveGoal(a.Name)); return; }
            var m = Trees.Milestones(B, a);
            using (var d = new DialogForm(S.MilestonesTitle(a.Name)))
            {
                d.AddText(S.MilestonesIntro(a));
                var boxes = new[] { new TextBox(), new TextBox(), new TextBox() };
                var labels = new[] { S.SproutLabel, S.SmallTreeLabel, S.FullTreeLabel };
                for (int i = 0; i < 3; i++) { boxes[i].Text = Money.ForEditing(m[i]); d.AddRow(labels[i], boxes[i]); }
                var ok = d.AddButton(S.OkButton, DialogResult.None);
                var cancel = d.AddButton(S.CancelButton, DialogResult.Cancel);
                d.AcceptButton = ok; d.CancelButton = cancel; d.ActiveControl = boxes[0];
                decimal[] chosen = null;
                ok.Click += (s, e) =>
                {
                    var v = new decimal[3];
                    for (int i = 0; i < 3; i++)
                        if (!Money.TryParse(boxes[i].Text, out v[i]) || v[i] <= 0) { Ui.Problem(d, S.NeedAmount); boxes[i].Focus(); return; }
                    if (!(v[0] < v[1] && v[1] < v[2])) { Ui.Problem(d, S.MilestonesOrder); boxes[1].Focus(); return; }
                    chosen = v;
                    d.DialogResult = DialogResult.OK;
                };
                if (d.ShowDialog(this) != DialogResult.OK || chosen == null) return;
                string id = a.Id;
                Do(S.UndoSetting, () => B.FindAccount(id).TreeMilestones = Trees.Format(chosen));
                Speech.Say(S.MilestonesSaved);
            }
        }

        // ---------------------------------------------------------------- importing

        /// <summary>
        /// Imports a statement or Money Talks file. From first-run setup, the wizard is the owner and only a Money Talks
        /// file is offered. Returns true when something was imported.
        /// </summary>
        /// <param name="asNewAccount">true: the file becomes a new account, filled in from the statement, with all its transactions.</param>
        bool ImportStatement(IWin32Window owner = null, bool asNewAccount = false)
        {
            owner = owner ?? this;
            string path;
            using (var dlg = new OpenFileDialog { Title = asNewAccount ? S.NewAccountFileTitle : S.ImportFileTitle, Filter = S.ImportFileFilter, CheckFileExists = true })
            {
                string downloads = System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Downloads");
                dlg.InitialDirectory = !string.IsNullOrEmpty(App.LastImportFolder) && System.IO.Directory.Exists(App.LastImportFolder) ? App.LastImportFolder
                                     : System.IO.Directory.Exists(downloads) ? downloads : Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments);
                if (dlg.ShowDialog(owner) != DialogResult.OK) return false;
                path = dlg.FileName;
                App.LastImportFolder = System.IO.Path.GetDirectoryName(path);
                Storage.SaveAppSettings(App);
            }
            byte[] fileData;
            try { fileData = System.IO.File.ReadAllBytes(path); }
            catch (Exception ex) when (ex is System.IO.IOException || ex is UnauthorizedAccessException) { Ui.Problem(owner, S.ImportCouldNotRead(System.IO.Path.GetFileName(path), ex.Message)); return false; }

            // A Money Talks file holds a whole account: it can come in as a new account.
            Account newAccount = null;
            if (StatementFiles.Detect(path, fileData) == StatementFileType.Mtf)
            {
                newAccount = MoneyTalksAccount(path, fileData, owner, !asNewAccount);
                if (newAccount == null && (asNewAccount || !B.OpenAccounts().Any())) return false;
            }

            // Any other file as a new account: read it with a stand-in account, then fill the account in from what it says.
            Account draft = null;
            if (newAccount == null && (asNewAccount || !B.OpenAccounts().Any()))
                draft = new Account { Name = System.IO.Path.GetFileNameWithoutExtension(path).Trim(), DataSource = "file" };

            // The account showing, or the one picked on Home; otherwise ask.
            Account a = newAccount ?? draft;
            if (a == null && _area == Areas.Account) a = CurrentRegisterAccount();
            if (a == null && _area == Areas.Home && _home.Selected != null && _home.Selected.Kind == HomeKind.Account) a = B.FindAccount(_home.Selected.Id);
            if (a == null)
            {
                var open = B.OpenAccounts().ToList();
                if (open.Count == 1) a = open[0];
                else
                {
                    var main = EndOfMonth.MainAccount(B);
                    int i = ChoiceDialog.Ask(owner, S.ImportWhichAccountTitle, S.ImportWhichAccount, open.Select(x => x.Name).ToList(), Math.Max(0, open.FindIndex(x => main != null && x.Id == main.Id)));
                    if (i < 0) return false;
                    a = open[i];
                }
            }
            Statement st;
            Func<bool, bool, Statement> read;
            Func<bool> changeColumns = null;
            CsvMap csvMap = null;
            StatementFileType type;
            string fileName = System.IO.Path.GetFileName(path);
            bool? signs = a.ImportUnsigned == null ? (bool?)null : a.ImportUnsigned == "out";
            bool? savedDayFirst = a.ImportUnsigned == null ? (bool?)null : a.ImportDayFirst;
            try
            {
                byte[] data = fileData;
                type = StatementFiles.Detect(path, data);
                if (type == StatementFileType.Pdf)
                {
                    var lines = new PdfText(data).Lines();
                    read = (u, df) => StatementReader.Read(lines, u, df);
                    st = StatementReader.Read(lines, signs, savedDayFirst);
                    // A saved way of reading that no longer adds up, when the other way does: go with the statement.
                    if (signs.HasValue && !st.AddsUp)
                    {
                        var other = StatementReader.Read(lines, !signs.Value, a.ImportDayFirst);
                        if (other.AddsUp) st = other;
                    }
                }
                else if (type == StatementFileType.Ofx)
                {
                    st = StatementFiles.ReadOfx(StatementFiles.Text(data));
                    var fixedSt = st;
                    read = (u, df) => fixedSt;
                }
                else if (type == StatementFileType.Mtf)
                {
                    string text = StatementFiles.Text(data);
                    read = (u, df) => StatementFiles.ReadMtf(text, df);
                    st = StatementFiles.ReadMtf(text, savedDayFirst);
                }
                else if (type == StatementFileType.Qif)
                {
                    string text = StatementFiles.Text(data);
                    read = (u, df) => StatementFiles.ReadQif(text, df);
                    st = StatementFiles.ReadQif(text, savedDayFirst);
                }
                else
                {
                    var rows = StatementFiles.CsvRows(StatementFiles.Text(data));
                    if (rows.Count == 0) throw new PdfReadException(S.FileNoTransactions);
                    var saved = CsvMap.Parse(a.ImportCsvColumns);
                    var guess = StatementFiles.Guess(rows);
                    if (saved != null && saved.Fits(rows)) csvMap = saved;
                    else if (StatementFiles.Confident(rows, guess)) csvMap = guess;   // headings say plainly what's what: no questions
                    else
                    {
                        // Not sure: check one transaction in plain words, and only ask about columns if that came out wrong.
                        Statement probe = null;
                        try { probe = StatementFiles.ReadCsv(rows, guess, StatementFiles.GuessUnsignedIsOut(rows, guess, a), guess.DayFirst); }
                        catch (PdfReadException) { }
                        if (probe != null && probe.Lines.Count > 0)
                        {
                            int ans = ChoiceDialog.Ask(owner, S.CsvCheckTitle, S.CsvCheckQuestion(probe.Lines[0]), new[] { S.CsvCheckYes, S.CsvCheckNo }, 0);
                            if (ans < 0) return false;
                            if (ans == 0) csvMap = guess;
                        }
                    }
                    if (csvMap == null)
                    {
                        // The first time for this account (or a file laid out differently): check the columns.
                        using (var cd = new CsvColumnsDialog(rows, guess))
                        {
                            if (cd.ShowDialog(owner) != DialogResult.OK) return false;
                            csvMap = cd.Map;
                        }
                    }
                    read = (u, df) => StatementFiles.ReadCsv(rows, csvMap, u, df);
                    changeColumns = () =>
                    {
                        using (var cd = new CsvColumnsDialog(rows, csvMap))
                        {
                            if (cd.ShowDialog(owner) != DialogResult.OK) return false;
                            csvMap = cd.Map;
                            return true;
                        }
                    };
                    st = StatementFiles.ReadCsv(rows, csvMap, signs ?? StatementFiles.GuessUnsignedIsOut(rows, csvMap, a), savedDayFirst ?? guess.DayFirst);
                }
            }
            catch (PdfReadException ex) { Ui.Problem(owner, S.ImportCouldNotRead(fileName, ex.Message)); return false; }
            catch (Exception ex) when (ex is System.IO.IOException || ex is UnauthorizedAccessException) { Ui.Problem(owner, S.ImportCouldNotRead(fileName, ex.Message)); return false; }

            if (draft != null)
            {
                newAccount = AccountFromStatement(draft, st, owner);
                if (newAccount == null) return false;
                a = newAccount;
            }

            using (var d = new ImportReviewDialog(B, a, read, st, changeColumns))
            {
                if (d.ShowDialog(owner) != DialogResult.OK) return false;
                string id = a.Id;
                var items = d.Items;
                var stmt = d.Statement;
                bool unsignedOut = d.UnsignedIsOut, dayFirst = d.DayFirst;
                ImportResult result = null;
                var adding = newAccount;
                Do(S.UndoImport(a.Name), () =>
                {
                    if (adding != null) B.Accounts.Add(adding);
                    var acc = B.FindAccount(id);
                    acc.ImportUnsigned = unsignedOut ? "out" : "in";
                    acc.ImportDayFirst = dayFirst;
                    if (csvMap != null) acc.ImportCsvColumns = csvMap.ToString();
                    result = Importer.Apply(B, acc, items, type.ToString().ToLowerInvariant());
                }, _area == Areas.Account ? null : id);
                var after = B.FindAccount(id);
                decimal? diff = null;
                if (stmt.EndBalance.HasValue && stmt.Lines.Count > 0)
                {
                    // Up to the statement's last date, counting what's cleared and everything that came from a statement.
                    string end = Account.DateText(stmt.Lines.Max(l => l.Date));
                    decimal mine = after.StartingBalance + B.Transactions.Where(t => t.AccountId == id && string.CompareOrdinal(t.Date, end) <= 0 && (t.Cleared || t.ImportKey != null)).Sum(t => t.Amount);
                    diff = mine - stmt.EndBalance.Value;
                }
                string said = S.ImportDone(result, after, stmt, diff);
                if (result.Cleared > 0 || result.BillsPaid > 0 || result.Transfers > 0 || result.Added > 0) Sounds.PlayThenSay(SoundId.Cleared, said);
                else Speech.Say(said);
                return true;
            }
        }

        /// <summary>
        /// For a Money Talks file: add it as a new account (filled in from the file, for you to check), or bring it
        /// into an account you already have. Returns the new account, not yet added, or null for an existing one.
        /// </summary>
        /// <summary>
        /// Fills in a new account from a statement: its starting balance (from the statement, or worked back from the ending balance)
        /// and the date of its first transaction, shown in the account form to check. Returns the account, not yet added, or null.
        /// </summary>
        Account AccountFromStatement(Account draft, Statement st, IWin32Window owner)
        {
            if (st.Lines.Count == 0) { Ui.Problem(owner, S.FileNoTransactions); return null; }
            DateTime first = st.Lines.Min(l => l.Date);
            decimal? start = st.StartBalance;
            if (!start.HasValue && st.EndBalance.HasValue) start = st.EndBalance.Value - st.Lines.Sum(l => l.Amount);
            draft.StartingBalance = start ?? 0;
            draft.StartingDate = Account.DateText(first);
            if (!start.HasValue) Ui.Info(owner, S.StatementNoBalance(first));
            using (var d = new AccountDialog(S.StatementAccountTitle, draft, true))
            {
                if (d.ShowDialog(owner) != DialogResult.OK) return null;
                return d.Apply(draft);
            }
        }

        Account MoneyTalksAccount(string path, byte[] data, IWin32Window owner, bool askExisting = true)
        {
            string name = System.IO.Path.GetFileNameWithoutExtension(path).Trim();
            if (askExisting && B.OpenAccounts().Any())
            {
                int pick = ChoiceDialog.Ask(owner, S.MtfTitle, S.MtfQuestion, new[] { S.MtfNewAccount(name), S.MtfExisting }, 0);
                if (pick != 0) return null;
            }
            var text = StatementFiles.Text(data);
            var info = StatementFiles.MtfHeader(text);
            DateTime first = Schedule.Today;
            try { var st = StatementFiles.ReadMtf(text, null); if (st.Lines.Count > 0) first = st.Lines.Min(l => l.Date); }
            catch (PdfReadException) { }
            var draft = new Account { Name = name, Type = AccountTypes.Checking, StartingBalance = info.StartBalance, StartingDate = Account.DateText(first), Buffer = info.MinBalance, DataSource = "file" };
            using (var d = new AccountDialog(S.MtfAccountTitle, draft, true))
            {
                if (d.ShowDialog(owner) != DialogResult.OK) return null;
                return d.Apply(draft);
            }
        }

        void AnswerImportQuestion(string questionId)
        {
            var q = B.ImportQuestions.FirstOrDefault(x => x.Id == questionId);
            if (q == null) return;
            var cands = q.CandidateIds.Select(id => B.FindTxn(id)).Where(t => t != null).ToList();
            var choices = cands.Select(t => S.ImportCandidate(t)).ToList();
            choices.Add(S.ImportAddAsNew);
            choices.Add(S.ImportLeaveOut);
            int i = ChoiceDialog.Ask(this, S.ImportQuestionTitle, S.ImportQuestionText(B, q), choices, 0);
            if (i < 0) return;
            string qid = q.Id;
            string txnId = i < cands.Count ? cands[i].Id : null;
            bool addNew = i == cands.Count;
            Do(S.UndoImport(B.FindAccount(q.AccountId) == null ? "" : B.FindAccount(q.AccountId).Name), () =>
            {
                var qq = B.ImportQuestions.FirstOrDefault(x => x.Id == qid);
                if (qq != null) Importer.Answer(B, qq, txnId, addNew);
            });
            Speech.Say(S.ImportAnswered);
        }

        // ---------------------------------------------------------------- end of the month

        void OpenLeftovers()
        {
            string month = EndOfMonth.OfferMonth(B) ?? Baskets.ThisMonth;
            var f = EndOfMonth.Figure(B, month);
            if (f.Main == null) { Ui.Info(this, S.NothingLeftOver(month)); return; }
            if (!f.HasTargets) { Ui.Info(this, S.NoLeftoverTargets); return; }
            if (f.Free <= 0 && f.BasketTotal <= 0) { Ui.Info(this, S.NothingLeftOver(month)); return; }
            using (var d = new EndOfMonthDialog(B, f))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                var parts = new List<string>();
                string mainId = f.Main.Id;
                decimal couldNot = 0;
                Do(S.UndoLeftovers(month), () =>
                {
                    var main = B.FindAccount(mainId);
                    if (d.Choice1 != EndOfMonthDialog.Keep)
                    {
                        EndOfMonth.MoveTo(B, main, d.Target1, d.Amount1, S.LeftoverMemo(month));
                        parts.Add(S.EomMoved(d.Amount1, S.EomTargetName(B, d.Target1)));
                    }
                    if (d.Choice2 != EndOfMonthDialog.Keep)
                    {
                        decimal moved = EndOfMonth.MoveBaskets(B, main, month, d.ChosenBaskets, d.Target2, S.LeftoverMemo(month), out couldNot);
                        if (moved > 0) parts.Add(S.EomBasketsMoved(moved, S.EomTargetName(B, d.Target2)));
                        if (couldNot > 0) parts.Add(S.EomCouldNotMove(couldNot));
                    }
                    B.Settings.LeftoversDoneMonth = month;
                });
                var acc = B.FindAccount(mainId);
                string said = parts.Count == 0 ? S.EomKeptAll : string.Join(" ", parts) + " " + S.TotalSaid(acc.Name, Money.Balance(acc, Ledger.Total(B, acc), true));
                if (parts.Count > 0) Sounds.PlayThenSay(SoundId.Transfer, said); else Speech.Say(said);
            }
        }

        void SkipLeftovers()
        {
            string month = EndOfMonth.OfferMonth(B);
            if (month == null) return;
            Do(S.UndoLeftovers(month), () => B.Settings.LeftoversDoneMonth = month);
            Speech.Say(S.LeftoversSkipped(month));
        }

        void ManageCategories()
        {
            using (var d = new CategoriesDialog(() => B, (what, change) => Do(what, change))) d.ShowDialog(this);
        }

        // ---------------------------------------------------------------- goals

        /// <summary>Which goal money going into (or out of) a shared savings account belongs to. Returns a goal id, or "" for none.</summary>
        string AskWhichGoal(Account a, bool into, string usual)
        {
            // Only savings accounts ask; everyday spending from checking shouldn't stop to ask about goals.
            if (a == null || a.Type != AccountTypes.Savings) return null;
            var goals = Goals.SharedIn(B, a.Id);
            if (goals.Count == 0) return null;
            var names = goals.Select(g => g.Name).ToList();
            names.Add(S.NotInAGoalPlace);
            int def = Math.Max(0, goals.FindIndex(g => g.Id == usual));
            int i = ChoiceDialog.Ask(this, S.WhichGoalTitle, into ? S.WhichGoalIn(a.Name) : S.WhichGoalOut(a.Name), names, def);
            return i >= 0 && i < goals.Count ? goals[i].Id : "";
        }

        static bool LessOftenThanMonthly(Recurring r)
        {
            if (r.Frequency == Frequencies.Yearly) return true;
            if (r.Frequency != Frequencies.Custom) return false;
            return (r.CustomUnit == "months" && r.CustomEvery >= 2) || (r.CustomUnit == "weeks" && r.CustomEvery >= 9) || (r.CustomUnit == "days" && r.CustomEvery >= 60);
        }

        void OfferGoalForBill(Recurring r)
        {
            if (r == null || r.IsIncome || !LessOftenThanMonthly(r) || B.Settings.NoYearlyBillGoalOffer) return;
            if (B.Goals.Any(g => g.RecurringId == r.Id)) return;
            int i = ChoiceDialog.Ask(this, S.NewGoalTitle, S.OfferGoalQuestion(r.Name), S.OfferGoalChoices, 0);
            if (i != 0) return;
            var savings = B.OpenAccounts().FirstOrDefault(a => a.Type == AccountTypes.Savings);
            NewGoal(new Goal { Kind = GoalKinds.Bill, Name = r.Name, Target = r.Amount, TargetDate = Account.DateText(Schedule.Due(r)), RecurringId = r.Id, AccountId = savings == null ? null : savings.Id });
        }

        void NewGoal(Goal prefill)
        {
            using (var d = new GoalDialog(B, null, prefill))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                var g = new Goal();
                d.Apply(g, true);
                Do(S.UndoAddGoal(g.Name), () => B.Goals.Add(g), g.Id);
                Speech.Say(S.GoalAdded(B, B.FindGoal(g.Id)));
            }
        }

        void EditGoal()
        {
            var g = _goals.Selected;
            if (g == null) return;
            string id = g.Id;
            using (var d = new GoalDialog(B, g, null))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                Do(S.UndoChangeGoal(g.Name), () => d.Apply(B.FindGoal(id), false), id);
                Speech.Say(S.GoalSaved(B.FindGoal(id).Name) + " " + S.GoalProgress(B, B.FindGoal(id)));
            }
        }

        void EndGoal()
        {
            var g = _goals.Selected;
            if (g == null) return;
            if (!Ui.YesNo(this, S.EndGoalQuestion(g.Name), false)) return;
            string id = g.Id, name = g.Name;
            Do(S.UndoEndGoal(name), () => B.Goals.Remove(B.FindGoal(id)), NeighborGoalId());
            Speech.Say(S.GoalEnded(name));
        }

        string NeighborGoalId()
        {
            int i = ListHelp.Current(_goals.List);
            foreach (int k in new[] { i + 1, i - 1 })
                if (k >= 0 && k < _goals.List.Items.Count) { var r = _goals.List.Items[k].Tag as GoalRow; if (r != null && r.Goal != null) return r.Goal.Id; }
            return null;
        }

        void MoveBetweenGoals()
        {
            var row = _goals.SelectedRow;
            string accountId = row == null ? null : row.Goal != null ? row.Goal.AccountId : row.AccountId;
            var shared = accountId == null ? new List<Goal>() : Goals.SharedIn(B, accountId);
            if (shared.Count == 0)
            {
                // Pick the first account that has shared goals.
                var acc = B.OpenAccounts().FirstOrDefault(a => Goals.SharedIn(B, a.Id).Count > 0);
                if (acc == null) { Ui.Info(this, S.NoSharedGoals); return; }
                accountId = acc.Id;
                shared = Goals.SharedIn(B, accountId);
            }
            var places = new List<string> { S.NotInAGoalPlace };
            places.AddRange(shared.Select(g => g.Name));
            // With a goal selected, the usual move is new money into it.
            int to = row != null && row.Goal != null ? shared.FindIndex(g => g.Id == row.Goal.Id) + 1 : 1;
            int from = 0;
            var acctFor = B.FindAccount(accountId);
            Func<int, decimal> have = i => i == 0 ? Goals.NotInAGoal(B, acctFor) : Goals.Saved(B, shared[i - 1]);
            using (var d = new MoveMoneyDialog(S.MoveGoalTitle, places, from, to, 0, have))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                string fromId = d.From == 0 ? null : shared[d.From - 1].Id;
                string toId = d.To == 0 ? null : shared[d.To - 1].Id;
                decimal amount = d.Amount;
                string acct = accountId;
                Do(S.UndoMoveGoal, () => B.GoalMoves.Add(new GoalMove { AccountId = acct, FromGoalId = fromId, ToGoalId = toId, Amount = amount }), toId ?? fromId);
                Speech.Say(S.GoalMoved(amount, places[d.From], places[d.To]));
            }
        }

        void OpenCalculator()
        {
            using (var d = new CalculatorDialog(B, _area == Areas.Goals ? _goals.Selected : null)) d.ShowDialog(this);
        }

        // ---------------------------------------------------------------- speaking

        void SpeakBalance(bool cleared)
        {
            var a = ContextAccount(true);
            if (a == null) { Speech.Say(S.ChooseAccountFirst); return; }
            decimal v = cleared ? Ledger.Cleared(B, a) : Ledger.Total(B, a);
            Speech.Say(cleared ? S.SayClearedBalance(a.Name, Money.Balance(a, v, true))
                : S.SayTotalBalance(a.Name, Money.Balance(a, v, true)) + S.ProjectedSaid(a, Ledger.Projected(B, a), Ledger.LastLater(B, a), v));
        }

        void SpeakAll()
        {
            string said = Ledger.AllAccountsTotalSaid(B);
            decimal owed = Ledger.OwedOnCards(B);
            if (owed > 0) said += " " + S.CardsOwedCounted(Money.Plain(owed), Ledger.OwedKinds(B));
            Speech.Say(said);
        }

        void QuickStatus()
        {
            var a = ContextAccount(true);
            if (a == null) { Speech.Say(Ledger.OpeningSummary(B)); return; }
            var parts = new List<string> { Ledger.AccountSummary(B, a) };
            var below = Ledger.BelowBufferNow(B, a);
            if (below.HasValue) parts.Add(S.QuickBelowBuffer(Money.Plain(below.Value)));
            else
            {
                decimal measure = Ledger.Total(B, a) + (a.IsCredit ? a.CreditLimit : 0);
                if (!a.IsCredit || a.CreditLimit > 0) parts.Add(S.QuickAboveBuffer(Money.Plain(measure - a.Buffer), a.IsCredit));
            }
            var next = Schedule.NextBill(B, a);
            if (next != null) parts.Add(S.QuickNextBill(next));
            Speech.Say(string.Join(" ", parts));
        }

        void SpeakDetails()
        {
            if (_area == Areas.Baskets)
            {
                string basket = _baskets.SelectedBasket;
                Speech.Say(basket != null ? S.BasketDetails(B, basket, _baskets.Month)
                         : Baskets.Style(B) == BudgetStyles.Baskets ? S.NotInBasketRow(Baskets.NotInABasket(B, _baskets.Month), 1, Baskets.RipeningTotal(B, _baskets.Month))[0] + "." : S.UndecidedOrTracking(Baskets.Style(B)));
                return;
            }
            if (_area == Areas.Goals)
            {
                var row = _goals.SelectedRow;
                if (row != null && row.Goal != null) Speech.Say(S.GoalDetails(B, row.Goal));
                else if (row != null && row.AccountId != null) { var a = B.FindAccount(row.AccountId); Speech.Say(S.NotInGoalDetails(a, Goals.NotInAGoal(B, a))); }
                else Speech.Say(S.NoGoalsYet);
                return;
            }
            if (_area == Areas.Bills)
            {
                var r = _bills.Selected;
                Speech.Say(r == null ? S.NoBillsYet : S.RecDetails(B, r));
                return;
            }
            if (_area == Areas.Home && _home.Selected != null && _home.Selected.Kind == HomeKind.Bill)
            {
                var r = B.FindRecurring(_home.Selected.Id);
                if (r != null) { Speech.Say(S.RecDetails(B, r)); return; }
            }
            if (_area == Areas.Account)
            {
                var t = _register.Selected;
                if (t == null) { Speech.Say(S.NoTransactionsYet); return; }
                var a = CurrentRegisterAccount();
                decimal running = a.StartingBalance;
                foreach (var x in Ledger.InOrder(B, a)) { running += x.Amount; if (x.Id == t.Id) break; }
                Speech.Say(S.TxnDetails(t, a, Money.Balance(a, running, true)));
            }
            else
            {
                var a = ContextAccount(false);
                if (a != null) Speech.Say(S.AccountDetails(a, Ledger.AccountSummary(B, a), Ledger.UnclearedCount(B, a)));
                else if (_home.List.FocusedItem != null) Speech.Say(_home.List.FocusedItem.Text);
            }
        }

        // ---------------------------------------------------------------- updates

        bool _checking;

        void ToggleUpdateCheck()
        {
            App.CheckUpdatesAtStart = !App.CheckUpdatesAtStart;
            if (Updater.Enabled) _cmds["autoupdates"].MenuItem.Checked = App.CheckUpdatesAtStart;
            Storage.SaveAppSettings(App);
            Speech.Say(App.CheckUpdatesAtStart ? S.CheckAtStartOn : S.CheckAtStartOff);
        }

        /// <param name="manual">true when the user chose Check for updates; false for the quiet check at opening.</param>
        void CheckForUpdates(bool manual)
        {
            if (!Updater.Enabled) return;
            string feed = Updater.FeedUrl(App);
            if (string.IsNullOrEmpty(feed))
            {
                if (manual) Ui.Info(this, S.UpdatesNotSetUp);
                return;
            }
            if (_checking) return;
            _checking = true;
            if (manual) Speech.Say(S.CheckingForUpdates);
            System.Threading.Tasks.Task.Run(() =>
            {
                string error;
                var info = Updater.Check(feed, out error);
                if (IsDisposed) return;
                BeginInvoke((Action)(() =>
                {
                    _checking = false;
                    if (info == null)
                    {
                        if (manual) Ui.Problem(this, S.UpdateCheckFailed(error));
                        return;
                    }
                    if (!Updater.IsNewer(info))
                    {
                        if (manual) Ui.Info(this, S.UpToDate(Program.VersionNumber));
                        return;
                    }
                    if (!manual && info.Version == App.SkippedVersion) return;
                    OfferUpdate(info);
                }));
            });
        }

        void OfferUpdate(UpdateInfo info)
        {
            int i = ChoiceDialog.Ask(this, S.UpdateTitle, S.UpdateAvailable(info.Version, Program.VersionNumber, info.Notes),
                                     new[] { S.UpdateInstallNow, S.UpdateLater, S.UpdateSkip }, 0);
            if (i == 2) { App.SkippedVersion = info.Version; Storage.SaveAppSettings(App); Speech.Say(S.UpdateSkipped(info.Version)); return; }
            if (i != 0) { Speech.Say(S.UpdateLaterSaid); return; }

            _checking = true;
            Speech.Say(S.UpdateDownloading);
            System.Threading.Tasks.Task.Run(() =>
            {
                string error;
                string file = Updater.Download(info, out error);
                if (IsDisposed) return;
                BeginInvoke((Action)(() =>
                {
                    _checking = false;
                    if (file == null) { Ui.Problem(this, S.UpdateDownloadFailed(error)); return; }
                    // Save and back up the budget, then hand over to the installer.
                    if (Session != null && !Session.SaveWithBackup() && Session.LastError != null)
                    {
                        Ui.Problem(this, Session.LastError);
                        return;
                    }
                    Storage.SaveAppSettings(App);
                    Ui.Info(this, S.UpdateReady(info.Version));
                    if (!Updater.StartInstaller(file, out error)) { Ui.Problem(this, S.UpdateInstallFailed(error)); return; }
                    Close();
                }));
            });
        }

        void UpdateViewChecks()
        {
            foreach (var k in TxnSorts.All) _cmds["tsort-" + k].MenuItem.Checked = (App.TxnSort ?? TxnSorts.Date) == k;
            _cmds["tsortreverse"].MenuItem.Checked = App.TxnSortReversed;
            foreach (var k in AccountSorts.All) _cmds["asort-" + k].MenuItem.Checked = (App.AccountSort ?? AccountSorts.Mine) == k;
            _cmds["asortreverse"].MenuItem.Checked = App.AccountSortReversed;
        }

        void SetTxnSort(string key, bool reversed)
        {
            App.TxnSort = key;
            App.TxnSortReversed = reversed;
            Storage.SaveAppSettings(App);
            UpdateViewChecks();
            if (HasBudget()) RefreshCurrent();
            Speech.Say(S.TxnSortSaid(key, reversed));
        }

        void SetAccountSort(string key, bool reversed)
        {
            App.AccountSort = key;
            App.AccountSortReversed = reversed;
            Storage.SaveAppSettings(App);
            UpdateViewChecks();
            if (_area == Areas.Home) _home.Fill(B, App, _home.Selected == null ? null : _home.Selected.Id);
            Speech.Say(S.AccountSortSaid(key, reversed));
        }

        bool CanMoveAccount()
        {
            return HasBudget() && _area == Areas.Home && _home.Selected != null && _home.Selected.Kind == HomeKind.Account;
        }

        void MoveAccount(int direction)
        {
            var a = B.FindAccount(_home.Selected.Id);
            if (a == null) return;
            if ((App.AccountSort ?? AccountSorts.Mine) != AccountSorts.Mine || App.AccountSortReversed)
            {
                // Moving only means something in your own order: offer to switch to it.
                if (!Ui.YesNo(this, S.MoveNeedsMyOrder, true)) return;
                App.AccountSort = AccountSorts.Mine;
                App.AccountSortReversed = false;
                Storage.SaveAppSettings(App);
                UpdateViewChecks();
            }
            var open = B.OpenAccounts().ToList();
            int to = open.IndexOf(a) + direction;
            if (to < 0 || to >= open.Count) { Speech.Say(direction < 0 ? S.AccountAlreadyFirst(a.Name) : S.AccountAlreadyLast(a.Name)); return; }
            Do(S.MovedAccountUndo(a.Name), () => ListOrder.MoveAccount(B, a, direction), a.Id);
            Speech.Say(S.AccountMovedSaid(a.Name, to + 1, open.Count));
        }

        void ChooseColumns()
        {
            using (var d = new ColumnsDialog(RegisterColumns.Chosen(App)))
            {
                if (d.ShowDialog(this) != DialogResult.OK) return;
                App.RegisterColumns = d.Columns;
                Storage.SaveAppSettings(App);
                if (HasBudget()) RefreshCurrent();
                Speech.Say(S.ColumnsSaid(d.Columns.Select(S.RegisterColumnName)));
            }
        }

        /// <summary>Income came in: in the baskets style, ask what to do with it.</summary>
        void OfferPendingFills()
        {
            if (_pendingFills.Count == 0) return;
            var ids = _pendingFills.ToList();
            _pendingFills.Clear();
            if (!HasBudget() || !Baskets.FillsByHand(B, Baskets.ThisMonth) || Baskets.All(B).Count == 0) return;
            var came = ids.Select(id => B.FindTxn(id)).Where(t => t != null && Baskets.AsksWhereItGoes(B, t)).ToList();
            if (came.Count == 0) return;
            string heading;
            if (came.Count == 1)
            {
                var a = B.FindAccount(came[0].AccountId);
                heading = S.FillCameIn(string.IsNullOrEmpty(came[0].Payee) ? S.NoPayee : came[0].Payee, came[0].Amount, a == null ? "" : a.Name);
            }
            else heading = S.FillCameInMany(came.Count, came.Sum(t => t.Amount));
            FillBaskets(heading, came.Count == 1 ? came[0].Id : null);
        }

        /// <summary>Baskets, Fill baskets: put money that isn't in a basket into baskets.</summary>
        void FillBaskets(string heading, string txnId)
        {
            string month = Baskets.ThisMonth;
            decimal available = Baskets.ReadyToFill(B, month);
            using (var d = new FillBasketsDialog(B, heading ?? S.FillHeading, available, Baskets.NotInABasket(B, month), month))
            {
                d.SoundsOnOk = () => d.Amounts.Count > 0 ? new[] { SoundId.FruitPluck } : new SoundId[0];
                if (d.ShowDialog(this) != DialogResult.OK || d.Amounts.Count == 0)
                {
                    Speech.Say(S.FillLeftOut(Baskets.NotInABasket(B, month)));
                    return;
                }
                var amounts = d.Amounts;
                Do(S.UndoFill, () => Baskets.Fill(B, amounts, month, txnId));
                if (!d.PlayedOnOk) Sounds.Play(SoundId.FruitPluck);
                WordsAfterSound(SoundId.FruitPluck, S.FillDone(amounts, Baskets.NotInABasket(B, month)));
            }
        }

        bool CanMoveBasket()
        {
            return HasBudget() && _area == Areas.Baskets && Baskets.Style(B) == BudgetStyles.Baskets && _baskets.SelectedBasket != null;
        }

        void MoveBasketInOrder(int direction)
        {
            string basket = _baskets.SelectedBasket;
            var order = Baskets.InFillOrder(B);
            int i = order.FindIndex(c => Baskets.NamesEqual(c.Name, basket));
            int to = i + direction;
            if (to < 0 || to >= order.Count) { Speech.Say(direction < 0 ? S.BasketAlreadyFirst(basket) : S.BasketAlreadyLast(basket)); return; }
            Do(S.UndoMoveBasketOrder(basket), () => Baskets.MoveInFillOrder(B, basket, direction));
            _baskets.Fill(B, basket);
            Speech.Say(S.BasketOrderSaid(basket, to + 1, order.Count));
        }

        /// <summary>Opens the help page (with headings to move between) in the web browser. False if it isn't there or no browser opens it.</summary>
        bool OpenHelpPage(string anchor)
        {
            try
            {
                string page = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "Money Grove Help.html");
                if (!File.Exists(page)) return false;
                string address = new Uri(page).AbsoluteUri + (anchor == null ? "" : "#" + anchor);
                System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(address) { UseShellExecute = true });
                return true;
            }
            catch (Exception) { return false; }
        }

        void ShowReadMe()
        {
            if (OpenHelpPage(null)) return;
            // The read me is installed next to Money Grove itself.
            string path = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "README.txt");
            string text;
            try { text = File.ReadAllText(path); }
            catch (Exception ex) when (ex is IOException || ex is UnauthorizedAccessException) { Ui.Problem(this, S.ReadMeMissing(path)); return; }
            using (var h = new HelpForm(text, S.ReadMeTitle)) h.ShowDialog(this);
        }

        void QuickSettings(string which)
        {
            Action applied = () =>
            {
                Theme.Mode = App.DarkMode ?? Theme.FollowWindows;
                PicturesState.On = !App.PicturesOff;
                SavePictureSettings();   // saves the settings, ticks the menus, redraws the pictures
                _cmds["soundson"].MenuItem.Checked = !App.SoundsMuted;
                _cmds["altsounds"].MenuItem.Checked = App.AltSounds;
                _cmds["autosummary"].MenuItem.Checked = App.ReportSummaryAuto;
                Theme.Refresh();
                if (HasBudget()) RefreshCurrent();
            };
            using (var d = new QuickSettingsDialog(App, which, applied))
            {
                var result = d.ShowDialog(this);
                bool changed = d.Changed;
                if (result != DialogResult.OK)
                {
                    if (changed) { d.Revert(); Speech.Say(S.QuickSettingsPutBack); }
                    return;
                }
                if (changed) Speech.Say(S.QuickSettingsKept);
            }
        }

        void FindTransactions()
        {
            var here = ContextAccount(false);
            using (var d = new FindDialog(B, here == null ? null : here.Id))
            {
                if (d.ShowDialog(this) != DialogResult.OK || d.Chosen == null) return;
                var t = d.Chosen;
                var a = B.FindAccount(t.AccountId);
                if (a == null) return;
                if (a.Closed) { Ui.Info(this, S.FindInClosedAccount(a.Name)); return; }
                ShowAccount(a, t.Id);
            }
        }

        void ShowHelp()
        {
            if (OpenHelpPage("keys")) return;
            string text = S.HelpIntro(_area) + Environment.NewLine + _cmds.ShortcutList(_area) + S.HelpMore;
            using (var h = new HelpForm(text)) h.ShowDialog(this);
        }
    }
}
