using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Globalization;
using System.Linq;

namespace MoneyGrove
{
    /// <summary>
    /// Trees for growing accounts: savings, accounts with goals, and any account you mark as growing. A tree grows
    /// through four stages and never goes back one; fruit comes with money in and is picked when money goes out.
    /// </summary>
    public static class Trees
    {
        public const int Seed = 0, Sprout = 1, SmallTree = 2, FullTree = 3;

        public static bool IsEveryday(Account a) { return a.Type == AccountTypes.Checking || a.Type == AccountTypes.Cash; }

        static List<Goal> GrowingGoals(Budget b, Account a)
        {
            return b.Goals.Where(g => g.AccountId == a.Id && g.Kind != GoalKinds.Bill && g.Target > 0).ToList();
        }

        /// <summary>Savings, a growing account, or one with a goal (paying down a card counts) gets a tree.</summary>
        public static bool IsTree(Budget b, Account a)
        {
            if (a.Closed) return false;
            return a.Type == AccountTypes.Savings || a.Growing || GrowingGoals(b, a).Count > 0;
        }

        /// <summary>Everyday accounts that aren't trees are ponds.</summary>
        public static bool IsPond(Budget b, Account a) { return !a.Closed && IsEveryday(a) && !IsTree(b, a); }

        /// <summary>How far along: by the account's goals when it has any, otherwise by its milestones.</summary>
        public static decimal Progress(Budget b, Account a, out decimal of)
        {
            var goals = GrowingGoals(b, a);
            if (goals.Count > 0)
            {
                of = goals.Sum(g => g.Target);
                return goals.Sum(g => Math.Max(0, Goals.Saved(b, g)));
            }
            var m = Milestones(b, a);
            of = a.StartingBalance + m[2];
            return Ledger.Total(b, a);
        }

        /// <summary>The amounts above the starting balance at which the tree becomes a sprout, a small tree and a full tree.</summary>
        public static decimal[] Milestones(Budget b, Account a)
        {
            var parsed = Parse(a.TreeMilestones);
            if (parsed != null) return parsed;
            decimal start = Math.Max(0, a.StartingBalance);
            if (b.Settings.TreeGrowth == "growth" && start >= 100) return new[] { Nice(start * 0.10m), Nice(start * 0.50m), Nice(start) };
            return Suggested(start);
        }

        public static decimal[] Suggested(decimal start)
        {
            if (start >= 2000) return new[] { Nice(start * 0.05m), Nice(start * 0.20m), Nice(start * 0.50m) };
            return new[] { 100m, 500m, 1500m };
        }

        static decimal Nice(decimal v) { return Math.Max(10, Math.Round(v / 10m) * 10m); }

        public static decimal[] Parse(string s)
        {
            if (string.IsNullOrWhiteSpace(s)) return null;
            var parts = s.Split(';');
            if (parts.Length != 3) return null;
            var v = new decimal[3];
            for (int i = 0; i < 3; i++) if (!decimal.TryParse(parts[i], NumberStyles.Number, CultureInfo.InvariantCulture, out v[i]) || v[i] <= 0) return null;
            return v[0] < v[1] && v[1] < v[2] ? v : null;
        }

        public static string Format(decimal[] m) { return string.Join(";", m.Select(x => x.ToString("0.##", CultureInfo.InvariantCulture))); }

        /// <summary>The stage the money says, before the never-go-back rule.</summary>
        public static int StageNow(Budget b, Account a)
        {
            var goals = GrowingGoals(b, a);
            if (goals.Count > 0)
            {
                decimal of;
                decimal saved = Progress(b, a, out of);
                decimal pct = of <= 0 ? 0 : saved * 100 / of;
                return pct >= 100 ? FullTree : pct >= 60 ? SmallTree : pct >= 25 ? Sprout : Seed;
            }
            var m = Milestones(b, a);
            decimal grown = Ledger.Total(b, a) - a.StartingBalance;
            return grown >= m[2] ? FullTree : grown >= m[1] ? SmallTree : grown >= m[0] ? Sprout : Seed;
        }

        public static int Stage(Budget b, Account a) { return Math.Max(a.TreeStage, StageNow(b, a)); }

