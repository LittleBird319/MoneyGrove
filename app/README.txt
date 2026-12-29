Money Grove
Grow your own way.

Version 5.0.1. Money Grove has been rewritten in Rust. It's faster, uses less memory, and needs nothing else installed. It reads and writes the same budget files and keeps the same settings, so it carries on where 4.x left off. It has its core (accounts, transactions, clearing, transfers and the overdraw warning), bills and income, sounds, baskets and goals, leftovers at the end of the month, importing statements (PDF, CSV, OFX, QFX, QIF and Money Talks), reports, pictures for sighted users, a practice budget, its own voice for when a screen reader stops working, a password for your budget, and sharing a budget with someone, one at a time.


== What's new in 5.0.1 ==

- Bills and income open faster: N, and editing one, no longer lay the window out again for every row.
- A new bill, income or transfer starts in the account you're working with: the one you have open, the one chosen on Home, or the chosen bill's account. The Account box now comes right after Kind, so it's easy to find in a shared budget.
- The how-many-days boxes in the bill window are number boxes now (type a number, or use the up and down arrows) instead of long lists, which made the window slow to open with a screen reader.
- Tab no longer stops on the picture beside the list (JAWS said "panel"). The picture now fits the window's height instead of scrolling.


== What's new in 5.0 ==

- Rewritten in Rust: it opens faster and uses less memory, and it no longer needs the .NET Framework.
- It installs over Money Grove 4.x, in the same place, with the same Start menu shortcut, settings, budgets and backups. Check for updates in 4.x offers 5.0.
- Lists can read each row as one line, with its columns together (View menu, Read each row as one line).
- Reports are a read-only text box, read line by line, with each number's column name.
- Every window puts you in its first field as soon as it's on screen.
- Two sounds that start together, like the water drop and the fruit pluck, play together.
- The sounds are real recordings now: a robin's song when Money Grove opens, a coin dropping into a cup for money in, a cash register for money out, a small hand bell, wind chimes for a goal reached, a twig snapping as fruit is picked, dry leaves when a tree grows, and the bird's wings and chirp when it settles into its nest. The alternate sounds are unchanged.
- When money moves, you hear the bird's wings as it flies, and on a transfer, the drop of water landing in the pond when it gets there (two new sounds, in Choose sounds).
- A bill or income added with a date that has passed, and said to be paid already, now puts that payment in the account on the day it was due, unless the payment is already there or the account started after it.
- If your chosen voice goes quiet (an online voice with no internet), the backup voice says the words within two seconds. If the backup voice isn't on the computer, another voice is used rather than none.
- Not in 5.0 yet: the small pictures beside each transaction and bill, and the picture chooser. The garden picture beside the list is there.


== Installing ==

Open "Money Grove Setup 5.0.0.exe". If you have Money Grove 4.x, you can also choose Check for updates on its Help menu. It installs Money Grove just for you, with no administrator prompt, into your AppData\Local\Programs folder. It adds Money Grove to the Start menu and to Installed apps in Windows Settings. On the last page you can choose to open Money Grove now and to add a desktop shortcut.

Windows may say "Windows protected your PC", because the installer isn't signed by a publisher yet. Choose "More info", then "Run anyway".

If Money Grove is open while you install, the installer asks you to close it first.

To uninstall, use Installed apps in Windows Settings. Uninstalling removes the program and its shortcuts only. Your budgets, backups and settings are kept.

Money Grove runs on Windows 10 and Windows 11, and needs nothing else installed.


== The first time it opens ==

Money Grove asks where to keep your budget files. The suggested place is a "Money Grove" folder in your Documents. Your budget never leaves your computer unless you choose a place that does, such as a synced folder. Money Grove only goes online to check for updates, when you ask it to or turn on the check at opening.

Then it asks whether to set up your accounts now or later. If you choose later, the Home screen says there are no accounts yet and offers Run setup and Add an account. You can always run setup again from the File menu, under Setup assistant. It never erases anything.

Setup has three steps:
Step 1, accounts: name, type (checking, savings, credit card, cash or loan), how much is in it now, and a safety buffer. For a credit card, it asks how much you owe and the credit limit. For a loan (a car loan, student loan or other debt), it asks only how much you owe: a loan has no limit or buffer, and payments to it are money in. Instead of typing an account in, you can bring it in from a statement or file (PDF, CSV, OFX, QFX, QIF or Money Talks), with its transactions; see "Adding an account" below.
Step 2, which balance Money Grove says when it opens: each account then the all accounts total, only the all accounts total, or one main account.
Step 3, how far ahead to look for a possible overdraw: 2 to 7 days, with 2 already chosen. Money Grove checks the bills and transfers coming up in that many days.


== Using it ==

When a budget opens, Money Grove says your balances first, then anything that needs attention.

The Home screen is one list in two parts: Accounts, and Needs attention. Arrow through it. Enter opens an account. Escape comes back to Home.

A password for your budget: File, Password sets one. With a password, the budget file and all its backups are locked (encrypted), and can't be opened, read or changed without it. Please write the password down and keep it somewhere safe, such as with your important papers: if it's forgotten, Money Grove can't open the budget, and no one can get it back. That's what makes it a real lock.
- When you set it, you type it twice. A hint is optional: it's shown when a wrong password is typed, and it's kept only on this computer, never in the budget file. Choose something only you would understand, never the password itself.
- Remember the password on this computer: Windows keeps it safely for your Windows account, so the budget opens without asking on this computer. Anyone signed in to your Windows account could then open it. It's never kept in the budget file, and File, Password can make the computer forget it.
- Backups made before the password was set are locked with it too, so none is left open. Changing the password changes the backups' too, so the old password opens nothing; removing it unlocks them.
- Opening a locked budget asks for the password; Caps Lock matters. After a wrong try, it shows your hint.
- File, Password on a budget with a password: change it, remove it (both need the current password), or remember or forget it on this computer.
- Anyone who has both the budget file and its password can see everything in it.
- The practice budget never has a password.

