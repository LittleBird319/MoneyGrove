// Money Grove - data model.
// Everything here is saved to the budget file as readable JSON.
// Dates are stored as yyyy-MM-dd text and kinds as plain words so the file stays easy to read.

using System;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.Serialization;

namespace MoneyGrove
{
    public static class AccountTypes
    {
        public const string Checking = "checking";
        public const string Savings = "savings";
        public const string CreditCard = "credit card";
        public const string Cash = "cash";
        public const string Loan = "loan";   // a car loan, student loan or other debt you pay down
        public static readonly string[] All = { Checking, Savings, CreditCard, Cash, Loan };
    }

    public static class TxnKinds
    {
        public const string MoneyOut = "money out";
        public const string MoneyIn = "money in";
        public const string Transfer = "transfer";
        public const string Refund = "refund";
    }

    public static class OpeningSpeech
    {
        public const string Combination = "combination";
        public const string AllTotal = "all accounts total";
        public const string MainAccount = "main account";
    }

    [DataContract]
    public class Budget
    {
        public const int CurrentFormatVersion = 3;   // 2: bills and income; 3: categories, baskets and goals

        [DataMember(Order = 1)] public int FormatVersion = CurrentFormatVersion;
        [DataMember(Order = 2)] public string App = "Money Grove";
        [DataMember(Order = 3)] public string Name = "My budget";
        [DataMember(Order = 4)] public BudgetSettings Settings = new BudgetSettings();
        [DataMember(Order = 5)] public List<Account> Accounts = new List<Account>();
        [DataMember(Order = 6)] public List<Txn> Transactions = new List<Txn>();
        [DataMember(Order = 7)] public List<Recurring> Recurring = new List<Recurring>();
        [DataMember(Order = 8)] public List<Category> Categories = new List<Category>();
        [DataMember(Order = 9)] public List<BasketAmount> BasketAmounts = new List<BasketAmount>();
        [DataMember(Order = 10)] public List<BasketMove> BasketMoves = new List<BasketMove>();
        [DataMember(Order = 11)] public List<Goal> Goals = new List<Goal>();
        [DataMember(Order = 12)] public List<GoalMove> GoalMoves = new List<GoalMove>();
        /// <summary>Imported lines that could be more than one of your entries, waiting for you to say which.</summary>
        [DataMember(Order = 13)] public List<ImportQuestion> ImportQuestions = new List<ImportQuestion>();
        /// <summary>Baskets style: money put into a basket, from money that isn't in a basket (usually when income comes in).</summary>
        [DataMember(Order = 14)] public List<BasketFill> BasketFills = new List<BasketFill>();
        /// <summary>The practice budget: made up, for trying things out. Never remembered as the last budget.</summary>
        [DataMember(Order = 15)] public bool IsPractice;
        /// <summary>Stays the same when the file is moved or renamed: how this computer finds its password hint.</summary>
        [DataMember(Order = 16)] public string Id;

        public void FixUp()
        {
            if (string.IsNullOrEmpty(Id)) Id = Account.NewId();
            if (Settings == null) Settings = new BudgetSettings();
            if (Accounts == null) Accounts = new List<Account>();
            if (Transactions == null) Transactions = new List<Txn>();
            if (Recurring == null) Recurring = new List<Recurring>();
            if (Categories == null) Categories = new List<Category>();
            if (BasketAmounts == null) BasketAmounts = new List<BasketAmount>();
            if (BasketMoves == null) BasketMoves = new List<BasketMove>();
            if (Goals == null) Goals = new List<Goal>();
            if (GoalMoves == null) GoalMoves = new List<GoalMove>();
            if (ImportQuestions == null) ImportQuestions = new List<ImportQuestion>();
            if (BasketFills == null) BasketFills = new List<BasketFill>();
            if (Settings.FillsFrom == null) Baskets.StartFills(this);
            if (FormatVersion < 3 && Categories.Count == 0) Baskets.StartCategories(this);
            if (FormatVersion < 2 || Settings.DefaultRemindDays < 0 || Settings.DefaultRemindDays > 60) Settings.DefaultRemindDays = 3;
            if (Settings.LookAheadDays < 2 || Settings.LookAheadDays > 7) Settings.LookAheadDays = 2;
            if (string.IsNullOrEmpty(Settings.OpeningSpeech)) Settings.OpeningSpeech = MoneyGrove.OpeningSpeech.Combination;
        }

        public Account FindAccount(string id)
        {
            foreach (var a in Accounts) if (a.Id == id) return a;
            return null;
        }

