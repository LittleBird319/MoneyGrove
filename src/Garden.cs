using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    /// <summary>
    /// The picture beside the words, for sighted users: a pond for each everyday account with the bird's nest on
    /// its bank, a tree for each growing account, and baskets for where this month's money went. The bird carries
    /// fruit to a basket when money goes out, and a drop of water between accounts for a transfer. Nothing here
    /// is only in the picture: the same facts are always in the words beside it.
    /// </summary>
    public class GardenView : Control
    {
        Budget _budget;
        AppSettings _app;
        readonly Timer _timer = new Timer { Interval = 33 };
        readonly Dictionary<string, RectangleF> _spots = new Dictionary<string, RectangleF>();   // where each account and basket was drawn
        PointF _nest;
        // The trip under way, if any.
        PointF _from, _to;
        DateTime _started;
        bool _carryingDrop, _carryingNothing;
        string _tripLabel;
        bool _saveTrouble;

        /// <summary>
        /// The last save didn't work: a twig has come loose from the nest, the bird waits beside it, and "Not saved"
        /// shows under the nest until a save works again.
        /// </summary>
        public bool SaveTrouble
        {
            get { return _saveTrouble; }
            set { if (_saveTrouble == value) return; _saveTrouble = value; AccessibleDescription = _budget == null ? "" : Describe(_budget) + (_saveTrouble ? " " + S.GardenNotSavedSaid : ""); Invalidate(); }
        }

        /// <summary>Ctrl+S worked: the bird hops down into its nest, and "Saved" shows for a moment.</summary>
        public void Settle()
        {
            if (_budget == null || _app == null || _app.BirdOff || _app.PicturesOff || !Visible) return;
            _from = new PointF(_nest.X - 60, _nest.Y - 55);
            _to = new PointF(_nest.X, _nest.Y - 12);
            _carryingDrop = false;
            _carryingNothing = true;
            _tripLabel = S.GardenSavedLabel;
            _started = DateTime.Now;
            if (_app.MotionOff) _started = DateTime.Now.AddSeconds(-TripSeconds);
            _timer.Start();
            Invalidate();
        }
        const double TripSeconds = 1.8, StaySeconds = 2.5;

        public GardenView()
        {
            SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.UserPaint, true);
            TabStop = false;
            AccessibleRole = AccessibleRole.Graphic;
            AccessibleName = S.GardenName;
            _timer.Tick += (s, e) =>
            {
                if ((DateTime.Now - _started).TotalSeconds > TripSeconds + StaySeconds) { _timer.Stop(); _tripLabel = null; }
                Invalidate();
            };
        }

        public void Display(Budget b, AppSettings app)
        {
            _budget = b;
            _app = app;
            FitHeight();
            AccessibleDescription = b == null ? "" : Describe(b) + (_saveTrouble ? " " + S.GardenNotSavedSaid : "");
            Invalidate();
        }

        /// <summary>The whole picture in words, for anyone who asks the screen reader about it.</summary>
        public static string Describe(Budget b) { return Describe(b, null); }

        /// <summary>The whole picture in words: each pond and tree, the bird and its nest, and this month's baskets.</summary>
        public static string Describe(Budget b, AppSettings app) { return Describe(b, app, false); }

        static string Describe(Budget b, AppSettings app, bool trouble)
        {
            var parts = new List<string>();
            foreach (var a in b.OpenAccounts())
            {
                if (Trees.IsTree(b, a)) parts.Add(S.GardenTree(a.Name, Trees.Describe(b, a)));
                else if (Trees.IsPond(b, a)) parts.Add(S.GardenPond(a.Name, Trees.DescribePond(b, a)));
                else if (a.IsCredit) parts.Add(S.GardenCard(a.Name, Owed(b, a), a.IsLoan, Ledger.IsPaidOff(b, a)));
            }
            if (app != null)
            {
                var firstPond = b.OpenAccounts().FirstOrDefault(a => Trees.IsPond(b, a));
                if (!app.BirdOff && !trouble) parts.Add(S.GardenBird(app.BirdName, firstPond == null ? null : firstPond.Name));
                var spent = SpentThisMonth(b);
                parts.Add(spent.Count == 0 ? S.GardenNoBaskets : S.GardenBaskets(spent.Select(x => S.GardenBasket(x.Item1, x.Item2, x.Item3)).ToList()));
            }
            return string.Join(" ", parts);
        }

        /// <summary>The picture in words, adding the loose twig while the last save didn't work.</summary>
        public string DescribeNow(Budget b, AppSettings app)
        {
            string d = Describe(b, app, _saveTrouble);
            return _saveTrouble ? d + " " + S.GardenNotSavedSaid : d;
        }

        /// <summary>This month's four biggest baskets: name, amount spent, and how many fruit are drawn (1 to 5).</summary>
        public static List<Tuple<string, decimal, int>> SpentThisMonth(Budget b)
        {
            string month = Baskets.ThisMonth;
            var spent = b.Transactions.Where(t => !t.IsTransfer && t.Amount < 0 && t.Date != null && t.Date.StartsWith(month, StringComparison.Ordinal))
                .GroupBy(t => string.IsNullOrWhiteSpace(t.Category) ? S.NoCategory : Baskets.TopLevel(t.Category))
                .Select(gr => new { Name = gr.Key, Total = -gr.Sum(t => t.Amount) }).OrderByDescending(x => x.Total).Take(4).ToList();
            decimal most = spent.Count == 0 ? 1 : Math.Max(0.01m, spent.Max(x => x.Total));
            return spent.Select(x => Tuple.Create(x.Name, x.Total, Math.Max(1, (int)Math.Ceiling(5 * x.Total / most)))).ToList();
        }

        /// <summary>The bird's trip: from an account to a basket (fruit), or from one account to another (a drop of water).</summary>
        public void Trip(string fromAccountId, string toAccountId, string basketLabel, bool drop)
        {
            if (_budget == null || _app == null || _app.BirdOff || _app.PicturesOff || !Visible) return;
            RectangleF from, to;
            _from = fromAccountId != null && _spots.TryGetValue("a:" + fromAccountId, out from) ? Center(from) : _nest;
            if (toAccountId != null && _spots.TryGetValue("a:" + toAccountId, out to)) _to = Center(to);
            else if (basketLabel != null && _spots.TryGetValue("b:" + basketLabel.ToLowerInvariant(), out to)) _to = Center(to);
            else if (basketLabel != null && _spots.TryGetValue("b:", out to)) _to = Center(to);
            else _to = _nest;
            _carryingDrop = drop;
            _carryingNothing = false;
            _tripLabel = basketLabel;
            _started = DateTime.Now;
            if (_app.MotionOff) _started = DateTime.Now.AddSeconds(-TripSeconds);   // no flying: the bird is simply there
            _timer.Start();
            Invalidate();
        }

        static PointF Center(RectangleF r) { return new PointF(r.X + r.Width / 2, r.Y + r.Height * 0.45f); }

        bool HighContrast { get { return SystemInformation.HighContrast; } }

        // Everything is drawn at a base size, then scaled up with the text size and the "Larger pictures" choice.
        const float BaseFontHeight = 15f;
        Font _lf, _bold;                // label fonts at base size, so they come out the app's size once scaled

        /// <summary>How much bigger than the base size the pictures are drawn: the text size, doubled for larger pictures.</summary>
        public float WantedScale(AppSettings app)
        {
            float text = Math.Max(1f, Font.Height / BaseFontHeight);
            return text * (app != null && app.LargerPictures ? 2f : 1f);
        }

        /// <summary>The width the panel would like: wide enough for two trees side by side at its scale.</summary>
        public int WantedWidth(AppSettings app) { return (int)Math.Ceiling(300 * WantedScale(app)); }

        /// <summary>Tall enough for everything at full size; the panel around it scrolls when the window is shorter.</summary>
        public void FitHeight()
        {
            if (_budget == null || _app == null) return;
            float k = WantedScale(_app);
            int want = (int)Math.Ceiling(ContentHeight(Width / k) * k) + 10;
            int min = Parent == null ? 0 : Parent.ClientSize.Height;
            want = Math.Max(want, min);
            if (Height != want) Height = want;
        }

        protected override void OnSizeChanged(EventArgs e)
        {
            base.OnSizeChanged(e);
            Invalidate();
        }

        static int Columns(float width) { return width >= 250 ? 2 : 1; }

        float ContentHeight(float width)
        {
            if (_budget == null) return 0;
            int cols = Columns(width);
            int trees = _budget.OpenAccounts().Count(a => Trees.IsTree(_budget, a));
            int ponds = _budget.OpenAccounts().Count(a => Trees.IsPond(_budget, a));
            int cards = Cards(_budget).Count;
            int basketRows = width >= 250 ? 1 : 2;
            return 10 + (trees + cols - 1) / cols * 170 + Math.Max(1, (ponds + cols - 1) / cols) * 120 + (cards + cols - 1) / cols * 100 + basketRows * 90;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            var g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;
            bool hc = HighContrast;
            g.Clear(hc ? SystemColors.Window : Background);
            _spots.Clear();
            if (_budget == null) return;

            // Scale up as far as wanted, but no further than fits the panel's height (and never below the text size).
            // Drawn at the full scale wanted; when that's taller than the window, the panel scrolls.
            float text = Math.Max(1f, Font.Height / BaseFontHeight);
            float k = WantedScale(_app);
            if (_lf == null || Math.Abs(_lf.Size - Font.Size / text) > 0.01f)
            {
                if (_lf != null) { _lf.Dispose(); _bold.Dispose(); }
                _lf = new Font(Font.FontFamily, Font.Size / text, FontStyle.Regular);
                _bold = new Font(Font.FontFamily, Font.Size / text * 1.25f, FontStyle.Bold);
            }
            g.ScaleTransform(k, k);

            var ink = hc ? SystemColors.WindowText : Ink;
            float W = ClientSize.Width / k, y = 10;
            int cols = Columns(W);
            float cell = (W - 20) / cols;

            // Trees across the top.
            var trees = _budget.OpenAccounts().Where(a => Trees.IsTree(_budget, a)).ToList();
            for (int i = 0; i < trees.Count; i++)
            {
                var a = trees[i];
                var box = new RectangleF(10 + (i % cols) * cell, y + (i / cols) * 170, cell, 160);
                _spots["a:" + a.Id] = box;
                if (_app.TreeNumbersOnly) DrawNumbers(g, a, box, ink);
                else DrawTree(g, a, box, hc, ink);
            }
            if (trees.Count > 0) y += ((trees.Count + cols - 1) / cols) * 170;

            // Ponds, with the nest on the first one's bank.
            var ponds = _budget.OpenAccounts().Where(a => Trees.IsPond(_budget, a)).ToList();
            for (int i = 0; i < ponds.Count; i++)
            {
                var a = ponds[i];
                var box = new RectangleF(10 + (i % cols) * cell, y + (i / cols) * 120, cell, 110);
                _spots["a:" + a.Id] = box;
                DrawPond(g, a, box, hc, ink);
                if (i == 0) { _nest = new PointF(box.Right - 22, box.Y + 18); DrawNest(g, _nest, hc); if (_saveTrouble) DrawTrouble(g, _nest, hc, ink); }
            }
            if (ponds.Count == 0) { _nest = new PointF(W - 30, y + 20); DrawNest(g, _nest, hc); if (_saveTrouble) DrawTrouble(g, _nest, hc, ink); y += 40; }
            else y += ((ponds.Count + cols - 1) / cols) * 120;

            // Credit cards that aren't growing a tree (paying one down with a goal grows a tree): a card, and the
            // stairs going down beside it while money is owed, for paying it off a step at a time.
            var cards = Cards(_budget);
            for (int i = 0; i < cards.Count; i++)
            {
                var a = cards[i];
                var box = new RectangleF(10 + (i % cols) * cell, y + (i / cols) * 100, cell, 95);
                _spots["a:" + a.Id] = box;
                DrawCard(g, a, box, hc, ink);
            }
            if (cards.Count > 0) y += ((cards.Count + cols - 1) / cols) * 100;

            // Baskets: where this month's money went, up to four, two to a row when the panel is narrow.
            string month = Baskets.ThisMonth;
            var spent = _budget.Transactions.Where(t => !t.IsTransfer && t.Amount < 0 && t.Date != null && t.Date.StartsWith(month, StringComparison.Ordinal))
                .GroupBy(t => string.IsNullOrWhiteSpace(t.Category) ? S.NoCategory : Baskets.TopLevel(t.Category))
                .Select(gr => new { Name = gr.Key, Total = -gr.Sum(t => t.Amount) }).OrderByDescending(x => x.Total).Take(4).ToList();
            int perRow = W >= 250 ? 4 : 2;
            float bw = (W - 20) / perRow;
            decimal most = spent.Count == 0 ? 1 : spent.Max(x => x.Total);
            for (int i = 0; i < spent.Count; i++)
            {
                var box = new RectangleF(10 + (i % perRow) * bw, y + (i / perRow) * 90, bw, 85);
                _spots["b:" + spent[i].Name.ToLowerInvariant()] = box;
                if (i == 0) _spots["b:"] = box;
                DrawBasket(g, box, spent[i].Name, (int)Math.Ceiling(5 * spent[i].Total / most), hc, ink);
            }

            DrawBird(g, hc, W);
        }

        // Colors chosen to stand out from the background by at least 3 to 1, and the words by much more.
        // Two sets of colors: for a light window and for a dark one. Each shape stands out from its background by at least 3 to 1.
        public static readonly Color[] LightColors = {
            Color.FromArgb(248, 249, 245), Color.FromArgb(33, 37, 35),
            Color.FromArgb(62, 122, 172), Color.FromArgb(30, 70, 110), Color.FromArgb(105, 80, 50),
            Color.FromArgb(100, 70, 42), Color.FromArgb(105, 80, 50),
            Color.FromArgb(58, 128, 66), Color.FromArgb(28, 80, 38),
            Color.FromArgb(205, 85, 40), Color.FromArgb(60, 20, 5),
            Color.FromArgb(176, 122, 62), Color.FromArgb(95, 62, 28),
            Color.FromArgb(140, 100, 58), Color.FromArgb(85, 58, 30),
            Color.FromArgb(55, 92, 140), Color.FromArgb(22, 40, 66), Color.FromArgb(230, 160, 40) };
        public static readonly Color[] DarkColors = {
            Color.FromArgb(32, 32, 32), Color.FromArgb(238, 240, 236),
            Color.FromArgb(80, 150, 215), Color.FromArgb(160, 205, 240), Color.FromArgb(150, 118, 80),
            Color.FromArgb(160, 120, 78), Color.FromArgb(150, 118, 80),
            Color.FromArgb(85, 170, 95), Color.FromArgb(160, 220, 160),
            Color.FromArgb(235, 120, 70), Color.FromArgb(255, 200, 165),
            Color.FromArgb(200, 150, 90), Color.FromArgb(240, 205, 150),
            Color.FromArgb(175, 132, 88), Color.FromArgb(225, 190, 140),
            Color.FromArgb(105, 155, 215), Color.FromArgb(200, 220, 245), Color.FromArgb(240, 180, 60) };
        static Color[] P { get { return Theme.IsDark ? DarkColors : LightColors; } }
        static Color Background { get { return P[0]; } }
        static Color Ink { get { return P[1]; } }
        static Color Water { get { return P[2]; } }
        static Color WaterEdge { get { return P[3]; } }
        static Color Bank { get { return P[4]; } }
        static Color Bark { get { return P[5]; } }
        static Color Soil { get { return P[6]; } }
        static Color Leaf { get { return P[7]; } }
        static Color LeafEdge { get { return P[8]; } }
        static Color FruitColor { get { return P[9]; } }
        static Color FruitEdge { get { return P[10]; } }
        static Color Wicker { get { return P[11]; } }
        static Color WickerEdge { get { return P[12]; } }
        static Color Nest { get { return P[13]; } }
        static Color NestEdge { get { return P[14]; } }
        static Color BirdBody { get { return P[15]; } }
        static Color BirdEdge { get { return P[16]; } }
        static Color Beak { get { return P[17]; } }

        void DrawLabel(Graphics g, string text, RectangleF box, float top, Color ink)
        {
            using (var b = new SolidBrush(ink))
            using (var f = new StringFormat { Alignment = StringAlignment.Center, Trimming = StringTrimming.EllipsisWord })
                g.DrawString(text, _lf, b, new RectangleF(box.X, top, box.Width, _lf.Height * 2 + 2), f);
        }

        void DrawNumbers(Graphics g, Account a, RectangleF box, Color ink)
        {
            DrawLabel(g, a.Name, box, box.Y + 30, ink);
            DrawLabel(g, Trees.Describe(_budget, a), box, box.Y + 30 + _lf.Height + 4, ink);
        }

        void DrawTree(Graphics g, Account a, RectangleF box, bool hc, Color ink)
        {
            int stage = Trees.Stage(_budget, a);
            float cx = box.X + box.Width / 2, ground = box.Y + 92;
            var soil = hc ? SystemColors.WindowText : Soil;
            var bark = hc ? SystemColors.WindowText : Bark;
            var leaf = hc ? SystemColors.Window : Leaf;
            var leafEdge = hc ? SystemColors.WindowText : LeafEdge;
            using (var soilPen = new Pen(soil, 2.5f)) g.DrawLine(soilPen, cx - 34, ground, cx + 34, ground);
            using (var barkBrush = new SolidBrush(bark))
            using (var leafBrush = new SolidBrush(leaf))
            using (var edge = new Pen(leafEdge, 1.5f))
            {
                switch (stage)
                {
                    case Trees.Seed:
                        g.FillEllipse(barkBrush, cx - 6, ground - 8, 12, 8);
                        break;
                    case Trees.Sprout:
                        g.FillRectangle(barkBrush, cx - 1.5f, ground - 24, 3, 24);
                        g.FillEllipse(leafBrush, cx - 14, ground - 30, 13, 8); g.DrawEllipse(edge, cx - 14, ground - 30, 13, 8);
                        g.FillEllipse(leafBrush, cx + 1, ground - 26, 13, 8); g.DrawEllipse(edge, cx + 1, ground - 26, 13, 8);
                        break;
                    default:
                        float size = stage == Trees.SmallTree ? 44 : 70, trunk = stage == Trees.SmallTree ? 26 : 34;
                        g.FillRectangle(barkBrush, cx - (stage == Trees.SmallTree ? 3 : 5), ground - trunk, stage == Trees.SmallTree ? 6 : 10, trunk);
                        var crown = new RectangleF(cx - size / 2, ground - trunk - size + 8, size, size);
                        g.FillEllipse(leafBrush, crown); g.DrawEllipse(edge, crown);
                        // Fruit, from money that came in this month.
                        int fruit = Trees.Fruit(_budget, a);
                        var spots = new[] { new PointF(.3f, .35f), new PointF(.62f, .3f), new PointF(.45f, .55f), new PointF(.72f, .58f), new PointF(.25f, .62f), new PointF(.5f, .2f) };
                        using (var fb = new SolidBrush(hc ? SystemColors.WindowText : FruitColor))
                        using (var fe = new Pen(hc ? SystemColors.WindowText : FruitEdge, 1.6f))
                            for (int i = 0; i < fruit; i++)
                            {
                                var fr = new RectangleF(crown.X + crown.Width * spots[i].X - 5, crown.Y + crown.Height * spots[i].Y - 5, 10, 10);
                                g.FillEllipse(fb, fr); g.DrawEllipse(fe, fr);
                            }
                        break;
                }
            }
            DrawLabel(g, a.Name, box, ground + 4, ink);
            DrawLabel(g, Trees.Describe(_budget, a) ?? Trees.StageName(stage), box, ground + 4 + _lf.Height, ink);
        }

        void DrawPond(Graphics g, Account a, RectangleF box, bool hc, Color ink)
        {
            var bank = new RectangleF(box.X + 8, box.Y + 10, box.Width - 16, 54);
            // The water level follows the balance against the highest it has been lately, and never runs dry.
            float level = 0.3f + 0.65f * (float)Trees.PondFullness(_budget, a);
            using (var edge = new Pen(hc ? SystemColors.WindowText : Bank, 2.5f))
            using (var water = new SolidBrush(hc ? SystemColors.Window : Water))
            {
                var state = g.Save();
                using (var clip = new GraphicsPath()) { clip.AddEllipse(bank); g.SetClip(clip); }
                float top = bank.Bottom - bank.Height * level;
                g.FillRectangle(water, bank.X, top, bank.Width, bank.Bottom - top);
                using (var p = new Pen(hc ? SystemColors.WindowText : WaterEdge, 1.5f) { DashStyle = hc ? DashStyle.Dash : DashStyle.Solid }) g.DrawLine(p, bank.X, top, bank.Right, top);
                g.Restore(state);
                g.DrawEllipse(edge, bank);
            }
            DrawLabel(g, a.Name, box, bank.Bottom + 4, ink);
            DrawLabel(g, Money.Balance(a, Ledger.Total(_budget, a), false), box, bank.Bottom + 4 + _lf.Height, ink);
        }

        static void DrawNest(Graphics g, PointF p, bool hc)
        {
            using (var b = new SolidBrush(hc ? SystemColors.Window : Nest))
            using (var pen = new Pen(hc ? SystemColors.WindowText : NestEdge, 1.8f))
            {
                var r = new RectangleF(p.X - 14, p.Y - 5, 28, 12);
                g.FillEllipse(b, r); g.DrawEllipse(pen, r);
                g.DrawArc(pen, p.X - 10, p.Y - 3, 20, 7, 10, 160);
            }
        }

        /// <summary>Open credit card accounts that aren't trees.</summary>
        static List<Account> Cards(Budget b) { return b.OpenAccounts().Where(a => a.IsCredit && !Trees.IsTree(b, a)).ToList(); }

        /// <summary>What's owed on a card, as a positive amount (0 when nothing is owed).</summary>
        public static decimal Owed(Budget b, Account a) { return Math.Max(0, -Ledger.Total(b, a)); }

        void DrawCard(Graphics g, Account a, RectangleF box, bool hc, Color ink)
        {
            decimal owed = Owed(_budget, a);
            bool paidOff = owed <= 0 && Ledger.IsPaidOff(_budget, a);
            float size = 46, top = box.Y + 6;
            float cx = box.X + box.Width / 2;
            bool beside = owed > 0 || paidOff;
            float left = beside ? cx - size - 4 : cx - size / 2;
            Icons.Draw(g, a.IsLoan ? IconArt.Loan : IconArt.Credit, new RectangleF(left, top, size, size), hc);
            // Owed: stairs going down, for paying it off a step at a time. Paid off: a sprout, where the stairs were.
            if (owed > 0) Icons.Draw(g, IconArt.Debt, new RectangleF(cx + 4, top + 4, size - 8, size - 8), hc);
            else if (paidOff) Icons.Draw(g, IconArt.Sprout, new RectangleF(cx + 4, top + 2, size - 6, size - 6), hc);
            DrawLabel(g, a.Name, box, top + size + 2, ink);
                using (var b = new SolidBrush(ink))
                using (var f = new StringFormat { Alignment = StringAlignment.Center })
                    g.DrawString(owed > 0 ? S.CardOwedShort(owed) : paidOff ? S.PaidOffShort : S.CardNothingOwedShort, _lf, b, new RectangleF(box.X, top + size + 2 + _lf.Height + 2, box.Width, _lf.Height + 4), f);
        }

        /// <summary>A twig come loose, lying below the nest, and "Not saved" in plain type under it.</summary>
        void DrawTrouble(Graphics g, PointF p, bool hc, Color ink)
        {
            using (var pen = new Pen(hc ? SystemColors.WindowText : NestEdge, 2.4f))
            {
                g.DrawLine(pen, p.X - 4, p.Y + 14, p.X + 16, p.Y + 20);
                g.DrawLine(pen, p.X + 8, p.Y + 17, p.X + 12, p.Y + 12);   // a small side shoot, so it reads as a twig
            }
            string label = S.GardenNotSavedLabel;
            var size = g.MeasureString(label, _bold);
            float x = Math.Max(2, p.X - size.Width - 8), ly = p.Y + 26;   // left of the twig, under where the bird waits
            using (var back = new SolidBrush(hc ? SystemColors.Window : Background))
            using (var edge = new Pen(hc ? SystemColors.WindowText : Ink, 1.2f))
            using (var bb = new SolidBrush(hc ? SystemColors.WindowText : ink))
            {
                g.FillRectangle(back, x - 4, ly - 2, size.Width + 8, size.Height + 4);
                g.DrawRectangle(edge, x - 4, ly - 2, size.Width + 8, size.Height + 4);
                g.DrawString(label, _bold, bb, x, ly);
            }
        }

        void DrawBasket(Graphics g, RectangleF box, string name, int fruit, bool hc, Color ink)
        {
            float cx = box.X + box.Width / 2, top = box.Y + 18;
            var shape = new[] { new PointF(cx - 22, top), new PointF(cx + 22, top), new PointF(cx + 16, top + 22), new PointF(cx - 16, top + 22) };
            using (var fb = new SolidBrush(hc ? SystemColors.WindowText : FruitColor))
            using (var fe = new Pen(hc ? SystemColors.WindowText : FruitEdge, 1.6f))
                for (int i = 0; i < Math.Min(5, fruit); i++)
                {
                    var fr = new RectangleF(cx - 20 + i * 8, top - 9 + (i % 2) * 2, 9, 9);
                    g.FillEllipse(fb, fr); g.DrawEllipse(fe, fr);
                }
            using (var b = new SolidBrush(hc ? SystemColors.Window : Wicker))
            using (var pen = new Pen(hc ? SystemColors.WindowText : WickerEdge, 1.8f))
            {
                g.FillPolygon(b, shape); g.DrawPolygon(pen, shape);
                g.DrawLine(pen, cx - 19, top + 8, cx + 19, top + 8);
                g.DrawLine(pen, cx - 17, top + 15, cx + 17, top + 15);
            }
            DrawLabel(g, name, box, top + 26, ink);
        }

        void DrawBird(Graphics g, bool hc, float width)
        {
            if (_app.BirdOff) return;
            bool onTrip = _timer.Enabled;
            double t = onTrip ? Math.Min(1, (DateTime.Now - _started).TotalSeconds / TripSeconds) : 1;
            PointF p;
            if (!onTrip) p = _saveTrouble ? new PointF(_nest.X - 34, _nest.Y - 4) : new PointF(_nest.X, _nest.Y - 12);   // waits beside the nest while it's not saved
            else
            {
                // An easy arc up and over, slow enough to follow.
                float lift = Math.Min(70, Math.Abs(_to.X - _from.X) / 2 + 35);
                float u = (float)(t < 0.5 ? 2 * t * t : 1 - Math.Pow(-2 * t + 2, 2) / 2);
                p = new PointF(_from.X + (_to.X - _from.X) * u, _from.Y + (_to.Y - _from.Y) * u - lift * (float)Math.Sin(Math.PI * u));
            }
            using (var b = new SolidBrush(hc ? SystemColors.Window : BirdBody))
            using (var pen = new Pen(hc ? SystemColors.WindowText : BirdEdge, 1.8f))
            using (var beak = new SolidBrush(hc ? SystemColors.WindowText : Beak))
            using (var eye = new SolidBrush(hc ? SystemColors.WindowText : Color.White))
            {
                // A round body and head, a beak, and a light eye; no expression, the same every time.
                g.FillEllipse(b, p.X - 13, p.Y - 9, 26, 18); g.DrawEllipse(pen, p.X - 13, p.Y - 9, 26, 18);
                g.FillEllipse(b, p.X + 5, p.Y - 16, 14, 14); g.DrawEllipse(pen, p.X + 5, p.Y - 16, 14, 14);
                var beakShape = new[] { new PointF(p.X + 18, p.Y - 11), new PointF(p.X + 26, p.Y - 8.5f), new PointF(p.X + 18, p.Y - 6) };
                g.FillPolygon(beak, beakShape); g.DrawPolygon(pen, beakShape);
                g.FillEllipse(eye, p.X + 12, p.Y - 12.5f, 4, 4);
                float flap = onTrip && t < 1 ? (float)Math.Sin((DateTime.Now - _started).TotalSeconds * 12) * 6 : 0;
                g.DrawArc(pen, p.X - 10, p.Y - 10 - flap, 16, 12, 200, 140);
                if (onTrip && t < 1 && !_carryingNothing)
                {
                    var carry = new RectangleF(p.X - 5, p.Y + 9, 11, 13);
                    using (var d = new SolidBrush(hc ? SystemColors.WindowText : _carryingDrop ? Water : FruitColor))
                        if (_carryingDrop) g.FillEllipse(d, carry); else g.FillEllipse(d, carry.X, carry.Y, 12, 12);
                }
            }
            // Where the fruit went, in large type with a plain backing, while the bird stays a moment.
            if (onTrip && t >= 1 && !string.IsNullOrEmpty(_tripLabel))
            {
                var size = g.MeasureString(_tripLabel, _bold);
                float x = Math.Max(4, Math.Min(width - size.Width - 8, p.X - size.Width / 2)), ly = p.Y + 14;
                using (var back = new SolidBrush(hc ? SystemColors.Window : Background))
                using (var edge = new Pen(hc ? SystemColors.WindowText : Ink, 1.2f))
                using (var bb = new SolidBrush(hc ? SystemColors.WindowText : Ink))
                {
                    g.FillRectangle(back, x - 4, ly - 2, size.Width + 8, size.Height + 4);
                    g.DrawRectangle(edge, x - 4, ly - 2, size.Width + 8, size.Height + 4);
                    g.DrawString(_tripLabel, _bold, bb, x, ly);
                }
            }
        }
    }
}