Sharing a budget: a budget can live in a folder two people share, such as Dropbox or OneDrive, and be used by one person at a time. Give it a password first (File, Password), and both of you use the same password.
- While a budget is open, Money Grove keeps a small note beside it (the budget's name with ".inuse" on the end) saying who has it open, on which computer, and since when. It's refreshed every couple of minutes and removed when the budget is closed. Don't delete it while the budget is open.
- If someone else has it open, Money Grove says who, on which computer and since when, and waits. As soon as they close it, Money Grove plays the greeting, says it's free, and opens it for you.
- If a computer was turned off or went to sleep with the budget open, its note stops being refreshed. After 15 minutes Money Grove says when that computer was last heard from, and asks whether to open the budget anyway.
- If both of you changed it at once anyway (for example, one computer was offline), Dropbox keeps both and names one a "conflicted copy". Money Grove finds those when the budget opens, and every couple of minutes while it's open, and offers to combine it. A list shows what the copy has that the budget doesn't (new transactions, bills, accounts and goals) and what was changed differently in each. Checked ones are taken from the copy; for something changed in both, the more recent change starts checked. Space checks or unchecks. Afterwards the copy is put with the backups, so it can still be restored. Combining can be undone.
- Backups stay next to the budget, in the shared folder, locked with its password, so either of you can restore one.
- Entered by: Settings, Accounts, Note who enters each transaction makes each new transaction note who entered it. Each computer's name is in Settings, Files, Your name (empty uses the Windows account name); the same name is what others see when you have the budget open. View, Columns, Entered by shows it.
- Hints and remembered passwords stay on each computer, so each of you sets your own.
- Each of you can use your own budgeting style: the style (baskets, spending limits or tracking only, in Settings, Budget or Budgeting style) is a choice on each computer, so one of you can use baskets while the other uses spending limits, with the same file. The monthly amounts are shared: they're the baskets' usual amounts in one style and the limits in the other, so changing one changes it for both. Income entered by someone using spending limits isn't put into baskets; the baskets person sees it as money not in a basket and fills baskets with Fill baskets (Ctrl+Shift+F). A basket that runs short is covered only by the baskets person. A budget with no style yet takes the first one chosen, as the starting point for anyone else who opens it.

The practice budget: File, Practice budget opens a made-up budget to learn in and try anything, without touching your own. It has an everyday checking account, savings with an emergency fund and a vacation goal, a credit card with an interest rate (and a payment where part went to interest), a car loan, bills and a paycheck coming up, baskets part way through the month, and a gift entered ahead of time. It's built around today's date, so bills are coming up and baskets are part way through the month. It says "Practice budget, nothing here is real money" when it opens, the window title says Practice budget, and the first line on Home says so too (Enter on it goes back to your own budget). File, Leave the practice budget goes back to the budget you had open; File, Start the practice budget over throws away your changes and builds a fresh one. Opening it again later asks whether to pick up where you left off or start fresh. It's kept in Money Grove's own folder, and is never the budget that opens at startup or in your recent budgets. With no budget open, Home also offers it: "Try the practice budget".

Where a budget opens: when it has only one account, Money Grove opens straight into that account. With more, it opens to Home. Settings, Accounts, Open to changes this: Automatic (that rule), Home, or any one account to always open to.

An account screen lists its transactions, newest first unless you choose another order on the View menu. Each row gives the payee, amount, type, date, whether it has cleared, the category, and the balance after it; View, Columns changes which of these are shown and in what order, and can add the memo. On the same date, money in is listed as coming before money out. A payment that would take the account below its safety buffer waits until after the next money coming in, so the balances don't show a dip that the deposit covers.

Total balance means one account including transactions that haven't cleared. Cleared balance is what your bank should show. All accounts total adds up every open account, credit cards included. Money you owe on a card counts as a minus: if you have $2,500 in checking and savings and owe $1,000 on a card, the all accounts total is $1,500. When you have a credit card, Money Grove says "including credit cards" with the total, and the A key also says how much owed on cards it took off.

Entries dated later: a transaction can be entered ahead of time, such as money to Sam entered on November 25 and dated December 1. It isn't counted in the total or cleared balance until its date, because it hasn't happened yet. Its Status is "Not yet: dated later", and it can't be cleared before then: the Cleared box is unavailable for a later date, and C says so. Home and T add what the balance will be once it happens, such as "Checking, $3,000.00, by December 1 $2,750.00". Saving one says it isn't counted until then. The overdraw warning checks the balance on the day of what you're entering: something dated today is checked against today's balance, so an entry dated December 1 doesn't make it warn, while something dated after December 1 counts it. The look-ahead warning on Home names an entry dated later when it would take an account below its buffer in the next few days ("when Sam, $250.00, goes out"). When an entry's day comes, it's treated as if it had just been entered: income asks where it goes in your baskets then (not when you enter it), and a goal reached, a card or loan paid off, or a tree growing plays its sound and is said. Money Grove notices this when a budget opens, and just after midnight if it's open.


== Keys ==

These work in the main window. Every one is also in the menus (press Alt), with its key shown beside it. F1 opens this help page at the keys, F2 opens it at the top (also Help, Read me), and F3 opens What's new (Help, What's new).

Enter: open the selected account (Home), or change the selected transaction (account screen).
Escape: back to Home.
N: new transaction.
Space: mark the selected transaction cleared, or not cleared.
Delete: delete the selected transaction. Ctrl+Z brings it back.
D: read every detail of the selected row.
T: say the total balance.
C: say the cleared balance.
A: say the all accounts total, which includes credit cards. Money owed on a card counts as a minus, so $1,000 owed takes $1,000 off the total.
Q: quick status, meaning the balances, where the account stands against its safety buffer, and the next bill due.
S: say the opening summary again.
B: Bills and income.
P: mark the selected bill paid, or income received. Press again to take it back.
Space on the Bills screen: mark the bill's last payment cleared or not cleared.
K: skip the selected bill or income this time.
L: postpone it this time.
R: Reports. In the table, S speaks the report's summary.
F: Baskets. There, Enter sets the selected basket's amount, M moves money between baskets, and Page Up and Page Down change the month.
G: Goals. There, N adds a goal, Enter changes it, M moves money between goals, and Delete ends it.
X: the goal calculator.
Ctrl+Z: undo. Ctrl+Y: redo.
Ctrl+S: save and make a backup copy.
Ctrl+I: import a statement (PDF, CSV, OFX, QFX or QIF) or a Money Talks file.
Ctrl+O: open a budget.
Alt+Enter: change the account you're on (Accounts, Edit account).
Ctrl+F: find transactions by name, date or amount.
Ctrl+Shift+R: reverse the order of transactions (for example oldest first).
Ctrl+Shift+C: choose the account screen's columns.
Ctrl+Shift+Up and Ctrl+Shift+Down (Home screen): move the account you're on up or down in your own order.
Ctrl+Shift+S: Settings.
Ctrl+Alt+S: quick speech and sounds settings.
Ctrl+Alt+P: quick picture settings.
F1: help.
F2: this read me.
F3: What's new.

Changing the keys comes in a later stage. The keys are all kept in one list in the code, so help always matches.


== Entering a transaction ==

Press N. The form asks for:
Kind: money out, money in, transfer to another account, transfer from another account, or refund. For a credit card, money out is called a purchase and money in a payment or credit.
Payee. Money Grove suggests payees you've used before, and fills in the category you usually use for that payee.
Amount: type it plainly, such as 12.40. The kind decides whether it's money in or out.
Date, category (optional), memo (optional), and Cleared, if the bank already shows it.

Every date field in Money Grove is a plain text field. Type the date the way you'd write it: 12/1/27, 12/01/2027, 12-1-27, 120127, 12/1 (this year), Dec 1 2027, December 1, today, tomorrow or yesterday. When you leave the field, it's written out in full, such as Wednesday, December 1, 2027. Up and Down Arrow change the date by a day, Page Up and Page Down by a month, and Ctrl+Up and Ctrl+Down by a year, and each change is spoken. If what you typed can't be read as a date, Money Grove says so when you leave the field, and saving takes you back to it. If Windows is set to write the day first (as in the UK), 1/12/27 is read as 1 December.

The category field lists the categories you've used; Up and Down Arrow go through them, or type a new one.

A transfer is entered once. The other account gets its side automatically, and each side clears on its own. Changing or deleting one side asks whether to change the other side too.


== Bills and income ==

Press B for Bills and income: one list of your bills, paychecks and other income, and repeating transfers, soonest first. Each row gives the name, amount, when it's next due or expected, its status, the account, how often it repeats, and the last payment. Escape goes back to Home.

