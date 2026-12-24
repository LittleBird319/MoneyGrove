// Money Grove - every word the app shows or says, kept in one place.
// Wording rules from the design: state facts neutrally, then offer choices. No shame, no alarm words,
// never "overdue", "missed", "overspent" or "behind".

using System;
using System.Collections.Generic;
using System.Linq;

namespace MoneyGrove
{
    public static class S
    {
        public const string AppName = "Money Grove";
        public const string Tagline = "Grow your own way.";
        public const string Minus = "minus";
        public const string DefaultBudgetFileName = "Budget.moneygrove";
        public const string FileFilter = "Money Grove budgets (*.moneygrove)|*.moneygrove|All files (*.*)|*.*";

        public static string Title(string screen, string budget)
        {
            return budget == null ? screen + " - " + AppName : screen + " - " + budget + " - " + AppName;
        }

        public static string Crash(string msg) { return "Something went wrong: " + msg + "\n\nYour budget is saved after every change, so your last change should be safe. If this keeps happening, please let the creator know what you were doing."; }
        public static string AboutText { get { return AppName + " " + Program.Version + "\n" + Tagline + (Updater.Enabled
                ? "\n\nYour budget stays on your own computer. Money Grove only goes online to check for updates, and only when you ask it to or turn on the check at opening."
                : "\n\nYour budget stays on your own computer. Money Grove does not connect to the internet."); } }

        // ----- buttons and common -----
        public const string OkButton = "OK";
        public const string CancelButton = "Cancel";
        public const string BackButton = "&Back";
        public const string NextButton = "&Next";
        public const string FinishButton = "&Finish";
        public const string SaveButton = "&Save";
        public const string CloseButton = "Close";
        public const string ContinueButton = "&Continue";
        public const string BrowseButton = "B&rowse...";
        public const string AddAccountButton = "&Add account";
        public const string ReopenButton = "&Reopen";
        public const string RestoreButton = "&Restore";
        public const string ChoicesGroup = "Choices";
        public const string StatusName = "Last message";

        // ----- menus -----
        public const string MenuFile = "&File", MenuEdit = "&Edit", MenuAccounts = "&Accounts", MenuTransactions = "&Transactions", MenuSpeak = "&Speak", MenuHelpTop = "&Help";
        public const string MenuNewBudget = "&New budget...", MenuOpenBudget = "&Open budget...", MenuSave = "&Save and back up", MenuRestore = "&Restore a backup...";
        public const string MenuSetup = "Setup &assistant...", MenuOpenAtStartup = "Open &last budget at startup", MenuCloseBudget = "&Close budget", MenuExit = "E&xit";
        public const string MenuUndo = "&Undo", MenuRedo = "&Redo";
        public const string MenuOpen = "&Open", MenuBackHome = "&Back to Home", MenuAddAccount = "&Add account...", MenuEditAccount = "&Edit account...";
        public const string MenuCloseAccount = "&Close account...", MenuClosedAccounts = "Closed accou&nts...";
        public const string MenuNewTxn = "&New transaction...", MenuEditTxn = "&Edit transaction...", MenuClear = "&Clear or unclear", MenuDelete = "&Delete transaction", MenuDetails = "Read de&tails";
        public const string MenuSayTotal = "&Total balance", MenuSayCleared = "&Cleared balance", MenuSayAll = "&All accounts total", MenuQuickStatus = "&Quick status", MenuSummary = "&Summary";
        public const string MenuHelp = "&Help and keys", MenuAbout = "&About Money Grove";

        // ----- what each command does (help and shortcut list) -----
        public const string HelpNewBudget = "Start a new, empty budget file.";
        public const string HelpOpenBudget = "Open a budget file.";
        public const string HelpSave = "Save now and make a backup copy. Changes are also saved automatically.";
        public const string HelpRestore = "Go back to one of the recent backup copies.";
        public const string HelpSetup = "Run the Setup assistant again. It never erases anything.";
        public const string HelpOpenAtStartup = "When this is checked, the last budget opens by itself when Money Grove starts.";
        public const string HelpCloseBudget = "Save and close the budget.";
        public const string HelpExit = "Close Money Grove.";
        public const string HelpUndo = "Undo the last change.";
        public const string HelpRedo = "Redo a change you undid.";
        public const string HelpOpen = "Open the selected account or item.";
        public const string HelpBackHome = "Go back to the Home screen.";
        public const string HelpAddAccount = "Add an account.";
        public const string HelpEditAccount = "Change the account you're on: its name, type, starting balance, safety buffer, and for a card or loan, its credit limit and interest.";
        public const string HelpCloseAccount = "Close the selected account. Its history is kept.";
        public const string HelpClosedAccounts = "See closed accounts and reopen one.";
        public const string HelpNewTxn = "Add a transaction to the current account.";
        public const string HelpEditTxn = "Change the selected transaction.";
        public const string HelpClear = "Mark the selected transaction cleared, or not cleared.";
        public const string HelpDelete = "Delete the selected transaction. Ctrl+Z brings it back.";
        public const string HelpDetails = "Read everything about the selected row.";
        public const string HelpSayTotal = "Say the total balance of the current account, including transactions that haven't cleared.";
        public const string HelpSayCleared = "Say the cleared balance of the current account, which is what the bank should show.";
        public const string HelpSayAll = "Say the all accounts total. It includes credit cards: money you owe on a card counts as a minus, so $1,000 owed takes $1,000 off the total.";
        public const string HelpQuickStatus = "Say the current account's balances and where it stands against its safety buffer.";
        public const string HelpSummary = "Say the opening summary again: balances, then anything that needs attention.";
        public const string HelpHelp = "Open help for the screen you're on, with every key. F2 opens the read me and F3 What's new.";
        public const string HelpAbout = "Which version of Money Grove this is.";

        public static string HelpKeysHere(string area) { return "Keys on the " + area + " (where you are now):"; }
        public static string HelpKeysIn(string area) { return area == "Anywhere" ? "Keys that work anywhere in the main window:" : "Keys on the " + area + ":"; }
        public const string HelpTitle = "Money Grove help";

        public static string HelpIntro(string area)
        {
            string here = area == "Baskets screen"
                ? "You're on the Baskets screen. Each row is a basket for the month shown: what's set aside (or its limit), anything carried in from last month, what's spent, and what's left. Baskets are the same idea as envelopes. Enter sets a basket's amount, M moves money between baskets, and Page Up and Page Down change the month. In the baskets style, the first row says how much of your everyday money isn't in a basket yet."
                : area == "Reports screen"
                ? "You're on the Reports screen. First choose a report: money in and out, spending by category, balances over time, bills and income paid and coming up, goal progress, or finding transactions. Then choose the period: this month, last month, this year, last year, all time, or dates you choose. Tab to the table and use your screen reader's table commands; S speaks the report's main point. The Reports menu saves a report as a web page or CSV file, or prints it. Transfers between your own accounts aren't counted as money in or spending, and refunds lower spending."
                : area == "Goals screen"
                ? "You're on the Goals screen. Each goal says how much is saved of its target, and the percent. Goals can share a savings account, and money in it that isn't in a goal is listed too; that's fine. N adds a goal, Enter changes it, M moves money between goals without moving it out of the account, D reads the details and pace, and X opens the goal calculator."
                : area == "Bills and income screen"
                ? "You're on the Bills and income screen. It lists your bills, income and repeating transfers, soonest first. Each row gives the name, amount, when it's next due or expected, its status, the account, how often it repeats, and the last payment. P marks the selected one paid or received, and pressing P again takes the payment back. Space marks its last payment cleared or not cleared. K skips it this time, L postpones it this time, and Enter changes it. When you change the amount or date, Money Grove asks whether that's for this time only or from now on. A bill whose amount changes can suggest an estimate from your recent payments."
                : area == "Account screen"
                ? "You're on an account screen. It lists the account's transactions, newest first. Arrow up and down to move through them. Each row gives the payee, amount, type, date, whether it has cleared, its category, and the balance after it."
                : "You're on the Home screen. It's one list in two parts: Accounts, with each account's balance, and Needs attention: possible overdraws first, then bills by due date, then transactions waiting to clear. Arrow through it and press Enter to open an account. On a bill in Needs attention, P marks it paid. B opens Bills and income.";
            return "Money Grove help. " + Tagline + "\n\n" + here + "\n\n"
                + "Total balance means one account including transactions that haven't cleared yet. Cleared balance is what your bank should show. All accounts total adds up every open account.\n\n"
                + "Every change is saved automatically. Ctrl+S also makes a backup copy, and a backup is made when Money Grove closes. Ctrl+Z undoes the last change.\n\n"
                + "Press Alt to open the menus. Every command is in a menu, with its key beside it.\n";
        }

        public static readonly string HelpMore = "This is stage 13 of Money Grove, version " + Program.VersionNumber + ". Still to come, in later stages: changing keys, and scanned PDF statements.\n";

        // ----- screens -----
        public const string ScreenHome = "Home";
        // The window title already names the screen, so the lists don't repeat it.
        public const string HomeListName = "Accounts and attention";
        public const string RegisterListName = "Transactions";
        public static string RegisterColumnName(string id)
        {
            switch (id)
            {
                case MoneyGrove.RegisterColumns.Payee: return "Payee";
                case MoneyGrove.RegisterColumns.Amount: return "Amount";
                case MoneyGrove.RegisterColumns.Type: return "Type";
                case MoneyGrove.RegisterColumns.Date: return "Date";
                case MoneyGrove.RegisterColumns.Status: return "Status";
                case MoneyGrove.RegisterColumns.Category: return "Category";
                case MoneyGrove.RegisterColumns.Memo: return "Memo";
                case MoneyGrove.RegisterColumns.Balance: return "Balance";
                case MoneyGrove.RegisterColumns.EnteredBy: return "Entered by";
            }
            return id;
        }
        public const string GroupAccounts = "Accounts";
        public const string GroupAttention = "Needs attention";
        public const string GroupStart = "Open a budget";
        public const string NothingNeedsAttention = "Nothing needs attention right now.";
        public const string NoAccountsYetItem = "There are no accounts yet.";
        public const string NoAccountsYetSpoken = "There are no accounts yet. Press Enter on Run setup, or on Add an account.";
        public const string RunSetupItem = "Run setup";
        public const string AddAccountItem = "Add an account";
        public const string NewBudgetItem = "Start a new budget";
        public const string OpenOtherItem = "Open another budget file";
        public static string OpenRecentItem(string name, string folder) { return "Open " + name + ", in " + folder; }
        public const string NoTransactionsYet = "No transactions yet. Press N to add one.";
        public const string NoPayee = "(no payee)";
        public const string StatusCleared = "Cleared";
        public const string StatusNotCleared = "Not cleared";
        public const string StatusLater = "Not yet: dated later";

        // ----- version 3.4: entries dated later, and where a budget opens -----
        /// <summary>"by December 1" (with the year when it isn't this year).</summary>
        public static string ByDate(DateTime d) { return "by " + d.ToString(d.Year == Schedule.Today.Year ? "MMMM d" : "MMMM d, yyyy"); }
        /// <summary>After a balance: what it will be once entries dated later happen. "" when there are none.</summary>
        public static string ProjectedSaid(Account a, decimal projected, DateTime? lastLater, decimal total)
        {
            if (!lastLater.HasValue || projected == total) return "";
            return " " + Capital(ByDate(lastLater.Value)) + ", with entries dated later: " + Money.Balance(a, projected, true) + ".";
        }
        static string Capital(string s) { return s.Length == 0 ? s : char.ToUpper(s[0]) + s.Substring(1); }
        public static string LaterEntryName(Txn t) { return string.IsNullOrWhiteSpace(t.Payee) ? "an entry dated then" : t.Payee; }
        public static string SavedForLater(DateTime when) { return "It's dated " + when.ToString(when.Year == Schedule.Today.Year ? "MMMM d" : "MMMM d, yyyy") + ", so it isn't counted in the balance until then."; }
        public static string CantClearLater(DateTime when) { return "That's dated " + when.ToString("MMMM d") + ", so it hasn't happened yet and can't be cleared. If the bank already shows it, change its date first."; }
        public const string ClearedLaterHelp = "Something dated later hasn't happened yet, so it can't be cleared until its date.";
        public const string SetOpenTo = "&Open to:", SetOpenToHelp = "Where this budget opens. Automatic opens the account itself when there's only one, otherwise Home, the list of accounts.";
        public const string OpenToAutomatic = "Automatic: the account when there's only one, otherwise Home";
        public const string OpenToHomeChoice = "Home, the list of accounts";

        public static string AccountRow(Account a, decimal total, decimal cleared, decimal? projected = null, DateTime? lastLater = null)
        {
            string s = a.Name + ", " + Money.Balance(a, total, false);
            if (cleared != total) s += ", cleared " + Money.Balance(a, cleared, false);
            if (projected.HasValue && lastLater.HasValue && projected.Value != total) s += ", " + ByDate(lastLater.Value) + " " + Money.Balance(a, projected.Value, false);
            if (a.Closed) s += ", closed";
            return s;
        }

        public static string AllAccountsRow(string total, bool cards, string kinds = "credit cards") { return (cards ? "All accounts total, including " + kinds + ", " : "All accounts total, ") + total; }

        public static string TxnTypeName(Txn t)
        {
            switch (t.Kind)
            {
                case TxnKinds.Transfer: return "Transfer";
                case TxnKinds.Refund: return "Refund";
                case TxnKinds.MoneyIn: return "Money in";
                default: return t.Amount < 0 ? "Money out" : "Money in";
            }
        }

        public static string TransferTo(string account) { return "Transfer to " + account; }
        public static string TransferFrom(string account) { return "Transfer from " + account; }

        // ----- speech -----
        public static string Owed(string amount) { return amount + " owed"; }
        public static string CreditOnCard(string amount) { return amount + " credit"; }
        public static string SummaryAllCleared(string name, string balance) { return name + ": " + balance + ", all cleared."; }
        public static string SummaryTotalAndCleared(string name, string total, string cleared) { return name + ": total balance " + total + ", cleared balance " + cleared + "."; }
        public static string AllAccountsTotalSpoken(string total) { return "All accounts total: " + total + "."; }
        public static string AllAccountsTotalWithCards(string total, string kinds = "credit cards") { return "All accounts total, including " + kinds + ": " + total + "."; }
        public static string CardsOwedCounted(string owed, string kinds = "credit cards") { return "The " + owed + " owed on " + kinds + " counts as a minus."; }
        public static string NeedsAttentionCount(int n) { return n == 1 ? "1 thing needs attention." : n + " things need attention."; }
        public static string SayTotalBalance(string name, string v) { return name + " total balance: " + v + "."; }
        public static string SayClearedBalance(string name, string v) { return name + " cleared balance: " + v + "."; }
        public const string ChooseAccountFirst = "Move to an account first, then press the key again.";
        public static string QuickBelowBuffer(string x) { return x + " below the safety buffer."; }
        public static string QuickAboveBuffer(string x, bool credit) { return credit ? x + " of available credit above the safety buffer." : x + " above the safety buffer."; }

        public static string AttentionBelowBuffer(Account a, decimal total, decimal below)
        {
            if (a.IsCredit)
                return a.Name + " has " + Money.Plain(a.CreditLimit + total) + " of available credit, " + Money.Plain(below) + " below its safety buffer.";
            return a.Name + " is at " + Money.Say(total) + ", " + Money.Plain(below) + " below its safety buffer.";
        }

        public static string AttentionWaiting(string name, int n) { return name + ": " + n + (n == 1 ? " transaction" : " transactions") + " waiting to clear."; }

        public static string TxnDetails(Txn t, Account a, string balanceAfter)
        {
            var parts = new List<string>();
            parts.Add(string.IsNullOrEmpty(t.Payee) ? NoPayee : t.Payee);
            parts.Add(TxnTypeName(t).ToLowerInvariant() + " " + Money.Plain(t.Amount));
            parts.Add(Money.SayDate(t.When));
            parts.Add(t.Cleared ? "cleared" : "not cleared");
            if (!string.IsNullOrEmpty(t.Category)) parts.Add("category " + t.Category);
            if (!string.IsNullOrEmpty(t.Memo)) parts.Add("memo " + t.Memo);
            return string.Join(", ", parts) + ". Balance after it: " + balanceAfter + ".";
        }

        public static string AccountDetails(Account a, string summary, int waiting)
        {
            string s = summary + " " + AccountTypeName(a.Type) + " account.";
            if (waiting > 0) s += " " + waiting + (waiting == 1 ? " transaction" : " transactions") + " waiting to clear.";
            s += " Safety buffer " + Money.Say(a.Buffer) + ".";
            if (a.IsCredit && a.CreditLimit > 0) s += " Credit limit " + Money.Plain(a.CreditLimit) + ".";
            return s;
        }

        // Each is in two parts: the words a sound already says, and the rest (see "When a sound plays" in Settings).
        public static string TxnSavedEcho(bool isNew) { return isNew ? "Added." : "Saved."; }
        public static string TxnSavedInfo(string account, string total) { return account + " total balance " + total + "."; }
        public static string ClearedEcho(bool cleared) { return cleared ? "Cleared." : "Marked not cleared."; }
        public static string ClearedBalanceInfo(string account, string clearedBalance)
        {
            return (string.IsNullOrEmpty(account) ? "Cleared balance " : account + " cleared balance ") + clearedBalance + ".";
        }

        public static string Deleted(string total) { return "Deleted. Total balance " + total + ". Ctrl+Z brings it back."; }
        public static string Undid(string what) { return "Undid: " + what + "."; }
        public static string Redid(string what) { return "Redid: " + what + "."; }
        public const string SavedAndBackedUp = "Saved, and a backup copy was made.";
        public const string BudgetClosed = "The budget is saved and closed.";
        public const string WelcomeBackNoBudget = "Money Grove. No budget is open. Choose one from the list.";
        public static string LastBudgetMissing(string path) { return "The last budget isn't where it was: " + path + ". It may have been moved or renamed. Choose a budget from the list."; }
        public const string StartupOn = "The last budget will open when Money Grove starts.";
        public const string StartupOff = "Money Grove will start without opening a budget.";

        // ----- undo descriptions -----
        public const string UndoAddTxn = "add transaction", UndoEditTxn = "change transaction", UndoDeleteTxn = "delete transaction";
        public const string UndoClear = "mark cleared", UndoUnclear = "mark not cleared", UndoClearAll = "mark all cleared";
        public const string UndoSetting = "change setting", UndoSetup = "finish setup", UndoRecordWithdrawn = "record money withdrawn";
        public static string UndoAddAccount(string n) { return "add account " + n; }
        public static string UndoEditAccount(string n) { return "change account " + n; }
        public static string UndoCloseAccount(string n) { return "close account " + n; }
        public static string UndoReopen(string n) { return "reopen account " + n; }

        // ----- accounts -----
        public const string AddAccountTitle = "Add an account - Money Grove";
        public static string EditAccountTitle(string n) { return "Change " + n + " - Money Grove"; }
        public const string AccountNameLabel = "&Name:";
        public const string AccountTypeLabel = "Account &type:";
        public const string BalanceNowLabel = "How &much is in it now:";
        public const string OwedNowLabel = "How &much do you owe on it now:";
        public const string StartingBalanceLabel = "&Starting balance:";
        public const string StartingOwedLabel = "&Starting amount owed:";
        public const string AsOfLabel = "&As of:";
        // A new account from a statement or Money Talks file starts just before the file's first transaction.
        public const string FileStartBalanceLabel = "Balance before the &file's first transaction:";
        public const string FileStartOwedLabel = "Amount owed before the &file's first transaction:";
        public const string FileStartDateLabel = "&Starting date (the file's first transaction):";
        public static string FromFileExplanation(DateTime first)
        {
            return "The account starts on " + first.ToString("dddd, MMMM d, yyyy") + ", the date of the file's first transaction, and every transaction in the file is added after that. "
                + "So the balance is what was in the account just before that first transaction, not what's in it now. Money Grove filled it in from the file: change it only if it's wrong.";
        }
        public static string FromFileBalanceHelp(DateTime first)
        {
            return "What was in the account just before " + first.ToString("MMMM d, yyyy") + ", before the file's first transaction. Not today's balance: the file's transactions are added to it.";
        }
        public const string CreditLimitLabel = "Credit &limit:";
        public const string BufferLabel = "Safety &buffer, warn me below:";
        public const string BufferCreditLabel = "Safety &buffer, warn me when available credit is below:";
        public const string BufferExplanation = "The safety buffer is the lowest you'd like the balance to go. At 0, Money Grove tells you before any overdraw. A higher amount gives you an early heads-up. A negative amount matches a grace amount your bank allows.";
        public static string AccountTypeName(string t)
        {
            switch (t)
            {
                case AccountTypes.Savings: return "Savings";
                case AccountTypes.CreditCard: return "Credit card";
                case AccountTypes.Cash: return "Cash";
                case AccountTypes.Loan: return "Loan (a car loan, student loan or other debt)";
                default: return "Checking";
            }
        }
        public const string NeedAccountName = "Please give the account a name, such as Checking.";
        public static string CouldNotReadAmount(string field) { return "I couldn't read the amount in " + field + ". Type a number, such as 12.40."; }
        public static string AccountAdded(string n, string bal) { return n + " added, " + bal + "."; }
        public static string AccountSaved(string n) { return n + " saved."; }
        public static string CloseAccountTitle(string n) { return "Close " + n + " - Money Grove"; }
        public static string CloseMoneyLeft(Account a, decimal total)
        {
            return a.Name + " still shows " + Money.Balance(a, total, true) + ". What would you like to do about it before closing?";
        }
        public const string CloseMoveIt = "Move it to another account, as a transfer";
        public const string CloseRecordWithdrawn = "Record it as withdrawn, so the account ends at zero";
        public const string CloseAnyway = "Close anyway and leave it as it is";
        public static string CloseUncleared(int n) { return n + (n == 1 ? " transaction in this account hasn't" : " transactions in this account haven't") + " cleared yet. Would you like to mark them cleared, or leave them as they are?"; }
        public const string CloseClearAll = "Mark them all cleared";
        public const string CloseLeaveUncleared = "Leave them as they are";
        public const string ClosingPayee = "Closing the account";
        public const string ClosingMemo = "Closing the account";
        public static string AccountClosed(string n) { return n + " is closed. Its history is kept, and you can reopen it from the Accounts menu, under Closed accounts."; }
        public const string NoClosedAccounts = "There are no closed accounts.";
        public const string ClosedAccountsTitle = "Closed accounts - Money Grove";
        public const string ClosedAccountsQuestion = "Which account would you like to reopen? Everything comes back as it was.";
        public static string AccountReopened(string n) { return n + " is open again."; }
        public const string WhichAccountQuestion = "Which account is this transaction for?";

        // ----- transactions -----
        public static string NewTransactionTitle(string account) { return "New transaction in " + account + " - Money Grove"; }
        public static string EditTransactionTitle(string account) { return "Change transaction in " + account + " - Money Grove"; }
        public const string KindLabel = "&Kind:";
        public const string PayeeLabel = "&Payee:";
        public const string OtherAccountLabel = "Move &to:";
        public const string FromAccountLabel = "Move &from:";
        public const string AmountLabel = "&Amount:";
        public const string DateLabel = "&Date:";
        public const string CategoryLabel = "&Category (optional):";
        public const string MemoLabel = "&Memo (optional):";
        public const string ClearedCheck = "C&leared (the bank already shows it)";
        public static string DraftKindName(string kind, Account a)
        {
            bool card = a.IsCard;
            if (a.IsLoan && kind == TxnDraft.KindIn) return "Payment (money in)";
            if (a.IsLoan && kind == TxnDraft.KindOut) return "Interest, fees or more borrowed (money out)";
            switch (kind)
            {
                case TxnDraft.KindIn: return card ? "Payment or credit (money in)" : "Money in";
                case TxnDraft.KindTransferOut: return "Transfer to another account";
                case TxnDraft.KindTransferIn: return "Transfer from another account";
                case TxnDraft.KindRefund: return "Refund";
                default: return card ? "Purchase (money out)" : "Money out";
            }
        }
        public const string NeedAmount = "Please type the amount, such as 12.40.";
        public const string NeedOtherAccount = "Please choose the other account for this transfer.";
        public const string NoOtherAccounts = "A transfer needs a second account. You can add one from the Accounts menu.";
        public static string ChangeBothSides(string other) { return "This is a transfer. Change the other side in " + other + " too?"; }
        public static string DeleteBothSides(string other) { return "This is a transfer. Delete the other side in " + other + " too?"; }
        public const string IncomeCategory = "Income";
        public static string AttentionOverPlan(string basket, decimal over) { return basket + " is " + Money.Plain(over) + " over plan this month."; }
        public static readonly string[] StarterCategories =
        {
            "Groceries", "Housing", "Utilities", "Phone and internet", "Transportation", "Dining out", "Health",
            "Personal care", "Entertainment", "Shopping", "Gifts", "Subscriptions", "Income", "Other"
        };