        public Txn FindTxn(string id)
        {
            if (id == null) return null;
            foreach (var t in Transactions) if (t.Id == id) return t;
            return null;
        }

        public Recurring FindRecurring(string id)
        {
            if (id == null) return null;
            foreach (var r in Recurring) if (r.Id == id) return r;
            return null;
        }

        public Goal FindGoal(string id)
        {
            if (id == null) return null;
            foreach (var g in Goals) if (g.Id == id) return g;
            return null;
        }

        public IEnumerable<Account> OpenAccounts()
        {
            foreach (var a in Accounts) if (!a.Closed) yield return a;
        }
    }

    [DataContract]
    public class BudgetSettings
    {
        [DataMember(Order = 1)] public bool SetupFinished;
        [DataMember(Order = 2)] public int LookAheadDays = 2;
        [DataMember(Order = 3)] public string OpeningSpeech = MoneyGrove.OpeningSpeech.Combination;
        [DataMember(Order = 4)] public string MainAccountId;
        /// <summary>Does the look-ahead overdraw check count income that hasn't arrived yet? Off: only money that has arrived.</summary>
        [DataMember(Order = 5)] public bool CountExpectedIncome;
        [DataMember(Order = 6)] public int DefaultRemindDays = 3;
        /// <summary>The one-time "no bills yet" note was dismissed.</summary>
        [DataMember(Order = 7)] public bool BillsNoteDismissed;
        /// <summary>"baskets", "limits", "tracking", or empty (decide later).</summary>
        [DataMember(Order = 8)] public string BudgetStyle;
        /// <summary>The offer to save for a new yearly bill as a goal is on unless this is set.</summary>
        [DataMember(Order = 9)] public bool NoYearlyBillGoalOffer;
        /// <summary>Baskets style: the basket that covers any basket a payment leaves short. Empty until chosen.</summary>
        [DataMember(Order = 10)] public string CoverFrom;
        /// <summary>Set when you choose not to have shortfalls covered automatically.</summary>
        [DataMember(Order = 11)] public bool NoAutoCover;
        /// <summary>The last month ("yyyy-MM") whose end-of-month leftovers were answered or skipped.</summary>
        [DataMember(Order = 12)] public string LeftoversDoneMonth;
        /// <summary>How a savings tree with no goal grows: fixed milestones (empty, the default) or "growth" from its starting balance.</summary>
        [DataMember(Order = 13)] public string TreeGrowth;
        /// <summary>Move bills and income off US bank holidays too, under their weekend rule. Not yet chosen: on when Windows is set to the United States.</summary>
        [DataMember(Order = 14)] public bool? BankHolidays;
        /// <summary>
        /// The month ("yyyy-MM") baskets began filling only when money is put in. Before it, a basket's amount went in by
        /// itself every month; from it on, in the baskets style, the amount is the basket's usual amount, a target to fill to.
        /// </summary>
        [DataMember(Order = 15)] public string FillsFrom;
        /// <summary>Where the budget opens: null for automatic (the account itself when there's only one, otherwise Home), OpenToHome, or an account's id.</summary>
        [DataMember(Order = 16)] public string OpenTo;
        public const string OpenToHome = "home";
        /// <summary>The last day whose entries dated later were noticed as they arrived (yyyy-MM-dd).</summary>
        [DataMember(Order = 17)] public string ArrivalsCheckedThrough;
        /// <summary>Note who enters each transaction (for a budget more than one person uses).</summary>
        [DataMember(Order = 18)] public bool NoteEnteredBy;
        /// <summary>
        /// Baskets style: put money in a basket right away, only when it's there. Off (the default) is ripening: each month a
        /// basket's usual amount is promised to it as ripening fruit, and picked into it as the money really becomes available.
        /// </summary>
        [DataMember(Order = 19)] public bool FillRightAway;
        /// <summary>
        /// Ripening: when spending goes past what's in a basket, call the basket short. Off (the default): the extra comes
        /// out of the basket's ripening money, so less is left to ripen.
        /// </summary>
        [DataMember(Order = 20)] public bool ShortWhenUnripe;
        /// <summary>Set to stop money that isn't in a basket from being moved in when spending goes past what a basket holds (on by default).</summary>
        [DataMember(Order = 21)] public bool NoRipeFirst;

        public bool UsesBankHolidays { get { return BankHolidays ?? Holidays.DefaultOn(); } }
    }