N adds one. The form asks for:
Kind: bill, income, or transfer (money moved between your own accounts, such as to savings each payday).
Name and amount. If the amount changes each time, check "The amount changes each time" and type an estimate, or press "Suggest from recent payments" to use the average of your last few payments.
The account it's paid from, paid into, or moved from and to.
Category (optional).
How often it repeats: every week, every two weeks, twice a month, every month, every year, or another schedule (every so many days, weeks or months). For monthly and yearly items, "Use the first day of the month" sets the next date to the 1st. If that 1st is only 10 days away or less, Money Grove checks: start then, or start the time after instead. That catches the case where you've just paid this month's, such as making a repeat from a transaction you entered today. When the repeat comes from a transaction, starting the time after is chosen to begin with. Twice-a-month items can use the last day of the month for their second date. When a new item's date has already passed, Money Grove asks whether that one was paid (or came in), and if so moves on to the next date.
The next date it's due. This is the payment P will mark paid; see "The next date is the one P pays" at the end of this section.
What to do if that date falls on a weekend or a bank holiday: leave it where it falls, or move it to the business day before, the business day after, or the nearest business day. For a weekend that means the Friday before, the Monday after, or Saturday to Friday and Sunday to Monday. A business day is a weekday that isn't a bank holiday.

US bank holidays are the days the Federal Reserve is closed: New Year's Day, Martin Luther King Jr. Day, Presidents Day, Memorial Day, Juneteenth, Independence Day, Labor Day, Columbus Day, Veterans Day, Thanksgiving and Christmas Day. One that falls on a Sunday is kept on the Monday; one on a Saturday doesn't close banks the Friday. So a paycheck due on Christmas, set to move to the business day before, is expected on Christmas Eve, and Needs attention says it was moved for Christmas Day. To turn this off (for example outside the United States), clear "Treat US bank holidays like weekends for bills and income" in Settings, on the Budget tab. It starts on when Windows is set to the United States.
Whether it can show up early: no (it comes on its date), or up to 1, 2 or 3 weekdays early. Some banks pay up to two days early, and some bills come out before their due date. It counts back from the date after any weekend or holiday move, skipping weekends and bank holidays: a paycheck due on a Saturday that moves to Friday, and can come 2 days early, could arrive from Wednesday. From that earliest day it goes on Needs attention ("could arrive early, any day now"), and importing a statement matches it anywhere from the earliest day through its date. When looking ahead for a possible overdraw, a bill that can come early is counted from the earliest day it could come out, and income only from its due date, since arriving early isn't promised.
How many days ahead to remind you (3 to start with).
Autopay, for bills the bank or company takes by itself.

Enter changes the selected one. If you change the amount or the next date, Money Grove asks whether that's for this time only or from now on.

P marks it paid (or received). It's added to the account as a transaction waiting to clear, and the next date moves on. For a bill whose amount changes, a small window asks only for the amount, already filled in with the estimate; Enter accepts it. Paying a bill uses the same overdraw warning as entering a transaction.
Pressing P again takes the payment back, as long as it hasn't cleared and the next one isn't due yet. After that, P pays the next one.
Space marks the bill's last payment cleared, or not cleared, the same as Space on an account screen.
K skips it this time, and L moves this time to another date. Neither changes the rest of the schedule.
Bills, Pause or resume pauses one; when it resumes, dates that went by while it was paused are skipped.
Delete ends it. Payments already made stay in your accounts, and Ctrl+Z brings it back.

You can also press P, K or L on a bill in the Needs attention list on Home.

When you add a transaction, the last field asks whether it happens just once or repeats. If it repeats, the transaction is saved and the bill form opens next, titled "How Netflix repeats" (with the transaction's name), already filled in from the transaction and starting at how often it happens. Check how often and the next date, then Save; Cancel keeps the transaction without making it repeat.

Changing a transaction (Enter on it) has a Repeats button (Alt+R) when it belongs to a bill, income or repeating transfer, such as a monthly credit card payment. It saves the transaction, then opens how it repeats: how often, the next date and the usual amount, for the times still to come. On a transaction that doesn't repeat, the button is Make it repeat, and sets one up from it. The same settings are on the Bills screen (B, then Enter on it). Transactions, Make it repeat does the same for a transaction you entered earlier.

=== The next date is the one P pays ===

The date in "The next date it's due" is the payment Money Grove is waiting for. When you press P, that's the one it marks paid, and the next date moves on by one. So set the next date to the first payment you haven't recorded yet.

Which date to use:
- If you still need to pay this month's (it's due, or the bill has come), use this month's due date. Press P when you pay it, and the next date moves on to next month.
- If this month's is already paid, and you don't need it in your account, use next month's due date. Don't press P until you pay next month's.

For example, with a bill due on the 1st of each month: you've just paid January's, so put January 1 as the next date and press P. The next date becomes February 1. If you put February 1 and press P, Money Grove counts February's as paid and moves on to March 1.

=== "Is that the one you want it to start with?" ===

This question only comes up when "Use the first day of the month" is checked and that 1st is 10 days away or less. "Yes, start on" keeps that 1st as the next date, so it's the one P pays: choose it if you still need to pay that one. "No, start on ... instead" moves on to the 1st after it, for when that one is already taken care of.

== Needs attention ==

The Needs attention list on Home is in this order:
1. Possible overdraws: an account already below its safety buffer, or bills and transfers in the next few days (2 unless you chose otherwise) that would take it below. Income you're expecting isn't counted until it arrives, so a late paycheck can't catch you out.
2. Bills and income by date. Bills appear 3 days before they're due (you can change this for each bill); one that's past its due date is called "not yet paid". Autopay bills stay on the list until you mark them paid. Income appears on the day it's expected, and stays until you mark it received.
3. Baskets over plan this month, imported lines waiting for you to choose which entry they are, and the end-of-month leftovers.
4. Transactions waiting to clear.

Until you add a bill, a note says you can add bills whenever you're ready. Delete on the note dismisses it for good.


== Baskets ==

Press F for Baskets. Each category is a basket. Baskets are the same thing as envelopes, for people who know the envelope method.

Baskets, Budgeting style chooses how the screen works. You can also choose it in setup, or decide later.
- Baskets: when money comes in, put it in baskets for what it's for. Spending takes it out, and spent money is gone until more comes in. The first row says how much money isn't in a basket yet: your everyday money (checking, cash and credit cards) less what every basket shows as left. A basket below zero counts too, because that spending already came out of what you have. Each basket shows its usual amount, carried in from last month, put in, came in, moved, spent and left, and a note saying how much is ripening.
- Spending limits: give each category a limit for the month. Each shows the limit, spent and left.
- Tracking only: just what was spent in each category.
Switching never deletes anything; it only changes how the same information is shown.

In the baskets style, Enter sets the selected basket's usual amount: what it's filled back up to. Setting it doesn't put money in. Money goes into baskets only when you put it there, so a new month never refills a basket by itself; what's left in a basket stays there until it's spent or moved. If you uncheck "What's left stays in the basket", what's left goes back to money not in a basket at the end of each month instead, ready to put somewhere again.

When income comes in to checking or cash (entered by hand, marked received with P, or imported), Money Grove asks what to do with it:
- Fill baskets back up to their usual amounts (chosen to start with). A list says what each basket would get, such as "Rent: $500.00, which fills it" or "Groceries: $300.00 of the $400.00 it needs", and what's left over.
- Choose how much goes in each basket. Each basket has a box, filled in with what it would get; change any of them, or leave one empty for nothing.
- Leave it out of baskets for now. It stays in your pond as money not in a basket. Not now does the same.
It doesn't ask for transfers between your accounts, refunds (they go back to their basket), money into savings, or income you've given a basket's category, since that already goes into its basket. When a statement brings in several deposits, it asks once for all of them.

Baskets, Fill baskets (Ctrl+Shift+F) asks the same thing any time, for money that isn't in a basket.