        // ----- overdraw -----
        public const string OverdrawTitle = "Before you save - Money Grove";
        public static readonly string[] OverdrawChoices = { "Go ahead and save it", "Change the amount", "Move money from another account first", "Wait, don't save it now" };
        public const int OverdrawDefault = 1;

        public static string OverdrawMessage(OverdrawInfo i)
        {
            string s;
            if (i.IsCredit)
                s = "This would leave " + Money.Say(i.NewBalance) + " of available credit on " + i.Account.Name + ", which is " + Money.Plain(i.Shortfall) + " below your safety buffer of " + Money.Say(i.Buffer) + ".";
            else
                s = "This would bring " + i.Account.Name + " to " + Money.Say(i.NewBalance) + ", which is " + Money.Plain(i.Shortfall) + " below your safety buffer of " + Money.Say(i.Buffer) + ".";
            string n = i.UnclearedCount == 1 ? "1 transaction that hasn't" : i.UnclearedCount + " transactions that haven't";
            if (i.CausedByUncleared)
                s += " This is because of " + n + " cleared yet, adding up to " + Money.Say(i.UnclearedSum) + ".";
            else if (i.UnclearedCount > 0)
                s += " This counts " + n + " cleared yet.";
            return s + " What would you like to do?";
        }

        // ----- files -----
        public static string FileMissing(string path) { return "I couldn't find the budget file " + path + ". It may have been moved or renamed."; }
        public static string FileUnreadable(string name) { return "I couldn't read " + name + ". It may not be a Money Grove budget, or it may be damaged. If it's damaged, File, Restore a backup can bring back a recent copy."; }
        public const string FileTooNew = "This budget was saved by a newer version of Money Grove. To keep it safe, this version won't open it. Please update Money Grove.";
        public static string SaveFailed(string why) { return "I couldn't save the budget: " + why; }
        public static string BackupFailed(string why) { return "The budget is saved, but I couldn't make the backup copy: " + why; }
        public const string OpenBudgetTitle = "Open a budget";
        public const string FormatUpgraded = "This budget was updated to work with bills and income. A backup copy of it as it was is in the Backups folder.";
        public const string NewBudgetTitle = "Start a new budget";
        public const string NoBackups = "There are no backup copies yet. One is made each time you press Ctrl+S and when Money Grove closes.";
        public const string RestoreTitle = "Restore a backup - Money Grove";
        public const string RestoreQuestion = "Which backup would you like to go back to? Newest first.";
        public static string BackupItem(DateTime when) { return Money.SayDate(when) + ", " + when.ToString("t"); }
        public static string RestoreConfirm(string which) { return "Go back to the backup from " + which + "? A backup of your budget as it is now is made first, so you can return to it."; }
        public static string Restored(string which) { return "Restored the backup from " + which + "."; }

        // ----- bills and income -----
        static string DayName(DateTime d)
        {
            return d.Year == Schedule.Today.Year ? d.ToString("dddd, MMMM d") : d.ToString("dddd, MMMM d, yyyy");
        }

        /// <summary>"today", "tomorrow", "in 3 days, on Monday, November 24", or "on Thursday, November 20".</summary>
        public static string When(DateTime d)
        {
            int days = (d.Date - Schedule.Today).Days;
            if (days == 0) return "today";
            if (days == 1) return "tomorrow";
            if (days == -1) return "yesterday, " + DayName(d);
            if (days > 1 && days <= 7) return "in " + days + " days, on " + DayName(d);
            return "on " + DayName(d);
        }

        public static string RecAmount(Recurring r) { return (r.AmountVaries ? "about " : "") + Money.Plain(r.NextAmount); }

        public static string AttentionRecurring(Budget b, Recurring r)
        {
            var due = Schedule.Due(r);
            var state = Schedule.State(r);
            string amt = RecAmount(r);
            if (r.IsIncome)
            {
                if (state == DueState.NotYetPaid) return r.Name + ", " + amt + ", was expected " + When(due) + ". Not marked received yet.";
                if (state == DueState.DueToday) return r.Name + ", " + amt + ", expected today.";
                if (state == DueState.CanComeNow) return r.Name + ", " + amt + ", could arrive early, any day now. It's due " + When(due) + "." + HolidayNote(r);
                return r.Name + ", " + amt + ", expected " + When(due) + EarlyNote(r, false) + "." + HolidayNote(r);
            }
            string auto = r.Autopay ? ", on autopay" : "";
            if (state == DueState.NotYetPaid)
                return r.Autopay ? r.Name + " is on autopay and was due " + When(due) + ". Mark it paid when it shows up."
                                 : r.Name + ", " + amt + ", was due " + When(due) + ". Not yet paid.";
            if (state == DueState.CanComeNow) return r.Name + ", " + amt + ", could come out early, any day now. It's due " + When(due) + auto + "." + HolidayNote(r);
            return r.Name + ", " + amt + ", due " + When(due) + auto + EarlyNote(r, true) + "." + HolidayNote(r);
        }

        /// <summary>" It was moved from Thursday, November 26, for Thanksgiving." when a bank holiday moved it; otherwise nothing.</summary>
        static string HolidayNote(Recurring r)
        {
            if (!Schedule.BankHolidays || !string.IsNullOrEmpty(r.NextDateOverride)) return "";
            var scheduled = Schedule.Scheduled(r);
            var due = Schedule.Due(r);
            if (scheduled == due) return "";
            var step = due > scheduled ? 1 : -1;
            for (var d = scheduled; d != due; d = d.AddDays(step))
            {
                var name = Holidays.BankHoliday(d);
                if (name != null) return " It was moved from " + DayName(scheduled) + ", for " + name + ".";
            }
            return "";
        }

        public const string HolidayNewYear = "New Year's Day", HolidayMlk = "Martin Luther King Jr. Day", HolidayPresidents = "Presidents Day",
            HolidayMemorial = "Memorial Day", HolidayJuneteenth = "Juneteenth", HolidayIndependence = "Independence Day", HolidayLabor = "Labor Day",
            HolidayColumbus = "Columbus Day", HolidayVeterans = "Veterans Day", HolidayThanksgiving = "Thanksgiving", HolidayChristmas = "Christmas Day";
        public const string SetHolidays = "Treat US &bank holidays like weekends for bills and income";
        public const string SetHolidaysHelp = "Banks don't move money on federal bank holidays such as Thanksgiving and Christmas. When this is on, a bill or income that falls on one moves the same way it would for a weekend, by its own weekend choice, and counting days early skips holidays too. Something set to stay where it falls isn't moved.";

        /// <summary>", and can come out as early as Wednesday, November 26" when it can come early; otherwise nothing.</summary>
        static string EarlyNote(Recurring r, bool bill)
        {
            if (r.EarlyDays <= 0) return "";
            return (bill ? ", and can come out as early as " : ", and can arrive as early as ") + DayName(Schedule.Earliest(r));
        }

        public const string RecEarlyLabel = "Can it &show up early?";
        public const string RecEarlyHelp = "Some banks pay up to two days early, and some bills come out before their due date. Choose how many weekdays early it can show up, counting back from its date after any weekend move. Money Grove lists it from the earliest day it could come, counts a bill that can come early from that day when looking ahead for an overdraw, and counts income only from its due date, since arriving early isn't promised.";
        public static string EarlyChoice(int days)
        {
            if (days <= 0) return "No, it comes on its date";
            return "Up to " + days + (days == 1 ? " weekday" : " weekdays") + " early";
        }

        public static string AttentionLookAhead(LookAheadWarning w)
        {
            string s = w.Account.IsCredit
                ? w.Account.Name + " could have " + Money.Say(w.Balance) + " of available credit " + When(w.Date) + ", when " + w.TriggerName + ", " + Money.Plain(w.TriggerAmount) + ", " + (w.Trigger != null ? "comes due." : "goes out.")
                : w.Account.Name + " could drop to " + Money.Say(w.Balance) + " " + When(w.Date) + ", when " + w.TriggerName + ", " + Money.Plain(w.TriggerAmount) + ", " + (w.Trigger != null ? "comes due." : "goes out.");
            s += " That's " + Money.Plain(w.Below) + " below its safety buffer.";
            if (w.IncomeNotCounted) s += " Income you're expecting isn't counted until it arrives.";
            return s;
        }

        public const string NoBillsYetNote = "No bills or income yet. You can add them whenever you're ready: press B for Bills and income. Press Delete on this note to dismiss it.";
        public const string BillsNoteDismissed = "Note dismissed. You can add bills any time from the Bills menu.";

        public static string RecKindName(string kind)
        {
            return kind == RecKinds.Income ? "Income" : kind == RecKinds.Transfer ? "Transfer" : "Bill";
        }

        public static string FrequencyName(string f)
        {
            switch (f)
            {
                case Frequencies.Weekly: return "Every week";
                case Frequencies.EveryTwoWeeks: return "Every two weeks";
                case Frequencies.TwiceAMonth: return "Twice a month";
                case Frequencies.Yearly: return "Every year";
                case Frequencies.Custom: return "Another schedule";
                default: return "Every month";
            }
        }

        public static string RepeatsText(Recurring r)
        {
            switch (r.Frequency)
            {
                case Frequencies.TwiceAMonth: return "twice a month, on the " + Ordinal(r.DayOfMonth) + " and " + (r.LastDayOfMonth ? "the last day" : "the " + Ordinal(r.SecondDay));
                case Frequencies.Monthly: return r.LastDayOfMonth ? "every month, on the last day" : "every month, on the " + Ordinal(r.DayOfMonth);
                case Frequencies.Custom: return "every " + (r.CustomEvery == 1 ? r.CustomUnit.TrimEnd('s') : r.CustomEvery + " " + r.CustomUnit);
                default: return FrequencyName(r.Frequency).ToLowerInvariant();
            }
        }

        /// <summary>How often, for a transaction's row: "repeats monthly", "repeats every two weeks".</summary>
        public static string RepeatsShort(Recurring r)
        {
            string how;
            switch (r.Frequency)
            {
                case Frequencies.Weekly: how = "weekly"; break;
                case Frequencies.EveryTwoWeeks: how = "every two weeks"; break;
                case Frequencies.TwiceAMonth: how = "twice a month"; break;
                case Frequencies.Yearly: how = "yearly"; break;
                case Frequencies.Custom: how = "every " + (r.CustomEvery == 1 ? (r.CustomUnit ?? "").TrimEnd('s') : r.CustomEvery + " " + r.CustomUnit); break;
                default: how = "monthly"; break;
            }
            return "repeats " + how + (r.Paused ? ", paused" : "");
        }

        public static string Ordinal(int n)
        {
            int t = n % 100;
            string suffix = (t >= 11 && t <= 13) ? "th" : (n % 10 == 1 ? "st" : n % 10 == 2 ? "nd" : n % 10 == 3 ? "rd" : "th");
            return n + suffix;
        }

        public static string WeekendName(string w)
        {
            if (w == WeekendRules.Before) return "Move it to the business day before (for a weekend, the Friday)";
            if (w == WeekendRules.After) return "Move it to the business day after (for a weekend, the Monday)";
            if (w == WeekendRules.Nearest) return "Move it to the nearest business day (Saturday to Friday, Sunday to Monday)";
            return "Leave it where it falls";
        }

        public static string DueStateName(Recurring r)
        {
            switch (Schedule.State(r))
            {
                case DueState.Paused: return "Paused";
                case DueState.NotYetPaid: return r.IsIncome ? "Not marked received yet" : "Not yet paid";
                case DueState.DueToday: return r.IsIncome ? "Expected today" : "Due today";
                case DueState.DueSoon: return r.IsIncome ? "Expected soon" : "Due soon";
                case DueState.CanComeNow: return r.IsIncome ? "Could arrive any day now" : "Could come out any day now";
                default: return "Upcoming";
            }
        }

        // Bills screen
        public const string ScreenBills = "Bills and income";
        public const string BillsListName = "Bills and income";
        public static readonly string[] BillsColumns = { "Name", "Amount", "Next date", "Status", "Account", "Repeats", "Last payment" };
        public const string NoBillsYet = "No bills or income yet. Press N to add one.";

        public static string LastPaymentText(Txn t)
        {
            if (t == null) return "";
            return Money.Plain(t.Amount) + " on " + Money.ShowDate(t.When) + ", " + (t.Cleared ? "cleared" : "waiting to clear");
        }

        public static string RecDetails(Budget b, Recurring r)
        {
            var acc = b.FindAccount(r.AccountId);
            var to = b.FindAccount(r.ToAccountId);
            var parts = new List<string>();
            parts.Add(r.Name + ", " + RecKindName(r.Kind).ToLowerInvariant() + ", " + RecAmount(r));
            if (r.Paused) parts.Add("paused");
            else parts.Add((r.IsIncome ? "next expected " : "next due ") + When(Schedule.Due(r)));
            parts.Add(RepeatsText(r));
            if (r.IsTransfer) parts.Add("from " + (acc == null ? "?" : acc.Name) + " to " + (to == null ? "?" : to.Name));
            else parts.Add((r.IsIncome ? "into " : "from ") + (acc == null ? "?" : acc.Name));
            if (r.Autopay) parts.Add("autopay");
            if (!string.IsNullOrEmpty(r.Category)) parts.Add("category " + r.Category);
            if (r.EarlyDays > 0) parts.Add("can show up to " + r.EarlyDays + (r.EarlyDays == 1 ? " weekday" : " weekdays") + " early");
            parts.Add("reminder " + (r.RemindDays == 0 ? "on the day" : r.RemindDays + (r.RemindDays == 1 ? " day" : " days") + " ahead"));
            var last = Schedule.LastPayment(b, r);
            if (last != null) parts.Add("last " + (r.IsIncome ? "received " : "paid ") + LastPaymentText(last));
            return string.Join(", ", parts) + ".";
        }

        // Bill dialog
        // ----- version 4.5: sharing a budget -----
        public const string SetNoteEnteredBy = "&Note who enters each transaction", SetNoteEnteredByHelp = "For a budget more than one person uses: each new transaction notes who entered it, using the name in Settings, Files, Your name on that computer. Show it with View, Columns, Entered by.";
        public const string SetYourName = "Your &name:", SetYourNameHelp = "Your name on this computer: shown to anyone else who tries to open a shared budget while you have it open, and as who entered transactions. Empty uses your Windows account name.";
        static string At(DateTime t) { return t.Date == DateTime.Today ? t.ToString("h:mm tt") : t.ToString("MMMM d 'at' h:mm tt"); }
        public static string InUseWait(string budget, string name, string computer, DateTime opened)
        {
            return name + " has " + budget + " open on " + computer + ", since " + At(opened) + ". Only one person can use a budget at a time, so Money Grove will open it for you as soon as it's closed.";
        }
        public static string InUseFree(string budget) { return budget + " is free now. Opening it."; }
        public static string InUseStale(string name, string computer, DateTime seen)
        {
            return name + "'s computer, " + computer + ", opened this budget but hasn't been heard from since " + At(seen) + ". It may have been turned off or gone to sleep with the budget open. If " + name + " isn't using it now, it's safe to open. Open it anyway?";
        }
        public static string ConflictFound(string who, DateTime when)
        {
            return (who == null ? "Dropbox" : "Dropbox, for " + who + ",") + " kept a separate copy of this budget on " + At(when) + ", because it was changed in two places at once. Combine it into this budget now? You'll choose what to take from it.";
        }
        public const string CombineTitle = "Combine a copy - Money Grove";
        public static string MergeIntro(string who, int added, int changed)
        {
            var parts = new List<string>();
            if (added > 0) parts.Add(Plural(added, "thing", "things") + " this budget doesn't");
            if (changed > 0) parts.Add(Plural(changed, "thing", "things") + " changed differently in each");
            return "The copy" + (who == null ? "" : " from " + who) + " has " + string.Join(", and ", parts) + ". Checked ones are taken from the copy: new ones are added, and for ones changed in both, the copy's version is used (checked when the copy's was changed more recently). Space checks or unchecks.";
        }
        static string Plural(int n, string one, string many) { return n + " " + (n == 1 ? one : many); }
        public const string MergeListName = "From the copy", MergeListHelp = "Space checks or unchecks. Checked: take it from the copy.", MergeColumn = "What";
        public const string CombineButton = "&Combine", NotNowButton = "Not &now";
        public const string UndoCombine = "combining a copy";
        public static string Combined(int n, string who) { return n == 0 ? "Nothing was taken from the copy. It's been put with the backups." : "Combined " + Plural(n, "thing", "things") + " from the copy" + (who == null ? "" : " from " + who) + ". The copy has been put with the backups."; }
        public const string ConflictNothingNew = "The copy has nothing this budget doesn't already have. It's been put with the backups.";
        public static string MergeNewTxn(Budget b, Txn t) { var a = b.FindAccount(t.AccountId); return "New transaction: " + (string.IsNullOrEmpty(t.Payee) ? "(no payee)" : t.Payee) + ", " + Money.Plain(t.Amount) + (t.Amount < 0 ? " out" : " in") + ", " + t.When.ToString("MMMM d") + (a == null ? "" : ", in " + a.Name) + (string.IsNullOrEmpty(t.EnteredBy) ? "" : ", entered by " + t.EnteredBy); }
        public static string MergeChangedTxn(Budget b, Txn t, Txn mine) { return "Changed in both: " + (string.IsNullOrEmpty(t.Payee) ? "(no payee)" : t.Payee) + ", " + t.When.ToString("MMMM d") + ": the copy has " + Money.Plain(t.Amount) + (t.Cleared ? ", cleared" : "") + "; this budget has " + Money.Plain(mine.Amount) + (mine.Cleared ? ", cleared" : ""); }
        public static string MergeNewAccount(Account a) { return "New account: " + a.Name; }
        public static string MergeChangedAccount(Account a) { return "Changed in both: the " + a.Name + " account's details"; }
        public static string MergeNewRec(Recurring r) { return "New bill or income: " + r.Name + ", " + Money.Plain(r.Amount); }
        public static string MergeChangedRec(Recurring r) { return "Changed in both: " + r.Name + " (its amount, dates or details)"; }
        public static string MergeNewGoal(Goal g) { return "New goal: " + g.Name; }
        public static string MergeChangedGoal(Goal g) { return "Changed in both: the " + g.Name + " goal"; }

        // ----- version 4.4: a password for the budget -----
        public const string MenuPassword = "Pass&word...", HelpPassword = "Sets a password for this budget, or changes or removes it. With a password, the budget and its backups can't be opened without it.";
        public const string WrongPassword = "That password didn't open it. Check Caps Lock, and try again.";
        public static string FileLocked(string name) { return name + " is protected with a password."; }
        public const string PasswordOpenTitle = "Password - Money Grove", PasswordTitle = "Password - Money Grove";
        public static string PasswordOpenText(string name, bool wrong, string hint)
        {
            string s = wrong ? "That password didn't open " + name + ". Check Caps Lock, and try again." : name + " is protected with a password.";
            if (wrong && !string.IsNullOrWhiteSpace(hint)) s += " Your hint: " + hint;
            return s;
        }
        public const string PasswordLabel = "&Password:", OpenButton = "&Open";
        public const string RememberPasswordCheck = "&Remember the password on this computer";
        public const string RememberPasswordHelp = "Windows keeps it safely for your Windows account, so this budget opens without asking on this computer. Anyone signed in to your Windows account could then open it. It's never kept in the budget file.";
        public const string NeedPassword = "Type the password.";
        public const string PasswordSetTitle = "Set a password - Money Grove", PasswordChangeTitle = "Change the password - Money Grove";
        public const string PasswordSetIntro = "A password keeps anyone else from opening this budget and its backups. Please write it down and keep it somewhere safe, such as with your important papers. If it's forgotten, Money Grove can't open the budget, and no one can get it back.";
        public const string CurrentPasswordLabel = "&Current password:", NewPasswordLabel = "&New password:", PasswordAgainLabel = "Type it &again:";
        public const string HintLabel = "&Hint (optional):";
        public const string HintHelp = "Something to jog your memory, shown when a wrong password is typed. It's kept only on this computer, never in the budget file. Choose something only you would understand, and never the password itself.";
        public const string SetPasswordButton = "Set pass&word", ChangePasswordButton = "Change pass&word";
        public const string PasswordTooShort = "Please use at least 4 characters. A longer password, such as a few words together, is safer.";
        public const string PasswordsDiffer = "The two passwords aren't the same. Type the new password twice, exactly the same.";
        public const string HintHasPassword = "The hint has the password in it. Please choose a hint that only jogs your memory.";
        public const string PasswordChangeChoice = "Change the password", PasswordRemoveChoice = "Remove the password";
        public const string PasswordRememberChoice = "Remember the password on this computer", PasswordForgetChoice = "Forget the password remembered on this computer";
        public static string PasswordManageQuestion(bool remembered) { return "This budget has a password" + (remembered ? ", remembered on this computer" : "") + ". What would you like to do?"; }
        public const string PasswordRemoveTitle = "Remove the password - Money Grove", PasswordRememberTitle = "Remember the password - Money Grove";
        public const string PasswordRemoveText = "Without a password, anyone with the budget file can open it. Type the current password to remove it.";
        public const string PasswordSet = "Password set. This budget and its backups now need it to open. Please write it down and keep it somewhere safe.";
        public const string PasswordChanged = "Password changed. The budget and its backups now open with the new password.";
        public const string PasswordRemoved = "Password removed. The budget and its backups open without one.";
        public const string PasswordRemembered = "The password is remembered on this computer.";
        public const string PasswordForgotten = "This computer no longer remembers the password. Money Grove will ask for it next time.";
        public static string BackupsNotChanged(int n) { return (n == 1 ? "1 older backup" : n + " older backups") + " couldn't be changed, because an earlier password locks " + (n == 1 ? "it." : "them."); }

        // ----- version 4.0: Money Grove's own voice -----
        public const string YesButton = "&Yes", NoButton = "&No";
        public const string MenuOwnVoice = "Speak with Money Grove's own &voice", HelpOwnVoice = "Turns Money Grove's own voice (a Windows voice) on or off, from anywhere, even in the middle of a form. Use it when the screen reader stops working. It doesn't silence your screen reader: if that's still talking, you'll hear both until you mute or unload it.";
        public const string MenuSayFocus = "Say &where I am (own voice)", HelpSayFocus = "With Money Grove's own voice on: says the window and the field or row you're on.";
        public const string OwnVoiceOn = "Money Grove's own voice is on. Ctrl stops it. Ctrl+Alt+F says where you are, and Ctrl+Alt+V turns it off again.";
        public const string OwnVoiceOff = "Back to your screen reader.";
        public const string ScreenReaderGone = "No screen reader is running, so Money Grove is speaking for itself.";
        public const string ScreenReaderBack = "Your screen reader is back, so Money Grove is using it again.";
        public const string SetVoiceMode = "Speak &with:", SetVoiceModeHelp = "Your screen reader, Money Grove's own voice, or its own voice whenever no screen reader is running. Ctrl+Alt+V turns the own voice on or off at any time. Money Grove never mutes your screen reader.";
        public static readonly string[] VoiceModeChoices = { "My screen reader", "Money Grove's own voice", "Money Grove's own voice when no screen reader is running" };
        public const string SetVoiceName = "&Voice:", SetVoiceNameHelp = "Which Windows voice Money Grove speaks with, when it speaks for itself.", NoVoicesHelp = "No Windows voices were found on this computer.";
        public const string WindowsDefaultVoice = "Windows' default voice";
        public const string SetBackupVoice = "&Backup voice:", SetBackupVoiceHelp = "The voice Money Grove switches to when your voice can't speak: an online voice when the internet is down, or a voice that stopped working or was removed. It switches back by itself. An offline voice is the safest choice here.";
        public static string UsingBackupVoice(string voice, bool noInternet) { return (noInternet ? "The internet isn't reachable, so " + voice + " can't speak." : voice + " isn't working right now.") + " Using the backup voice."; }
        public static string VoiceIsBack(string voice) { return voice + " is back."; }
        public const string SetVoiceRate = "Voice spee&d:", SetVoiceRateHelp = "How fast Money Grove's own voice speaks. Normal is the middle.";
        public static string RateChoice(int r) { return r == 0 ? "Normal" : r < 0 ? (-r) + " slower" : r + " faster"; }
        public const string SetVoiceVolume = "Voice v&olume:", SetVoiceVolumeHelp = "How loud Money Grove's own voice is.";
        public const string TryVoiceButton = "&Try the voice", TryVoiceHelp = "Says a sentence with the voice, speed and volume chosen above.";
        public const string TryVoiceSample = "This is Money Grove's own voice. Grow your own way.";
        public const string RoleCheck = "check box", RoleRadio = "radio button", RoleButton = "button", RoleCombo = "combo box", RoleList = "list", RoleTab = "tab", RoleEdit = "edit", RoleReadOnly = "read-only text";
        public const string StateChecked = "checked", StateNotChecked = "not checked", StateUnavailable = "unavailable";
        public const string Blank = "blank", NothingSelected = "nothing selected", ListEmpty = "empty", PasswordField = "password";
        public static string Of(int i, int n) { return i + " of " + n; }
        public static string ItemsCount(int n) { return n == 1 ? "1 item" : n + " items"; }
        public static string CharSaid(char ch)
        {
            switch (ch)
            {
                case ' ': return "space";
                case '.': return "dot";
                case ',': return "comma";
                case '-': return "dash";
                case '$': return "dollar";
                case '/': return "slash";
                case '\'': return "apostrophe";
                default: return char.IsUpper(ch) ? "cap " + ch : ch.ToString();
            }
        }
        public const string StarSaid = "star";
        public static string DeletedSaid(string text) { return (text.Length == 1 ? CharSaid(text[0]) : text) + " deleted"; }
        public static string MenuItemSaid(System.Windows.Forms.ToolStripItem item)
        {
            string s = (item.Text ?? "").Replace("&&", "\u0001").Replace("&", "").Replace("\u0001", "&");
            var mi = item as System.Windows.Forms.ToolStripMenuItem;
            if (mi != null)
            {
                if (mi.Checked) s += ", checked";
                if (mi.DropDownItems.Count > 0 && mi.OwnerItem != null) s += ", submenu";
                string keys = mi.ShortcutKeyDisplayString;
                if (!string.IsNullOrEmpty(keys)) s += ", " + keys;
            }
            if (!item.Enabled) s += ", unavailable";
            return s;
        }