        /// <summary>Raises each tree to the stage it has reached. Returns the accounts that grew a stage.</summary>
        public static List<Account> Update(Budget b)
        {
            var grew = new List<Account>();
            foreach (var a in b.Accounts.Where(x => IsTree(b, x)))
            {
                int now = StageNow(b, a);
                if (now > a.TreeStage) { a.TreeStage = now; grew.Add(a); }
            }
            return grew;
        }

        /// <summary>Fruit on the tree: money that came in this month, less what went out, one fruit each, up to six.</summary>
        public static int Fruit(Budget b, Account a)
        {
            string month = Baskets.ThisMonth;
            var ts = b.Transactions.Where(t => t.AccountId == a.Id && t.Date != null && t.Date.StartsWith(month, StringComparison.Ordinal)).ToList();
            return Math.Max(0, Math.Min(6, ts.Count(t => t.Amount > 0) - ts.Count(t => t.Amount < 0)));
        }

        public static string StageName(int stage) { return S.TreeStageName(stage); }

        /// <summary>What the screen reader says about the tree, such as "sprout, $340.00 of $1,000.00".</summary>
        /// <summary>How full a pond is drawn: the balance against the highest it's been in the last eight weeks (0 to 1).</summary>
        public static double PondFullness(Budget b, Account a)
        {
            decimal now = Ledger.Total(b, a);
            decimal high = Math.Max(1, Math.Max(now, Enumerable.Range(0, 9).Select(w => Reports.BalanceOn(b, a, Schedule.Today.AddDays(-7 * w))).Max()));
            return Math.Max(0, Math.Min(1, (double)(now / high)));
        }

        /// <summary>What a pond looks like, in words, such as "a pond, mostly full".</summary>
        public static string DescribePond(Budget b, Account a)
        {
            return IsPond(b, a) ? S.PondDescription(PondFullness(b, a)) : null;
        }

        public static string Describe(Budget b, Account a)
        {
            if (!IsTree(b, a)) return null;
            decimal of;
            decimal saved = Progress(b, a, out of);
            return S.TreeDescription(StageName(Stage(b, a)), GrowingGoals(b, a).Count > 0 ? saved : (decimal?)null, of);
        }
    }

    /// <summary>The small pictures: one per row, all the same size, always beside words.</summary>
    public static class Icons
    {
        public const string In = "in", Out = "out", Transfer = "transfer";
        public const string Electric = "electric", Phone = "phone", Internet = "internet", Rent = "rent", Car = "car", Other = "other", Income = "income";
        /// <summary>Every picture a bill or transaction can have, in the order they're listed.</summary>
        public static string[] BillIcons { get { return IconArt.Choosable.Select(p => p.Id).ToArray(); } }

        /// <summary>A bill's picture: the one you chose, or a guess from its name and category.</summary>
        public static string ForBill(Recurring r)
        {
            if (!string.IsNullOrEmpty(r.Icon)) return r.Icon;
            if (r.IsTransfer) return Transfer;
            return Guess(r.Name, r.Category) ?? (r.IsIncome ? IconArt.Paycheck : Other);
        }

        /// <summary>The picture that fits a name and category, if any: the name's words first, then the category's.</summary>
        public static string Guess(string name, string category)
        {
            return IconArt.Find(name) ?? IconArt.Find((category ?? "").Replace(":", " "));
        }

        /// <summary>A transaction's picture: the one you chose, a guess from its payee and category, or just in or out.</summary>
        public static string ForTxn(Txn t)
        {
            if (!string.IsNullOrEmpty(t.Icon)) return t.Icon;
            if (t.IsTransfer) return Transfer;
            if (t.Kind == TxnKinds.Refund) return IconArt.Refund;
            return Guess(t.Payee, t.Category) ?? (t.Amount >= 0 ? In : Out);
        }

        /// <summary>A bill's picture with its sign: a bell when it's due or waiting to be paid, pause bars when paused.</summary>
        public static string ForBillRow(Recurring r)
        {
            var s = Schedule.State(r);
            string sign = s == DueState.Paused ? IconArt.Pause
                : s == DueState.DueSoon || s == DueState.DueToday || s == DueState.NotYetPaid || s == DueState.CanComeNow ? IconArt.Bell : "";
            return ForBill(r) + "|" + sign;
        }