Ripening: each month, every basket is promised its usual amount, less anything it carried in. Money that's promised but not in the basket yet is ripening fruit, still on the tree. It isn't counted as money you have, so it never causes an overdraw warning and a basket isn't called over plan just because its money hasn't come in yet. When money really is there, it's picked into the baskets in your fill order: the first choice when income comes in becomes "Pick ripe fruit into baskets", and only what's still promised for the month goes in. The first row of the Baskets screen says how much is ripening in all, and each basket's note says how much of it is still ripening, such as "Groceries: $150 in the basket, $250 ripening". Income expected for a basket, like someone's share of the rent, isn't part of what ripens, since it isn't yours to set aside.

Filling baskets keeps your safety buffer: only money above the buffers of your checking and cash accounts is ready to go in baskets. Uncleared transactions count; ones dated later don't.

When spending goes past what's in a basket:
- First, money that isn't in a basket (above your safety buffer) is moved in to cover it, and Money Grove says so. Settings, Budget, "First move in money that isn't in a basket" turns this off.
- If that isn't enough, the rest comes out of the basket's ripening money, so less is left to ripen. Money Grove says how much is still ripening. Or, with Settings, Budget, "Spending past what's in a basket" set to "Call the basket short", the basket is short, and covering shortfalls works as below.

Settings, Budget, "When money for a basket isn't here yet" turns ripening off: "Put money in baskets right away, only what's there" fills baskets back up to their usual amounts with whatever money is there, as before.

Baskets are filled in order until the money runs out. On the Baskets screen, which lists them in that order, Ctrl+Shift+Up and Ctrl+Shift+Down move the basket you're on, so rent can come before groceries, and Money Grove says where it is now, such as "Rent is now filled 1st of 5". Ctrl+Z undoes a move. Deleting an income also takes back what it put in baskets.

M moves money from one basket to another for the month showing. Page Up and Page Down go to the previous or next month.

In the spending limits style, Enter sets the limit for the month instead. It continues month after month until you change it, and leftover rolls over unless you uncheck "Unspent money rolls over".

Updating from a version before 1.9: whatever your baskets held keeps its place, including this month's amounts, which had already gone in on the 1st. From next month on, they fill only when you put money in.

When a basket goes over plan, it appears in Needs attention, and saying a transaction is saved also says the basket is over. Enter on an over-plan basket offers to move money in from another basket, to put in money that isn't in a basket, or to change its usual amount.

Income you give a basket's category goes into that basket: it shows in the Came in column and adds to what's left. A refund lowers the basket's spending instead. Income set up under Bills and income with a basket's category, such as someone's share of the rent, isn't in the basket until it arrives, but it keeps the basket from being called over plan or covered from another basket while it's on its way. (In the spending limits style it counts from the start of the month it's expected in; the Came in column says how much is still expected.) Mark the income received with P when it arrives, and it moves from expected to came in.

Covering shortfalls: in the baskets style, when a payment leaves a basket below zero (say rent, after your share from someone else came in), Money Grove moves the rest in from your covering basket and tells you, for example "rent: $392.45 moved from expenses to cover it." The first time, it asks which basket covers shortfalls. Baskets, Cover shortfalls from changes that basket or turns this off. Baskets, Cover short baskets now covers every basket that's below zero in the month showing. If the covering basket runs out, Money Grove moves what it has and says how much is still short. Ctrl+Z undoes a cover. The Moved column on the Baskets screen shows money moved in (with a plus) or out (with a minus).

Baskets, Categories adds, renames, merges and hides categories. Write "Parent: Child", like "Food: Groceries", for a subcategory; spending in a subcategory counts toward its parent's basket. A category marked as income isn't a basket.


== Goals ==

Press G for Goals, and N for a new goal. There are four kinds: saving up for something, paying off a debt, an emergency fund, and an upcoming bill. Each can have a target amount and a date.

A goal lives in an account. It can use the whole account, or several goals can share one savings account. When money goes into or out of a savings account with shared goals, Money Grove asks which goal it's for. The rest is listed as "not in a goal". M moves money between goals in the same account; no money leaves the account. A debt goal follows what you still owe on the card or loan.

When a goal is reached, a short sound plays and Money Grove says so.

X opens the goal calculator. It works out how long reaching an amount will take at a monthly amount, or how much to save each month to reach it in a number of months, with optional yearly interest.

When you add a bill that comes yearly, or less often than monthly, Money Grove offers to save for it as a goal. When you mark that bill paid, it offers to bring the saved money over to the bill's account first, and the goal then starts over for the next one.


== Importing statements ==

Transactions, Import statement (Ctrl+I) reads a statement from your bank: a PDF statement, or a CSV, OFX, QFX or QIF file downloaded from its website. It also reads data files from APH's Money Talks (see below). Money Grove tells which kind it is from what's inside. It goes into the account showing, or the account selected on Home; otherwise Money Grove asks which account. The file is read on your own computer and never changed.

The review comes first. It says what period the statement covers, how many transactions it has, the money in and out, and whether it adds up from its starting balance to its ending balance. Money Grove works out by itself how to read the file: which way amounts without a plus or minus sign go (the way that makes the statement add up), and whether dates like 03/04 are month first or day first. There are no settings to fill in. If something in the list came out wrong, choose "Something's wrong" and pick what, in plain words: money in and money out are the wrong way round; the day and month are swapped; or, for a CSV file, things are mixed up, such as an amount where the description should be. The list is read again straight away, and the answer is remembered for that account.

Then a list has one line per transaction, saying what will happen to it:
- Matches your entry: something you entered with the same amount within a few days. It's marked cleared.
- Marks your bill paid (or income received): a bill or income you set up, due around then.
- Transfer to or from another of your accounts, such as "To Savings". This only happens when that other account had already started by the line's date; otherwise the line comes in as an ordinary transaction, so the other account's balance isn't thrown off.
- New: added, with the category you used for that payee before, if any.
- From before the account's starting date: left out to start with, because the starting balance already counts it.
- More than one of your entries could be this: Needs attention will ask you which, rather than guessing.
Space checks or unchecks a line; checked lines are imported. Pending lines come in but aren't marked cleared.

After importing, Money Grove says what happened and whether the account matches the statement's ending balance. Importing the same statement again skips everything that came in before. Ctrl+Z undoes the whole import.

CSV files: a CSV file is a table, and every bank puts things in different columns. Money Grove works out which column is which by itself, from the headings and what's in them. When the headings say plainly which is the date, the description and the amount, it asks nothing. When it's less sure (some banks, such as Wells Fargo, leave the headings out), it reads you the first transaction as it understood it, such as "Friday, October 2, 2026, GREEN MOUNTAIN GROCERY, $45.20 money out. Is that right?" Yes goes on to the review. Only if you say No does a form ask which column holds the date, the description, the amount and so on; each choice is one of the file's columns with its heading and an example, and Money Grove's guesses are already chosen. Whatever is decided is saved for the account. Semicolons, tabs, dates written day first and amounts with a comma for cents are all understood.

OFX and QFX files include the bank's own id for each transaction, so nothing can come in twice. QIF files can carry categories, which new transactions use, and transfers like [Savings], which go to the account with that name.

Money Talks files (.mtf), from APH's Money Talks. In setup, when it asks how to add your first account, choose "Bring it in from a Money Talks file" to start from one; setup also offers it for further accounts. Afterwards, Ctrl+I imports one at any time, even before you have any accounts. A Money Talks file holds one whole account, so Money Grove asks whether to add it as a new account or bring its transactions into one you already have. For a new account, a form shows what came from the file to check first: the name (from the file name), the starting balance, the date of its first transaction, and Money Talks' minimum balance as the safety buffer. Categories like bill:dental come across as "bill: dental". Money Talks keeps a word such as bill or deposit in its number field; that goes at the start of the memo. Anything not cleared in Money Talks comes in not cleared. The account number in the file is never kept. A Money Talks file has no separate ending balance, so the review says where its transactions bring the account instead. As with every import, you review everything first, and Ctrl+Z undoes the whole import, including a new account it added.