    [DataContract]
    public class Account
    {
        [DataMember(Order = 1)] public string Id = NewId();
        [DataMember(Order = 2)] public string Name = "";
        [DataMember(Order = 3)] public string Type = AccountTypes.Checking;
        /// <summary>Balance when the account was added. For a credit card, money owed is negative.</summary>
        [DataMember(Order = 4)] public decimal StartingBalance;
        [DataMember(Order = 5)] public string StartingDate = DateText(DateTime.Today);
        /// <summary>Safety buffer: warn when the balance (or available credit) would drop below this.</summary>
        [DataMember(Order = 6)] public decimal Buffer;
        [DataMember(Order = 7)] public decimal CreditLimit;
        [DataMember(Order = 8)] public string DataSource = "manual";
        [DataMember(Order = 9)] public bool Closed;
        /// <summary>How this account's statements are read: amounts with no + or - are "out" or "in". Empty until the first import.</summary>
        [DataMember(Order = 10)] public string ImportUnsigned;
        /// <summary>Statement dates like 03/04 are day first (4 March) rather than month first.</summary>
        [DataMember(Order = 11)] public bool ImportDayFirst;
        /// <summary>Imported lines you chose to leave out, so importing the same statement again skips them.</summary>
        [DataMember(Order = 12)] public List<string> ImportLeftOut;
        /// <summary>Which column of this account's CSV files holds what (see CsvMap).</summary>
        [DataMember(Order = 13)] public string ImportCsvColumns;
        /// <summary>Shown as a growing tree, like savings, rather than a pond.</summary>
        [DataMember(Order = 14)] public bool Growing;
        /// <summary>The furthest stage its tree has reached (0 seed to 3 full tree). A tree never goes back a stage.</summary>
        [DataMember(Order = 15)] public int TreeStage;
        /// <summary>For a tree with no goal: how much above the starting balance each stage is ("100;500;1500"). Empty: suggested.</summary>
        [DataMember(Order = 16)] public string TreeMilestones;
        /// <summary>A card or loan's yearly interest rate, in percent (0: not known). Used to estimate a month's interest.</summary>
        [DataMember(Order = 17)] public decimal InterestRate;
        /// <summary>Or the interest charged each month, when it's about the same every month (wins over the rate).</summary>
        [DataMember(Order = 18)] public decimal InterestMonthly;
        /// <summary>When a payment is made, ask to add that month's interest, so what's owed stays true.</summary>
        [DataMember(Order = 19)] public bool InterestAsk;
        public bool HasInterest { get { return IsCredit && (InterestRate > 0 || InterestMonthly > 0); } }

        /// <summary>Money owed: a credit card or a loan. Its balance is what's owed, stored as a negative amount.</summary>
        public bool IsCredit { get { return Type == AccountTypes.CreditCard || Type == AccountTypes.Loan; } }
        public bool IsCard { get { return Type == AccountTypes.CreditCard; } }
        public bool IsLoan { get { return Type == AccountTypes.Loan; } }