        /// <summary>A basket's picture: one that fits its name (a cart for groceries), or a woven basket.</summary>
        public static string ForBasket(string name) { return IconArt.Find(name) ?? IconArt.Basket; }

        /// <summary>How full a basket is, 0 to 3, for its picture: what's left against its usual amount (or limit). -1: no plan to measure against.</summary>
        public static int BasketFullness(Budget b, string basket, string month)
        {
            var style = Baskets.Style(b);
            if (style != BudgetStyles.Baskets && style != BudgetStyles.Limits) return -1;
            decimal of = Baskets.SetAside(b, basket, month);
            decimal left = Baskets.Left(b, basket, month);
            if (of <= 0) return left > 0 ? 3 : -1;
            if (left <= 0) return 0;
            if (left >= of) return 3;
            return left * 2 >= of ? 2 : 1;
        }

        public static string ForBasketRow(Budget b, string basket, string month)
        {
            int full = BasketFullness(b, basket, month);
            return ForBasket(basket) + "|" + (full < 0 ? "" : "basket" + full);
        }

        /// <summary>A goal's picture: an umbrella for an emergency fund, the stairs for debt (a sprout once paid off), the bill's own picture for a bill, or one that fits its name.</summary>
        public static string ForGoal(Budget b, Goal g)
        {
            switch (g.Kind)
            {
                case GoalKinds.Emergency: return IconArt.Umbrella;
                case GoalKinds.Debt: return Goals.IsReached(b, g) ? IconArt.Sprout : IconArt.Debt;
                case GoalKinds.Bill:
                    var r = string.IsNullOrEmpty(g.RecurringId) ? null : b.FindRecurring(g.RecurringId);
                    return r != null ? ForBill(r) : (IconArt.Find(g.Name) ?? Other);
                default: return IconArt.Find(g.Name) ?? IconArt.Piggy;
            }
        }

        /// <summary>A goal's stage, like a tree's: seed, sprout at 25 percent, small tree at 60, full tree when reached.</summary>
        public static int GoalStage(Budget b, Goal g)
        {
            if (Goals.IsReached(b, g)) return Trees.FullTree;
            int pct = Goals.Percent(b, g);
            return pct >= 60 ? Trees.SmallTree : pct >= 25 ? Trees.Sprout : Trees.Seed;
        }

        public static string StagePicture(int stage) { return stage == Trees.FullTree ? IconArt.FullTree : stage == Trees.SmallTree ? IconArt.Tree : stage == Trees.Sprout ? IconArt.Sprout : IconArt.Seed; }

        public static string ForGoalRow(Budget b, Goal g) { return ForGoal(b, g) + "|" + StagePicture(GoalStage(b, g)); }

        /// <summary>A small picture for an account: a pond for everyday money, a tree for what grows, a card for a credit card.</summary>
        public static string ForAccount(Budget b, Account a)
        {
            if (a.IsLoan) return IconArt.Loan;
            if (a.IsCredit) return IconArt.Credit;
            if (Trees.IsTree(b, a)) return IconArt.Tree;
            if (a.Type == AccountTypes.Cash) return IconArt.Coins;
            return IconArt.Pond;
        }

        static readonly Dictionary<string, Bitmap> _cache = new Dictionary<string, Bitmap>();

        public static Bitmap Get(string name, int size)
        {
            string key = name + size + (SystemInformation() ? "hc" : Theme.IsDark ? "dark" : "");
            Bitmap bmp;
            if (_cache.TryGetValue(key, out bmp)) return bmp;
            bmp = new Bitmap(size, size);
            using (var g = Graphics.FromImage(bmp))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.Clear(Color.Transparent);
                Draw(g, name, new RectangleF(1, 1, size - 2, size - 2), SystemInformation());
            }
            _cache[key] = bmp;
            return bmp;
        }

        static bool SystemInformation() { return System.Windows.Forms.SystemInformation.HighContrast; }

        public const string BadgeRepeats = "r", BadgeCleared = "c", BadgeNotCleared = "u";