Scanned statements (pictures of text) can't be read yet.


== Pictures ==

Ctrl+Alt+P (Pictures, Quick picture settings) opens a small window with just the picture settings. Each change shows straight away; Close keeps it and Cancel or Escape puts everything back.

Pictures are for sighted users. They sit beside the words and never replace them; everything in them is also in the words.

- Each everyday account (checking or cash) is a pond. The water rises and falls with the balance against its highest lately, and never runs dry. The bird's nest sits on the bank of the first pond.
- Savings, accounts with a goal, and any account you mark as growing are trees. A tree grows through four stages: seed, sprout, small tree and full tree. With a goal, it follows the goal: a sprout at 25 percent, a small tree at 60, a full tree when the goal is reached. Without one, it follows milestones above the starting balance: $100, $500 and $1,500 to start with (more for a large starting balance), which you can change. A tree never goes back a stage when money goes out; fruit comes with money in and is picked when money goes out.
- Baskets show where this month's money went, up to four, with fruit for how much.
- Ctrl+S: the bird hops down into its nest, and "Saved" shows for a moment. If a save doesn't work, a twig comes loose from the nest, the bird waits beside it, and "Not saved" stays under the nest until saving works again.
- When money goes out, the bird carries fruit to its basket. For a transfer, it carries one drop of water between the accounts, whatever the amount. When money comes in, it brings fruit home.
- Transactions and bills have one small picture beside them, chosen from their name and category: for example a grocery cart for Kroger, a pill bottle for Walgreens, a paw print for Chewy, a building with columns for SSI. When nothing fits, a transaction shows money in or money out, and a bill shows a bill. Transfers show the transfer arrows, and refunds an arrow curving back.
- To choose a picture yourself, open the transaction or bill (pictures must be on) and type what it's for in "Picture, type what it's for", such as dog food, Netflix, SNAP or dentist. Press Enter or Tab: Money Grove picks the closest picture and says which, such as "Picked: a paw print." Or choose from the Picture list, whose first choice, "Chosen from the name", says which picture the name gives right now. Every picture has words, so you always know what's there.
- The pictures: house (rent), electric plug, flame (heating gas), water faucet, trash can, cell phone, computer (internet), TV (streaming), music note, open book, game controller, grocery cart, card with a stalk of wheat (EBT and SNAP), fork and knife (eating out), coffee cup, soap bottle (household), washing machine (laundry), shirt (clothes), scissors (hair), pill bottle (pharmacy), stethoscope (doctor), tooth (dental), shield (insurance), car, gas pump, bus, taxi (Uber and Lyft), airplane (travel), wrench (repairs), paw print (pets), baby bottle, graduation cap (school), gift, heart (giving), dumbbell (gym), envelope (mail), calculator (taxes), percent sign (fees), credit card, stairs going down (debt, for paying it off a step at a time), receipt (general expenses), bill, paycheck, building with columns and a check (SSI, SSDI and other benefits), coin pouch (allowance), piggy bank (savings), stack of coins (cash), and an arrow curving back (refunds). Each answers to several words: EBT also to food stamps and SNAP; SSI to SSDI, Social Security and benefits; debt to loan, student loan and payment plan; the stethoscope to doctor, copay and hospital; allowance to pocket money; and so on.
- On an account screen, each transaction's picture has two signs beside it. A circular arrow means it came from a bill, income or repeating transfer (marked paid with P, matched when importing, or made into a repeat); one-time transactions leave that space empty. Then a water drop: filled once the transaction has cleared, an empty outline until it does, like the water drop sound. With Speak pictures on, the Type column says how often it repeats, such as "Money out, repeats monthly" or "Money in, repeats every two weeks" (and "paused" when it is). The Status column already says Cleared or Not cleared.
- Bills and income: each has its picture, then a bell when it's due soon, due today, could come any day, or isn't paid yet, or pause bars when it's paused. The Status column says the same in words.
- Baskets: each basket has a picture that fits its name (a grocery cart for Groceries, a house for Rent), or a woven basket when nothing fits. Beside it, a little basket holds three fruit when it's full, two when it's more than half full, one when there's a little left, and none when it's empty, against its usual amount or limit. With Speak pictures on, the Note column says so, such as "a grocery cart, basket more than half full". "Not in a basket yet" has a stack of coins.
- Goals: each goal has a picture: an umbrella for an emergency fund, the stairs for paying down debt (a sprout once it's paid off), the bill's own picture for a yearly bill, or one that fits its name (an airplane for Vacation), otherwise a piggy bank. Beside it, its stage, like a tree's: a seed, a sprout at 25 percent, a small tree at 60, and a full tree with fruit when it's reached. With Speak pictures on, the Percent column adds the stage, such as "40 percent, a sprout".
- Each account on Home has a small picture too: a pond for checking, a tree for what grows, coins for cash, and a card for a credit card.
- A credit card that isn't growing a tree (paying a card down with a goal makes it a tree) is drawn as a card under the ponds, with how much is owed. While money is owed, stairs going down stand beside it, for paying it off a step at a time. Its line on Home says so too, while Speak pictures is on.
- A loan is drawn the same way, with a loan paper (a page with a dollar sign) instead of a card.
- Paid off: when a card or loan that owed money owes nothing, its stairs are replaced by a sprout, and it says "paid off". The goal reached sound plays at that moment, with "Visa is paid off" (and, with picture words on, that the bird planted a sprout where the stairs were). For a loan it plays whenever it's paid off. For a card it plays only when the card had carried a balance for more than a month, so paying a card in full each month stays quiet. If you had a payoff goal for that account, its own goal reached message plays instead, once.

Everything in the pictures is also said in words, while Speak pictures is on. An everyday account's line on Home says its pond and how full it is: full, mostly full, about half full, or low (the level follows the balance against the highest it's been in the last eight weeks, and never runs dry). A savings account's line says its tree's stage. When money moves, Money Grove says what the bird did: carried fruit to a basket, carried a drop of water from one account to another, or brought fruit home to an account, using the bird's name if you gave it one. Press W (Pictures, Describe the picture) to hear the whole picture: each pond and tree, the bird and its nest, and this month's baskets with how much went into each.

When a tree grows a stage, a leaf rustle plays, and with Speak pictures on, Money Grove says so. If a goal is reached at the same moment, both sounds play, one after the other, then the words. With pictures on, an account's line on Home includes its tree's stage, such as "sprout, $420.00 of $1,000.00".