        // ----- version 3.9: the practice budget, and a volume for each sound -----
        public static string SoundVolumeName(string sound) { return sound + " volume"; }
        public const string SoundVolumeHelp = "How loud this sound plays. 100 percent is as it was made. Changing it plays the sound at the new volume.";
        public static string VolumeChoice(int percent) { return percent + " percent" + (percent == 100 ? " (as made)" : ""); }
        public const string PracticeFileName = "Practice budget.moneygrove", PracticeName = "Practice budget";
        public const string MenuPractice = "&Practice budget...", HelpPractice = "Opens a made-up budget to try everything in. Nothing in it is real money, and your own budget isn't touched.";
        public const string MenuLeavePractice = "Lea&ve the practice budget", HelpLeavePractice = "Goes back to your own budget.";
        public const string MenuRestartPractice = "Start the practice bud&get over", HelpRestartPractice = "Throws away the changes made in the practice budget and starts a fresh one.";
        public const string PracticeItem = "Try the practice budget: a made-up budget to learn and try things in";
        public const string PracticeHomeItem = "Practice budget: nothing here is real money. Press Enter to leave it and go back to your own budget.";
        public const string PracticeOpened = "Practice budget. Nothing here is real money, so try anything. File, Leave the practice budget goes back to your own.";
        public const string PracticeTitle = "Practice budget - Money Grove";
        public const string PracticeAgainQuestion = "You've used the practice budget before. Pick up where you left off, or start a fresh one?";
        public static readonly string[] PracticeAgainChoices = { "Pick up where I left off", "Start a fresh practice budget" };
        public const string PracticeRestartQuestion = "Start the practice budget over? Everything you changed in it is thrown away, and a fresh one starts. Your own budget isn't touched.";
        public static string PracticeLeftTo(string budget) { return "Left the practice budget. Back in " + budget + "."; }
        public const string PracticeLeft = "Left the practice budget.";

        public const string RepeatsButton = "&Repeats...", RepeatsButtonHelp = "Saves this transaction, then opens how it repeats: how often, the next date and the usual amount. Changes there are for the times still to come.";
        public const string MakeRepeatButton = "Make it &repeat...", MakeRepeatButtonHelp = "Saves this transaction, then sets up a bill, income or repeating transfer from it, starting with the next time.";
        public static string RepeatTitle(string name) { return "How " + (string.IsNullOrWhiteSpace(name) ? "it" : name) + " repeats - Money Grove"; }
        public const string RepeatIntro = "The transaction is saved. Now set up how it repeats: this is filled in from the transaction, starting with the next time. Check how often and the next date, then Save. Cancel keeps the transaction without making it repeat.";
        public static string NewRecTitle = "New bill or income - Money Grove";
        public static string EditRecTitle(string name) { return "Change " + name + " - Money Grove"; }
        public const string RecKindLabel = "&Kind:";
        public const string RecNameLabel = "&Name:";
        public const string RecAmountLabel = "&Amount:";
        public const string RecVariesCheck = "The amount &changes each time (this is an estimate)";
        public const string SuggestButton = "Su&ggest from recent payments";
        public const string RecAccountBillLabel = "Paid &from:";
        public const string RecAccountIncomeLabel = "Paid &into:";
        public const string RecAccountTransferLabel = "Move &from:";
        public const string RecToLabel = "Move t&o:";
        public const string RecCategoryLabel = "Ca&tegory (optional):";
        public const string RecFrequencyLabel = "&Repeats:";
        public const string RecFirstDateLabel = "Next &date:";
        public const string RecFirstDayLabel = "First da&y of the month:";
        public const string RecSecondDayLabel = "Second day of the month:";
        public const string RecSecondIsLastCheck = "Second day is the &last day of the month";
        public const string RecLastDayCheck = "Use the &last day of the month";
        public const string RecFirstOfMonthCheck = "Use the f&irst day of the month";
        public const string RecEveryLabel = "E&very:";
        public const string RecUnitLabel = "&Unit:";
        public const string RecWeekendLabel = "If it falls on a &weekend or bank holiday:";
        public const string RecRemindLabel = "Remind me, days a&head:";
        public const string RecAutopayCheck = "Auto&pay (the bank or company takes it by itself)";
        public static readonly string[] Units = { "days", "weeks", "months" };
        public static string UnitName(string u) { return u == "days" ? "Days" : u == "weeks" ? "Weeks" : "Months"; }
        public const string NeedRecName = "Please give it a name, such as Electric or Paycheck.";
        public const string NeedRecAmount = "Please type the amount, such as 85.00. For a bill that changes, type your best estimate.";
        public const string NeedRecAccount = "Please choose the account.";
        public const string NeedRecToAccount = "Please choose a different account to move the money to.";
        public static string Suggested(string amount, int count) { return "Suggested " + amount + ", the average of the last " + (count == 1 ? "payment" : count + " payments") + "."; }
        public const string NothingToSuggest = "There are no earlier payments with this name to suggest from yet. Type your best estimate.";
        public const string ThisTimeOrFromNow = "You changed this. Should the change apply to this time only, or from now on?";
        public const string ThisTimeOnly = "This time only";
        public const string FromNowOn = "From now on";

        // Commands and menus
        public const string MenuBills = "&Bills";
        public const string MenuBillsScreen = "&Bills and income", HelpBillsScreen = "Open the list of bills, income and repeating transfers.";
        public const string MenuNewRec = "&New bill or income...", HelpNewRec = "Add a bill, a paycheck or other income, or a repeating transfer.";
        public const string MenuEditRec = "&Edit...", HelpEditRec = "Change the selected bill or income.";
        public const string MenuMarkPaid = "Mark &paid or received", HelpMarkPaid = "Mark the selected bill paid, or income received, as a transaction waiting to clear. Press it again to take the payment back, while it hasn't cleared and the next one isn't due yet.";
        public const string MenuBillClear = "&Clear or unclear the last payment", HelpBillClear = "Mark the selected bill's last payment cleared, or not cleared.";
        public static string AmountPromptTitle(Recurring r) { return (r.IsIncome ? "Mark " + r.Name + " received" : "Mark " + r.Name + " paid") + " - Money Grove"; }
        public const string MarkPaidButton = "Mark &paid";
        public const string MarkReceivedButton = "Mark &received";
        public const string UndoTakeBack = "take back payment";
        public static string TakenBack(Recurring r, string account, string total)
        {
            return (r.IsIncome ? r.Name + " receipt taken back. " : r.Name + " payment taken back. ") + account + " total balance " + total + ". "
                + r.Name + (r.IsIncome ? " is expected " : " is due ") + When(Schedule.Due(r)) + " again.";
        }
        public static string NoPaymentToClear(string name) { return name + " has no payment to clear yet. Press P to mark it paid."; }
        public static string PaymentClearedEcho(string name, bool cleared) { return name + (cleared ? " payment cleared." : " payment marked not cleared."); }
        public const string MenuSkip = "S&kip this time", HelpSkip = "Skip the next occurrence of the selected bill or income, without changing the rest.";
        public const string MenuPostpone = "Postpone this &time...", HelpPostpone = "Move the next occurrence to another date, without changing the rest.";
        public const string MenuPause = "Pa&use or resume", HelpPause = "Pause the selected bill or income, or start it again.";
        public const string MenuEndRec = "E&nd this...", HelpEndRec = "Stop the selected bill or income from repeating. Past payments are kept. Ctrl+Z brings it back.";
        public const string MenuMakeRepeat = "Make it &repeat...", HelpMakeRepeat = "Turn the selected transaction into a bill, income or transfer that repeats.";
        public const string MenuDismissNote = "Dismiss note";

        // Speech after actions
        public static string RecAdded(Recurring r) { return r.Name + " added, " + RecAmount(r) + ", " + (r.IsIncome ? "next expected " : "next due ") + When(Schedule.Due(r)) + "."; }
        public const string PastDateTitle = "Date already passed - Money Grove";
        public static string PastDateQuestion(Recurring r, DateTime d) { return "The date for " + r.Name + ", " + DayName(d) + ", has already passed. " + (r.IsIncome ? "Did that one come in?" : "Has that one been paid?"); }
        public static string PastDateDone(Recurring r, DateTime next) { return (r.IsIncome ? "Yes, it came in. Next expected " : "Yes, it's paid. Next due ") + DayName(next); }
        public static string PastDateOwed(Recurring r) { return r.IsIncome ? "No, it hasn't come in yet" : "No, it still needs paying"; }
        public static string RecSaved(string name) { return name + " saved."; }
        public static string MarkedPaidEcho(Recurring r, decimal amount) { return r.Name + (r.IsIncome ? " received, " : " marked paid, ") + Money.Plain(amount) + ", waiting to clear."; }
        public static string MarkedPaidInfo(Recurring r, string account, string total)
        {
            return account + " total balance " + total + ". " + (r.Paused ? "" : (r.IsIncome ? "Next expected " : "Next due ") + When(Schedule.Due(r)) + ".");
        }
        public static string Skipped(Recurring r, DateTime was) { return "Skipped " + DayName(was) + ". " + r.Name + " is next " + (r.IsIncome ? "expected " : "due ") + When(Schedule.Due(r)) + "."; }
        public static string PostponeQuestion(Recurring r) { return "Move this time's " + r.Name + " to which date? The rest of the schedule stays the same."; }
        public const string PostponeDateLabel = "New &date:";
        public static string Postponed(Recurring r) { return r.Name + " moved to " + DayName(Schedule.Due(r)) + ", this time only."; }
        public static string PausedSaid(string n) { return n + " is paused. It stays in the list and won't come due until you resume it."; }
        public static string ResumedSaid(Recurring r) { return r.Name + " resumed, " + (r.IsIncome ? "next expected " : "next due ") + When(Schedule.Due(r)) + "."; }
        public static string EndRecQuestion(string n) { return "End " + n + "? It won't repeat any more. Payments already made stay in your accounts. Ctrl+Z brings it back."; }
        public static string RecEnded(string n) { return n + " ended. Ctrl+Z brings it back."; }
        public static string NoRecAccount(string n) { return "The account for " + n + " is closed or missing. Edit it to choose another account."; }
        public const string ChooseBillFirst = "Move to a bill or income first.";
        public const string HappensLabel = "&Happens:";
        public const string HappensOnce = "Just once";
        public const string HappensRepeats = "Repeats (set it up next)";
        public const string UndoAddRec = "add bill or income", UndoEditRec = "change bill or income", UndoMarkPaid = "mark paid", UndoSkip = "skip", UndoPostpone = "postpone";
        public const string UndoPause = "pause or resume", UndoEndRec = "end bill or income", UndoDismissNote = "dismiss note", UndoRecAccount = "change bill account";
        public static string QuickNextBill(Recurring r) { return "Next bill: " + r.Name + ", " + RecAmount(r) + ", due " + When(Schedule.Due(r)) + "."; }

        // Closing an account with bills
        public static string CloseRecQuestion(Recurring r, string account)
        {
            string how = r.IsIncome ? "arrives in" : r.IsTransfer ? "moves money with" : "is paid from";
            return r.Name + " " + how + " " + account + ". What should happen to it?";
        }
        public const string CloseRecPause = "Pause it";
        public const string CloseRecOther = "Use another account";
        public const string CloseRecEnd = "End it";
        public static string WhichAccountFor(string n) { return "Which account should " + n + " use now?"; }

        // ----- baskets -----
        public static string MonthName(string key) { return Baskets.MonthStart(key).ToString("MMMM yyyy"); }
        public static string ScreenBaskets(string month) { return "Baskets, " + MonthName(month); }
        public const string ScreenGoals = "Goals";
        public const string BasketsListName = "Baskets";
        public const string GoalsListName = "Goals";
        public static string[] Pad(string[] a, int n) { var r = new string[Math.Max(n, a.Length)]; for (int i = 0; i < r.Length; i++) r[i] = i < a.Length ? a[i] : ""; return r; }

        public static string[] BasketColumns(string style)
        {
            if (style == BudgetStyles.Baskets) return new[] { "Basket", "Usual amount", "Carried in", "Put in", "Came in", "Moved", "Spent", "Left", "Note" };
            if (style == BudgetStyles.Limits) return new[] { "Basket", "Limit", "Came in", "Spent", "Left", "Note" };
            return new[] { "Category", "Came in", "Spent" };
        }

        public static string[] BasketRowTexts(Budget b, string basket, string month, string style)
        {
            decimal spent = Baskets.Spent(b, basket, month), came = Baskets.CameIn(b, basket, month);
            decimal expected = Baskets.UsesPlans(b) ? Baskets.ExpectedCounted(b, basket, month) : Baskets.Expected(b, basket, month);
            string cameText = Money.Show(came) + (expected != 0 ? ", " + Money.Plain(expected) + " expected" : "");
            if (style != BudgetStyles.Baskets && style != BudgetStyles.Limits) return new[] { basket, cameText, Money.Show(spent) };
            decimal left = Baskets.Left(b, basket, month);
            decimal overBy = Baskets.Shortfall(b, basket, month);
            string note = overBy > 0 && Baskets.HasPlan(b, basket, month) ? "Over plan by " + Money.Plain(overBy) : "";
            if (style == BudgetStyles.Limits)
                return new[] { basket, Money.Show(Baskets.SetAside(b, basket, month) + Baskets.MovedIn(b, basket, month)), cameText, Money.Show(spent), Money.Show(left), note };
            decimal moved = Baskets.MovedIn(b, basket, month);
            decimal needs = Baskets.FillsByHand(b, month) ? Baskets.Needs(b, basket, month) : 0;
            decimal ripening = Baskets.Ripening(b, basket, month);
            if (ripening > 0) note = note.Length == 0 ? Money.Plain(ripening) + " ripening" : note + ", " + Money.Plain(ripening) + " ripening";
            else if (note.Length == 0 && needs > 0 && !Baskets.IsRipening(b, month)) note = "Needs " + Money.Plain(needs) + " to be full";
            if (PicturesState.Spoken) note = AddPictureWords(note, BasketPictureWords(b, basket, month));
            return new[] { basket, Money.Show(Baskets.Usual(b, basket, month)), Money.Show(Baskets.Carried(b, basket, month)), Money.Show(Baskets.PutIn(b, basket, month)), cameText, (moved > 0 ? "+" : "") + Money.Show(moved), Money.Show(spent), Money.Show(left), note };
        }

        public static string[] NotInBasketRow(decimal amount, int columns, decimal ripening = 0)
        {
            string text = amount >= 0 ? "Not in a basket yet: " + Money.Show(amount) : "Put in baskets more than you have, by " + Money.Plain(amount);
            if (ripening > 0) text += ". Ripening: " + Money.Show(ripening);
            return Pad(new[] { text }, columns);
        }

        // ----- ripening -----
        public static string RipeCovered(string basket, decimal put) { return "Moved " + Money.Plain(put) + " that wasn't in a basket into " + basket + " to cover it."; }
        public static string FromRipening(string basket, decimal took, decimal stillRipening)
        {
            return basket + " went " + Money.Plain(took) + " past what's in it. That comes out of its ripening money, so " + Money.Plain(stillRipening) + " is still ripening.";
        }
        public static string RipeningInAll(decimal total) { return "Ripening in your baskets: " + Money.Plain(total) + "."; }
        public const string UndoRipeCover = "covering a basket with money not in a basket";
        public static string FillReady(decimal notInBasket, decimal ready)
        {
            if (notInBasket < 0) return "Baskets already hold " + Money.Plain(-notInBasket) + " more than you have.";
            if (ready < notInBasket) return "Not in a basket now: " + Money.Plain(notInBasket) + ". Ready to put in baskets, keeping your safety buffer: " + Money.Plain(ready) + ".";
            return "Not in a basket now: " + Money.Plain(notInBasket) + ".";
        }
        public static string RipeChoice(decimal total, int baskets)
        {
            if (total <= 0) return "&Pick ripe fruit into baskets (nothing is ripening, or there's no money ready yet)";
            return "&Pick ripe fruit into baskets: " + Money.Plain(total) + " into " + baskets + (baskets == 1 ? " basket" : " baskets");
        }

        public const string NoBasketsYet = "No baskets yet. Add categories from the Baskets menu, under Categories.";
        public const string UndecidedNote = "You haven't chosen a budgeting style yet, so this shows what was spent. Choose one from the Baskets menu, under Budgeting style.";

        public static string BasketDetails(Budget b, string basket, string month)
        {
            string style = Baskets.Style(b);
            decimal spent = Baskets.Spent(b, basket, month), came = Baskets.CameIn(b, basket, month);
            decimal expected = Baskets.UsesPlans(b) ? Baskets.ExpectedCounted(b, basket, month) : Baskets.Expected(b, basket, month);
            string expectedText = expected != 0 ? Money.Plain(expected) + " still expected" : "";
            string spentText = spent >= 0 ? "spent " + Money.Plain(spent) : "refunds of " + Money.Plain(spent) + " more than spending";
            if (!Baskets.UsesPlans(b))
                return basket + ", " + MonthName(month) + ": " + (came != 0 ? Money.Plain(came) + " came in, " : "") + (expected != 0 ? expectedText + ", " : "") + spentText + ".";
            decimal set = Baskets.SetAside(b, basket, month), moved = Baskets.MovedIn(b, basket, month), carried = Baskets.Carried(b, basket, month), left = Baskets.Left(b, basket, month);
            var parts = new List<string>();
            bool byHand = Baskets.FillsByHand(b, month);
            if (byHand)
            {
                parts.Add(basket + ", " + MonthName(month) + ": usual amount " + Money.Plain(set));
                decimal putIn = Baskets.PutIn(b, basket, month);
                if (putIn != 0) parts.Add("put in " + Money.Plain(putIn));
            }
            else parts.Add(basket + ", " + MonthName(month) + ": " + (style == BudgetStyles.Limits ? "limit " : "set aside ") + Money.Plain(set));
            if (moved != 0) parts.Add((moved > 0 ? "moved in " : "moved out ") + Money.Plain(moved));
            if (carried != 0) parts.Add("carried in " + Money.Plain(carried));
            if (came != 0) parts.Add(Money.Plain(came) + " came in");
            if (expected != 0) parts.Add(expectedText);
            parts.Add(spentText);
            parts.Add(left >= 0 ? Money.Plain(left) + " left" : Money.Plain(-left) + " over plan");
            decimal need = byHand ? Baskets.Needs(b, basket, month) : 0;
            decimal ripening = Baskets.Ripening(b, basket, month);
            if (ripening > 0) parts.Add(Money.Plain(ripening) + " ripening, picked in when the money is there");
            else if (need > 0 && !Baskets.IsRipening(b, month)) parts.Add("needs " + Money.Plain(need) + " to be back to its usual amount");
            var cat = Baskets.Find(b, basket);
            if (byHand) parts.Add(cat != null && cat.ResetsEachMonth ? "what's left goes back to money not in a basket at the end of the month" : "what's left stays in the basket");
            else parts.Add(cat != null && cat.ResetsEachMonth ? "starts fresh each month" : "unspent money rolls over");
            return string.Join(", ", parts) + ".";
        }

        public static string BasketSaid(Budget b, string basket, string month)
        {
            decimal left = Baskets.Left(b, basket, month);
            return basket + ": " + (left >= 0 ? Money.Plain(left) + " left" : Money.Plain(-left) + " over plan") + " in " + MonthName(month) + ".";
        }

        public static string BasketMovedPlain(decimal amount, string from, string to) { return "Moved " + Money.Plain(amount) + " from " + from + " to " + to + "."; }
        public static string UndecidedOrTracking(string style)
        {
            return string.IsNullOrEmpty(style) ? UndecidedNote : "Tracking only: this shows what was spent in each category. You can choose baskets or spending limits from the Baskets menu, under Budgeting style.";
        }
        public static string NowOverPlan(string basket, decimal over) { return basket + " is now " + Money.Plain(over) + " over plan this month."; }
        public static string BasketDialogTitle(string basket, string month) { return basket + ", " + MonthName(month) + " - Money Grove"; }
        public static string BasketDialogIntro(Budget b, string basket, string month)
        {
            if (Baskets.FillsByHand(b, month))
                return "The usual amount is what this basket is filled back up to when money comes in. Setting it doesn't put money in the basket: you're asked when income comes in, or choose Fill baskets from the Baskets menu. " + BasketDetails(b, basket, month);
            return "This amount continues each month from " + MonthName(month) + " until you change it. " + BasketDetails(b, basket, month);
        }
        public const string UsualLabel = "&Usual amount:";
        public const string StaysCheck = "What's left &stays in the basket at the end of the month (unchecked: it goes back to money not in a basket)";
        public const string SetAsideLabel = "&Set aside each month:";
        public const string LimitLabel = "&Limit each month:";
        public const string RollsOverCheck = "Unspent money &rolls over to next month";
        public static string BasketAmountSaid(string basket, decimal amount, string month, bool limits) { return basket + (limits ? " limit " : " set aside ") + Money.Plain(amount) + " a month from " + MonthName(month) + "."; }
        public static string BasketUsualSaid(string basket, decimal amount) { return basket + " usual amount " + Money.Plain(amount) + ". Money goes in when you fill baskets."; }
        public static string UndoSetAmount(string basket) { return "set amount for " + basket; }
        public const string MoveBasketTitle = "Move money between baskets - Money Grove";
        public const string MoveFromLabel = "&From:";
        public const string MoveToLabel = "&To:";
        public const string MoveButton = "&Move";
        public const string MoveSamePlace = "Please choose two different places.";
        public static string BasketMoved(decimal amount, string from, string to, string month) { return "Moved " + Money.Plain(amount) + " from " + from + " to " + to + " for " + MonthName(month) + "."; }
        public const string UndoMoveBasket = "move money between baskets";
        public static string MonthSaid(string month, int baskets) { return MonthName(month) + "."; }
        public const string ChooseBasketFirst = "Move to a basket first.";
        public const string NeedTwoBaskets = "Moving money needs at least two baskets. Add categories from the Baskets menu, under Categories.";
        public const string OverPlanTitle = "Over plan - Money Grove";
        public static string OverPlanQuestion(string basket, decimal over) { return basket + " is " + Money.Plain(over) + " over plan this month. What would you like to do?"; }
        public static readonly string[] OverPlanChoices = { "Move money from another basket", "Raise the amount", "Leave it" };

        // budgeting style
        public const string StyleTitle = "Budgeting style - Money Grove";
        public const string StyleQuestion = "How would you like to budget? Baskets: when money comes in, put it in baskets for what it's for, and spending takes it out; spent money is gone until more comes in. Baskets are the same idea as envelopes. Spending limits: give each category a limit for the month. Tracking only: just see what you spent. Switching later never deletes anything; it only changes how the same information is shown.";
        public static readonly string[] StyleChoices = { "Baskets", "Spending limits", "Tracking only", "Decide later" };
        public static readonly string[] StyleValues = { BudgetStyles.Baskets, BudgetStyles.Limits, BudgetStyles.Tracking, "" };
        public static string StyleSaid(string style)
        {
            int i = Array.IndexOf(StyleValues, style ?? "");
            return "Budgeting style: " + StyleChoices[Math.Max(0, i)].ToLowerInvariant() + ".";
        }
        public const string StepStyle = "Budgeting style";
        public const string UndoStyle = "change budgeting style";