        /// <summary>
        /// A transaction's picture with its badges: the repeat arrows when it came from a bill, income or repeating
        /// transfer, and a water drop, filled when cleared and an empty outline when not.
        /// </summary>
        public static string ForTxnWithBadges(Budget b, Txn t)
        {
            string key = ForTxn(t);
            if (Repeating(b, t) != null) key += "|" + BadgeRepeats;
            key += "|" + (t.Cleared ? BadgeCleared : BadgeNotCleared);
            return key;
        }

        /// <summary>The bill, income or repeating transfer a transaction came from, if it still exists.</summary>
        public static Recurring Repeating(Budget b, Txn t)
        {
            return string.IsNullOrEmpty(t.RecurringId) ? null : b.FindRecurring(t.RecurringId);
        }

        /// <summary>
        /// A transaction's picture and its two signs side by side, each the full height of the row: the picture,
        /// then the repeat arrow (or a gap, so the columns line up), then the water drop, filled once cleared and an
        /// empty outline until then. "picture|r|c" is drawn three slots wide.
        /// </summary>
        public static Bitmap GetRow(string key, int size) { return GetRow(key, size, 3); }

        /// <summary>
        /// A row's picture and its signs side by side, slots wide. "picture|sign" puts another picture from the set
        /// in the next slot (a bell, a basket of fruit, a tree stage); a transaction's r, c and u signs keep their own slots.
        /// </summary>
        public static Bitmap GetRow(string key, int size, int slots)
        {
            string cacheKey = "row:" + slots + key + size + (SystemInformation() ? "hc" : Theme.IsDark ? "dark" : "");
            Bitmap bmp;
            if (_cache.TryGetValue(cacheKey, out bmp)) return bmp;
            var parts = key.Split('|');
            bool hc = SystemInformation();
            bmp = new Bitmap(size * slots, size);
            using (var g = Graphics.FromImage(bmp))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.Clear(Color.Transparent);
                Draw(g, parts[0], new RectangleF(1, 1, size - 2, size - 2), hc);
                for (int i = 1; i < parts.Length && i < slots; i++)
                {
                    string p = parts[i];
                    if (p.Length == 0) continue;
                    if (p == BadgeRepeats) DrawSign(g, p, new RectangleF(size + 2, 2, size - 4, size - 4), hc);
                    else if (p == BadgeCleared || p == BadgeNotCleared) DrawSign(g, p, new RectangleF(size * 2 + 2, 2, size - 4, size - 4), hc);
                    else Draw(g, p, new RectangleF(size * i + 1, 1, size - 2, size - 2), hc);
                }
            }
            _cache[cacheKey] = bmp;
            return bmp;
        }

        static void DrawSign(Graphics g, string sign, RectangleF r, bool hc)
        {
            bool dark = !hc && Theme.IsDark;
            Color ink = hc ? SystemColors.WindowText : dark ? Color.FromArgb(200, 206, 212) : Color.FromArgb(70, 80, 90);
            Color teal = hc ? SystemColors.WindowText : dark ? Color.FromArgb(90, 195, 185) : Color.FromArgb(46, 125, 120);
            float w = r.Width, stroke = Math.Max(1.4f, w / 8f);
            if (sign == BadgeRepeats)
            {
                // One circular arrow with a clear gap and a solid arrowhead: "this comes round again".
                using (var pen = new Pen(ink, stroke))
                using (var headFill = new SolidBrush(ink))
                {
                    var c = new RectangleF(r.X + w * .16f, r.Y + w * .16f, w * .68f, w * .68f);
                    const float start = 20, sweep = 270;   // clockwise, leaving the top right open
                    g.DrawArc(pen, c, start, sweep);
                    float cx = c.X + c.Width / 2, cy = c.Y + c.Height / 2, rad = c.Width / 2;
                    double a = (start + sweep) * Math.PI / 180;
                    var end = new PointF(cx + (float)(rad * Math.Cos(a)), cy + (float)(rad * Math.Sin(a)));
                    // Going clockwise on screen, the way ahead is (-sin, cos); out from the centre is (cos, sin).
                    float tx = (float)-Math.Sin(a), ty = (float)Math.Cos(a), nx = (float)Math.Cos(a), ny = (float)Math.Sin(a);
                    float len = w * .34f, half = w * .2f;
                    var tip = new PointF(end.X + tx * len * .75f, end.Y + ty * len * .75f);
                    var b1 = new PointF(end.X + nx * half - tx * len * .25f, end.Y + ny * half - ty * len * .25f);
                    var b2 = new PointF(end.X - nx * half - tx * len * .25f, end.Y - ny * half - ty * len * .25f);
                    g.FillPolygon(headFill, new[] { tip, b1, b2 });
                }
            }
            else
            {
                // A water drop: filled once cleared, an empty outline until then.
                using (var path = new GraphicsPath())
                {
                    float cx = r.X + w / 2, top = r.Y + w * .06f, bottom = r.Bottom - w * .06f, half = w * .34f;
                    path.AddBezier(cx, top, cx + half * .2f, top + w * .3f, cx + half * 1.3f, bottom - w * .34f, cx, bottom);
                    path.AddBezier(cx, bottom, cx - half * 1.3f, bottom - w * .34f, cx - half * .2f, top + w * .3f, cx, top);
                    path.CloseFigure();
                    if (sign == BadgeCleared) using (var fill = new SolidBrush(teal)) g.FillPath(fill, path);
                    using (var pen = new Pen(sign == BadgeCleared ? teal : ink, stroke)) g.DrawPath(pen, path);
                }
            }
        }

        /// <summary>Calm colors, or plain outlines in high contrast.</summary>
        public static void Draw(Graphics g, string name, RectangleF r, bool hc)
        {
            bool dark = !hc && Theme.IsDark;
            Color ink = hc ? SystemColors.WindowText : dark ? Color.FromArgb(200, 206, 212) : Color.FromArgb(70, 80, 90);
            Color teal = hc ? SystemColors.WindowText : dark ? Color.FromArgb(90, 195, 185) : Color.FromArgb(46, 125, 120);
            Color clay = hc ? SystemColors.WindowText : dark ? Color.FromArgb(230, 150, 105) : Color.FromArgb(176, 110, 70);
            float w = r.Width, h = r.Height, x = r.X, y = r.Y;
            using (var pen = new Pen(ink, Math.Max(1.2f, w / 12)))
            using (var teal2 = new Pen(teal, Math.Max(1.6f, w / 9)) { StartCap = LineCap.Round, EndCap = LineCap.ArrowAnchor })
            using (var clay2 = new Pen(clay, Math.Max(1.6f, w / 9)) { StartCap = LineCap.Round, EndCap = LineCap.ArrowAnchor })
            {
                switch (name)
                {
                    case In:
                    case Income:
                        g.DrawLine(pen, x + w * .15f, y + h * .85f, x + w * .85f, y + h * .85f);
                        g.DrawLine(teal2, x + w * .5f, y + h * .1f, x + w * .5f, y + h * .7f);
                        break;
                    case Out:
                        g.DrawLine(pen, x + w * .15f, y + h * .85f, x + w * .85f, y + h * .85f);
                        g.DrawLine(clay2, x + w * .5f, y + h * .75f, x + w * .5f, y + h * .1f);
                        break;
                    case Transfer:
                        g.DrawLine(teal2, x + w * .1f, y + h * .32f, x + w * .9f, y + h * .32f);
                        g.DrawLine(clay2, x + w * .9f, y + h * .7f, x + w * .1f, y + h * .7f);
                        break;
                    case Electric:   // a plug
                        g.DrawRectangle(pen, x + w * .3f, y + h * .35f, w * .4f, h * .3f);
                        g.DrawLine(pen, x + w * .4f, y + h * .1f, x + w * .4f, y + h * .35f);
                        g.DrawLine(pen, x + w * .6f, y + h * .1f, x + w * .6f, y + h * .35f);
                        g.DrawLine(pen, x + w * .5f, y + h * .65f, x + w * .5f, y + h * .92f);
                        break;
                    case Phone:      // a cell phone
                        g.DrawRectangle(pen, x + w * .32f, y + h * .08f, w * .36f, h * .84f);
                        g.DrawLine(pen, x + w * .45f, y + h * .8f, x + w * .55f, y + h * .8f);
                        break;
                    case Internet:   // a computer screen
                        g.DrawRectangle(pen, x + w * .12f, y + h * .15f, w * .76f, h * .52f);
                        g.DrawLine(pen, x + w * .5f, y + h * .67f, x + w * .5f, y + h * .82f);
                        g.DrawLine(pen, x + w * .3f, y + h * .85f, x + w * .7f, y + h * .85f);
                        break;
                    case Rent:       // a house
                        g.DrawLines(pen, new[] { new PointF(x + w * .12f, y + h * .5f), new PointF(x + w * .5f, y + h * .12f), new PointF(x + w * .88f, y + h * .5f) });
                        g.DrawRectangle(pen, x + w * .24f, y + h * .45f, w * .52f, h * .43f);
                        break;
                    case Car:
                        g.DrawLines(pen, new[] { new PointF(x + w * .1f, y + h * .65f), new PointF(x + w * .2f, y + h * .4f), new PointF(x + w * .75f, y + h * .4f), new PointF(x + w * .9f, y + h * .65f), new PointF(x + w * .1f, y + h * .65f) });
                        g.DrawEllipse(pen, x + w * .2f, y + h * .62f, w * .18f, h * .18f);
                        g.DrawEllipse(pen, x + w * .62f, y + h * .62f, w * .18f, h * .18f);
                        break;
                    default:         // one of the picture set, or else a bill: a page with lines
                        if (IconArt.Draw(g, name, r, hc, pen, ink, teal, clay)) break;
                        g.DrawRectangle(pen, x + w * .25f, y + h * .1f, w * .5f, h * .8f);
                        for (int i = 0; i < 3; i++) g.DrawLine(pen, x + w * .35f, y + h * (.32f + i * .18f), x + w * .65f, y + h * (.32f + i * .18f));
                        break;
                }
            }
        }
    }

    /// <summary>Whether pictures are showing, and whether their names are spoken: set from the app's settings.</summary>
    public static class PicturesState
    {
        public static bool On = true, Speak = true;
        public static bool Spoken { get { return On && Speak; } }

        /// <summary>Puts each row's small picture beside it, or takes them all away in the plain view.</summary>
        public static void SetIcons(System.Windows.Forms.ListView lv, Func<object, string> iconFor) { SetIcons(lv, iconFor, 1); }

        /// <param name="withSigns">Rows three pictures wide: the picture, the repeat sign and the cleared drop (an account's transactions).</param>
        public static void SetIcons(System.Windows.Forms.ListView lv, Func<object, string> iconFor, bool withSigns) { SetIcons(lv, iconFor, withSigns ? 3 : 1); }

        /// <param name="slots">How many pictures wide each row's image is: the picture, then its signs.</param>
        public static void SetIcons(System.Windows.Forms.ListView lv, Func<object, string> iconFor, int slots)
        {
            bool withSigns = slots > 1;
            if (!On)
            {
                if (lv.SmallImageList != null) lv.SmallImageList = null;
                return;
            }
            if (lv.SmallImageList == null)
            {
                int size = Math.Max(16, lv.Font.Height);
                var list = new System.Windows.Forms.ImageList { ImageSize = new Size(size * slots, size), ColorDepth = System.Windows.Forms.ColorDepth.Depth32Bit };
                if (!withSigns) foreach (var p in IconArt.All) if (!list.Images.ContainsKey(p.Id)) list.Images.Add(p.Id, Icons.Get(p.Id, size));
                lv.SmallImageList = list;
            }
            foreach (System.Windows.Forms.ListViewItem item in lv.Items)
            {
                string key = item.Tag == null ? null : iconFor(item.Tag);
                // A picture with badges is made the first time it's needed.
                if (key != null && !lv.SmallImageList.Images.ContainsKey(key))
                {
                    int h = lv.SmallImageList.ImageSize.Height;
                    lv.SmallImageList.Images.Add(key, withSigns ? Icons.GetRow(key, h, slots) : Icons.Get(key, h));
                }
                if ((item.ImageKey ?? "") != (key ?? "")) item.ImageKey = key ?? "";
            }
        }
    }
}