The Pictures menu: Show pictures (off gives a plain view with words only); Speak pictures (off: the stage isn't added to what's read); Motion (off: the bird just appears where it's going); The bird; Bird's name; Trees as numbers only; Show account as a tree (for the account selected on Home or showing); Tree milestones; and Savings trees grow from the starting balance (instead of fixed milestones: a tenth, half, and all of the starting balance again). For low vision: the pictures and their words grow with your Windows text size and display scaling, and Pictures, Larger pictures doubles them; the picture panel scrolls when they're taller than the window. Every shape is drawn with a dark outline and stands out from the background by at least 3 to 1. The bird flies slowly and, when it lands, shows where the money went in large type for a moment. Pictures follow Windows high contrast, using only the system's colors.

Dark colors: dark backgrounds with light text, for the whole program, including the title bar, menus, lists, buttons and the pictures. By default Money Grove follows Windows: when Windows is set to dark for apps (Settings, Personalization, Colors, "Choose your mode"), Money Grove is dark too, and it changes as soon as Windows does. Pictures, Dark colors chooses Follow Windows, Always or Never. Text stands out from the dark background by well over 7 to 1, and the button with focus has a thick bright blue outline. A Windows high contrast theme always comes first. Windows' own message boxes and the file picker follow Windows, not this setting.


== Reports ==

Press R for Reports. The first choice is the report, the second the period: this month, last month, this year, last year, all time, or dates you choose (two date fields appear for those). Finding transactions adds a box for what to look for.

The reports:
- Money in and out: for one month, by account; for longer, month by month; with a total. Transfers between your own accounts aren't counted, and refunds lower spending.
- Spending by category: each category, its share, and the same figure for the period before, with how much more or less. Subcategories count in their parent.
- Balances over time: each account and all of them together, weekly for a month or two, monthly beyond that.
- Bills and income, paid and coming up: what was paid in the period, then everything due in the next 30 days.
- Goal progress: saved, target, percent, the date you chose, and how much each month would reach it by then.
- Find transactions: by payee, memo, category, account or amount.

Each report is a table with column headings, so screen reader table commands work. Tab to the table; S speaks the report's main point in a sentence or two. Comparisons only say more or less. The Reports menu saves a report as a web page (a real table, which also prints well) or a CSV file, prints it, and turns on "Speak summary automatically" for anyone who wants summaries without pressing S.


== Leftovers at the end of the month ==

On the last day of the month, Needs attention on Home has an item for that month's leftovers. It stays until you answer it, skip it with Delete, or your first income of the new month arrives. Press Enter on it to open the offer. Goals, Leftovers at the end of the month opens it any time; before the month ends it shows what's left over so far.

The offer has two parts, each with its own choice:
- Money free to move in your main account: the balance (counting what hasn't cleared) above your safety buffer, after keeping enough for bills due before your next income (or the next 30 days if no income is set up), money in your baskets, and goals kept in that account. Money saved because bills came in under their estimates is said separately. If that saving is no longer in the account, Money Grove says so and offers only what's there.
- In the baskets style, what's left in each basket that rolls over. You check which baskets to move from; all are checked to start with.

For each part you choose Keep it where it is (chosen to start with, so nothing moves unless you choose), Put it toward a goal, or Move it to savings, then the goal or savings account. Money for a goal in another account is moved there as a transfer, marked for that goal; for a goal kept in the same account, it's just set aside for the goal. Ask me later closes the offer without changing anything. Ctrl+Z undoes everything the offer did.


== The overdraw warning ==

Before saving anything that would take an account below its safety buffer, Money Grove says so plainly and asks what to do. It counts transactions that haven't cleared yet, and says so when one of them is the reason. For a credit card it measures your available credit instead.

The choices are always the same, in the same order, with "Change the amount" chosen to start with:
Go ahead and save it.
Change the amount.
Move money from another account first. This opens a transfer for the amount you're short, then brings you back to what you were entering.
Wait, don't save it now.

Escape at the warning takes you back to the form with nothing lost.

The safety buffer is the lowest you'd like the balance to go. At 0, you're told before any overdraw. A higher amount gives an early heads-up. A negative amount matches a grace amount your bank allows. You can change it for each account with Accounts, Edit account.

Changing an account: Alt+Enter, or Accounts, Edit account, changes the account you're on, on Home or its own screen: its name, type, starting balance and date, safety buffer, and for a credit card its limit. Anything you skipped when you added it can be filled in later.

Interest on credit cards and loans: part of a payment can go to interest. When you pay a card or loan (money in on the card or loan, a move from checking to it, or marking a payment to it paid with P), there's a box, "Of that, interest (optional)", right after the amount. It starts empty. If you pay $250 and type 50 for interest, the full $250 still comes out of checking. On the card, Money Grove records the $250 payment and a $50 "Interest charge" in the Interest category, so reports show what interest costs you, and what you owe goes down $200: $2,490 owed becomes $2,290. Money Grove says how the payment split: "Of your $250.00 payment, $50.00 went to interest and $200.00 to what you owe," and what's owed now. The interest stays with its payment: change the payment and the box shows its interest to change or empty, and delete the payment and its interest goes too. When you import a statement that lists the interest on its own line (such as "INTEREST CHARGE ON PURCHASES" or "FINANCE CHARGE"), it's matched to the interest you typed, up to about 45 days apart, so it isn't counted twice. A card or loan can also have a yearly interest rate (such as 24.99, from your statement), or the interest it charges each month when that's about the same (such as 50); both are optional and can be added later with Alt+Enter. When one is set, Money Grove fills in the interest box for you with its estimate, so interest isn't forgotten: the monthly amount you gave, or what you owe before the payment times the rate, divided by 12 (24% a year on $2,400 owed is $48). It's filled in for the first payment each month only, and you can change it to match your statement or clear it. Without a rate or monthly amount, the box starts empty, and its description suggests adding the rate. When you add a new card or loan without either, Money Grove gently reminds you once, explaining that the rate is on the statement (usually called the APR or purchase rate) and that with it, interest is filled in for you. Choose "Add the rate now" to go straight to the rate box, or "Not now" to add the account as it is. Card companies work interest out day by day, so the estimate is usually close but not exact; when you import a statement, its interest line replaces the estimate with the real amount instead of being added on top, and the import list says so, such as "changes it from $48.00 to the statement's $47.12".


== Your files ==

Opening a budget from an earlier version of Money Grove updates it to the new format. A backup copy of it as it was is made first, in the Backups folder, and Money Grove says so.


Your budget is one file ending in .moneygrove, in the folder you chose. It is plain readable text.
Every change is saved straight away.
Ctrl+S also makes a backup copy, and one is made each time Money Grove closes. Backups go in a Backups folder next to your budget. The newest 10 are kept.
File, Restore a backup lets you go back to one. It backs up your budget as it is first, so you can come back.
File, Open last budget at startup: when checked, your last budget opens by itself. It's off to start with.
Money Grove's own settings are kept in your Windows profile (AppData, Roaming, Money Grove), separate from your budget.


== Sounds ==

Money Grove plays gentle sounds alongside speech. Each is under a second, plays before Money Grove speaks and never over it, and only one plays at a time however many things happened. A sound plays before the screen reader has anything new to read: as you press OK or Save, while the window is still open, or before the list changes. So the screen reader reading the window or row that gets focus next can't talk over it. Everything a sound tells you is also spoken and shown, unless you choose otherwise (see When a sound plays, below).

The standard sounds:
When Money Grove opens: a short bird song.
Money in: a bright rising chime.
Money out: a soft cash register.
Transfer: one note up, one note down.
Transaction cleared: a soft water drop. It also plays when you save a transaction with "Cleared (the bank already shows it)" checked, just before the money sound.
Possible overdraw: a low, calm two-tone sound, when the overdraw warning appears, and when a budget opens with an account that could go below its buffer.
Bill coming due: a single soft bell, when a budget opens with a bill due.
Goal reached: a warm rising flourish. A tree grows: a gentle leaf rustle. The bird helper: a tiny chirp, when you try sounds.
Saved with Ctrl+S: the bird settling into its nest, a soft rustle of twigs and a small, low chirp. Saving after every change makes no sound; only Ctrl+S does.
Saving didn't work: a low knock and the bird's soft, questioning call, twice. It plays once when a save fails (Money Grove also says what went wrong), and not again until saving has worked.
Money goes into a basket: a soft pluck, when you fill baskets, put money in a basket that went over its plan, or move money between baskets.
The bird carries fruit to a basket: the same soft pluck plays right after the money out sound when you save money going out (not a transfer) or mark a bill paid.
A bill or repeating transfer is added: a soft paper tap, then two gentle bells going down. Income is added: the same tap, then two bells going up. Adding one only sets it up, so no money moves yet; the money in or money out sound plays when you mark it paid or received with P.

Help, Sound check shows whether all sounds are on, which sounds are switched off in Choose sounds, and what happened the last 20 times Money Grove tried to play a sound: played (and for how long), not played because it's switched off, or couldn't play, with the reason Windows gave. The report is also copied, so it can be pasted into a message when asking for help. In Choose sounds, each sound's checkbox says whether it plays when it happens; the Play button after it tries the sound either way.

Sounds, Alternate sounds for hearing difficulties switches to a second set told apart by rhythm and length instead of pitch, in a lower range: for example money in is three short taps, money out one long low tone, and a transfer a short sound followed by a long one. Saved is one long tone then a short one, and saving didn't work is short, long, short.

Ctrl+Alt+S (Sounds, Quick speech and sounds settings) opens a small window with just the sound and speech settings: sounds on, the alternate sounds, choose sounds, when a sound plays, speak pictures, and speak report summaries automatically. Each change works straight away, so you can hear it. Close keeps your changes; Cancel or Escape puts everything back.

When a sound plays (in Settings on the Sounds and speech tab, and in Ctrl+Alt+S) chooses how much is said with a sound:
- Say everything (to start with).
- Leave out words the sound already says. For example, adding a transaction plays the cash register and says only "Checking total balance $750.00", leaving out "Added". Balances, dates and amounts are still said.
- Sound only, no words. T, C and A still say your balances whenever you like.
This covers adding a transaction, clearing one, marking a bill or income paid or received, and saving with Ctrl+S. Warnings, questions, and a save that didn't work are always said. When sounds are off, or that one sound is turned off, everything is said, so nothing is ever silent.

Sounds, Sounds on turns every sound off or on. Sounds, Choose sounds lets you try each sound with its Play button and turn each one on or off. After each sound's Play button is its volume, from 10 to 300 percent (100 percent is as the sound was made). Changing a volume plays the sound at the new volume, so you can hear the difference; Save keeps it. Each sound keeps its own volume, in both the standard and alternate sets.

The sounds are all made by Money Grove itself (sounds/make_sounds.py in the source), so there are no outside recordings.


== Speech ==

With JAWS, Money Grove speaks through JAWS directly. With NVDA or Narrator, it uses the standard Windows announcement that screen readers read. Every message also appears in the line at the bottom of the window, so nothing is speech only. That line is not in the Tab order. With JAWS, the Say Bottom Line of Window command (Insert+Page Down) reads it.

Money Grove's own voice: for when a screen reader stops working (or isn't there), Money Grove can speak for itself with a Windows voice. It then reads everything in its windows the way a screen reader would: the window that opens and the question or message in it, the field you move to with its name, kind, value and help, the row you arrow to (all its columns and where it is in the list), choices and check boxes as they change, the letters you type and delete, the letter or line you move to in a text box, and the menus. Its own messages (balances, saved, warnings) are spoken too, and messages that would be Windows message boxes become Money Grove windows it can read.
- Ctrl+Alt+V turns Money Grove's own voice on or off, from anywhere, even in the middle of a form, so nothing you were entering is lost. It's also Speak, Speak with Money Grove's own voice. It doesn't silence your screen reader: Money Grove never mutes or controls it, so a crash can never leave your screen reader silent.
- Ctrl stops the voice. Ctrl+Alt+F (Speak, Say where I am) says the window and the field or row you're on.
- Settings, Sounds and speech, Speak with: My screen reader (the default), Money Grove's own voice, or Money Grove's own voice when no screen reader is running. With the last one, Money Grove checks every couple of seconds: if JAWS, NVDA or Narrator stops running it starts speaking for itself, and when one comes back it hands back. (A screen reader that's still running but stuck doesn't count as stopped; Ctrl+Alt+V covers that.)
- On the same tab: Voice (any Windows voice on the computer, the classic ones and the newer ones Narrator uses), Backup voice, Voice speed, Voice volume, and Try the voice.
- Backup voice: the voice Money Grove switches to when yours can't speak: an online voice while the internet is down (Money Grove checks every half minute), a voice that fails, or one that's been removed. It plays a sound and says once that it's using the backup voice and why (a soft glide down), and another when your voice is back (a soft glide up and a small bell), so you notice even if the words get cut off by Ctrl or typing. For an online voice, it notices the internet going down or coming back within about half a minute, without waiting for something to be said. Both sounds are in Choose sounds. An offline voice, such as Microsoft David or Zira, is the safest backup.
- If your screen reader is still talking while Money Grove's own voice is on, you'll hear both. Mute or unload the screen reader yourself if you want only Money Grove's voice, and press Ctrl+Alt+V to turn Money Grove's voice off once the screen reader is working again.
- The more natural Microsoft voices (Aria, Jenny, Guy, and the Edge voices such as Ava) are kept for Narrator and Edge by Microsoft, so they don't appear in the Voice list by themselves. A free add-on, NaturalVoiceSAPIAdapter (on GitHub, from gexgd0419), makes them available to programs like Money Grove; once it's installed they appear in the list. It isn't part of Money Grove: its own author calls it more of a hack than a proper solution that can stop working after a Windows update, and warns that the newest Narrator natural voices on Windows 11 don't work with it and can upset Narrator. Its Edge voices need the internet (they have "Online" in their names), so set an offline backup voice if you use one.

Money Grove uses only standard Windows controls, so screen reader list, menu and dialog commands work as usual.


== Settings ==

File, Settings (Ctrl+Shift+S) holds every setting in one window, in tabs. Ctrl+Tab and Ctrl+Shift+Tab move between tabs; Tab moves through a tab's settings. Each setting has a short description that your screen reader reads with it. Nothing changes until you choose Save. Settings for the open budget are saved in the budget, and Ctrl+Z undoes them in one step; the rest are for Money Grove itself.

Accounts (shown when a budget is open): the balance spoken when the budget opens (each account then the all accounts total, only the all accounts total, or one main account); the main account; how many days ahead to look for a possible overdraw (2 to 7); and whether income that's expected in those days counts.
Budget (shown when a budget is open): budgeting style; which basket covers shortfalls, in the baskets style; ripening or putting money in right away, what happens when spending goes past what's in a basket, and whether money that isn't in a basket covers it first; how many days ahead new bills remind you; whether to offer saving for yearly bills as a goal; whether US bank holidays count like weekends for bills and income; and how savings trees with no goal grow.
Starting and reports: open the last budget at startup; speak a report's summary as soon as it opens; allow more than one copy of Money Grove to run at once.
Sounds and speech: sounds on; the alternate sounds for hearing difficulties; choose which sounds play (and try each one); when a sound plays, how much is said with it; speak pictures.
Pictures: show pictures, larger pictures, dark colors, motion, the bird, the bird's name, trees as numbers only.
Files: the budget folder, where new budgets are saved and Open budget looks first.

The menu items that change settings, such as those in the Pictures and Sounds menus, still work as before.

For a quick change without opening all of Settings: Ctrl+Alt+S for speech and sounds, and Ctrl+Alt+P for pictures. These change things the moment you check a box or pick a choice, so you can hear or see the difference. Close keeps the changes; Cancel or Escape puts everything back the way it was.


== The View menu: order and columns ==

The View menu chooses how lists are laid out. Your choices are kept for every budget you open, and stay until you change them. The one in use has a check mark.

Transactions on an account screen can be sorted by date (newest first, to start with), payee (A to Z), amount (largest first, money in or out alike), category (A to Z, with no category last), or status (not cleared first). Within each, ties are newest first. Reverse transaction order (Ctrl+Shift+R) turns the order around: by date that means oldest first. Money Grove says the new order when you change it. The balance after each transaction is always worked out by date, whatever order the rows are in.

Accounts on the Home screen can be in my order (to start with, the order you added them), by name, by balance (largest first, so money owed on a card comes last), or by type (checking, savings, credit cards, then cash). Reverse account order turns that around. In my order, Ctrl+Shift+Up and Ctrl+Shift+Down move the account you're on up or down a place, and Money Grove says where it is now, such as "Savings moved to 1 of 3". Moving can be undone with Ctrl+Z. If accounts are sorted another way, moving one offers to switch back to my order first. My order is also the order the opening summary names your accounts in.

Columns (Ctrl+Shift+C) chooses the account screen's columns: payee, amount, type, date, status, category, memo and balance. Space shows or hides one; Move up and Move down, or Alt+Up and Alt+Down in the list, change the order. The first column is the one your screen reader reads first, so put the one you most want to hear at the top. Back to the default puts the usual columns back. Memo is new, and hidden to start with.


== Finding transactions ==

Transactions, Find transactions (Ctrl+F) looks through your transactions. Fill in any of these, and leave the rest empty:
Name, memo or category contains: part of a payee's name, a memo or a category, such as walmart or groceries. Capitals don't matter.
Date: a date on its own finds that one day. Fill in Through date as well for everything from the first date to the second. Through date on its own finds everything up to that date. Dates are typed the same way as anywhere else in Money Grove, including today and yesterday.
Amount: an amount, such as 42.17, finds exactly that amount, money in or out. A range, such as 10 to 20 or 10-20, finds anything in between.
Account: all accounts (to start with), or just one. It starts on the account you're in.

Enter (or the Search button) searches. Money Grove says how many it found and moves to the results, newest first. Enter on a result closes the window and goes to that transaction in its account. Every box that's filled in has to match, so walmart with an amount of 10 to 50 finds only Walmart payments between $10 and $50.

Reports also has a Find transactions report, which is handy for saving or printing what was found.


== Running more than one copy ==

If you open Money Grove while it's already open, it says so and asks what to do: go to the Money Grove that's already open (chosen to start with), or open another copy anyway. Cancel opens nothing. There's no need to run two copies, since one Money Grove can switch between budgets.

To let more than one copy run without being asked, turn on "Allow more than one copy of Money Grove to run at once" in Settings, on the Starting and reports tab. Don't open the same budget in two copies at once: each copy saves its own changes, so one could save over the other's.


== Version numbers ==

Versions go 0.1, 0.2 and so on up to 0.9, then 1.0, 1.1 up to 1.9, then 2.0, and so on. Help, What's new (F3) lists what changed in each version, and Help, About says which version you have.

To move to a new version, use Help, Check for updates (see "Updates" below), or run the new installer by hand; either way it replaces the program and leaves your budgets alone.


== Updates ==

Money Grove only goes online to look for updates, and only when you ask it to or you've turned on the check at opening.

Help, Check for updates looks for a newer version. If there is one, it says which version it is and what's new in it, and you choose Install now, Not now (ask me next time), or Skip this version. Skipped versions are still offered when you check from the Help menu yourself.

Install now downloads the installer, checks it against its published SHA-256 fingerprint (if it doesn't match, it's deleted and not run), saves and backs up your open budget, closes Money Grove, installs the new version, and opens Money Grove again. Your budgets, backups and settings are never changed. When it opens, it tells you which version you now have, and F3 shows what's new.

Help, Check for updates when Money Grove opens turns the check at opening on or off; it's off to start with. It's also in Settings. If you're offline, nothing happens.

Updates come from the Money Grove page on GitHub (github.com/LittleBird319/MoneyGrove, under Releases). If you'd rather not use updates, leave the check at opening off and don't choose Check for updates; Money Grove then never goes online.

Versions before 4.9 can't update themselves. Install 4.9 by hand once, and updates come from inside Money Grove after that.


== Adding an account ==

Accounts, Add account (Ctrl+Shift+A), or the "Add an account" line at the end of the accounts on Home. No need to run setup again. It asks how you'd like to add it:
Type in its name and balance: the account form, as in setup.
Bring it in from a statement or file: choose a PDF statement, or a CSV, OFX, QFX, QIF or Money Talks file. Money Grove reads it and fills in the account form for you to check: the name (from the file name; change it to whatever you like), the type, the starting balance and the date it starts. The starting balance is the statement's starting balance, or worked back from its ending balance (OFX and QFX files give that); the date is the date of the file's first transaction. Most CSV and QIF files don't say the balance at all. Then Money Grove says so, the form starts at $0.00, and you type what was in the account just before the first transaction. After the form, the usual import review lists every transaction; choose Import, and the account is added with them. Ctrl+Z undoes the whole thing.

Ctrl+I (Import statement) brings a file into an account you already have. When there are no accounts yet, it makes a new one from the file instead.


== Deleting an account ==

Accounts, Delete account removes an account for good: the account selected on Home or showing, or, if none is, the one you pick (closed accounts are listed too). It first says what goes with it, such as "Delete Old savings for good? This removes the account with its 42 transactions, 1 bill, income or repeating transfer and 1 goal", and the answer No is chosen to start with. Transfers between that account and others stay in the other accounts as ordinary transactions, named like "Transfer to Old savings", so their balances don't change. Ctrl+Z brings everything back until you close the budget.

Use Delete for an account added by mistake or a test. For an account you've really closed, such as an old bank account, use Close account instead: its history stays in your reports.


== Closing an account ==

Accounts, Close account. If there is money left, you choose: move it to another account, record it as withdrawn, or close anyway. If transactions haven't cleared, you choose to clear them or leave them. For each bill, income or transfer that uses the account, you choose to pause it (the first choice), move it to another account, or end it. A closed account's history is kept. Accounts, Closed accounts reopens it.


== What's coming ==

Stages 1 to 14 are done. Later stages, roughly in this order:
Changing keys.
Scanned PDF statements, when someone needs them.


== Credits ==

The sounds are real recordings. The robin's song and chirp, the bird's wings, the coin, the small bell, the wind chimes, the twig, the knock, the page and the leaves are from BigSoundBank.com, by Joseph Sardin, free and royalty-free. The cash register is "Cha Ching Register" by Muska666, and the water drop for clearing is "Water Drop" by Mike Koenig, both from SoundBible.com under the Creative Commons Attribution 3.0 license. The bird's water drop on a transfer is "Water Drop Low" by Mike Koenig, and its alternate is "Water Drop Sound High" by Mike Koenig, both from SoundBible.com, under the Creative Commons Attribution 3.0 license (creativecommons.org/licenses/by/3.0).


== Building from the source ==

Money Grove 5.0 is written in Rust, with wxDragon for its windows. The core (core folder) holds the budget, and its checks run with "cargo test". The app (app folder) is built for Windows: on Linux with MinGW-w64 and NSIS, run app/build.sh, which builds Money Grove.exe and the installer in app/out. The installer script is app/installer/MoneyGrove.nsi.


== Making a new version (for the creator) ==

Raise the version in app/Cargo.toml, add a section to What's new in help/Money Grove Help.html and to this README, and run app/build.sh. Publish the installer and update.json (Version, Notes, InstallerUrl and Sha256) on a new GitHub release marked Latest.