        // categories
        public const string CategoriesTitle = "Categories - Money Grove";
        public const string CategoriesIntro = "Each top-level category is a basket. A subcategory, such as Groceries: Milk, is part of its parent's basket. Hidden categories stay on past transactions but aren't offered for new ones. Enter changes the selected category, and Delete hides or shows it.";
        public const string CategoriesListLabel = "&Categories:";
        public const string AddCategoryButton = "&Add...";
        public const string ChangeCategoryButton = "C&hange...";
        public const string MergeCategoryButton = "&Merge into...";
        public const string HideCategoryButton = "Hi&de or show";
        public static string CategoryListText(Category c)
        {
            var notes = new List<string>();
            if (c.Income) notes.Add("income");
            if (c.Hidden) notes.Add("hidden");
            if (!c.IsSub && !c.Income && c.ResetsEachMonth) notes.Add("starts fresh each month");
            return (c.IsSub ? "    " : "") + c.Name + (notes.Count > 0 ? " (" + string.Join(", ", notes) + ")" : "");
        }
        public const string NewCategoryTitle = "New category - Money Grove";
        public static string ChangeCategoryTitle(string n) { return "Change " + n + " - Money Grove"; }
        public const string CategoryNameLabel = "&Name:";
        public const string CategoryParentLabel = "&Part of:";
        public const string NoParent = "Nothing (it's a basket of its own)";
        public const string IncomeCheck = "This is for &income (not a basket)";
        public const string CategoryHelp = "Choosing \"Part of\" makes this a subcategory that shares that basket. Renaming a category changes it on every transaction and bill that uses it.";
        public const string NeedCategoryName = "Please give the category a name, without a colon.";
        public static string UndoAddCategory(string n) { return "add category " + n; }
        public static string UndoChangeCategory(string n) { return "change category " + n; }
        public static string UndoMergeCategory(string a, string b) { return "merge " + a + " into " + b; }
        public static string UndoHideCategory(string n) { return "hide category " + n; }
        public static string UndoShowCategory(string n) { return "show category " + n; }
        public static string CategoryAdded(string n) { return n + " added."; }
        public static string CategorySaved(string n) { return n + " saved."; }
        public static string MergeTitle(string n) { return "Merge " + n + " - Money Grove"; }
        public static string MergeQuestion(string n) { return "Merge " + n + " into which category? Every transaction, bill and basket amount in " + n + " moves to the one you choose."; }
        public static string CategoryMerged(string a, string b) { return a + " merged into " + b + ". Ctrl+Z undoes it."; }
        public static string CategoryHidden(string n) { return n + " hidden."; }
        public static string CategoryShown(string n) { return n + " shown again."; }

        // goals
        public static string GoalKindName(string k)
        {
            switch (k)
            {
                case GoalKinds.Debt: return "Paying down a debt";
                case GoalKinds.Emergency: return "Emergency fund";
                case GoalKinds.Bill: return "Upcoming bill";
                default: return "Saving up for something";
            }
        }
        public static readonly string[] GoalColumns = { "Goal", "Kind", "Saved", "Target", "Progress", "Account", "By" };
        public static string[] GoalRowTexts(Budget b, Goal g)
        {
            var a = b.FindAccount(g.AccountId);
            return new[]
            {
                g.Name, GoalKindName(g.Kind), Money.Show(Goals.Saved(b, g)), Money.Show(g.Target),
                Goals.Percent(b, g) + " percent" + (PicturesState.Spoken ? ", " + GoalStageWords(Icons.GoalStage(b, g)) : ""),
                a == null ? "" : a.Name + (g.WholeAccount ? " (whole account)" : ""),
                string.IsNullOrEmpty(g.TargetDate) ? "" : Money.ShowDate(Account.ParseDate(g.TargetDate))
            };
        }
        /// <summary>The goal's tree stage, as its picture shows it: "a sprout".</summary>
        public static string GoalStageWords(int stage) { return stage == Trees.FullTree ? "a full tree" : stage == Trees.SmallTree ? "a small tree" : stage == Trees.Sprout ? "a sprout" : "a seed"; }

        /// <summary>A basket's picture in words: "a grocery cart, basket more than half full".</summary>
        public static string BasketPictureWords(Budget b, string basket, string month)
        {
            int full = Icons.BasketFullness(b, basket, month);
            string pic = IconArt.Describe(Icons.ForBasket(basket));
            if (full < 0) return pic;
            string how = full == 3 ? "basket full" : full == 2 ? "basket more than half full" : full == 1 ? "a little fruit left" : "basket empty";
            return pic + ", " + how;
        }

        static string AddPictureWords(string note, string words) { return note.Length == 0 ? words : note + "; " + words; }

        public static string[] NotInGoalRow(Account a, decimal amount, int columns)
        {
            return Pad(new[] { a.Name + ": not in a goal", "", Money.Show(amount) }, columns);
        }
        public const string NoGoalsYet = "No goals yet. Press N to add one.";
        public static string GoalProgress(Budget b, Goal g)
        {
            string done = g.Kind == GoalKinds.Debt ? " paid down" : "";
            return g.Name + ": " + Money.Plain(Goals.Saved(b, g)) + done + " of " + Money.Plain(g.Target) + ", " + Goals.Percent(b, g) + " percent.";
        }
        public static string GoalDetails(Budget b, Goal g)
        {
            var a = b.FindAccount(g.AccountId);
            string s = GoalProgress(b, g) + " " + GoalKindName(g.Kind) + (a == null ? "" : ", in " + a.Name + (g.WholeAccount ? ", using the whole account" : "")) + ".";
            if (!string.IsNullOrEmpty(g.TargetDate)) s += " Target date " + Money.SayDate(Account.ParseDate(g.TargetDate)) + ".";
            int months;
            var per = Goals.MonthlyToDate(b, g, out months);
            if (per != null) s += " About " + Money.Plain(per.Value) + " a month for the " + (months == 1 ? "next month" : "next " + months + " months") + " reaches it.";
            var r = b.FindRecurring(g.RecurringId);
            if (r != null) s += " For the bill " + r.Name + ".";
            return s;
        }
        public static string NotInGoalDetails(Account a, decimal amount) { return a.Name + ": " + Money.Plain(amount) + " isn't in a goal. That's fine; press M to move some into a goal."; }
        public static string GoalReachedSaid(Goal g) { return g.Name + " reached its goal of " + Money.Plain(g.Target) + "."; }
        public const string NewGoalTitle = "New goal - Money Grove";
        public static string ChangeGoalTitle(string n) { return "Change " + n + " - Money Grove"; }
        public const string GoalKindLabel = "&Kind:";
        public const string GoalNameLabel = "&Name:";
        public const string GoalTargetLabel = "&Target amount:";
        public const string GoalDebtTargetLabel = "&Amount to pay down:";
        public const string GoalBillLabel = "&Bill:";
        public const string GoalAccountLabel = "In a&ccount:";
        public const string GoalWholeCheck = "This goal uses the &whole account";
        public const string GoalHasDateCheck = "It has a target &date";
        public const string GoalDateLabel = "&Reach it by:";
        public const string NeedGoalName = "Please give the goal a name, such as Vacation.";
        public const string NeedGoalTarget = "Please type the target amount, such as 1000.";
        public static string GoalAdded(Budget b, Goal g) { return g.Name + " added. " + GoalProgress(b, g); }
        public static string GoalSaved(string n) { return n + " saved."; }
        public static string UndoAddGoal(string n) { return "add goal " + n; }
        public static string UndoChangeGoal(string n) { return "change goal " + n; }
        public static string UndoEndGoal(string n) { return "end goal " + n; }
        public const string UndoMoveGoal = "move money between goals";
        public static string EndGoalQuestion(string n) { return "End the goal " + n + "? The money stays in its account and simply isn't in a goal any more. Ctrl+Z brings the goal back."; }
        public static string GoalEnded(string n) { return n + " ended. Its money is still in the account. Ctrl+Z brings it back."; }
        public const string MoveGoalTitle = "Move money between goals - Money Grove";
        public const string NotInAGoalPlace = "Not in a goal";
        public static string MoveTooMuch(string place, decimal have) { return have <= 0 ? place + " has no money to move." : place + " has only " + Money.Plain(have) + " to move."; }
        public static string GoalPlace(Goal g) { return g.Name; }
        public static string GoalMoved(decimal amount, string from, string to) { return "Moved " + Money.Plain(amount) + " from " + from + " to " + to + ". No money left the account."; }
        public const string NoSharedGoals = "Moving money between goals works for goals that share an account. Add a goal that doesn't use the whole account first.";
        public static string WhichGoalIn(string account) { return "This money goes into " + account + ". Which goal is it for?"; }
        public static string WhichGoalOut(string account) { return "This money comes out of " + account + ". Which goal did it come from?"; }
        public const string WhichGoalTitle = "Which goal - Money Grove";
        public static string OfferGoalQuestion(string bill) { return bill + " comes less often than once a month. Would you like to save for it as a goal, a little each month, so no single month takes the whole amount?"; }
        public static readonly string[] OfferGoalChoices = { "Yes, set up a goal", "Not now" };
        public static string PayFromGoalQuestion(Goal g, decimal saved, string from, string to)
        {
            return "The goal " + g.Name + " has " + Money.Plain(saved) + " saved in " + from + ". Would you like to move it to " + to + " to pay this bill?";
        }
        public static string PayFromGoalYes(decimal amount, string from) { return "Yes, move " + Money.Plain(amount) + " from " + from + " first"; }
        public static string PayFromGoalNo(string to) { return "No, just pay it from " + to; }
        public const string FromGoalMemo = "From the goal";
        public const string ChooseGoalFirst = "Move to a goal first.";

        // calculator
        public const string CalculatorTitle = "Goal calculator - Money Grove";
        public const string CalcModeLabel = "&Find:";
        public const string CalcHowLong = "How long it will take";
        public const string CalcHowMuch = "How much to save each month";
        public const string CalcTargetLabel = "&Target amount:";
        public const string CalcSavedLabel = "Already sa&ved:";
        public const string CalcMonthlyLabel = "&Saving each month:";
        public const string CalcMonthsLabel = "&Number of months:";
        public const string CalcRateLabel = "Yearly &interest, percent (optional):";
        public const string CalcResultLabel = "&Result:";
        public const string CalcWorkButton = "&Work it out";
        public const string CalcRateProblem = "I couldn't read the interest. Type a number such as 4.5, or leave it empty.";
        static string MonthsText(int n) { return n == 1 ? "1 month" : n + " months"; }
        static string YearsMonths(int n)
        {
            if (n < 12) return MonthsText(n);
            int y = n / 12, m = n % 12;
            return (y == 1 ? "1 year" : y + " years") + (m == 0 ? "" : " and " + MonthsText(m));
        }
        public static string CalcHowLongAnswer(decimal target, decimal saved, decimal monthly, int months, bool interest)
        {
            if (months == 0) return "That's already reached: " + Money.Plain(saved) + " of " + Money.Plain(target) + ".";
            if (months < 0) return "Saving " + Money.Plain(monthly) + " a month doesn't reach " + Money.Plain(target) + ". A larger monthly amount would.";
            string s = "Saving " + Money.Plain(monthly) + " a month, you'd reach " + Money.Plain(target) + " in " + YearsMonths(months) + ", around " + Schedule.Today.AddMonths(months).ToString("MMMM yyyy") + ".";
            return interest ? s + " With interest this is an estimate." : s;
        }
        public static string CalcHowMuchAnswer(decimal target, decimal saved, int months, decimal monthly, bool interest)
        {
            if (monthly <= 0) return "That's already reached: " + Money.Plain(saved) + " of " + Money.Plain(target) + ".";
            string s = "Saving " + Money.Plain(monthly) + " a month for " + MonthsText(months) + " reaches " + Money.Plain(target) + ", around " + Schedule.Today.AddMonths(months).ToString("MMMM yyyy") + ".";
            return interest ? s + " With interest this is an estimate." : s;
        }

        // menus and help for baskets and goals
        public const string MenuBaskets = "Bas&kets";
        public const string MenuBasketsScreen = "&Baskets", HelpBasketsScreen = "Open the Baskets screen for this month.";
        public const string MenuSetAmount = "&Set amount...", HelpSetAmount = "Set how much goes into the selected basket each month (or its limit), and whether leftovers roll over.";
        public const string MenuMoveBasket = "&Move money between baskets...", HelpMoveBasket = "Move money from one basket to another, for the month shown.";
        public const string MenuPrevMonth = "&Previous month", HelpPrevMonth = "Show the month before.";
        public const string MenuNextMonth = "&Next month", HelpNextMonth = "Show the month after.";
        public const string MenuStyle = "Budgeting st&yle...", HelpStyle = "Choose baskets, spending limits or tracking only. It's your choice on this computer: someone else using the same budget keeps their own. Nothing is deleted when you switch.";
        // ----- pictures -----
        public const string GardenName = "Picture of your accounts";
        public static string GardenTree(string account, string description) { return account + ": a tree, " + description + "."; }
        public static string GardenPond(string account, string description) { return account + ": " + description + "."; }
        public static string GardenCard(string account, decimal owed, bool loan = false, bool paidOff = false)
        {
            string what = loan ? "a loan paper" : "a credit card";
            if (owed > 0) return account + ": " + what + ", with stairs going down beside it for paying off the " + Money.Plain(owed) + " owed, a step at a time.";
            if (paidOff) return account + ": " + what + ", paid off. A sprout is growing where the stairs were.";
            return account + ": " + what + ", nothing owed.";
        }
        public static string CardOwedShort(decimal owed) { return "owe " + Money.Plain(owed); }
        public const string CardNothingOwedShort = "nothing owed", PaidOffShort = "paid off";
        public static string CardRowWords(decimal owed, bool loan = false, bool paidOff = false)
        {
            string what = loan ? "a loan paper" : "a credit card";
            if (owed > 0) return what + ", with stairs going down for paying it off";
            return paidOff ? what + ", paid off, with a sprout beside it" : what;
        }
        public static string PaidOffSaid(string account, string birdName, bool sayPicture)
        {
            return account + " is paid off." + (sayPicture ? " " + BirdCalled(birdName) + " planted a sprout where the stairs were." : "");
        }
        public static string PondDescription(double fullness)
        {
            string level = fullness >= 0.9 ? "full" : fullness >= 0.6 ? "mostly full" : fullness >= 0.35 ? "about half full" : "low";
            return "a pond, " + level;
        }
        public static string BirdCalled(string name) { return string.IsNullOrWhiteSpace(name) ? "The bird" : name.Trim(); }
        public static string GardenBird(string name, string pond)
        {
            return BirdCalled(name) + (string.IsNullOrWhiteSpace(name) ? "" : ", the bird,") + " is in its nest" + (pond == null ? "." : " on the bank of the " + pond + " pond.");
        }
        public const string GardenNoBaskets = "No baskets yet this month.";
        public static string GardenBasket(string name, decimal spent, int fruit) { return name + ", " + Money.Show(spent) + ", " + fruit + (fruit == 1 ? " fruit" : " fruits"); }
        public static string GardenBaskets(IList<string> baskets) { return "This month's baskets: " + string.Join("; ", baskets) + "."; }
        public static string BirdFruitTo(string name, string basket) { return BirdCalled(name) + (basket == NoCategory ? " carried fruit to the basket for no category." : " carried fruit to the " + basket + " basket."); }
        public static string BirdDrop(string name, string from, string to) { return BirdCalled(name) + " carried a drop of water from " + from + " to " + to + "."; }
        public static string BirdFruitHome(string name, string account) { return BirdCalled(name) + " brought fruit home to " + account + "."; }
        public const string GardenSavedLabel = "Saved", GardenNotSavedLabel = "Not saved";
        public static string BirdSettled(string name) { return BirdCalled(name) + " settled into its nest."; }
        public const string GardenNotSavedSaid = "A twig has come loose from the nest, and the bird is waiting beside it: the last save didn't work.";
        public const string SaveWorksAgain = "Saving works again. The nest is mended.";

        // When a sound plays: how much is said with it.
        public const string SoundWordsAll = "", SoundWordsBrief = "brief", SoundWordsNone = "none";
        public static readonly string[] SoundWordsValues = { SoundWordsAll, SoundWordsBrief, SoundWordsNone };
        public static readonly string[] SoundWordsChoices = {
            "Say everything",
            "Leave out words the sound already says (balances, dates and amounts are still said)",
            "Sound only, no words" };
        public const string SetSoundWords = "When a sound &plays:";
        public const string SetSoundWordsHelp = "For things that have a sound, such as adding a transaction, clearing one, marking a bill paid, or saving with Ctrl+S. Warnings, questions, and a save that didn't work are always said. With sound only, T, C and A still say your balances whenever you like. If sounds are off, or that sound is turned off, everything is said.";
        public const string MenuDescribePicture = "&Describe the picture", HelpDescribePicture = "Say everything in the picture: each pond and tree, the bird, and this month's baskets.";
        public const string PicturesOffSaid = "Pictures are off. Turn them on in the Pictures menu or in Settings.";
        public static string TreeStageName(int stage) { return stage == 1 ? "sprout" : stage == 2 ? "small tree" : stage == 3 ? "full tree" : "seed"; }
        public static string TreeDescription(string stage, decimal? saved, decimal of)
        {
            return saved.HasValue ? stage + ", " + Money.Plain(saved.Value) + " of " + Money.Plain(of) : stage;
        }
        public static string TreeGrew(Account a, int stage) { return a.Name + "'s tree has grown into a " + TreeStageName(stage) + "."; }
        public static string IconName(string icon)
        {
            string d = IconArt.Describe(icon);
            // "a paw print" reads as "Paw print" in a list
            if (d.StartsWith("a ")) d = d.Substring(2); else if (d.StartsWith("an ")) d = d.Substring(3);
            return d.Length == 0 ? d : char.ToUpperInvariant(d[0]) + d.Substring(1);
        }
        public const string BillIconLabel = "Pictur&e:";
        public const string BillIconAuto = "Chosen from the name";
        public const string PictureFindLabel = "Pict&ure, type what it's for:";
        public const string PictureFindHelp = "Type what it's for, like dog food, Netflix, SSI or dentist, then press Enter or Tab. Money Grove picks the closest picture and says which.";
        public const string PictureListLabel = "Pictur&e:";
        public const string PictureListHelp = "The picture beside it in lists. The first choice picks one from the name and category.";
        public static string PictureAuto(string id) { return "Chosen from the name (now " + IconArt.Describe(id) + ")"; }
        public static string PicturePicked(string description) { return "Picked: " + description + "."; }
        public static string PictureNotFound(string typed) { return "No picture for " + typed + ". Try another word, or choose from the list."; }
        public const string MenuPictures = "&Pictures";
        public const string MenuShowPictures = "&Show pictures", HelpShowPictures = "For sighted users: a pond for each everyday account, a tree for savings and goals, baskets, the bird, and a small picture beside each transaction and bill. Off gives a plain view with words only.";
        public const string MenuLargerPictures = "Lar&ger pictures", HelpLargerPictures = "Draw the pictures twice as big, with larger words in them. They also grow with your Windows text size.";
        public const string MenuSpeakPictures = "S&peak pictures", HelpSpeakPictures = "When pictures are showing, say what they show, such as a tree's stage. Off: pictures are silent.";
        public const string MenuMotion = "&Motion", HelpMotion = "Let the bird fly. Off: it just appears where it's going.";
        public const string MenuBird = "The &bird", HelpBird = "Show the bird helper, who carries fruit to the baskets and drops of water between accounts.";
        public const string MenuBirdName = "Bird's &name...", HelpBirdName = "Give the bird a name.";
        public const string MenuTreeNumbers = "Trees as n&umbers only", HelpTreeNumbers = "Show growing accounts as words and numbers instead of trees.";
        public const string MenuGrowing = "Show account as a &tree", HelpGrowing = "Show the selected account as a growing tree instead of a pond.";
        public const string MenuMilestones = "Tree mi&lestones...", HelpMilestones = "For a tree with no goal: how much it grows above its starting balance to become a sprout, a small tree and a full tree.";
        public const string MenuGrowthStyle = "Savings trees grow &from the starting balance", HelpGrowthStyle = "Checked: a savings tree with no goal grows by how much it has grown from its starting balance. Unchecked: by fixed milestones.";
        public static string PicturesSaid(bool on) { return on ? "Pictures on." : "Pictures off: words only."; }
        public static string OnOff(string what, bool on) { return what + (on ? " on." : " off."); }
        public const string BirdNameTitle = "Bird's name - Money Grove", BirdNameLabel = "&Name:";
        public static string BirdNamed(string name) { return string.IsNullOrWhiteSpace(name) ? "The bird has no name." : "The bird is called " + name + "."; }
        public const string ChooseAccountForPictures = "Choose an account on Home first.";
        public static string GrowingSaid(Account a, bool on) { return on ? a.Name + " is shown as a tree." : a.Name + " is shown as a pond again."; }
        public static string MilestonesTitle(string account) { return "Tree milestones for " + account + " - Money Grove"; }
        public static string MilestonesIntro(Account a) { return "How much " + a.Name + " grows above its starting balance of " + Money.Plain(a.StartingBalance) + " to become each stage. A tree never goes back a stage."; }
        public const string SproutLabel = "S&prout at:", SmallTreeLabel = "S&mall tree at:", FullTreeLabel = "&Full tree at:";
        public const string MilestonesOrder = "Each amount needs to be more than the one before.";
        public static string MilestonesHaveGoal(string account) { return account + " has a goal, so its tree grows with the goal instead."; }
        public const string MilestonesSaved = "Milestones saved.";