        public static string NewId() { return Guid.NewGuid().ToString("N").Substring(0, 12); }
        public static string DateText(DateTime d) { return d.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture); }
        public static DateTime ParseDate(string s)
        {
            DateTime d;
            if (DateTime.TryParseExact(s ?? "", "yyyy-MM-dd", CultureInfo.InvariantCulture, DateTimeStyles.None, out d)) return d;
            return DateTime.Today;
        }
    }

    [DataContract]
    public class Txn
    {
        [DataMember(Order = 1)] public string Id = Account.NewId();
        [DataMember(Order = 2)] public string AccountId;
        [DataMember(Order = 3)] public string Date = Account.DateText(DateTime.Today);
        [DataMember(Order = 4)] public string Payee = "";
        /// <summary>Signed: positive is money into the account, negative is money out.</summary>
        [DataMember(Order = 5)] public decimal Amount;
        [DataMember(Order = 6)] public string Kind = TxnKinds.MoneyOut;
        [DataMember(Order = 7)] public string Category = "";
        [DataMember(Order = 8)] public string Memo = "";
        [DataMember(Order = 9)] public bool Cleared;
        [DataMember(Order = 10)] public string ClearedOn;
        /// <summary>For a transfer, the Id of the other side in the other account.</summary>
        [DataMember(Order = 11)] public string LinkId;
        [DataMember(Order = 12)] public string EnteredBy;
        [DataMember(Order = 13)] public string CreatedAt = Stamp();
        [DataMember(Order = 14)] public string ChangedAt = Stamp();
        /// <summary>The bill, income or repeating transfer this pays, and which occurrence (its scheduled date).</summary>
        [DataMember(Order = 15)] public string RecurringId;
        [DataMember(Order = 16)] public string OccurrenceDate;
        /// <summary>In an account that holds goals: the goal this money went into or came out of (null = not in a goal).</summary>
        [DataMember(Order = 17)] public string GoalId;
        /// <summary>Set when this came from (or was matched to) a line in an imported statement, so it's never imported twice.</summary>
        [DataMember(Order = 18)] public string ImportKey;
        /// <summary>The picture you chose for it (see IconArt). Empty: chosen from the payee and category.</summary>
        [DataMember(Order = 19)] public string Icon;
        /// <summary>For an interest charge: the payment to a card or loan it was entered with (so they change and go together).</summary>
        [DataMember(Order = 20)] public string InterestOf;

        public DateTime When { get { return Account.ParseDate(Date); } }
        public bool IsTransfer { get { return Kind == TxnKinds.Transfer; } }

        public static string Stamp() { return DateTime.Now.ToString("yyyy-MM-ddTHH:mm:ss", CultureInfo.InvariantCulture); }
    }

    public static class RecKinds
    {
        public const string Bill = "bill";
        public const string Income = "income";
        public const string Transfer = "transfer";
    }

    public static class Frequencies
    {
        public const string Weekly = "weekly";
        public const string EveryTwoWeeks = "every 2 weeks";
        public const string TwiceAMonth = "twice a month";
        public const string Monthly = "monthly";
        public const string Yearly = "yearly";
        public const string Custom = "custom";
        public static readonly string[] All = { Weekly, EveryTwoWeeks, TwiceAMonth, Monthly, Yearly, Custom };
    }

    public static class WeekendRules
    {
        public const string AsIs = "as is";
        public const string Before = "Friday before";
        public const string After = "Monday after";
        public const string Nearest = "nearest weekday";   // Saturday to Friday, Sunday to Monday
        public static readonly string[] All = { AsIs, Before, After, Nearest };
    }

    /// <summary>A bill, a paycheck or other income, or a repeating transfer.</summary>
    [DataContract]
    public class Recurring
    {
        [DataMember(Order = 1)] public string Id = Account.NewId();
        [DataMember(Order = 2)] public string Kind = RecKinds.Bill;
        [DataMember(Order = 3)] public string Name = "";
        /// <summary>Always positive; the kind decides direction. For a changing bill this is the estimate.</summary>
        [DataMember(Order = 4)] public decimal Amount;
        [DataMember(Order = 5)] public bool AmountVaries;
        [DataMember(Order = 6)] public string AccountId;          // paid from (bill), paid into (income), from (transfer)
        [DataMember(Order = 7)] public string ToAccountId;        // transfer only
        [DataMember(Order = 8)] public string Category = "";
        [DataMember(Order = 9)] public string Frequency = Frequencies.Monthly;
        [DataMember(Order = 10)] public int DayOfMonth;           // monthly, yearly, twice a month (first day)
        [DataMember(Order = 11)] public int SecondDay = 15;       // twice a month
        [DataMember(Order = 12)] public bool LastDayOfMonth;
        [DataMember(Order = 13)] public int CustomEvery = 1;
        [DataMember(Order = 14)] public string CustomUnit = "months";   // days, weeks, months
        [DataMember(Order = 15)] public string Weekend = WeekendRules.AsIs;
        [DataMember(Order = 16)] public int RemindDays = 3;
        [DataMember(Order = 17)] public bool Autopay;
        [DataMember(Order = 18)] public bool Paused;
        /// <summary>The scheduled date of the next occurrence that hasn't been paid, received or skipped.</summary>
        [DataMember(Order = 19)] public string NextScheduled;
        /// <summary>This time only: a moved due date, and a different amount.</summary>
        [DataMember(Order = 20)] public string NextDateOverride;
        [DataMember(Order = 21)] public decimal? NextAmountOverride;
        [DataMember(Order = 22)] public string Memo = "";
        [DataMember(Order = 23)] public string CreatedAt = Txn.Stamp();
        /// <summary>For a repeating transfer into savings: the goal it usually goes to.</summary>
        [DataMember(Order = 24)] public string GoalId;
        /// <summary>The small picture beside the bill's name (electric, phone, internet, rent, car, other). Empty: guessed from the name.</summary>
        [DataMember(Order = 25)] public string Icon;
        /// <summary>
        /// How many weekdays early it can show up, 0 to 3: for example a bank that pays up to two days early.
        /// Counted back from the due date (after the weekend rule), skipping weekends.
        /// </summary>
        [DataMember(Order = 26)] public int EarlyDays;

        public bool IsBill { get { return Kind == RecKinds.Bill; } }
        public bool IsIncome { get { return Kind == RecKinds.Income; } }
        public bool IsTransfer { get { return Kind == RecKinds.Transfer; } }
        public decimal NextAmount { get { return NextAmountOverride ?? Amount; } }
    }

    public static class BudgetStyles
    {
        public const string Baskets = "baskets";
        public const string Limits = "limits";
        public const string Tracking = "tracking";
    }

    /// <summary>A category. A subcategory's name is "Parent: Child", and it shares its parent's basket.</summary>
    [DataContract]
    public class Category
    {
        [DataMember(Order = 1)] public string Name = "";
        [DataMember(Order = 2)] public bool Hidden;
        [DataMember(Order = 3)] public bool Income;
        /// <summary>Unspent money in this basket carries into next month (top-level categories only).</summary>
        [DataMember(Order = 4)] public bool ResetsEachMonth;
        /// <summary>Baskets style: its place when baskets are filled (1 first). 0: after the ones with a place, by name.</summary>
        [DataMember(Order = 5)] public int FillRank;

        public bool IsSub { get { return Name.Contains(":"); } }
        public string Parent { get { int i = Name.IndexOf(':'); return i < 0 ? Name : Name.Substring(0, i).Trim(); } }
    }

    /// <summary>How much is set aside (or the limit) for a basket, from this month on, until changed.</summary>
    [DataContract]
    public class BasketAmount
    {
        [DataMember(Order = 1)] public string Month;      // yyyy-MM
        [DataMember(Order = 2)] public string Category;
        [DataMember(Order = 3)] public decimal Amount;
    }

    /// <summary>Money put into a basket from money not in a basket, in the month it was put in.</summary>
    [DataContract]
    public class BasketFill
    {
        [DataMember(Order = 1)] public string Month;      // yyyy-MM
        [DataMember(Order = 2)] public string Basket;
        [DataMember(Order = 3)] public decimal Amount;
        /// <summary>The income it came from, when it was put in as that came in (so deleting the income takes it back out).</summary>
        [DataMember(Order = 4)] public string TxnId;
    }

    /// <summary>Money moved from one basket to another, for one month only.</summary>
    [DataContract]
    public class BasketMove
    {
        [DataMember(Order = 1)] public string Month;
        [DataMember(Order = 2)] public string From;
        [DataMember(Order = 3)] public string To;
        [DataMember(Order = 4)] public decimal Amount;
    }

    public static class GoalKinds
    {
        public const string Save = "save";
        public const string Debt = "debt";
        public const string Emergency = "emergency";
        public const string Bill = "bill";
        public static readonly string[] All = { Save, Debt, Emergency, Bill };
    }

    [DataContract]
    public class Goal
    {
        [DataMember(Order = 1)] public string Id = Account.NewId();
        [DataMember(Order = 2)] public string Kind = GoalKinds.Save;
        [DataMember(Order = 3)] public string Name = "";
        [DataMember(Order = 4)] public decimal Target;
        [DataMember(Order = 5)] public string AccountId;
        /// <summary>The goal is the whole account, rather than sharing it with other goals.</summary>
        [DataMember(Order = 6)] public bool WholeAccount;
        /// <summary>Paying down a debt: how much was owed when the goal started.</summary>
        [DataMember(Order = 7)] public decimal StartOwed;
        [DataMember(Order = 8)] public string TargetDate;
        [DataMember(Order = 9)] public string RecurringId;
        [DataMember(Order = 10)] public bool Reached;
        [DataMember(Order = 11)] public string CreatedAt = Txn.Stamp();
    }

    /// <summary>Money moved between goals in the same account, without a real transfer. Null means "not in a goal".</summary>
    [DataContract]
    public class GoalMove
    {
        [DataMember(Order = 1)] public string Date = Account.DateText(DateTime.Today);
        [DataMember(Order = 2)] public string AccountId;
        [DataMember(Order = 3)] public string FromGoalId;
        [DataMember(Order = 4)] public string ToGoalId;
        [DataMember(Order = 5)] public decimal Amount;
    }

    /// <summary>An imported statement line that matches more than one of your entries.</summary>
    [DataContract]
    public class ImportQuestion
    {
        [DataMember(Order = 1)] public string Id = Guid.NewGuid().ToString("N");
        [DataMember(Order = 2)] public string AccountId;
        [DataMember(Order = 3)] public string Date;
        [DataMember(Order = 4)] public string Payee;
        [DataMember(Order = 5)] public string Memo;
        [DataMember(Order = 6)] public decimal Amount;
        [DataMember(Order = 7)] public string ImportKey;
        [DataMember(Order = 8)] public bool Pending;
        [DataMember(Order = 9)] public List<string> CandidateIds = new List<string>();
    }
}