        // ----- reports -----
        public const string ScreenReports = "Reports";
        public const string AllTime = "All time";
        public const string NoCategory = "No category";
        public static string ReportName(string kind)
        {
            switch (kind)
            {
                case Reports.Spending: return "Spending by category";
                case Reports.Balances: return "Balances over time";
                case Reports.Bills: return "Bills and income, paid and coming up";
                case Reports.GoalProgress: return "Goal progress";
                case Reports.Find: return "Find transactions";
                default: return "Money in and out";
            }
        }
        public static string PeriodChoiceName(string kind)
        {
            switch (kind)
            {
                case ReportPeriod.LastMonth: return "Last month";
                case ReportPeriod.ThisYear: return "This year";
                case ReportPeriod.LastYear: return "Last year";
                case ReportPeriod.All: return "All time";
                case ReportPeriod.Custom: return "Dates I choose";
                default: return "This month";
            }
        }
        public const string ColAccount = "Account", ColMoneyIn = "Money in", ColMoneyOut = "Money out", ColDifference = "Difference", ColMonth = "Month";
        public const string ColCategory = "Category", ColSpent = "Spent", ColShare = "Share", ColCompared = "Compared";
        public const string ColDate = "Date", ColName = "Name", ColAmount = "Amount", ColStatus = "Status";
        public const string ColGoal = "Goal", ColSaved = "Saved", ColTarget = "Target", ColProgress = "Progress", ColReachBy = "Reach by", ColEachMonth = "Each month to reach it";
        public const string ColPayee = "Payee", ColMemo = "Memo", ColCleared = "Cleared";
        public const string Total = "Total", AllAccountsCol = "All accounts", About = "about ", Today = "Today", Yes = "Yes", No = "No";
        public const string StatusPaid = "Paid", StatusReceived = "Received", StatusComing = "Coming up";
        public static string StatusNotYet(bool income) { return income ? "Not received yet" : "Not paid yet"; }
        public const string GoalReachedWord = "Reached";
        public static string Difference(decimal d) { return d > 0 ? Money.Plain(d) + " more in" : d < 0 ? Money.Plain(-d) + " more out" : "even"; }
        public static string Compared(decimal d) { return d > 0 ? Money.Plain(d) + " more" : d < 0 ? Money.Plain(-d) + " less" : "the same"; }
        static string MoreLess(decimal d, string than) { return d > 0 ? Money.Plain(d) + " more than " + than : d < 0 ? Money.Plain(-d) + " less than " + than : "the same as " + than; }
        static string During(ReportPeriod p) { return (p.Kind == ReportPeriod.All ? "Over all time" : "In " + p.Name) + (p.SoFar ? " so far" : ""); }
        public static string ReportNothingIn(string period) { return "Nothing came in or went out in " + period + "."; }
        public static string ReportNothingSpent(string period) { return "Nothing was spent in " + period + "."; }
        public const string ReportNoAccounts = "No accounts had started by then.";
        public const string ReportNoBills = "No bills or income were paid in this period, and none are coming up in the next 30 days.";
        public static string InOutSummary(ReportPeriod p, decimal moneyIn, decimal moneyOut, ReportPeriod prev, decimal prevOut, bool prevHasData)
        {
            string s = During(p) + ", " + Money.Plain(moneyIn) + " came in and " + Money.Plain(moneyOut) + " was spent.";
            if (prev != null && prevHasData) s += " That's " + MoreLess(moneyOut - prevOut, prev.Name) + " spent.";
            return s + " Transfers between your own accounts aren't counted.";
        }
        public static string SpendingSummary(ReportPeriod p, decimal total, int categories, string top, decimal topAmount, ReportPeriod prev, decimal prevTotal, bool prevHasData)
        {
            if (categories == 0) return ReportNothingSpent(p.Name);
            string s = During(p) + ", " + Money.Plain(total) + " was spent across " + categories + (categories == 1 ? " category" : " categories") + ". The most was " + top + ", " + Money.Plain(topAmount) + ".";
            if (prev != null && prevHasData) s += " In all, that's " + MoreLess(total - prevTotal, prev.Name) + ".";
            return s;
        }
        public static string BalancesSummary(bool several, Account only, DateTime from, decimal start, DateTime to, decimal end)
        {
            string who = several ? "All your accounts together" : only.Name;
            Func<decimal, string> say = v => only != null ? Money.Balance(only, v, true) : Money.Say(v);
            return who + " went from " + say(start) + " on " + from.ToString("MMMM d", System.Globalization.CultureInfo.CurrentCulture) + " to " + say(end) + " on " + to.ToString("MMMM d", System.Globalization.CultureInfo.CurrentCulture)
                + (end == start ? ", no change." : ", " + Money.Plain(Math.Abs(end - start)) + (end > start ? " more." : " less."));
        }
        public static string BillsSummary(ReportPeriod p, int paid, decimal paidTotal, int coming, decimal comingTotal, int late)
        {
            string s = (paid == 0 ? "No bills were paid" : paid + (paid == 1 ? " bill was" : " bills were") + " paid, " + Money.Plain(paidTotal) + " in all,") + " in " + p.Name + (p.SoFar ? " so far" : "") + ".";
            if (late > 0) s += " " + late + (late == 1 ? " is" : " are") + " past " + (late == 1 ? "its" : "their") + " date and not paid yet.";
            s += coming == 0 ? " No bills are coming up in the next 30 days." : " " + coming + (coming == 1 ? " is" : " are") + " coming up in the next 30 days, about " + Money.Plain(comingTotal) + ".";
            return s;
        }
        public static string GoalsSummary(Budget b)
        {
            if (b.Goals.Count == 0) return NoGoalsYet;
            int reached = b.Goals.Count(g => Goals.IsReached(b, g));
            string s = b.Goals.Count + (b.Goals.Count == 1 ? " goal" : " goals") + (reached > 0 ? ", " + reached + " reached" : "") + ". ";
            var closest = b.Goals.Where(g => !Goals.IsReached(b, g) && g.Target > 0).OrderByDescending(g => Goals.Percent(b, g)).FirstOrDefault();
            if (closest != null) s += "Closest to its target: " + GoalProgress(b, closest);
            return s.Trim();
        }
        public const string FindTypeSomething = "Type a payee, memo, category, account or amount to look for.";
        public static string FindNothing(string q, string period) { return "Nothing matches \"" + q + "\" in " + period + "."; }
        public static string FindSummary(int n, string q, string period, decimal net)
        {
            return n + (n == 1 ? " transaction matches" : " transactions match") + " \"" + q + "\" in " + period + ", " + (net >= 0 ? Money.Plain(net) + " out" : Money.Plain(-net) + " in") + " altogether.";
        }
        public static string ReportMadeBy(DateTime d) { return "Made by Money Grove on " + d.ToString("MMMM d, yyyy", System.Globalization.CultureInfo.CurrentCulture) + "."; }
        public const string ReportLabel = "&Report:", PeriodLabel = "&Period:", FindLabel = "&Look for:";
        public const string ReportTableName = "Report";
        public static string ReportOpened(Report r) { return r.Title + ", " + r.Period + ", " + (r.Rows.Count == 0 ? "nothing to show" : r.Rows.Count + (r.Rows.Count == 1 ? " row" : " rows")) + ". Press S in the table for the summary."; }
        public const string ChooseDatesTitle = "Choose dates - Money Grove", FromLabel = "&From:", ToLabel = "&To:";
        public const string MenuReports = "&Reports", MenuReportsScreen = "&Reports", HelpReportsScreen = "Look back: money in and out, spending by category, balances over time, bills, goal progress, and finding transactions.";
        public const string MenuReportSummary = "Speak report &summary", HelpReportSummary = "Say the main point of the report in one or two sentences.";
        public const string MenuSaveReport = "Sa&ve report...", HelpSaveReport = "Save the report as a web page (a real table, good with screen readers and for printing) or as a CSV file.";
        public const string MenuPrintReport = "&Print report...", HelpPrintReport = "Print the report.";
        public const string MenuAutoSummary = "Speak summary &automatically", HelpAutoSummary = "When on, a report's summary is spoken as soon as it opens. Off: press S for it.";
        public const string SaveReportFilter = "Web page (*.html)|*.html|CSV file (*.csv)|*.csv";
        public static string ReportSaved(string file) { return "Saved " + file + "."; }
        public const string AutoSummaryOn = "Report summaries will be spoken automatically.", AutoSummaryOff = "Report summaries wait for S.";
        public static string PrintFailed(string why) { return "Printing didn't work: " + why + " You can save the report as a web page and print it from your browser."; }

        // ----- importing -----
        public const string PdfNotPdf = "This file isn't a PDF, or it's damaged.";
        public const string PdfUnsupported = "This PDF uses a kind of compression Money Grove can't read yet.";
        public const string PdfNoText = "This PDF has no text in it. It may be a scanned picture of a statement, which Money Grove can't read yet.";
        public const string PdfNoTransactions = "I couldn't find any transactions in this PDF: no rows that start with a date and have an amount.";
        public static string PdfBadDate(string text, int page) { return "I couldn't read the date \"" + text + "\" on page " + page + "."; }
        public static string FeeFor(string description) { return "Fee: " + description; }
        public static string FileBadRow(string what, int n) { return "I couldn't read " + what + " " + n + " in this file."; }
        public static string CheckNumber(string n) { return "Check " + n + "."; }
        public const string FileNoTransactions = "I couldn't find any transactions in this file.";
        public static string FileBadDate(string text, int row) { return "I couldn't read the date \"" + text + "\" in row " + row + "."; }
        public static string FileBadAmount(string text, int row) { return "I couldn't read the amount \"" + text + "\" in row " + row + "."; }
        public const string ChangeColumnsButton = "Change &columns...";
        public const string CsvColumnsTitle = "Columns in this file - Money Grove";
        public const string CsvColumnsIntro = "A CSV file is a table, and banks put things in different columns. Each question below asks which column of this file holds one thing, such as the date, and each choice is a column, with its heading and an example from the file. Money Grove's best guesses are already chosen, so usually you only check them and press OK. A question that doesn't apply to this file can be Not in this file. Your answers are saved for this account, so you won't be asked again.";
        public static string CsvStartRow(int n, List<string> row) { return "Row " + n + (row == null ? "" : ": " + Short(string.Join(", ", row.Where(c => c.Length > 0)), 60)); }
        static string Short(string s, int max) { return s.Length <= max ? s : s.Substring(0, max) + "…"; }
        public const string CsvStartLabel = "&First row of transactions:";
        public const string CsvDateLabel = "Column with the &date:", CsvDescLabel = "Column with the d&escription:", CsvAmountLabel = "Column with the &amount (money in and out together):";
        public const string CsvOutLabel = "Column with money &out:", CsvInLabel = "Column with money &in:", CsvTypeLabel = "Column saying de&bit or credit (optional):";
        public const string CsvMemoLabel = "Column with a &memo or notes (optional):", CsvCategoryLabel = "Column with the ca&tegory (optional):";
        public const string CsvCommaCheck = "Amounts use a com&ma for cents, like 12,50";
        public const string CsvNone = "Not in this file";
        public static string CsvColumn(int n, string heading, string example)
        {
            return "Column " + n + (string.IsNullOrWhiteSpace(heading) ? "" : ", " + heading) + (string.IsNullOrWhiteSpace(example) ? "" : ", for example " + Short(example, 40));
        }
        public const string CsvNeedColumns = "Choose which column has the date, and which has the amount (or the money out and money in).";
        public static string ImportTitle(string account) { return "Import a statement into " + account + " - Money Grove"; }
        public const string UnsignedLabel = "Amounts with &no plus or minus sign are:";
        public const string UnsignedOut = "Money out", UnsignedIn = "Money in";
        public const string DateOrderLabel = "&Dates like 03/04 are:";
        public const string MonthFirst = "Month first: March 4", DayFirstChoice = "Day first: 3 April";
        public const string ImportListLabel = "&Transactions to import:";
        public const string CsvCheckTitle = "Check the file - Money Grove";
        public static string CsvCheckQuestion(StatementLine l)
        {
            return "Money Grove read the first transaction in this file as: " + l.Date.ToString("dddd, MMMM d, yyyy") + ", " + l.Description + ", " + Money.Show(Math.Abs(l.Amount)) + (l.Amount < 0 ? " money out" : " money in") + ". Is that right?";
        }
        public const string CsvCheckYes = "Yes, that's right";
        public const string CsvCheckNo = "No, let me say which column is which";
        public const string SomethingWrongButton = "Something's &wrong...";
        public const string SomethingWrongTitle = "Fix how the file was read - Money Grove";
        public const string SomethingWrongQuestion = "Money Grove worked out how to read this file by itself. What came out wrong?";
        public const string WrongInOut = "Money in and money out are the wrong way round";
        public const string WrongDates = "The dates are wrong: the day and month are swapped";
        public const string WrongColumns = "Things are mixed up, such as an amount where the description should be";
        public const string WrongNothingToFix = "This file says plainly which way each amount goes and what each date is, so there's nothing to change. Uncheck any transaction you don't want, or choose Cancel.";
        public const string ImportButton = "&Import";
        public const string ImportNothingChecked = "No transactions are checked, so there's nothing to import.";
        public const string ImportAllDone = "Every transaction in this statement was imported before.";
        public static string ImportSummary(Statement st, Account a)
        {
            string kind = st.FileKind == "statement" ? "statement" : st.FileKind;
            string s = (st.Period != null ? st.Period + " " + kind : char.ToUpper(kind[0]) + kind.Substring(1)) + ": " + st.Lines.Count + (st.Lines.Count == 1 ? " transaction, " : " transactions, ")
                + Money.Plain(st.MoneyIn) + " in and " + Money.Plain(st.MoneyOut) + " out.";
            if (st.AddsUp) s += " It adds up: from " + Money.Say(st.StartBalance.Value) + " to " + Money.Say(st.EndBalance.Value) + ".";
            else if (st.Difference.HasValue)
                s += " It doesn't add up: starting at " + Money.Say(st.StartBalance.Value) + ", these transactions come to " + Money.Say(st.StartBalance.Value + st.Lines.Sum(l => l.Amount))
                   + ", but the statement ends at " + Money.Say(st.EndBalance.Value) + ". Some lines may have been read wrong; check the list, or the choices below.";
            else if (st.StartBalance.HasValue && !st.EndBalance.HasValue && st.Lines.Count > 0)
                s += " It starts at " + Money.Say(st.StartBalance.Value) + ", and its transactions bring it to " + Money.Say(st.StartBalance.Value + st.Lines.Sum(l => l.Amount)) + ".";
            else if (st.EndBalance.HasValue) s += " It gives an ending balance of " + Money.Say(st.EndBalance.Value) + ", and after importing I'll check the account against it.";
            else if (st.FileKind == "statement") s += " The statement's starting and ending balances weren't found, so I couldn't check that it adds up.";
            else s += " It has no balances in it to check against.";
            int notCleared = st.Lines.Count(l => l.NotCleared && !l.Pending);
            if (notCleared > 0) s += " " + notCleared + (notCleared == 1 ? " isn't" : " aren't") + " cleared yet in the file, so " + (notCleared == 1 ? "it comes" : "they come") + " in not cleared.";
            int pending = st.Lines.Count(l => l.Pending);
            if (pending > 0) s += " " + pending + (pending == 1 ? " is" : " are") + " still pending at the bank, so " + (pending == 1 ? "it isn't" : "they aren't") + " marked cleared.";
            return s;
        }
        public static string ImportCounts(List<ImportItem> items)
        {
            var parts = new List<string>();
            int match = items.Count(i => i.Kind == ImportKind.Match), bills = items.Count(i => i.Kind == ImportKind.PaysBill), tr = items.Count(i => i.Kind == ImportKind.Transfer),
                nw = items.Count(i => i.Kind == ImportKind.New), amb = items.Count(i => i.Kind == ImportKind.Ambiguous), before = items.Count(i => i.Kind == ImportKind.BeforeStart),
                done = items.Count(i => i.Kind == ImportKind.AlreadyImported);
            if (match > 0) parts.Add(match + " match what you entered");
            if (bills > 0) parts.Add(bills + (bills == 1 ? " pays a bill or income" : " pay bills or income") + " you set up");
            if (tr > 0) parts.Add(tr + (tr == 1 ? " is a transfer" : " are transfers") + " between your accounts");
            if (nw > 0) parts.Add(nw + " new");
            if (amb > 0) parts.Add(amb + " could be more than one of your entries; you'll choose from Needs attention");
            if (before > 0) parts.Add(before + " from before this account's starting date, left out unless you check them");
            if (done > 0) parts.Add(done + " imported before and skipped");
            return string.Join(", ", parts) + ". Checked transactions are imported; Space checks or unchecks one.";
        }
        public static string ImportItemText(Budget b, Account a, ImportItem it)
        {
            var l = it.Line;
            string head = l.Date.ToString("MMM d") + ", " + (l.Description.Length > 0 ? l.Description : "no description") + ", " + Money.Plain(l.Amount) + (l.Amount < 0 ? " out" : " in") + ". ";
            string what;
            switch (it.Kind)
            {
                case ImportKind.Match: what = "Matches your entry " + it.Match.Payee + ", " + it.Match.When.ToString("MMM d")
                    + (it.Match.InterestOf != null && it.Match.Amount != it.Line.Amount ? ", and changes it from " + Money.Plain(-it.Match.Amount) + " to the statement's " + Money.Plain(-it.Line.Amount) : "")
                    + (it.Match.Cleared ? ", already cleared." : ", and clears it."); break;
                case ImportKind.PaysBill: what = (it.Bill.IsIncome ? "Marks " + it.Bill.Name + " received." : "Marks your bill " + it.Bill.Name + " paid."); break;
                case ImportKind.Transfer: what = (l.Amount < 0 ? "Transfer to " : "Transfer from ") + it.Other.Name + "."; break;
                case ImportKind.Ambiguous: what = it.Candidates.Count + " of your entries could be this; you'll choose from Needs attention."; break;
                case ImportKind.BeforeStart: what = "Before this account's starting date, so it's already in the starting balance."; break;
                default: what = "New" + (string.IsNullOrEmpty(it.Category) ? "." : ", category " + it.Category + "."); break;
            }
            return head + what + (l.Pending ? " Pending at the bank." : l.NotCleared ? " Not cleared yet." : "");
        }
        public static string ImportDone(ImportResult r, Account a, Statement st, decimal? bankCheckDifference)
        {
            var parts = new List<string>();
            if (r.Cleared > 0) parts.Add(r.Cleared + " cleared");
            if (r.BillsPaid > 0) parts.Add(r.BillsPaid + (r.BillsPaid == 1 ? " bill or income marked" : " bills or income marked") + " paid");
            if (r.Transfers > 0) parts.Add(r.Transfers + (r.Transfers == 1 ? " transfer" : " transfers"));
            if (r.Added > 0) parts.Add(r.Added + " added as new");
            if (r.Questions > 0) parts.Add(r.Questions + (r.Questions == 1 ? " needs" : " need") + " you to choose, in Needs attention");
            if (r.AlreadyImported > 0) parts.Add(r.AlreadyImported + " already imported");
            if (r.Left > 0) parts.Add(r.Left + " left out");
            string s = "Imported into " + a.Name + ": " + (parts.Count == 0 ? "nothing changed" : string.Join(", ", parts)) + ".";
            if (bankCheckDifference.HasValue && st.EndBalance.HasValue)
                s += Math.Abs(bankCheckDifference.Value) < 0.005m ? " " + a.Name + " matches the statement's ending balance of " + Money.Say(st.EndBalance.Value) + "."
                   : " The statement ends at " + Money.Say(st.EndBalance.Value) + ", and " + a.Name + " shows " + Money.Plain(Math.Abs(bankCheckDifference.Value)) + (bankCheckDifference.Value > 0 ? " more" : " less")
                     + " up to that date. Something you entered may not be on the statement yet, or the other way round.";
            return s + " Ctrl+Z undoes the whole import.";
        }
        public const string ImportFileTitle = "Choose a statement to import";
        public const string MtfTitle = "Money Talks file - Money Grove";
        public const string MtfFileTitle = "Choose a Money Talks file";
        public const string MtfFileFilter = "Money Talks files (*.mtf)|*.mtf|All files (*.*)|*.*";
        public static string NotMoneyTalks(string file) { return file + " isn't a Money Talks file. You can import other kinds of files once setup is done, from the Transactions menu."; }
        public const string AnotherFromFile = "Bring in another account from a statement or file, with its transactions";
        public const string FirstAccountHow = "How would you like to add your first account?";
        public const string FirstAccountTyped = "Type in its name and balance";
        public const string FirstAccountFromFile = "Bring it in from a statement or file (PDF, CSV, OFX, QFX, QIF or Money Talks), with its transactions";
        public const string AddAccountHow = "How would you like to add the account?";
        public const string NewAccountFileTitle = "Choose a statement or file for the new account";
        public const string StatementAccountTitle = "New account from a statement - Money Grove";
        public static string StatementNoBalance(DateTime first) { return "This file doesn't say what the balance was, so the next form starts the account at $0.00. Please change the balance to what was in the account just before " + first.ToString("dddd, MMMM d, yyyy") + ", the date of the file's first transaction."; }
        public const string MenuDeleteAccount = "&Delete account...", HelpDeleteAccount = "Remove an account for good, with its transactions, bills and goals. To keep its history, close it instead.";
        public const string DeleteAccountTitle = "Delete account - Money Grove";
        public const string DeleteWhichAccount = "Which account do you want to delete?";
        public static string ClosedName(string name) { return name + " (closed)"; }
        public static string DeleteAccountQuestion(string name, int txns, int recurring, int goals, int transfers, bool closed)
        {
            var parts = new System.Collections.Generic.List<string> { txns == 1 ? "1 transaction" : txns + " transactions" };
            if (recurring > 0) parts.Add(recurring == 1 ? "1 bill, income or repeating transfer" : recurring + " bills, income and repeating transfers");
            if (goals > 0) parts.Add(goals == 1 ? "1 goal" : goals + " goals");
            string list = parts.Count == 1 ? parts[0] : string.Join(", ", parts.Take(parts.Count - 1)) + " and " + parts[parts.Count - 1];
            return "Delete " + name + " for good? This removes the account with its " + list + "."
                + (transfers > 0 ? " " + (transfers == 1 ? "1 transfer" : transfers + " transfers") + " with other accounts will stay in those accounts as ordinary transactions, so their balances don't change." : "")
                + (closed ? "" : " To keep its history instead, choose No and use Close account.")
                + " Ctrl+Z undoes the delete until you close the budget.";
        }
        public static string UndoDeleteAccount(string name) { return "delete account " + name; }
        public static string AccountDeleted(string name) { return name + " was deleted. Ctrl+Z brings it back."; }
        public static string TransferWithDeleted(bool outgoing, string name) { return (outgoing ? "Transfer to " : "Transfer from ") + name; }
        public const string MtfQuestion = "This is a Money Talks file. It holds one whole account: its starting balance and every transaction. Add it as a new account, or bring its transactions into an account you already have?";
        public static string MtfNewAccount(string name) { return "Add a new account, " + name; }
        public const string MtfExisting = "Bring them into an account I already have";
        public const string MtfAccountTitle = "New account from Money Talks - Money Grove";
        public const string ImportFileFilter = "Statements (*.pdf, *.csv, *.ofx, *.qfx, *.qif, *.mtf)|*.pdf;*.csv;*.ofx;*.qfx;*.qif;*.mtf;*.txt|PDF statements (*.pdf)|*.pdf|CSV files (*.csv)|*.csv|OFX and QFX files (*.ofx, *.qfx)|*.ofx;*.qfx|QIF files (*.qif)|*.qif|Money Talks files (*.mtf)|*.mtf|All files (*.*)|*.*";
        public const string ImportWhichAccount = "Which account is this statement for?";
        public const string ImportWhichAccountTitle = "Import a statement - Money Grove";
        public static string ImportCouldNotRead(string file, string why) { return "I couldn't read " + file + ". " + why; }
        public const string ImportNeedAccount = "Add an account first.";
        public const string MenuImport = "&Import statement...", HelpImport = "Read a statement from your bank (a PDF, CSV, OFX, QFX or QIF file), match it with what you've entered, and clear or add transactions. You review everything before it's applied.";
        public static string UndoImport(string account) { return "importing into " + account; }
        public static string AttentionImportQuestion(Budget b, ImportQuestion q)
        {
            var a = b.FindAccount(q.AccountId);
            return (q.CandidateIds.Count == 2 ? "Two" : q.CandidateIds.Count.ToString()) + " possible matches for this " + Money.Plain(q.Amount) + (q.Amount < 0 ? " charge" : " deposit") + " on "
                + Account.ParseDate(q.Date).ToString("MMM d") + ", " + q.Payee + (a == null ? "" : ", in " + a.Name) + ". Press Enter to choose.";
        }
        public static string ImportQuestionText(Budget b, ImportQuestion q)
        {
            return "The statement shows " + q.Payee + ", " + Money.Plain(q.Amount) + (q.Amount < 0 ? " out" : " in") + ", on " + Account.ParseDate(q.Date).ToString("dddd, MMMM d") + ". Which is it?";
        }
        public static string ImportCandidate(Txn t) { return "Your entry " + t.Payee + ", " + t.When.ToString("dddd, MMMM d") + (t.Cleared ? ", cleared" : ", not cleared yet") + (string.IsNullOrEmpty(t.Memo) ? "" : ", " + t.Memo); }
        public const string ImportAddAsNew = "None of these: add it as a new transaction";
        public const string ImportLeaveOut = "Leave it out";
        public const string ImportQuestionTitle = "Which entry is it - Money Grove";
        public const string ImportAnswered = "Done.";

        // ----- end of the month -----
        public static string EomTitle(string month) { return "End of " + MonthName(month) + " - Money Grove"; }
        public static string EomIntro(string month)
        {
            bool thisMonth = month == Baskets.ThisMonth, lastDay = Schedule.Today.AddDays(1).Month != Schedule.Today.Month;
            return (!thisMonth ? MonthName(month) + " has ended. Here's what's left over." : lastDay ? MonthName(month) + " ends today. Here's what's left over." : MonthName(month) + " isn't over yet, so this is what's left over so far.")
                + " Keep it where it is is chosen to start with, so nothing moves unless you choose.";
        }
        static string Parts(List<string> parts)
        {
            if (parts.Count == 0) return "";
            if (parts.Count == 1) return parts[0];
            return string.Join(", ", parts.Take(parts.Count - 1)) + " and " + parts[parts.Count - 1];
        }
        public static string EomFreeText(LeftoverFigures f)
        {
            var kept = new List<string>();
            if (f.Buffer > 0) kept.Add("your " + Money.Plain(f.Buffer) + " safety buffer");
            if (f.BillsAhead > 0) kept.Add(Money.Plain(f.BillsAhead) + " for bills due " + (f.NextIncome.HasValue ? "before your next income, " + DayName(f.NextIncome.Value) : "in the next 30 days"));
            if (f.InBaskets > 0) kept.Add(Money.Plain(f.InBaskets) + " in your baskets");
            if (f.InGoals > 0) kept.Add(Money.Plain(f.InGoals) + " in goals kept there");
            string after = kept.Count > 0 ? " That's after keeping " + Parts(kept) + "." : "";
            string s;
            if (f.Free <= 0) s = "Nothing in " + f.Main.Name + " is free to move right now." + after;
            else if (f.SavedShown > 0)
                s = f.Main.Name + " has " + Money.Plain(f.Free) + " free to move: " + Money.Plain(f.LeftOver) + " left over, and " + Money.Plain(f.SavedShown) + " saved because bills came in under their estimates." + after;
            else s = f.Main.Name + " has " + Money.Plain(f.Free) + " left over, free to move." + after;
            if (f.SavedOnBills > f.SavedShown)
                s += f.SavedShown > 0 ? " Bills came in " + Money.Plain(f.SavedOnBills) + " under their estimates, but only " + Money.Plain(f.SavedShown) + " of that is still free to move."
                                      : " Bills came in " + Money.Plain(f.SavedOnBills) + " under their estimates, but that money isn't free to move now.";
            return s;
        }
        public static string EomBasketsText(LeftoverFigures f)
        {
            return "Your baskets have " + Money.Plain(f.BasketTotal) + " left over: " + Parts(f.BasketLeftovers.Select(kv => kv.Key + " " + Money.Plain(kv.Value)).ToList())
                + ". Kept in the baskets, it rolls over to next month.";
        }
        public static string EomBasketItem(string basket, decimal amount) { return basket + ", " + Money.Plain(amount); }
        public static string EomGoalItem(Budget b, Goal g)
        {
            var a = b.FindAccount(g.AccountId);
            return g.Name + ", in " + (a == null ? "" : a.Name) + (g.Target > 0 ? ", " + Money.Plain(Goals.Saved(b, g)) + " of " + Money.Plain(g.Target) : "");
        }
        public static string EomChoiceName(int option, bool baskets)
        {
            if (option == EndOfMonthDialog.ToGoal) return "Put it toward a goal";
            if (option == EndOfMonthDialog.ToSavings) return "Move it to savings";
            return baskets ? "Keep it in the baskets" : "Keep it where it is";
        }
        public const string EomWhatLabel = "&What to do with it:";
        public const string EomGoalLabel = "&Goal:";
        public const string EomSavingsLabel = "&Savings account:";
        public const string EomAmountLabel = "&Amount:";
        public const string EomBasketsWhatLabel = "What to do with &basket leftovers:";
        public const string EomWhichBasketsLabel = "Baskets to move fro&m:";
        public const string EomGoalLabel2 = "G&oal for basket leftovers:";
        public const string EomSavingsLabel2 = "Sa&vings account for basket leftovers:";
        public const string EomDoneButton = "&Done", EomLaterButton = "Ask me &later";
        public static string EomTooMuch(decimal free) { return "Only " + Money.Plain(free) + " is free to move."; }
        public const string EomNoBasketsChecked = "Check at least one basket, or choose Keep it in the baskets.";
        public static string EomTargetName(Budget b, LeftoverTarget t) { return t.Goal != null ? t.Goal.Name : t.Savings.Name; }
        public static string EomMoved(decimal amount, string to) { return "Moved " + Money.Plain(amount) + " to " + to + "."; }
        public static string EomBasketsMoved(decimal amount, string to) { return "Moved " + Money.Plain(amount) + " of basket leftovers to " + to + "."; }
        public static string EomCouldNotMove(decimal amount) { return Money.Plain(amount) + " of basket leftovers stayed, because the account didn't have more above its safety buffer."; }
        public const string EomKeptAll = "Everything stays where it is.";
        public static string TotalSaid(string account, string total) { return account + " total balance " + total + "."; }
        public static string AttentionLeftovers(LeftoverFigures f)
        {
            var parts = new List<string>();
            if (f.Free > 0) parts.Add(Money.Plain(f.Free) + " free to move");
            if (f.BasketTotal > 0) parts.Add(Money.Plain(f.BasketTotal) + " left in baskets");
            return MonthName(f.Month) + "'s leftovers: " + Parts(parts) + ". Press Enter to choose what to do with them, or Delete to skip this month.";
        }
        public static string UndoLeftovers(string month) { return "leftovers from " + MonthName(month); }
        public static string LeftoverMemo(string month) { return "Left over from " + MonthName(month); }
        public static string LeftoversSkipped(string month) { return "Skipped " + MonthName(month) + "'s leftovers. You can still open them from the Goals menu, under Leftovers."; }
        public static string NothingLeftOver(string month) { return "Nothing from " + MonthName(month) + " is free to move, and no basket has money left over."; }
        public const string NoLeftoverTargets = "To move leftovers, add a goal (press G, then N) or a savings account.";
        public const string MenuLeftovers = "&Leftovers at the end of the month...", HelpLeftovers = "Choose what to do with money left over at the end of the month: put it toward a goal, move it to savings, or keep it where it is.";
        public const string MenuSkipLeftovers = "Skip this month's leftovers";

        public const string MenuCategories = "&Categories...", HelpCategories = "Add, change, merge, hide or show categories.";
        public const string MenuCoverFrom = "Cover shortfalls &from...", HelpCoverFrom = "Choose the basket that covers any basket a payment leaves short, or turn automatic covering off.";
        public const string MenuCoverNow = "Cover short baskets no&w", HelpCoverNow = "Move money from your covering basket into every basket that's below zero this month.";
        public const string CoverTitle = "Cover shortfalls - Money Grove";
        public static string CoverQuestion(string basket) { return basket + " doesn't have enough for this. Which basket should cover the rest, now and whenever a basket runs short?"; }
        public const string CoverQuestionMenu = "When a payment leaves a basket short, which basket should cover the rest?";
        public const string DontCoverChoice = "Don't cover shortfalls automatically";
        public static string Covered(string basket, decimal amount, string from) { return basket + ": " + Money.Plain(amount) + " moved from " + from + " to cover it."; }
        public static string CoveredPart(string basket, decimal amount, string from, decimal still) { return basket + ": " + Money.Plain(amount) + " moved from " + from + ", all it had. " + basket + " is still short " + Money.Plain(still) + "."; }
        public static string CoverNothing(string basket, string from, decimal still) { return basket + " is short " + Money.Plain(still) + ", and " + from + " has nothing left to cover it."; }
        public static string UndoCover(string basket) { return "covering " + basket; }
        public static string CoverFromSaid(string from) { return "Shortfalls will be covered from " + from + "."; }
        public const string CoverOffSaid = "Shortfalls won't be covered automatically. You can still move money with M.";
        public const string CoverOnlyBaskets = "Covering shortfalls works with the baskets budgeting style. Choose it from the Baskets menu, under Budgeting style.";
        public static string NothingShort(string month) { return "No basket is short in " + MonthName(month) + "."; }
        public const string MenuGoals = "&Goals";
        public const string MenuGoalsScreen = "&Goals", HelpGoalsScreen = "Open the list of goals.";
        public const string MenuNewGoal = "&New goal...", HelpNewGoal = "Add a goal: saving up for something, paying down a debt, an emergency fund, or an upcoming bill.";
        public const string MenuEditGoal = "&Edit goal...", HelpEditGoal = "Change the selected goal.";
        public const string MenuMoveGoal = "&Move money between goals...", HelpMoveGoal = "Move money from one goal to another in the same account. No money leaves the account.";
        public const string MenuEndGoal = "E&nd goal...", HelpEndGoal = "End the selected goal. The money stays in the account. Ctrl+Z brings it back.";
        public const string MenuCalculator = "Goal &calculator...", HelpCalculator = "Work out how long a goal takes, or how much to save each month.";

        // ----- sounds -----
        public const string MenuSounds = "S&ounds";
        public const string MenuSoundsOn = "&Sounds on", HelpSoundsOn = "Turn all sounds on or off. Everything a sound tells you is also spoken and shown.";
        public const string MenuAltSounds = "&Alternate sounds for hearing difficulties", HelpAltSounds = "Use the second set of sounds, told apart by rhythm and length instead of pitch.";
        public const string MenuChooseSounds = "&Choose sounds...", HelpChooseSounds = "Turn each sound on or off, and try each one.";
        public const string SoundsOnSaid = "Sounds on.";
        public const string SoundsOffSaid = "Sounds off. Everything is still spoken and shown.";
        public const string AltSoundsOnSaid = "Using the alternate sounds, told apart by rhythm. That was money in: three short taps.";
        public const string AltSoundsOffSaid = "Using the standard sounds. That was money in: a rising chime.";
        public const string SoundsSaved = "Sounds saved.";
        public const string SoundsTitle = "Choose sounds - Money Grove";
        public const string SoundsIntro = "Check a sound to keep it on. Each Play button lets you hear it. Sounds play before Money Grove speaks, never over it, and everything a sound tells you is also spoken. Some sounds are for parts of Money Grove that come in later stages.";
        public const string AltSoundsCheck = "Use the &alternate sounds for hearing difficulties (told apart by rhythm, not pitch)";
        public const string PlayButton = "Play";
        public static string PlaySound(string name) { return "Play " + name; }

        public static string SoundName(SoundId id)
        {
            switch (id)
            {
                case SoundId.Startup: return "Greeting when Money Grove opens";
                case SoundId.MoneyIn: return "Money in";
                case SoundId.MoneyOut: return "Money out";
                case SoundId.Transfer: return "Transfer";
                case SoundId.BillDue: return "Bill coming due";
                case SoundId.Overdraw: return "Possible overdraw";
                case SoundId.Cleared: return "Transaction cleared";
                case SoundId.GoalReached: return "Goal reached";
                case SoundId.FruitPluck: return "Money goes into a basket";
                case SoundId.LeafRustle: return "A tree grows";
                case SoundId.Saved: return "Saved, with Ctrl+S";
                case SoundId.SaveFailed: return "Saving didn't work";
                case SoundId.BillAdded: return "A bill or repeating transfer is added";
                case SoundId.IncomeAdded: return "Income is added";
                case SoundId.VoiceBackup: return "Money Grove's voice switches to the backup voice (such as when the internet is down)";
                case SoundId.VoiceBack: return "Money Grove's voice is back (such as when the internet returns)";
                default: return "The bird helper (trying sounds)";
            }
        }

        public static string SoundDescription(SoundId id, bool alternate)
        {
            switch (id)
            {
                case SoundId.Startup: return alternate ? "a short pattern of low chirps" : "a short bird song";
                case SoundId.MoneyIn: return alternate ? "three short taps" : "a bright rising chime";
                case SoundId.MoneyOut: return alternate ? "one long low tone" : "a soft cash register";
                case SoundId.Transfer: return alternate ? "a short sound, then a long one" : "one note up, one note down";
                case SoundId.BillDue: return alternate ? "two even taps" : "a single soft bell";
                case SoundId.Overdraw: return alternate ? "two long low tones" : "a low, calm two-tone sound";
                case SoundId.Cleared: return alternate ? "one short soft knock" : "a soft water drop";
                case SoundId.GoalReached: return alternate ? "short, short, short, long" : "a warm rising flourish";
                case SoundId.FruitPluck: return alternate ? "a low pluck" : "a soft pluck";
                case SoundId.LeafRustle: return alternate ? "a soft rustle" : "a gentle leaf rustle";
                case SoundId.Saved: return alternate ? "one long tone, then a short one" : "the bird settling into its nest: a soft rustle of twigs and a small, low chirp";
                case SoundId.SaveFailed: return alternate ? "short, long, short" : "a low knock and the bird's soft, questioning call, twice";
                case SoundId.BillAdded: return alternate ? "one low tap, a pause, then two more" : "a soft paper tap, then two gentle bells going down";
                case SoundId.IncomeAdded: return alternate ? "two taps, a pause, then one more" : "a soft paper tap, then two gentle bells going up";
                case SoundId.VoiceBackup: return alternate ? "long, long, short, low" : "a soft glide down, and a smaller one after it";
                case SoundId.VoiceBack: return alternate ? "short, long, long" : "a soft glide up, then a small bright bell";
                default: return alternate ? "one low chirp" : "a tiny chirp";
            }
        }

        // ----- version 2.5: interest on cards and loans -----
        public const string InterestRateLabel = "Yearly &interest rate, percent (optional):";
        public const string InterestRateHelp = "The rate on your statement, such as 24.99. Money Grove uses it to estimate each month's interest: what you owe times the rate, divided by 12, filled in for you when you make the month's first payment. Leave it empty if you don't know it.";
        public const string InterestMonthlyLabel = "Or interest each mont&h, in dollars (optional):";
        public const string InterestMonthlyHelp = "If the interest is about the same every month, type it here, such as 50. This is used instead of the rate.";
        public const string InterestRateProblem = "The interest rate isn't a number Money Grove can read. Type it like 24.99, or leave it empty.";
        public const string InterestPayee = "Interest charge";

        // ----- version 2.7: the interest box when paying a card or loan -----
        public const string InterestBoxLabel = "Of that, &interest (optional):";
        public static string InterestBoxHelp(Account debt, decimal estimate, bool filledIn)
        {
            string from = debt.InterestMonthly > 0 ? "the monthly interest you gave" : "the yearly rate you gave";
            string est = filledIn ? " Filled in with Money Grove's estimate, from " + from + ". Change it to match your statement, or clear it if there was no interest."
                : estimate > 0 ? " Money Grove estimates about " + Money.Plain(estimate) + ", from " + from + "."
                : !debt.HasInterest ? " Tip: add " + debt.Name + "'s interest rate with Alt+Enter on the account, and Money Grove will fill this in for you." : "";
            return "How much of this payment went to interest on " + debt.Name + ". The whole payment still comes out. On " + debt.Name
                + ", the interest is recorded as an interest charge, so what you owe goes down by the payment less the interest: pay 250 with 50 of interest, and you owe 200 less. Empty means none. An imported statement's interest line replaces this with the real amount." + est;
        }
        public const string MenuSoundCheck = "Sound &check", HelpSoundCheck = "Shows whether sounds are on, and what happened the last few times Money Grove tried to play one.";
        public const string SoundBoxHelp = "Checked: this sound plays when it happens. Not checked: it's switched off. The Play button after it tries the sound either way.";
        public const string SoundCheckTitle = "Sound check - Money Grove";
        public const string SoundCheckIntro = "This is also copied, so you can paste it into a message.";
        public const string RateReminderTitle = "Interest rate - Money Grove";
        public static string RateReminderQuestion(string name, bool loan)
        {
            string what = name.Length > 0 ? name : (loan ? "This loan" : "This card");
            return what + " doesn't have an interest rate yet. " + (loan
                ? "Most loans charge interest, and part of each payment goes to it. The rate is on your loan statement or agreement, often called the APR or interest rate."
                : "If you don't pay a card off in full each month, the company charges interest, and part of your next payment goes to it. The rate is on your statement, usually called the APR or purchase rate, such as 24.99%.")
                + " With it, Money Grove fills in its estimate of the interest when you make a payment, so it isn't forgotten. You can add it now, or later with Alt+Enter on the account.";
        }
        public static readonly string[] RateReminderChoices = { "Add the rate now", "Not now" };
        public const string InterestBoxProblem = "Type the interest as an amount, such as 50.00, or leave it empty for none.";
        public static string InterestMoreThanPayment(decimal payment) { return "The interest can't be more than the payment of " + Money.Plain(payment) + "."; }
        /// <summary>After a payment with interest: how it split, and what's owed now.</summary>
        public static string InterestSplitSaid(string debt, decimal paid, decimal interest, string owedNow)
        {
            return "Of your " + Money.Plain(paid) + " payment, " + Money.Plain(interest) + " went to interest and " + Money.Plain(Math.Max(0, paid - interest))
                + " to what you owe. " + debt + " total balance " + owedNow + ".";
        }
        public const string InterestLineMatched = "matched to the interest you typed";

        // ----- version 1.9: baskets fill when money is put in -----
        public const string SoonFirstTitle = "Starting on the 1st - Money Grove";
        public static string SoonFirstQuestion(Recurring r, DateTime first, int days)
        {
            string name = string.IsNullOrWhiteSpace(r.Name) ? (r.IsIncome ? "This income" : "This bill") : r.Name;
            string when = days == 0 ? "today" : days == 1 ? "tomorrow" : "in " + days + " days";
            string what = r.IsIncome ? " would next be expected on " : r.IsTransfer ? " would next be due on " : " would next be due on ";
            return name + what + DayName(first) + ", " + when + ". Is that the one you want it to start with, or have you already taken care of this month's?";
        }
        public static string SoonFirstKeep(DateTime d) { return "Yes, start on " + DayName(d); }
        public static string SoonFirstLater(DateTime d) { return "No, start on " + DayName(d) + " instead"; }
        public const string MenuFillBaskets = "F&ill baskets...", HelpFillBaskets = "Put money that isn't in a basket into baskets: fill them back up to their usual amounts, or choose how much goes in each.";
        public const string MenuBasketUp = "Move basket &up in fill order", HelpBasketUp = "Fill the basket you're on sooner when money comes in. Baskets are filled in this order until the money runs out.";
        public const string MenuBasketDown = "Move basket d&own in fill order", HelpBasketDown = "Fill the basket you're on later when money comes in.";
        public const string FillTitle = "Fill baskets - Money Grove";
        public const string FillHeading = "Fill baskets.";
        public static string FillCameIn(string payee, decimal amount, string account) { return payee + ", " + Money.Plain(amount) + ", came in to " + account + ". What would you like to do with it?"; }
        public static string FillCameInMany(int n, decimal total) { return n + " deposits came in, " + Money.Plain(total) + " in all. What would you like to do with them?"; }
        public static string FillNotInBasket(decimal amount) { return amount >= 0 ? "Not in a basket now: " + Money.Plain(amount) + "." : "Baskets already hold " + Money.Plain(-amount) + " more than you have."; }
        public static string FillRefillChoice(decimal total, int baskets)
        {
            if (total <= 0) return "&Fill baskets back up to their usual amounts (they're all full, or have no usual amount)";
            return "&Fill baskets back up to their usual amounts: " + Money.Plain(total) + " into " + baskets + (baskets == 1 ? " basket" : " baskets");
        }
        public const string FillChooseChoice = "&Choose how much goes in each basket";
        public const string FillLeaveChoice = "&Leave it out of baskets for now";
        public const string FillLaterButton = "Not &now";
        public const string FillPlanLabel = "&What goes where:", FillPlanName = "What goes where";
        public static string FillPlanText(Budget b, List<KeyValuePair<string, decimal>> plan, decimal available, string month)
        {
            if (plan.Count == 0) return "Every basket is at its usual amount, or has none set. Set a basket's usual amount with Enter on the Baskets screen.";
            var lines = new List<string>();
            foreach (var p in plan)
            {
                decimal need = Baskets.IsRipening(b, month) ? Baskets.Promised(b, p.Key, month) : Baskets.Needs(b, p.Key, month);
                if (p.Value <= 0) lines.Add(p.Key + ": nothing, the money runs out first. It needs " + Money.Plain(need) + ".");
                else if (p.Value >= need) lines.Add(p.Key + ": " + Money.Plain(p.Value) + ", which fills it.");
                else lines.Add(p.Key + ": " + Money.Plain(p.Value) + " of the " + Money.Plain(need) + " it needs.");
            }
            decimal rest = available - plan.Sum(p => p.Value);
            lines.Add("Still ready for baskets after this: " + Money.Plain(rest) + ".");
            return string.Join("\r\n", lines);
        }
        public static string FillBoxLabel(Budget b, string basket, string month)
        {
            return basket + " (has " + Money.Plain(Baskets.Left(b, basket, month)) + ", usual " + Money.Plain(Baskets.Usual(b, basket, month)) + "):";
        }
        public static string FillBoxHelp(Budget b, string basket, string month)
        {
            decimal need = Baskets.Needs(b, basket, month);
            return need > 0 ? "It needs " + Money.Plain(need) + " to be full. Leave it empty to put nothing in." : "Leave it empty to put nothing in.";
        }
        public static string FillBadAmount(string basket) { return "The amount for " + basket + " isn't an amount Money Grove can read. Type an amount like 25.00, or leave it empty."; }
        public static string FillTooMuch(decimal total, decimal available) { return "That's " + Money.Plain(total) + ", but only " + Money.Plain(available) + " isn't in a basket. Please lower an amount."; }
        public static string FillDone(List<KeyValuePair<string, decimal>> amounts, decimal notInBasket)
        {
            string what = amounts.Count == 1 ? "Put " + Money.Plain(amounts[0].Value) + " in " + amounts[0].Key + "."
                : "Put " + Money.Plain(amounts.Sum(a => a.Value)) + " in " + amounts.Count + " baskets: " + string.Join(", ", amounts.Select(a => a.Key + " " + Money.Plain(a.Value))) + ".";
            return what + " " + Money.Plain(Math.Max(0, notInBasket)) + " isn't in a basket.";
        }
        public static string FillLeftOut(decimal notInBasket) { return "Nothing put in baskets. " + Money.Plain(Math.Max(0, notInBasket)) + " isn't in a basket; Fill baskets, Ctrl+Shift+F, puts it in later."; }
        public const string UndoFill = "filling baskets";
        public static string BasketAlreadyFirst(string basket) { return basket + " is already filled first."; }
        public static string BasketAlreadyLast(string basket) { return basket + " is already filled last."; }
        public static string UndoMoveBasketOrder(string basket) { return "moving " + basket + " in the fill order"; }
        public static string BasketOrderSaid(string basket, int place, int of) { return basket + " is now filled " + Ordinal(place) + " of " + of + "."; }
        public static string[] OverPlanChoicesByHand(decimal notInBasket)
        {
            return new[] { "Move money from another basket", "Put in money that isn't in a basket (" + Money.Plain(notInBasket) + ")", "Change the usual amount", "Leave it" };
        }
        public const string NothingNotInABasket = "There's no money that isn't in a basket right now. You can move money from another basket instead.";

        // ----- version 1.8: the View menu (sorting and columns) -----
        public const string MenuView = "&View";
        public static string MenuTxnSort(string key)
        {
            switch (key)
            {
                case TxnSorts.Payee: return "Sort transactions by &payee";
                case TxnSorts.Amount: return "Sort transactions by &amount";
                case TxnSorts.Category: return "Sort transactions by &category";
                case TxnSorts.Status: return "Sort transactions by &status";
                default: return "Sort transactions by &date";
            }
        }
        public const string HelpTxnSort = "Choose the order of transactions on an account screen. The balance after each one is still worked out by date.";
        public const string MenuReverseTxns = "&Reverse transaction order", HelpReverseTxns = "Turn the order of transactions around: for example oldest first instead of newest first.";
        public static string MenuAccountSort(string key)
        {
            switch (key)
            {
                case AccountSorts.Name: return "Sort accounts by &name";
                case AccountSorts.Balance: return "Sort accounts by &balance";
                case AccountSorts.Type: return "Sort accounts by &type";
                default: return "Sort accounts in &my order";
            }
        }
        public const string HelpAccountSort = "Choose the order of accounts on the Home screen. My order is the order you arrange them in with Move account up and Move account down.";
        public const string MenuReverseAccounts = "R&everse account order", HelpReverseAccounts = "Turn the order of accounts on the Home screen around.";
        public const string MenuAccountUp = "Move account &up", HelpAccountUp = "On the Home screen, move the account you're on up one place in your own order.";
        public const string MenuAccountDown = "Move account d&own", HelpAccountDown = "On the Home screen, move the account you're on down one place in your own order.";
        public const string MenuColumns = "Co&lumns...", HelpColumns = "Choose which columns an account screen shows, and their order.";

        static string TxnOrderWords(string key, bool reversed)
        {
            switch (key)
            {
                case TxnSorts.Payee: return reversed ? "by payee, Z to A" : "by payee, A to Z";
                case TxnSorts.Amount: return reversed ? "by amount, smallest first" : "by amount, largest first";
                case TxnSorts.Category: return reversed ? "by category, Z to A" : "by category, A to Z";
                case TxnSorts.Status: return reversed ? "by status, cleared first" : "by status, not cleared first";
                default: return reversed ? "by date, oldest first" : "by date, newest first";
            }
        }
        public static string TxnSortSaid(string key, bool reversed) { return "Transactions sorted " + TxnOrderWords(key, reversed) + "."; }
        public static string AccountSortSaid(string key, bool reversed)
        {
            string how;
            switch (key)
            {
                case AccountSorts.Name: how = reversed ? "by name, Z to A" : "by name, A to Z"; break;
                case AccountSorts.Balance: how = reversed ? "by balance, smallest first" : "by balance, largest first"; break;
                case AccountSorts.Type: how = reversed ? "by type, reversed" : "by type: checking, savings, credit cards, then cash"; break;
                default: how = reversed ? "in your order, reversed" : "in your order"; break;
            }
            return "Accounts sorted " + how + ".";
        }
        public const string MoveNeedsMyOrder = "Accounts can only be moved when they're sorted in your own order. Switch to My order now?";
        public static string AccountAlreadyFirst(string name) { return name + " is already first."; }
        public static string AccountAlreadyLast(string name) { return name + " is already last."; }
        public static string MovedAccountUndo(string name) { return "moving " + name; }
        public static string AccountMovedSaid(string name, int place, int of) { return name + " moved to " + place + " of " + of + "."; }

        public const string ColumnsTitle = "Columns - Money Grove";
        public const string ColumnsIntro = "Check the columns an account screen should show. The first column is the one read first, so put the one you want to hear first at the top.";
        public const string ColumnsListLabel = "&Columns:", ColumnsListHelp = "Space shows or hides a column. Alt+Up and Alt+Down move it.";
        public const string ColumnsUp = "Move &up", ColumnsDown = "Move &down";
        public const string ColumnsDefault = "Back to the &default", ColumnsDefaultHelp = "Payee, amount, type, date, status, category and balance, in that order.";
        public const string ColumnsBackToDefault = "Back to the default columns.";
        public const string ColumnsAlreadyFirst = "Already first.", ColumnsAlreadyLast = "Already last.";
        public static string ColumnsMoved(string name, int place, int of) { return name + ", " + place + " of " + of + "."; }
        public const string ColumnsNeedOne = "Check at least one column to show.";
        public static string ColumnsSaid(IEnumerable<string> names) { return "Columns: " + string.Join(", ", names) + "."; }

        // ----- version 1.5: read me, quick settings, finding transactions, one copy at a time -----
        public const string MenuReadMe = "&Read me", HelpReadMe = "Open the read me: installing, getting started, and how everything in Money Grove works.";
        public const string ReadMeTitle = "Read me - Money Grove", WhatsNewTitle = "What's new - Money Grove";
        public static string ReadMeMissing(string path) { return "The read me couldn't be opened. It should be at " + path + ". Installing Money Grove again puts it back; your budgets aren't touched."; }

        public const string MenuQuickSounds = "&Quick speech and sounds settings...", HelpQuickSounds = "Change speech and sounds without opening all of Settings. Each change works straight away.";
        public const string MenuQuickPictures = "&Quick picture settings...", HelpQuickPictures = "Change the pictures without opening all of Settings. Each change works straight away.";
        public const string QuickSoundsTitle = "Speech and sounds - Money Grove", QuickPicturesTitle = "Pictures - Money Grove";
        public const string QuickSettingsIntro = "Each change works as soon as you make it. Close keeps your changes. Cancel or Escape puts everything back.";
        public const string QuickSettingsKept = "Changes kept.", QuickSettingsPutBack = "Put back the way it was.";

        public const string MenuFindTxns = "&Find transactions...", HelpFindTxns = "Find transactions by name, date or amount, in one account or all of them. Enter on a result goes to it.";
        public const string FindTitle = "Find transactions - Money Grove";
        public const string FindTextLabel = "&Name, memo or category contains:", FindTextHelp = "Part of a payee's name, a memo or a category. Leave it empty to find any name.";
        public const string FindDateLabel = "&Date:", FindDateHelp = "A date, like 11/23/2026, Nov 23, or today. On its own it finds that one day. Leave it empty for any date.";
        public const string FindThroughLabel = "&Through date (optional):", FindThroughHelp = "Fill this in to find everything from the date above through this one. On its own it finds everything up to this date.";
        public const string FindAmountLabel = "A&mount:", FindAmountHelp = "An amount, like 12.50, finds exactly that, money in or out. A range like 10 to 20 finds anything in between.";
        public const string FindAccountLabel = "A&ccount:", FindAllAccounts = "All accounts";
        public static string FindClosedAccount(string name) { return name + " (closed)"; }
        public const string FindResultsLabel = "&Results:", FindResultsName = "Results";
        public const string FindSearchButton = "&Search", FindGoButton = "&Go to transaction";
        public const string FindTypeSomethingBox = "Type a name, a date or an amount to look for.";
        public const string FindNoneFound = "No transactions match.";
        public static string FindFoundCount(int n) { return n == 1 ? "1 transaction found." : n + " transactions found."; }
        public static string FindAmountUnreadable(string typed) { return "\"" + typed + "\" can't be read as an amount. Type an amount like 12.50, or a range like 10 to 20."; }
        public static string FindDateUnreadable(string typed) { return "\"" + typed + "\" can't be read as a date. Type a date like 11/23/2026, Nov 23, or today."; }
        public static string FindInClosedAccount(string name) { return "That transaction is in " + name + ", which is closed. To see it there, reopen the account with Accounts, Closed accounts."; }

        public const string AlreadyOpenTitle = "Money Grove is already open";
        public const string AlreadyOpenQuestion = "Money Grove is already open. Please close it before opening it again, or choose what to do:";
        public const string AlreadyOpenGoThere = "Go to the Money Grove that's already open";
        public const string AlreadyOpenAnother = "Open another copy anyway (don't open the same budget in both, or one copy can save over the other's changes)";
        public const string SetManyCopies = "Allow more than one copy of Money Grove to run at once";
        public const string SetManyCopiesHelp = "Off: opening Money Grove while it's already open asks what to do. On: another copy opens without asking. Don't open the same budget in two copies, or one can save over the other's changes.";

        // ----- updates -----
        public const string MenuWhatsNew = "&What's new";
        public const string HelpWhatsNew = "What changed in each version.";
        public const string MenuCheckUpdates = "Check for &updates...";
        public const string HelpCheckUpdates = "See whether a newer Money Grove is available. Nothing is installed unless you choose to.";
        public const string MenuCheckAtStart = "Check for updates when Money Grove &opens";
        public const string HelpCheckAtStart = "When this is checked, Money Grove quietly checks for a new version each time it opens, and tells you only if there is one.";
        public const string CheckAtStartOn = "Money Grove will check for updates when it opens.";
        public const string CheckAtStartOff = "Money Grove won't check for updates when it opens. You can still check from the Help menu.";
        public const string UpdatesNotSetUp = "Money Grove doesn't have an update address yet, so there's nothing to check. Once Money Grove is published online, this will look for new versions.";
        public const string CheckingForUpdates = "Checking for updates.";
        public static string UpdateCheckFailed(string why) { return "I couldn't check for updates right now. Your computer may be offline, or the update page may be unavailable. Details: " + why; }
        public static string UpToDate(string v) { return "You have the newest version, " + v + "."; }
        public const string UpdateTitle = "Update available - Money Grove";
        public static string UpdateAvailable(string newer, string current, string notes)
        {
            return "Money Grove " + newer + " is available. You have " + current + "."
                + (string.IsNullOrWhiteSpace(notes) ? "" : "\n\nWhat's new: " + notes.Trim())
                + "\n\nInstalling closes Money Grove, saves and backs up your budget first, installs the update, and opens Money Grove again. Your budgets and settings aren't changed.";
        }
        public const string UpdateInstallNow = "Install now";
        public const string UpdateLater = "Not now, ask me next time";
        public const string UpdateSkip = "Skip this version";
        public static string UpdateSkipped(string v) { return "Version " + v + " skipped. Check for updates in the Help menu still offers it."; }
        public const string UpdateLaterSaid = "The update can wait.";
        public const string UpdateDownloading = "Downloading the update. You can keep working.";
        public static string UpdateDownloadFailed(string why) { return "The update didn't download, so nothing was changed. Details: " + why; }
        public static string UpdateReady(string v) { return "Version " + v + " is downloaded and checked. Your budget is saved and backed up. Money Grove will now close, install the update, and open again in a moment."; }
        public static string UpdateInstallFailed(string why) { return "I couldn't start the installer, so nothing was changed. Details: " + why; }
        public static string UpdatedTo(string v) { return "Money Grove was updated to version " + v + ". What's new is in the Help menu."; }
        public const string UpdateNeedsHttps = "The update address isn't a secure https address, so Money Grove won't use it.";
        public const string UpdateFeedUnreadable = "The update information couldn't be read.";
        public const string UpdateFingerprintWrong = "The downloaded update didn't match its published fingerprint, so it was deleted and not installed. This can happen if the download was damaged. Please try again later.";

        public const string MenuSettings = "Se&ttings...", HelpSettings = "Every setting in one place, in tabs: accounts, budget, starting and reports, sounds and speech, pictures, and files. Ctrl+Tab moves between tabs.";
        public const string SettingsTitle = "Settings - Money Grove";
        public const string SettingsNoBudget = "Open a budget to see its settings as well: accounts and budget.";
        public const string SettingsSaved = "Settings saved.", SettingsSavedUndo = "Settings saved. Ctrl+Z undoes the budget changes.";
        public const string UndoSettings = "change settings";
        public const string TabAccounts = "Accounts", TabBudget = "Budget", TabStarting = "Starting and reports", TabSounds = "Sounds and speech", TabPictures = "Pictures", TabFiles = "Files";
        public const string SetOpening = "Balance &spoken when a budget opens:", SetOpeningHelp = "What Money Grove says first when this budget opens.";
        public const string SetMainAccount = "&Main account:", SetMainAccountHelp = "The account whose balance is spoken, when one main account is chosen above.";
        public const string SetLookAhead = "&Look ahead for overdraws:", SetLookAheadHelp = "How many days ahead Money Grove checks bills and transfers for a possible overdraw.";
        public const string SetCountIncome = "&Count expected income when looking ahead", SetCountIncomeHelp = "Checked: paychecks and other income due in those days count toward the balance. Unchecked: only money already in the account.";
        public const string SetStyle = "Budgeting &style:";
        public const string SetCover = "Cover &shortfalls from:", SetCoverHelp = "In the baskets style, the basket that covers any basket a payment leaves short.";
        public const string SetRemind = "&Remind about new bills, days ahead:", SetRemindHelp = "How many days before a new bill is due it appears in Needs attention. Each bill can still have its own.";
        public const string SetYearlyGoal = "Offer to save for &yearly bills as a goal", SetYearlyGoalHelp = "When you add a bill that comes less often than monthly, offer to set aside money for it each month.";
        public const string SetGrowth = "Savings trees with no goal &grow:";
        public const string SetFillWay = "&When money for a basket isn't here yet:";
        public static readonly string[] FillWayChoices = { "Let it ripen, and pick it into the basket when the money is there", "Put money in baskets right away, only what's there" };
        public const string SetFillWayHelp = "In the baskets style. Ripening, the default, promises each basket its usual amount every month as ripening fruit. When money is really there, above your safety buffers, it's picked into the baskets in your fill order. Ripening money never counts as money you have, so it can't cause an overdraw warning.";
        public const string SetPastWhatsIn = "Spending &past what's in a basket:";
        public static readonly string[] PastWhatsInChoices = { "Take the rest from its ripening money", "Call the basket short" };
        public const string SetPastWhatsInHelp = "With ripening. When spending goes past what's in a basket and there's no money outside baskets to cover it: take the rest from the basket's ripening money, so less is left to ripen (the default), or call the basket short and cover it from another basket.";
        public const string SetRipeFirst = "First move in &money that isn't in a basket, when there is some";
        public const string SetRipeFirstHelp = "When spending goes past what's in a basket, money that isn't in any basket is moved in to cover it first, keeping your safety buffers. On to start with.";
        public const string SetGrowthMilestones = "By fixed milestones", SetGrowthFromStart = "From the starting balance";
        public const string SetUpdatesHelp = "Check for a new version each time Money Grove opens.";
        public const string SetChooseSounds = "Choose which sounds &play...";
        public const string SetDark = "&Dark colors:";
        public const string SetBirdName = "Bird's &name:";
        public const string SetFolder = "&Budget folder:", SetFolderHelp = "Where new budgets are saved and Open budget looks first. Budgets already saved elsewhere stay where they are.";
        public const string SetBrowseFolder = "B&rowse for the budget folder...";
        public static string SetFolderMissing(string folder) { return folder.Length == 0 ? "Please choose a budget folder." : "The folder " + folder + " doesn't exist. Choose a folder that does, with Browse."; }
        public const string DateBoxHint = "Type a date, such as 12/1/27. Up and Down Arrow change the day, Page Up and Page Down the month.";
        public static string DateNotRead(string text) { return "Couldn't read " + text + " as a date."; }
        public static string DateProblem(string text) { return "Money Grove couldn't read \"" + text + "\" as a date. Type it like 12/1/27, 12/01/2027 or December 1 2027."; }
        public const string MenuDarkMode = "&Dark colors...", HelpDarkMode = "Dark backgrounds with light text, for anyone who finds a bright screen hard to look at. Normally follows Windows: dark when Windows is set to dark for apps.";
        public const string DarkModeTitle = "Dark colors";
        public const string DarkModeQuestion = "When should Money Grove use dark colors?";
        public static readonly string[] DarkModeChoices = { "Follow Windows (dark when Windows apps are dark)", "Always", "Never" };
        public static readonly string[] DarkModeValues = { Theme.FollowWindows, Theme.AlwaysDark, Theme.NeverDark };
        public static string DarkModeSaid(string mode, bool darkNow, bool highContrast)
        {
            string what = mode == Theme.AlwaysDark ? "Dark colors always." : mode == Theme.NeverDark ? "Dark colors never." : "Dark colors follow Windows" + (darkNow ? ", which is dark now." : ", which is light now.");
            return highContrast ? what + " High contrast is on, so its colors are used instead." : what;
        }

        public const string WhatsNewText =
            "What's new in Money Grove\n\n"
            + "Version 4.12: clearer questions for a new account from a file\n"
            + "When a statement or Money Talks file becomes a new account, the form now says what it wants: the balance just before the file's first transaction, and that transaction's date. It used to ask how much is in the account now, and left the balance from the file out, which could make the account's total wrong. The balance from the file is now filled in for you to check.\n\n"
            + "Version 4.11: an update fix\n"
            + "Money Grove 4.10 told its updater it was still 4.9, so it would have gone on offering 4.10 after you had it. It now knows its own version.\n\n"
            + "Version 4.10: help in a web page\n"
            + "Help is now a web page with headings, so you can move through it with H in your screen reader, or pick a section from the contents list. F1 opens it at the keys, F2 at the top and F3 at What's new. It opens in your web browser; close the tab and you are back in Money Grove.\n\n"
            + "Version 4.9: updates\n"
            + "Money Grove can now update itself. Help, Check for updates looks for a newer version and tells you what's new in it; nothing is downloaded or installed unless you choose Install now. Installing saves and backs up your budget first, closes Money Grove, installs, and opens it again, and it never changes your budgets or settings. The download is checked against its published fingerprint before it runs. There's also a choice to look each time Money Grove opens, in Settings and in the Help menu, off to start with. Money Grove goes online only for these checks. If you have an earlier version, run this version's installer once by hand; after that, updates come from inside Money Grove.\n\n"
            + "Version 4.8: sounds when money moves\n"
            + "Marking a bill or income paid or received played its money sound twice. It now plays once. The soft pluck now plays after the money out sound whenever the bird carries fruit to a basket: when you save money going out (not a transfer, which carries water) and when you mark a bill paid. As a safety, the same sound asked for again within a second and a half is skipped, and Help, Sound check says so when that happens.\n\n"
            + "Version 4.7: ripening\n"
            + "Baskets no longer count on money that isn't there yet. Each month, every basket's usual amount is promised to it as ripening fruit, and it's picked into the basket when the money really is there, in your fill order. Ripening money never causes an overdraw warning, and filling baskets now keeps your safety buffer. When spending goes past what's in a basket, money that isn't in a basket covers it first; after that, the rest comes out of the basket's ripening money. Settings, Budget has a choice for each of these, including putting money in right away instead of ripening.\n\n"
            + "Version 4.6: your own budgeting style\n"
            + "The budgeting style is now a choice on each computer, so two people sharing a budget can each use their own: one with baskets and the other with spending limits, in the same file. The monthly amounts are shared.\n\n"
            + "Version 4.5: sharing a budget\n"
            + "A budget can live in a folder you share, such as Dropbox, and be used by one person at a time. If someone else has it open, Money Grove says who, on which computer and since when, and opens it for you as soon as they close it. If both of you changed it at once and Dropbox kept a conflicted copy, Money Grove offers to combine it: you choose what to take from it, and the copy is put with the backups.\n"
            + "Settings, Accounts, Note who enters each transaction adds who entered each new one, using Settings, Files, Your name on each computer; View, Columns shows it as Entered by.\n\n"
            + "Version 4.4: a password for your budget\n"
            + "File, Password locks the budget and all its backups, so they can't be opened without it. Please write the password down and keep it somewhere safe: if it's forgotten, no one can get it back. An optional hint, kept only on this computer, is shown after a wrong try, and Windows can remember the password for you on this computer. File, Password also changes or removes it.\n\n"
            + "Version 4.3: sounds for the backup voice\n"
            + "When Money Grove's own voice switches to the backup voice (such as when the internet goes down), a soft glide down plays before it says so; when your voice is back, a soft glide up and a small bell. With an online voice, Money Grove notices the internet going down or coming back within about half a minute, without waiting for something to be said.\n\n"
            + "Version 4.2: a backup voice\n"
            + "Settings, Sounds and speech has a Backup voice. When your voice can't speak (an online voice while the internet is down, a voice that fails, or one that's been removed), Money Grove switches to the backup, says so once, and switches back when your voice is working again. An offline voice makes the safest backup.\n\n"
            + "Version 4.1: clearer words about Money Grove's own voice\n"
            + "Ctrl+Alt+V turns Money Grove's own voice on or off; it never mutes or controls your screen reader, so if the screen reader is still talking you'll hear both. The read me also explains how the more natural Microsoft voices, such as Aria and Jenny, can be added.\n\n"
            + "Version 4.0: Money Grove's own voice\n"
            + "When your screen reader stops working, Money Grove can speak for itself with a Windows voice, reading everything a screen reader would: windows, fields, rows, choices, typing and menus. Ctrl+Alt+V switches between your screen reader and Money Grove's own voice from anywhere, even in the middle of a form. Ctrl stops it, and Ctrl+Alt+F says where you are.\n"
            + "Settings, Sounds and speech, Speak with chooses your screen reader, Money Grove's own voice, or its own voice whenever no screen reader is running. The same tab chooses the voice, its speed and volume.\n\n"
            + "Version 3.9: the practice budget, and a volume for each sound\n"
            + "File, Practice budget opens a made-up budget to learn in and try anything, without touching your own: checking, savings with goals, a credit card with interest, a car loan, bills, a paycheck, and baskets part way through the month, all dated around today. It says it's for practice when it opens and on Home. File, Leave the practice budget goes back to yours, and Start the practice budget over gives you a fresh one.\n"
            + "Choose sounds now has a volume for each sound, from 10 to 300 percent, after its Play button. Changing it plays the sound at the new volume.\n"
            + "A loan no longer counts as everyday money for baskets, so owing on a loan doesn't make it look like your baskets hold more than you have.\n\n"
            + "Version 3.8: the Repeats button\n"
            + "When you change a transaction that repeats, such as a monthly credit card payment, the window has a Repeats button (Alt+R). It saves the transaction, then opens how it repeats: how often, the next date and the usual amount. On a transaction that doesn't repeat, it's Make it repeat.\n\n"
            + "Version 3.7: making a transaction repeat is clearer\n"
            + "When you save a transaction that repeats, the form that opens next is now titled \"How Netflix repeats\" (with its name), says the transaction is saved, and starts at how often it happens instead of the amount, so it no longer seems to put you back where you were.\n\n"
            + "Version 3.6: a small fix\n"
            + "Undoing something from before midnight no longer announces that day's arrivals (a goal reached, a tree grown) a second time.\n\n"
            + "Version 3.5: entries dated later, finished\n"
            + "The overdraw warning now checks the balance on the day of what you're entering, so an entry dated December 1 no longer makes something dated today warn. Home's look-ahead still warns about it in the days before.\n"
            + "When an entry's day comes, it's treated as if it had just been entered: income asks where it goes in your baskets then, not when you enter it, and a goal reached, a card paid off or a tree growing plays its sound and is said. This happens when a budget opens, and just after midnight if Money Grove is open.\n\n"
            + "Version 3.4: entries dated later, and where a budget opens\n"
            + "A transaction dated later, such as one entered today for December 1, isn't counted in the total or cleared balance until its date, and can't be cleared before then. Home and T add what the balance will be by that date, and overdraw warnings still count it.\n"
            + "A budget with only one account now opens straight into that account. Settings, Accounts, Open to lets you choose Home or any account instead.\n\n"
            + "Version 3.3: sounds for adding bills and income\n"
            + "Adding a bill or repeating transfer now plays a soft paper tap and two bells going down; adding income plays the tap and two bells going up. Adding only sets it up, so the money sounds still wait until you mark it paid or received with P. Both can be switched off in Choose sounds, and the alternate set has its own patterns for them.\n\n"
            + "Version 3.2: Sound check\n"
            + "Help, Sound check shows whether sounds are on, which are switched off in Choose sounds, and what happened the last few times Money Grove tried to play one, with any reason Windows gave. It's also copied, ready to paste into a message.\n\n"
            + "Version 3.1: sounds play before the screen reader moves on\n"
            + "Sounds now play as you press Save or OK, while the window is still open, or before the list changes, so the screen reader reading where focus lands can't cut them off. This replaces the change in 3.0, which quieted JAWS during sounds. Filling baskets and moving money between baskets also follow the setting to not speak for features with sounds.\n\n"
            + "Version 3.0: sounds aren't cut off\n"
            + "After you save a transaction or mark something paid, JAWS could start reading the window or row that just got focus while the sound played, cutting it off. Now JAWS is kept quiet while a sound plays, and Money Grove's message follows right after.\n\n"
            + "Version 2.9: a reminder about interest rates\n"
            + "When you add a credit card or loan without an interest rate, Money Grove reminds you once that the rate is on your statement (usually called the APR), and that with it, the interest on each month's first payment is filled in for you. Add the rate now takes you straight to it; Not now adds the account as it is. You can always add it later with Alt+Enter.\n\n"
            + "Version 2.8: interest filled in for you\n"
            + "When a card or loan has its yearly rate or monthly interest set (Alt+Enter), the interest box is filled in with Money Grove's estimate on the first payment each month, so interest isn't forgotten. Change it to match your statement, or clear it. When you import a statement, its interest line replaces the estimate with the real amount, instead of counting interest twice.\n\n"
            + "Version 2.7: interest when you pay, and basket and tree sounds\n"
            + "Paying a card or loan now has a box for how much of the payment went to interest. It starts empty. Pay $250 with 50 typed for interest, and the full $250 comes out of checking, while the card records the payment and a $50 interest charge in the Interest category, so you owe $200 less: $2,490 becomes $2,290. Changing or deleting the payment changes or deletes its interest, and an imported statement's interest line is matched to it so it isn't counted twice. This replaces the question asked after a payment in 2.5.\n"
            + "The soft pluck now plays when money goes into a basket: filling baskets, putting money in one that went over, or moving money between baskets.\n"
            + "The leaf rustle now plays whenever a tree grows, even with picture words off, and a goal reached at the same moment no longer silences it. Each sound plays once, before the words.\n\n"
            + "Version 2.6: pictures on the Bills, Baskets and Goals screens\n"
            + "Bills and income show a bell beside their picture when they're due or waiting to be paid, and pause bars when paused.\n"
            + "Baskets have a picture that fits their name, or a woven basket, and a little basket with three, two, one or no fruit for how full it is. With Speak pictures on, the Note column says so.\n"
            + "Goals have a picture (an umbrella for an emergency fund, the stairs for debt, an airplane for Vacation) and their stage, like a tree's: seed, sprout, small tree, full tree. With Speak pictures on, the Percent column adds the stage.\n\n"
            + "Version 2.5: changing accounts, and interest\n"
            + "Alt+Enter now changes the account you're on (it's also Accounts, Edit account), so anything skipped when adding it can be filled in later.\n"
            + "Credit cards and loans can have a yearly interest rate, or the interest charged each month. When you make a payment, Money Grove asks whether interest was charged this month, with an estimate you can change, and adds it to what you owe: pay $250 with $50 of interest, and what you owe goes down $200. It asks once a month, and not for imported statements.\n\n"
            + "Version 2.4: paid off, and loans\n"
            + "When a credit card or loan is paid off, the goal reached sound plays and Money Grove says so. In the picture, the stairs beside it are replaced by a sprout. For a card, this happens only when it had carried a balance for more than a month, so paying in full every month stays quiet.\n"
            + "A new account type, Loan, for a car loan, student loan or other debt: it asks only how much you owe, has no limit or buffer, and is drawn as a loan paper. The all accounts total says it includes loans.\n\n"
            + "Version 2.3: signs for repeating and cleared transactions\n"
            + "On an account screen, each transaction's picture now has two signs beside it: a circular arrow when it came from a bill, income or repeating transfer, and a water drop, filled once it has cleared and an empty outline until then.\n"
            + "With Speak pictures on, the Type column says how often a transaction repeats, such as \"Money out, repeats monthly\" or \"Money in, repeats every two weeks\".\n\n"
            + "Version 2.2: many more pictures, chosen by typing\n"
            + "There are now 48 pictures for transactions and bills, all in the same simple style: among them a grocery cart, gas pump, pill bottle, stethoscope, tooth, paw print, TV, a building with columns for SSI, a card with wheat for EBT, a credit card, stairs going down for debt, a coin pouch for allowance, and a receipt for general expenses.\n"
            + "Transactions now get pictures too, chosen from the payee and category. To choose one yourself, type what it's for in \"Picture, type what it's for\" (dog food, Netflix, SNAP, dentist) and press Enter: Money Grove picks the closest picture and says which. Every picture has words.\n"
            + "Credit card accounts are drawn as a card in the picture, with stairs going down beside them while money is owed. Accounts on Home have small pictures: a pond, a tree, coins for cash, or a card.\n\n"
            + "Version 2.1: save sounds and pictures, and how much is said with a sound\n"
            + "Ctrl+S now plays the bird settling into its nest, and the bird hops into its nest in the picture with \"Saved\" beside it. Saving after every change stays quiet.\n"
            + "If a save ever doesn't work, a gentle warning plays once: a low knock and the bird's questioning call. In the picture a twig comes loose from the nest, the bird waits beside it, and \"Not saved\" stays until saving works again. Money Grove still says what went wrong.\n"
            + "A new setting, When a sound plays, on the Sounds and speech tab and in Ctrl+Alt+S: say everything, leave out the words the sound already says (balances and dates are still said), or sound only. Warnings and questions are always said.\n\n"
            + "Version 2.0: the water drop when saving a cleared transaction\n"
            + "Saving a transaction with \"Cleared (the bank already shows it)\" checked now plays the water drop, then the cash register (or the transfer sound). Checking it when changing a transaction plays the water drop too.\n\n"
            + "Version 1.9: baskets fill when money comes in\n"
            + "In the baskets style, money goes into a basket only when you put it there. Spending takes it out, and spent money is gone until more comes in. A new month no longer refills baskets by itself; what's left stays until it's spent or moved.\n"
            + "A basket's amount is now its usual amount: what it's filled back up to. When income comes in to checking or cash, Money Grove asks what to do with it: fill baskets back up to their usual amounts, choose how much goes in each, or leave it out of baskets for now. Baskets, Fill baskets (Ctrl+Shift+F) does the same any time.\n"
            + "Baskets are filled in an order you set, until the money runs out. On the Baskets screen, Ctrl+Shift+Up and Ctrl+Shift+Down move a basket in that order.\n"
            + "A basket that doesn't keep what's left now gives it back to money not in a basket at the end of the month. Income someone else sends for a basket, like a share of the rent, keeps that basket from being called short while it's on its way. Spending limits still work month by month.\n"
            + "Whatever your baskets held when you updated is kept.\n"
            + "When \"Use the first day of the month\" picks a 1st that's only days away, Money Grove now checks whether to start then or the time after, so a bill you've just paid isn't added again on the 1st.\n\n"
            + "Version 1.8: the View menu, for order and columns\n"
            + "A new View menu sorts an account's transactions by date, payee, amount, category or status. Reverse transaction order (Ctrl+Shift+R) turns it around, so by date you can have oldest first. Newest first is still where it starts.\n"
            + "Accounts on the Home screen can be in your own order, by name, by balance or by type, and reversed too. In your own order, Ctrl+Shift+Up and Ctrl+Shift+Down move the account you're on, and Ctrl+Z undoes a move.\n"
            + "View, Columns (Ctrl+Shift+C) chooses which columns an account screen shows and in what order, including a new memo column. The first column is the one read first.\n"
            + "Money Grove says the new order when you change it, and remembers your choices for every budget.\n\n"
            + "Version 1.7: bank holidays\n"
            + "Bills and income now move off US bank holidays as well as weekends, by the same choice: the business day before, the business day after, or the nearest business day. The choice is now called \"If it falls on a weekend or bank holiday\". So a paycheck due on Christmas that moves to the day before is expected on Christmas Eve, and Needs attention says it was moved for Christmas Day. Counting days early skips holidays too.\n"
            + "The holidays are the eleven days the Federal Reserve is closed. One on a Sunday is kept on the Monday; one on a Saturday doesn't close banks the Friday. Settings, Budget tab, \"Treat US bank holidays like weekends\" turns this off, for example outside the United States. It starts on when Windows is set to the United States.\n\n"
            + "Version 1.6: bills and income that can come early\n"
            + "Each bill and income now has \"Can it show up early?\": no, or up to 1, 2 or 3 weekdays early. Some banks pay up to two days early, so a Friday paycheck can land on Wednesday or Thursday. Money Grove counts back from the date after any weekend move, skipping weekends.\n"
            + "From the earliest day, it's on Needs attention as could arrive (or come out) early, any day now, and P marks it received or paid as usual. Importing a statement matches it anywhere from the earliest day through its date. Looking ahead for a possible overdraw counts a bill that can come early from its earliest day, and income only from its due date, since arriving early isn't promised.\n"
            + "There's a new choice for dates on a weekend: move it to the nearest weekday, so Saturday goes to Friday and Sunday to Monday.\n\n"
            + "Version 1.5: keys, quick settings, and finding transactions\n"
            + "F2 opens the read me and F3 opens What's new, from anywhere. Both are on the Help menu too, which didn't have the read me before. F1 is still help.\n"
            + "Settings moved to Ctrl+Shift+S (it was Ctrl+Comma).\n"
            + "Ctrl+Alt+S changes speech and sounds, and Ctrl+Alt+P changes the pictures, without opening all of Settings. Each change works straight away, so you can hear or see it. Close keeps your changes, and Cancel or Escape puts everything back. They're on the Sounds and Pictures menus as well.\n"
            + "Transactions, Find transactions (Ctrl+F) finds transactions by name, date or amount, in one account or all of them. A date on its own finds that day; add a through date for a range. An amount finds exactly that amount, money in or out, and a range like 10 to 20 finds anything in between. Money Grove says how many it found, and Enter on one goes to it in its account.\n"
            + "A, the all accounts total, now says plainly when it includes credit cards, and how much owed on cards it counts as a minus. So if you owe $1,000 on a card, the total is $1,000 less. The Home screen and the opening summary say \"including credit cards\" too.\n"
            + "Opening Money Grove while it's already open now says so, and asks whether to go to the one that's open or open another copy. To let more than one copy run without asking, turn on Allow more than one copy in Settings, on the Starting and reports tab.\n\n"
            + "Version 1.4: adding and deleting accounts\n"
            + "Accounts, Add account (Ctrl+Shift+A), and a new Add an account line at the end of the accounts on Home, add an account at any time, without the setup assistant. It asks how: type in its name and balance, or bring it in from a statement or file.\n"
            + "A new account can now come from any statement or file Money Grove reads: PDF, CSV, OFX, QFX, QIF or Money Talks. Money Grove fills in the account from the file, with the starting balance from the statement (or worked back from its ending balance) and the date of its first transaction, for you to check and name. Then the usual review brings in all its transactions. If the file doesn't say the balance, as with most CSV and QIF files, Money Grove says so, and you type the balance just before the first transaction. Setup offers the same for the first account and any more, and Ctrl+I offers it when there are no accounts yet.\n"
            + "Accounts, Delete account removes an account for good, with its transactions, its bills and income, and its goals, after asking. The other side of a transfer stays in its own account as an ordinary transaction, so that account's balance doesn't change. Ctrl+Z brings it all back until you close the budget. To keep an account's history, close it instead.\n"
            + "Importing asks fewer questions. Money Grove works out how to read a file by itself. A CSV file whose headings name the date, description and amount goes straight to the review; when it's less sure, it reads you the first transaction and asks if that's right, and only asks about columns if you say no. The review no longer shows choices about signs and dates. Instead, Something's wrong lets you say in plain words what came out wrong: money in and out the wrong way round, day and month swapped, or things mixed up.\n\n"
            + "Version 1.3: Settings\n"
            + "File, Settings (Ctrl+Comma before version 1.5, now Ctrl+Shift+S) gathers every setting in one window, in tabs: Accounts (the balance spoken when a budget opens, the main account, how far ahead to look for overdraws, and whether expected income counts), Budget (budgeting style, which basket covers shortfalls, reminder days for new bills, the offer to save for yearly bills, and how savings trees grow), Starting and reports, Sounds and speech, Pictures (including dark colors and the bird's name), and Files (the budget folder). Ctrl+Tab and Ctrl+Shift+Tab move between tabs, and each setting has a short description your screen reader reads with it. Nothing changes until you choose Save, and Ctrl+Z undoes the budget settings. A few of these, such as counting expected income and the reminder days for new bills, couldn't be changed anywhere before. The menu items for settings are all still there too.\n"
            + "Pictures are now described as well as drawn. With Speak pictures on, an everyday account's line on Home says its pond and how full it is (full, mostly full, about half full, or low), as a savings account's line already said its tree. When money moves, Money Grove says what the bird did, such as \"The bird carried fruit to the Groceries basket\" or \"carried a drop of water from Checking to Savings\", using its name if you gave it one. Press W, or Pictures, Describe the picture, to hear everything in the picture: each pond and tree, the bird and its nest, and this month's baskets with how much is in each.\n\n"
            + "Version 1.2: dark colors, and typing dates\n"
            + "Money Grove now has dark colors: dark backgrounds with light text, including the title bar, menus, lists and the pictures. By default it follows Windows, so when Windows is set to dark for apps, Money Grove is dark too, and it changes when Windows does. Pictures, Dark colors chooses Follow Windows, Always or Never. A Windows high contrast theme still comes first.\n"
            + "Date fields are now plain text fields. Type the date the way you'd write it, such as 12/1/27, 12/01/2027, 120127, Dec 1 2027, today or tomorrow, and when you leave the field it's written out in full, such as Wednesday, December 1, 2027. Up and Down Arrow change it by a day, Page Up and Page Down by a month, Ctrl+Up and Ctrl+Down by a year, and each change is spoken. If a date can't be read, saving says so and goes back to it. Before, typing 12/01/27 could give June 12, 2001.\n"
            + "Category fields no longer fill in the rest of a category as you type, which stopped screen readers echoing your typing. Up and Down Arrow still go through your categories.\n\n"
            + "Version 1.1: Money Talks files\n"
            + "Import statement (Ctrl+I) now reads data files from APH's Money Talks, ending in .mtf. A Money Talks file holds one whole account, so Money Grove offers to add it as a new account, filled in from the file (its name, starting balance and the date it starts, and its minimum balance as the safety buffer), for you to check first. Or you can bring its transactions into an account you already have. In setup, the first account (and any more) can come from a Money Talks file instead of being typed in. Categories come across, the word Money Talks keeps in its number field (like bill or deposit) goes with the memo, and anything not cleared in Money Talks comes in not cleared. The account number in the file isn't kept. A Money Talks file has no separate ending balance, so the review says where its transactions bring the account instead.\n"
            + "For every kind of import: an entry like \"transfer to savings\" becomes a transfer between your accounts only when that other account had already started by the entry's date. Otherwise it comes in as an ordinary transaction, so the other account's balance isn't thrown off.\n\n"
            + "Version 1.0: pictures\n"
            + "For sighted users, a picture now sits beside the words: a pond for each everyday account, its water rising and falling with the balance and never running dry; a tree for savings, goals and any account you mark as growing; baskets for where this month's money went; and a small bird whose nest is on the pond's bank. When money goes out, the bird carries fruit to that basket; for a transfer, it carries a drop of water between the accounts.\n"
            + "A tree grows from a seed to a sprout, a small tree and a full tree, following its goal, or milestones above its starting balance for savings with no goal. It never goes back a stage. When it grows, you hear a leaf rustle and Money Grove says so, and the account's line on Home includes its stage, such as sprout, $420.00 of $1,000.00.\n"
            + "Transactions and bills have a small picture beside them: money in, money out, a transfer, or the kind of bill (electric, phone, internet, rent, car, or other). A bill's picture can be changed in its form.\n"
            + "The Pictures menu turns pictures off for a plain view, stops the picture names being spoken, turns off motion or the bird, names the bird, shows trees as numbers only, marks an account as growing, and sets a tree's milestones. Pictures follow Windows high contrast and grow with your Windows text size, and Larger pictures doubles them; the panel scrolls when they don't fit. Every shape stands out from the background by at least 3 to 1, and the bird flies slowly, then shows where it went in large type for a moment.\n\n"
            + "Version 0.9: reports\n"
            + "Press R for Reports. Choose a report, then a period: this month, last month, this year, last year, all time, or dates you choose. The reports are money in and out, spending by category, balances over time, bills and income paid and coming up, goal progress, and finding transactions by payee, memo, category, account or amount.\n"
            + "Each report is a table with column headings, so your screen reader's table commands work. In the table, S speaks the report's main point, such as how much came in, how much was spent, and how much more or less that is than the month before. Comparisons are just more or less, never good or bad. Transfers between your own accounts aren't counted as money in or spending, and refunds lower spending.\n"
            + "The Reports menu saves a report as a web page (a real table) or a CSV file, prints it, and can have summaries spoken as soon as a report opens.\n\n"
            + "Version 0.8: importing CSV, OFX, QFX and QIF files\n"
            + "Import statement (Ctrl+I) now also reads the files banks offer for download: CSV, OFX, QFX and QIF. Money Grove tells them apart by what's inside, whatever they're called.\n"
            + "The first time you import a CSV file into an account, a form shows which column Money Grove thinks is the date, the description, the amount (or the money out and money in), and optionally debit or credit, memo and category, each with an example from the file. Change any that are wrong; the choice is saved for the account, and Change columns in the review opens it again.\n"
            + "OFX and QFX files carry the bank's own id for each transaction, so a file can never bring the same one in twice. QIF categories are used for new transactions, and a QIF transfer goes to the account it names.\n\n"
            + "Version 0.7: importing PDF statements\n"
            + "Transactions, Import statement (Ctrl+I) reads a PDF statement from your bank into the account showing, or the one selected on Home. Everything is read on your own computer.\n"
            + "First you hear what the statement says and whether it adds up from its starting balance to its ending balance. Then a list says what will happen to each transaction: it matches and clears something you entered, marks a bill or income paid, is a transfer between your accounts, or is new. Uncheck any you don't want, and choose Import. A statement that shows amounts without a sign is read correctly by working out which way makes it add up; you can change that in the review if it guessed wrong.\n"
            + "Lines dated before an account's starting date are left out to start with, since the starting balance already counts them. Pending lines come in but aren't marked cleared. Importing the same statement twice skips what came in before. When two of your entries could be the same line, Money Grove asks you in Needs attention instead of guessing. Ctrl+Z undoes a whole import.\n"
            + "Afterwards it says whether the account matches the statement's ending balance.\n\n"
            + "Version 0.6: leftovers at the end of the month\n"
            + "On the last day of the month, Needs attention on Home offers that month's leftovers, and keeps offering until your first income of the new month arrives. Press Enter on it to choose, or Delete to skip the month. Goals, Leftovers at the end of the month opens it any time.\n"
            + "It shows two things separately. First, the money in your main account that's free to move: what's above your safety buffer once bills due before your next income, money in your baskets, and goals kept there are set aside, with the part saved because bills came in under their estimates said on its own. Second, in the baskets style, what's left in each basket that rolls over.\n"
            + "For each, choose Keep it where it is (chosen to start with), Put it toward a goal, or Move it to savings. Ctrl+Z undoes the whole thing.\n\n"
            + "Version 0.5: baskets and goals\n"
            + "In an account's transactions, money in now comes before money out on the same date. A payment that would take the account below its safety buffer is placed after the next money coming in, so the running balance doesn't show a dip that the deposit covers.\n"
            + "In the baskets style, when a payment leaves a basket short, Money Grove moves the rest from your covering basket and says so. It asks which basket the first time; change it, or turn this off, from the Baskets menu under Cover shortfalls from. Cover short baskets now does it for every short basket at once. The Baskets screen has a new Moved column for money moved in or out.\n"
            + "A basket is only called over plan when you set an amount for it, moved money into it, or it carried money in. Income that came in under its category, like someone paying half a bill, doesn't count as a plan by itself.\n"
            + "Not in a basket yet is now your everyday money less what every basket shows as left, including baskets below zero, since that spending came out of what you have.\n"
            + "Income set up under Bills and income with a basket's category counts for that basket as soon as it's expected that month, so paying a bill before that money arrives doesn't show the basket over plan. The Came in column says how much is still expected. Marking the income received with P moves it from expected to came in.\n"
            + "Income given a basket's category, such as Expenses, now goes into that basket. The Baskets screen shows it in its own Came in column, and it adds to what's left; it no longer counts as spending.\n"
            + "In the bill and income form, a checkbox now sets the date to the first of the month, and a date that has already passed asks whether that one was paid or came in.\n"
            + "Press F for the Baskets screen. Choose a budgeting style from the Baskets menu, or in setup: baskets, where you set money aside in each basket ahead of time; spending limits for each category; or tracking only. Switching never deletes anything.\n"
            + "On the Baskets screen, Enter sets how much goes in the selected basket, M moves money from one basket to another, and Page Up and Page Down go to the previous or next month. A basket's leftover rolls over to next month unless you choose that it starts fresh each month. A basket that goes over plan appears in Needs attention, and saying a transaction is saved also says when it took a basket over plan.\n"
            + "Categories, in the Baskets menu, lets you add, rename, merge and hide categories, and make subcategories by writing Parent: Child.\n"
            + "Press G for the Goals screen, and N there for a new goal: saving up, paying off a debt, an emergency fund, or an upcoming bill. Several goals can share one savings account, and Money Grove asks which goal money going in or out is for. M moves money between goals. A goal reached plays a short sound.\n"
            + "X opens the goal calculator: how long it will take, or how much to save each month.\n"
            + "When you add a yearly bill, Money Grove offers to save for it as a goal, and when you pay it, offers to bring the saved money over first.\n\n"
            + "Version 0.4: sounds\n"
            + "P on a bill now marks it paid straight away; for a bill whose amount changes it asks only for the amount. Pressing P again takes the payment back, while it hasn't cleared and the next one isn't due. On the Bills screen, Space marks the bill's last payment cleared or not cleared.\n"
            + "A short bird song greets you when Money Grove opens. Money in plays a rising chime, money out a soft cash register, and a transfer one note up and one note down. A cleared transaction makes a soft water drop. The overdraw warning has a low, calm two-tone sound, and when a budget opens with a bill due, a single soft bell plays before the summary.\n"
            + "Sounds play before Money Grove speaks, never over it, and only one plays at a time, however many things happened. Everything a sound tells you is still spoken and shown.\n"
            + "The Sounds menu turns sounds on or off, switches to the alternate sounds for hearing difficulties (told apart by rhythm and length instead of pitch), and has Choose sounds, where you can try each sound and turn each one on or off.\n\n"
            + "Version 0.3: bills and income\n"
            + "Bills, paychecks and other income, and repeating transfers, all in one list. Press B for Bills and income, and N there to add one.\n"
            + "They repeat every week, every two weeks, twice a month, every month, every year, or on another schedule, with the last day of the month and a choice for dates that fall on a weekend.\n"
            + "Bills due soon appear in Needs attention, 3 days ahead to start with, which you can change for each bill. One that isn't paid by its due date is called not yet paid. Autopay bills stay there until you mark them paid.\n"
            + "P marks a bill paid or income received, as a transaction waiting to clear. K skips it this time, and L postpones it this time.\n"
            + "For a bill whose amount changes, Money Grove can suggest an estimate from your recent payments, and asks the real amount when you mark it paid.\n"
            + "Money Grove looks ahead 2 days, or however many you chose, for bills that could take an account below its safety buffer. Income you're expecting isn't counted until it arrives.\n"
            + "A new transaction asks whether it happens just once or repeats, and Transactions, Make it repeat turns an existing one into a repeating one.\n"
            + "Q now also says the next bill due.\n"
            + "Setup is now one window whose pages change, so JAWS no longer goes back to Home between steps. Window titles are said once, not twice. Lists update once after a change, so a row isn't read again and again. The bill form uses plain lists instead of spin boxes for its numbers.\n\n"
            + "Version 0.2\n"
            + "Money Grove now comes with an installer. It installs just for you, with no administrator prompt, and adds Money Grove to the Start menu and to Windows' list of apps so it can be uninstalled. Uninstalling never removes your budgets.\n"
            + "JAWS no longer says the account name twice when you open an account, and setup questions and other choices are read once instead of twice.\n"
            + "When a budget opens, the balances are said once, in the opening summary. No row is selected until you press an arrow key, so JAWS doesn't read a balance first.\n\n"
            + "Version 0.1\n"
            + "The first stage: accounts, transactions, clearing, transfers, the overdraw warning, balance keys, setup, backups and undo.\n";

        // ----- first run and setup -----
        public const string FolderTitle = "Welcome to Money Grove";
        public const string Welcome = "Welcome to Money Grove. Grow your own way.\n\nFirst, where should Money Grove keep your budget files? They stay on your computer unless you choose a different place, such as a USB drive or a synced folder.";
        public const string FolderLabel = "&Folder:";
        public const string FolderBrowseDescription = "Choose the folder for your Money Grove budget files.";
        public const string FolderEmpty = "Please type a folder, or choose one with Browse.";
        public static string FolderProblem(string why) { return "I couldn't use that folder: " + why; }
        public const string SetupTitle = "Setup - Money Grove";
        public const string SetupWindowSuffix = "Money Grove setup";
        public const string SetupTitleShort = "Set up now or later";
        public const string SetupDoneTitle = "Setup is done";
        public const string SetupDoneGroup = "Setup is done. Here's what you chose.";
        public const string YourChoicesLabel = "Your &choices:";
        public const string SetupNowOrLater = "Would you like to set up your accounts now, or later? You can come back to setup any time from the File menu, under Setup assistant.";
        public const string SetupNow = "Set up now";
        public const string SetupLater = "Later";
        public const string SetupPostponed = "Setup can wait. There are no accounts yet. You can run setup or add an account from this list whenever you're ready.";
        public const string SetupStopped = "Setup stopped. Anything you finished is kept, and you can pick up again from the File menu, under Setup assistant.";
        public static string StepTitle(int n, int total, string name) { return "Step " + n + " of " + total + ": " + name; }
        public const string StepFirstAccount = "Your first account";
        public const string StepMoreAccounts = "More accounts";
        public const string StepAnotherAccount = "Another account";
        public const string StepOpening = "When Money Grove opens";
        public const string StepLookAhead = "Looking ahead";
        public static string MoreAccountsQuestion(List<string> names)
        {
            string list = names.Count == 1 ? names[0] : string.Join(", ", names.Take(names.Count - 1)) + " and " + names.Last();
            return "You have " + (names.Count == 1 ? "1 account" : names.Count + " accounts") + ": " + list + ". Would you like to add another account now? You can always add one later from the Accounts menu.";
        }
        public const string NoMoreAccounts = "That's all for now";
        public const string AddAnotherAccount = "Add another account";
        public const string OpeningQuestion = "When Money Grove opens, it says your balance first, then anything that needs attention. Which balance would you like to hear?";
        public const string OpeningCombination = "Each account with its balance, then the all accounts total";
        public const string OpeningAllTotal = "Only the all accounts total";
        public const string OpeningMain = "One main account";
        public const string WhichMainAccount = "Which account is your main account?";
        public const string LookAheadQuestion = "How far ahead should Money Grove look for a possible overdraw? It checks the bills and transfers coming up in this many days. You can change this later.";
        public static string DaysChoice(int n) { return n + " days"; }

        public static string SetupWrapUp(Budget b)
        {
            var names = b.OpenAccounts().Select(a => a.Name).ToList();
            string opening = b.Settings.OpeningSpeech == OpeningSpeech.AllTotal ? OpeningAllTotal
                : b.Settings.OpeningSpeech == OpeningSpeech.MainAccount ? OpeningMain + " (" + (b.FindAccount(b.Settings.MainAccountId) == null ? "" : b.FindAccount(b.Settings.MainAccountId).Name) + ")"
                : OpeningCombination;
            return "Accounts: " + (names.Count == 0 ? "none yet" : string.Join(", ", names)) + ".\n"
                + "When Money Grove opens: " + opening + ".\n"
                + "Looking ahead: " + b.Settings.LookAheadDays + " days.\n\n"
                + "A few keys to start with: Enter opens an account, Escape goes back, N adds a transaction, Space clears one, T says the total balance, C the cleared balance, A the all accounts total, and F1 opens help with every key.";
        }
    }
}
