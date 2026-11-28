// Money Grove - the picture set: small, simple line drawings in one calm style, each with a description that is
// spoken, and the words it answers to. Typing what something is for ("dog food", "Netflix", "SSI") finds the
// closest picture. Nothing is fetched or generated: every picture is drawn here, so it works offline and stays private.

using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Linq;
using System.Text.RegularExpressions;

namespace MoneyGrove
{
    public class PictureInfo
    {
        public string Id;
        public string Description;     // spoken: "a paw print"
        public string[] Words;         // what it answers to, lower case

        public PictureInfo(string id, string description, params string[] words) { Id = id; Description = description; Words = words; }
    }

    public static class IconArt
    {
        // Ids. The first ten existed before 2.2 and keep their names, since budgets store them.
        public const string Receipt = "receipt", Ssi = "ssi", Ebt = "ebt", Credit = "credit", Debt = "debt", Allowance = "allowance",
            Pills = "pills", Doctor = "doctor", Tooth = "tooth", Cart = "cart", GasPump = "gaspump", Faucet = "faucet", Flame = "flame",
            Trash = "trash", Tv = "tv", Music = "music", Shield = "shield", Bus = "bus", Taxi = "taxi", Cap = "cap", Gift = "gift",
            Heart = "heart", Coffee = "coffee", Dining = "dining", Dumbbell = "dumbbell", Paw = "paw", Shirt = "shirt", Scissors = "scissors",
            Wrench = "wrench", Baby = "baby", Plane = "plane", Piggy = "piggy", Paycheck = "paycheck", Coins = "coins", Percent = "percent",
            Envelope = "envelope", Book = "book", Game = "game", Refund = "refund", Calculator = "calculator", Laundry = "laundry", Soap = "soap",
            Pond = "pond", Tree = "tree", Loan = "loan", Sprout = "sprout",
            Basket = "basket", Umbrella = "umbrella", Bell = "bell", Pause = "pause", Seed = "seed", FullTree = "fulltree",
            Basket0 = "basket0", Basket1 = "basket1", Basket2 = "basket2", Basket3 = "basket3";

        /// <summary>Every picture, with what it's called and the words that find it. Order: the order they're listed in.</summary>
        public static readonly List<PictureInfo> All = new List<PictureInfo>
        {
            new PictureInfo(Icons.Rent, "a house", "rent", "mortgage", "housing", "lease", "landlord", "hoa", "home", "apartment"),
            new PictureInfo(Icons.Electric, "an electric plug", "electric", "electricity", "power", "energy", "utility", "utilities", "gas and electric", "duke energy", "con ed"),
            new PictureInfo(Flame, "a flame", "heating", "heat", "natural gas", "propane", "gas bill", "gas company", "oil heat"),
            new PictureInfo(Faucet, "a water faucet", "water", "sewer", "water bill", "water and sewer"),
            new PictureInfo(Trash, "a trash can", "trash", "garbage", "waste", "recycling", "dumpster"),
            new PictureInfo(Icons.Phone, "a cell phone", "phone", "cell", "cell phone", "mobile", "verizon", "wireless", "t-mobile", "at&t", "cricket", "metro", "boost", "mint mobile", "lifeline", "assurance"),
            new PictureInfo(Icons.Internet, "a computer", "internet", "wifi", "wi-fi", "broadband", "comcast", "xfinity", "spectrum", "fiber", "computer", "laptop", "software", "app"),
            new PictureInfo(Tv, "a TV", "tv", "television", "streaming", "netflix", "hulu", "disney", "disney plus", "cable", "youtube tv", "hbo", "max", "peacock", "paramount", "prime video", "roku", "sling", "apple tv"),
            new PictureInfo(Music, "a music note", "music", "spotify", "pandora", "apple music", "audible", "concert", "sirius", "siriusxm", "podcast"),
            new PictureInfo(Book, "an open book", "book", "books", "kindle", "library", "magazine", "newspaper", "bookshare", "braille"),
            new PictureInfo(Game, "a game controller", "games", "game", "gaming", "xbox", "playstation", "nintendo", "steam"),
            new PictureInfo(Cart, "a grocery cart", "grocery", "groceries", "food", "supermarket", "walmart", "aldi", "kroger", "publix", "safeway", "target", "costco", "trader joe's", "whole foods", "food lion", "giant", "instacart", "shopping"),
            new PictureInfo(Ebt, "a card with a stalk of wheat", "ebt", "snap", "snap benefits", "food stamp benefits", "ebt benefits", "food stamps", "wic", "food benefits", "food assistance"),
            new PictureInfo(Dining, "a fork and knife", "restaurant", "restaurants", "dining", "dining out", "eating out", "takeout", "take out", "doordash", "grubhub", "uber eats", "pizza", "mcdonald's", "fast food", "lunch", "dinner", "breakfast"),
            new PictureInfo(Coffee, "a coffee cup", "coffee", "starbucks", "dunkin", "cafe", "tea", "snack", "snacks"),
            new PictureInfo(Soap, "a soap bottle", "household", "toiletries", "cleaning", "cleaning supplies", "soap", "toilet paper", "paper towels", "personal care"),
            new PictureInfo(Laundry, "a washing machine", "laundry", "laundromat", "dry cleaning", "detergent"),
            new PictureInfo(Shirt, "a shirt", "clothes", "clothing", "shoes", "apparel", "coat"),
            new PictureInfo(Scissors, "a pair of scissors", "haircut", "hair", "salon", "barber", "beauty", "nails"),
            new PictureInfo(Pills, "a pill bottle", "pharmacy", "prescription", "prescriptions", "medicine", "medication", "meds", "walgreens", "cvs", "rite aid", "pills", "vitamins"),
            new PictureInfo(Doctor, "a stethoscope", "doctor", "doctors", "medical", "hospital", "clinic", "copay", "co-pay", "health", "health care", "urgent care", "therapy", "therapist", "counseling", "eye doctor", "optometrist", "glasses"),
            new PictureInfo(Tooth, "a tooth", "dental", "dentist", "teeth", "orthodontist", "braces", "tooth"),
            new PictureInfo(Shield, "a shield", "insurance", "geico", "progressive", "state farm", "allstate", "renters insurance", "life insurance", "car insurance", "health insurance", "coverage", "warranty"),
            new PictureInfo(Icons.Car, "a car", "car", "auto", "vehicle", "truck", "car payment", "registration", "dmv", "parking", "tolls", "oil change"),
            new PictureInfo(GasPump, "a gas pump", "gas", "fuel", "gasoline", "gas station", "shell", "exxon", "bp", "chevron", "sunoco", "speedway", "wawa", "sheetz", "circle k"),
            new PictureInfo(Bus, "a bus", "bus", "transit", "train", "subway", "metro card", "paratransit", "transportation", "bus pass", "amtrak", "greyhound"),
            new PictureInfo(Taxi, "a taxi", "taxi", "cab", "uber", "lyft", "rideshare", "ride share", "ride"),
            new PictureInfo(Plane, "an airplane", "travel", "vacation", "flight", "airline", "hotel", "trip", "airbnb"),
            new PictureInfo(Wrench, "a wrench", "repair", "repairs", "maintenance", "plumber", "mechanic", "hardware", "home depot", "lowe's", "tools", "handyman"),
            new PictureInfo(Paw, "a paw print", "pet", "pets", "dog", "cat", "vet", "veterinarian", "petsmart", "petco", "chewy", "dog food", "cat food", "guide dog", "service dog"),
            new PictureInfo(Baby, "a baby bottle", "baby", "diapers", "formula", "childcare", "child care", "daycare", "babysitter", "kids", "child", "children", "school supplies"),
            new PictureInfo(Cap, "a graduation cap", "school", "tuition", "college", "university", "education", "class", "classes", "student", "textbooks", "training"),
            new PictureInfo(Gift, "a gift", "gift", "gifts", "present", "presents", "birthday", "pattmas", "holiday", "holidays"),
            new PictureInfo(Heart, "a heart", "donation", "donations", "charity", "church", "tithe", "tithing", "offering", "giving"),
            new PictureInfo(Dumbbell, "a dumbbell", "gym", "fitness", "planet fitness", "ymca", "exercise", "workout"),
            new PictureInfo(Envelope, "an envelope", "mail", "postage", "stamps", "usps", "post office", "shipping", "ups", "fedex", "po box"),
            new PictureInfo(Calculator, "a calculator", "tax", "taxes", "irs", "accountant", "h&r block", "tax prep", "property tax"),
            new PictureInfo(Percent, "a percent sign", "fee", "fees", "bank fee", "overdraft fee", "service charge", "finance charge", "interest charge", "late fee", "atm fee"),
            new PictureInfo(Credit, "a credit card", "credit card", "credit", "visa", "mastercard", "discover", "amex", "american express", "capital one", "card payment", "chase card"),
            new PictureInfo(Debt, "stairs going down, for paying it off a step at a time", "debt", "loan", "loans", "payment plan", "student loan", "student loans", "payoff", "pay off", "owe", "installment", "collections", "afterpay", "klarna", "affirm", "personal loan", "medical bill payment plan"),
            new PictureInfo(Receipt, "a receipt", "expense", "expenses", "spending", "purchase", "purchases", "store", "misc", "miscellaneous", "other expenses", "bought"),
            new PictureInfo(Icons.Other, "a bill", "bill", "bills", "invoice", "statement", "payment"),
            new PictureInfo(Paycheck, "a paycheck", "paycheck", "pay", "salary", "wages", "payroll", "direct deposit", "job", "work", "income", "earnings", "tips"),
            new PictureInfo(Ssi, "a building with columns and a check in front", "ssi", "ssdi", "social security", "benefits", "government", "disability", "disability benefits", "pension", "va", "veterans benefits", "unemployment", "tanf", "child support", "stimulus"),
            new PictureInfo(Allowance, "a coin pouch", "allowance", "pocket money", "spending money", "chores", "weekly allowance"),
            new PictureInfo(Piggy, "a piggy bank", "savings", "save", "saving", "emergency fund", "nest egg", "rainy day"),
            new PictureInfo(Coins, "a stack of coins", "cash", "atm", "withdrawal", "interest", "dividend", "dividends", "change", "coins"),
            new PictureInfo(Refund, "an arrow curving back", "refund", "return", "returned", "reimbursement", "rebate", "cash back", "tax refund"),
            new PictureInfo(Icons.In, "money in: an arrow down into a line"),
            new PictureInfo(Icons.Out, "money out: an arrow up from a line"),
            new PictureInfo(Icons.Transfer, "a transfer: arrows going both ways"),
            new PictureInfo(Icons.Income, "money in: an arrow down into a line"),
            new PictureInfo(Loan, "a loan paper with a dollar sign", "loan papers", "loan account", "car loan", "mortgage loan"),
            new PictureInfo(Sprout, "a sprout", "paid off", "sprout", "fresh start"),
            new PictureInfo(Basket, "a woven basket", "basket", "envelope budget"),
            new PictureInfo(Umbrella, "an umbrella", "emergency", "emergency fund", "rainy day fund", "just in case"),
            new PictureInfo(Bell, "a bell, for due"),
            new PictureInfo(Pause, "pause bars, for paused"),
            new PictureInfo(Seed, "a seed"),
            new PictureInfo(FullTree, "a full tree with fruit"),
            new PictureInfo(Basket0, "an empty basket"),
            new PictureInfo(Basket1, "a basket with a little fruit"),
            new PictureInfo(Basket2, "a basket more than half full"),
            new PictureInfo(Basket3, "a full basket"),
            new PictureInfo(Pond, "a pond", "checking"),
            new PictureInfo(Tree, "a small tree"),
        };

        static readonly Dictionary<string, PictureInfo> _byId = All.GroupBy(p => p.Id).ToDictionary(g => g.Key, g => g.First());

        public static PictureInfo Info(string id)
        {
            PictureInfo p;
            return id != null && _byId.TryGetValue(id, out p) ? p : null;
        }

        public static string Describe(string id)
        {
            var p = Info(id);
            return p == null ? "a bill" : p.Description;
        }

        /// <summary>The pictures to choose from for a bill or a transaction (not the plain in, out and transfer arrows).</summary>
        public static IEnumerable<PictureInfo> Choosable
        {
            get
            {
                var skip = new HashSet<string> { Icons.In, Icons.Out, Icons.Transfer, Icons.Income, Pond, Tree, Sprout, Bell, Pause, Seed, FullTree, Basket0, Basket1, Basket2, Basket3 };
                return All.Where(p => !skip.Contains(p.Id));
            }
        }

        /// <summary>
        /// The picture whose words best fit the text: the longest word or phrase found as whole words wins, so
        /// "student loan" goes to debt, not school, and "gas company" to the flame, not the gas pump. A picture's own
        /// description counts a little too ("paw" finds the paw print). Null when nothing fits.
        /// </summary>
        public static string Find(string text)
        {
            string s = " " + Regex.Replace((text ?? "").ToLowerInvariant(), @"[^a-z0-9&'+\-]+", " ") + " ";
            if (s.Trim().Length == 0) return null;
            string best = null;
            int bestScore = 0;
            foreach (var p in All)
            {
                if (p.Words.Length == 0) continue;
                foreach (var w in p.Words)
                {
                    int score = w.Length * 10;
                    if (score > bestScore && Has(s, w)) { best = p.Id; bestScore = score; }
                }
                foreach (var w in p.Description.ToLowerInvariant().Split(' ', ',', ':'))
                {
                    if (w.Length < 3 || w == "and" || w == "the" || w == "for" || w == "with") continue;
                    int score = w.Length * 10 - 5;   // a little less than the same word in its list
                    if (score > bestScore && Has(s, w)) { best = p.Id; bestScore = score; }
                }
            }
            return best;
        }

        static bool Has(string padded, string phrase)
        {
            string p = Regex.Replace(phrase, @"[^a-z0-9&'+\-]+", " ").Trim();
            if (p.Length == 0) return false;
            if (padded.Contains(" " + p + " ")) return true;
            // a plain s on the end: "pharmacies" and "groceries" aside, "dogs" finds "dog"
            return padded.Contains(" " + p + "s ");
        }

        // ------------------------------------------------------------------ drawing

        /// <summary>Draws a picture from the set into r. False when the id isn't one of these (the caller draws it).</summary>
        public static bool Draw(Graphics g, string id, RectangleF r, bool hc, Pen pen, Color ink, Color teal, Color clay)
        {
            float x = r.X, y = r.Y, w = r.Width, h = r.Height;
            Func<float, float> X = u => x + w * u;
            Func<float, float> Y = v => y + h * v;
            Action<float, float, float, float> L = (a, b, c, d) => g.DrawLine(pen, X(a), Y(b), X(c), Y(d));
            Action<float, float, float, float> R = (a, b, c, d) => g.DrawRectangle(pen, X(a), Y(b), w * c, h * d);
            Action<float, float, float, float> E = (a, b, c, d) => g.DrawEllipse(pen, X(a), Y(b), w * c, h * d);
            Action<float[]> P = pts =>
            {
                var list = new List<PointF>();
                for (int i = 0; i + 1 < pts.Length; i += 2) list.Add(new PointF(X(pts[i]), Y(pts[i + 1])));
                g.DrawLines(pen, list.ToArray());
            };
            using (var tealPen = new Pen(teal, pen.Width) { StartCap = LineCap.Round, EndCap = LineCap.Round })
            using (var clayPen = new Pen(clay, pen.Width) { StartCap = LineCap.Round, EndCap = LineCap.Round })
            using (var tealFill = new SolidBrush(hc ? Color.Transparent : Color.FromArgb(70, teal)))
            using (var clayFill = new SolidBrush(hc ? Color.Transparent : Color.FromArgb(70, clay)))
            {
                switch (id)
                {
                    case Receipt:   // a slip with lines and a torn bottom edge
                        P(new[] { .28f, .9f, .28f, .1f, .72f, .1f, .72f, .9f, .64f, .82f, .57f, .9f, .5f, .82f, .43f, .9f, .36f, .82f, .28f, .9f });
                        for (int i = 0; i < 3; i++) L(.37f, .28f + i * .16f, .63f, .28f + i * .16f);
                        break;
                    case Ssi:       // a building with columns, a check in front
                        P(new[] { .1f, .3f, .5f, .08f, .9f, .3f, .1f, .3f });
                        L(.12f, .62f, .88f, .62f);
                        foreach (var c in new[] { .22f, .4f, .58f, .76f }) L(c, .32f, c, .6f);
                        g.FillRectangle(tealFill, X(.3f), Y(.68f), w * .5f, h * .22f);
                        g.DrawRectangle(tealPen, X(.3f), Y(.68f), w * .5f, h * .22f);
                        g.DrawLine(tealPen, X(.38f), Y(.79f), X(.7f), Y(.79f));
                        break;
                    case Ebt:       // a card with a stalk of wheat
                        R(.08f, .22f, .84f, .56f);
                        g.DrawLine(clayPen, X(.62f), Y(.7f), X(.62f), Y(.32f));
                        for (int i = 0; i < 3; i++)
                        {
                            float v = .36f + i * .1f;
                            g.DrawLine(clayPen, X(.62f), Y(v + .06f), X(.53f), Y(v));
                            g.DrawLine(clayPen, X(.62f), Y(v + .06f), X(.71f), Y(v));
                        }
                        L(.16f, .64f, .4f, .64f);
                        break;
                    case Credit:    // a card with a stripe and a chip
                        R(.08f, .22f, .84f, .56f);
                        g.FillRectangle(tealFill, X(.08f), Y(.33f), w * .84f, h * .1f);
                        L(.08f, .38f, .92f, .38f);
                        g.DrawRectangle(clayPen, X(.18f), Y(.5f), w * .16f, h * .12f);
                        L(.5f, .66f, .82f, .66f);
                        break;
                    case Debt:      // stairs going down, left to right
                        P(new[] { .1f, .2f, .3f, .2f, .3f, .4f, .5f, .4f, .5f, .6f, .7f, .6f, .7f, .8f, .9f, .8f });
                        L(.1f, .2f, .1f, .88f); L(.1f, .88f, .9f, .88f);
                        g.DrawLine(tealPen, X(.62f), Y(.18f), X(.84f), Y(.4f));
                        g.DrawLine(tealPen, X(.84f), Y(.4f), X(.84f), Y(.27f));
                        g.DrawLine(tealPen, X(.84f), Y(.4f), X(.71f), Y(.4f));
                        break;
                    case Allowance: // a drawstring coin pouch with a coin peeking out
                        P(new[] { .34f, .38f, .2f, .62f, .24f, .86f, .76f, .86f, .8f, .62f, .66f, .38f });
                        L(.34f, .38f, .66f, .38f);
                        L(.4f, .3f, .5f, .38f); L(.6f, .3f, .5f, .38f);
                        g.FillEllipse(clayFill, X(.42f), Y(.12f), w * .2f, h * .2f);
                        g.DrawEllipse(clayPen, X(.42f), Y(.12f), w * .2f, h * .2f);
                        break;
                    case Pills:     // a pill bottle with a cap and label
                        R(.3f, .3f, .4f, .6f);
                        g.FillRectangle(clayFill, X(.26f), Y(.12f), w * .48f, h * .16f);
                        g.DrawRectangle(clayPen, X(.26f), Y(.12f), w * .48f, h * .16f);
                        g.DrawRectangle(tealPen, X(.36f), Y(.46f), w * .28f, h * .24f);
                        break;
                    case Doctor:    // a stethoscope
                        P(new[] { .3f, .12f, .3f, .4f, .42f, .56f, .54f, .4f, .54f, .12f });
                        P(new[] { .42f, .56f, .42f, .7f, .55f, .82f, .7f, .74f, .72f, .6f });
                        g.FillEllipse(tealFill, X(.64f), Y(.44f), w * .16f, h * .16f);
                        g.DrawEllipse(tealPen, X(.64f), Y(.44f), w * .16f, h * .16f);
                        break;
                    case Tooth:     // a tooth with two roots
                        P(new[] { .25f, .3f, .3f, .14f, .5f, .2f, .7f, .14f, .75f, .3f, .7f, .55f, .66f, .88f, .56f, .62f, .5f, .58f, .44f, .62f, .34f, .88f, .3f, .55f, .25f, .3f });
                        break;
                    case Cart:      // a shopping cart
                        P(new[] { .08f, .18f, .22f, .18f, .32f, .62f, .78f, .62f, .88f, .3f, .26f, .3f });
                        E(.32f, .72f, .12f, .12f); E(.66f, .72f, .12f, .12f);
                        break;
                    case GasPump:   // a fuel pump with its hose
                        R(.2f, .14f, .4f, .74f);
                        g.DrawRectangle(tealPen, X(.28f), Y(.24f), w * .24f, h * .18f);
                        P(new[] { .6f, .3f, .76f, .3f, .8f, .4f, .8f, .72f, .7f, .72f, .7f, .58f });
                        L(.14f, .88f, .66f, .88f);
                        break;
                    case Faucet:    // a faucet with a drop
                        P(new[] { .12f, .3f, .6f, .3f, .7f, .36f, .7f, .5f });
                        L(.12f, .42f, .58f, .42f);
                        L(.36f, .3f, .36f, .18f); L(.26f, .18f, .46f, .18f);
                        g.FillEllipse(tealFill, X(.64f), Y(.6f), w * .12f, h * .18f);
                        g.DrawEllipse(tealPen, X(.64f), Y(.6f), w * .12f, h * .18f);
                        break;
                    case Flame:     // a flame
                        using (var path = new GraphicsPath())
                        {
                            path.AddBezier(X(.5f), Y(.9f), X(.15f), Y(.88f), X(.2f), Y(.45f), X(.48f), Y(.1f));
                            path.AddBezier(X(.48f), Y(.1f), X(.55f), Y(.38f), X(.85f), Y(.5f), X(.5f), Y(.9f));
                            g.FillPath(clayFill, path);
                            g.DrawPath(clayPen, path);
                        }
                        break;
                    case Trash:     // a trash can with a lid
                        P(new[] { .26f, .3f, .32f, .88f, .68f, .88f, .74f, .3f });
                        L(.18f, .26f, .82f, .26f); L(.42f, .18f, .58f, .18f); L(.42f, .18f, .42f, .26f); L(.58f, .18f, .58f, .26f);
                        L(.42f, .4f, .44f, .78f); L(.58f, .4f, .56f, .78f);
                        break;
                    case Tv:        // a TV on a stand, with antennas
                        R(.1f, .3f, .8f, .5f);
                        L(.38f, .1f, .5f, .3f); L(.62f, .1f, .5f, .3f);
                        L(.3f, .88f, .7f, .88f);
                        g.DrawLine(tealPen, X(.42f), Y(.45f), X(.42f), Y(.66f)); g.DrawLine(tealPen, X(.42f), Y(.45f), X(.6f), Y(.55f)); g.DrawLine(tealPen, X(.42f), Y(.66f), X(.6f), Y(.55f));
                        break;
                    case Music:     // a pair of eighth notes
                        g.FillEllipse(tealFill, X(.18f), Y(.66f), w * .2f, h * .16f); E(.18f, .66f, .2f, .16f);
                        g.FillEllipse(tealFill, X(.58f), Y(.58f), w * .2f, h * .16f); E(.58f, .58f, .2f, .16f);
                        L(.38f, .74f, .38f, .2f); L(.78f, .66f, .78f, .12f); L(.38f, .2f, .78f, .12f);
                        break;
                    case Shield:    // a shield
                        P(new[] { .5f, .1f, .82f, .22f, .78f, .58f, .5f, .9f, .22f, .58f, .18f, .22f, .5f, .1f });
                        g.DrawLine(tealPen, X(.36f), Y(.5f), X(.47f), Y(.62f)); g.DrawLine(tealPen, X(.47f), Y(.62f), X(.66f), Y(.38f));
                        break;
                    case Bus:       // a bus
                        R(.12f, .18f, .76f, .56f);
                        L(.12f, .44f, .88f, .44f);
                        L(.36f, .18f, .36f, .44f); L(.62f, .18f, .62f, .44f);
                        E(.22f, .7f, .14f, .14f); E(.64f, .7f, .14f, .14f);
                        break;
                    case Taxi:      // a car with a roof sign
                        P(new[] { .1f, .68f, .2f, .44f, .78f, .44f, .9f, .68f, .1f, .68f });
                        g.FillRectangle(clayFill, X(.4f), Y(.28f), w * .2f, h * .12f);
                        g.DrawRectangle(clayPen, X(.4f), Y(.28f), w * .2f, h * .12f);
                        E(.2f, .64f, .18f, .18f); E(.62f, .64f, .18f, .18f);
                        break;
                    case Cap:       // a graduation cap
                        P(new[] { .08f, .38f, .5f, .2f, .92f, .38f, .5f, .56f, .08f, .38f });
                        P(new[] { .26f, .47f, .26f, .7f, .5f, .8f, .74f, .7f, .74f, .47f });
                        g.DrawLine(clayPen, X(.86f), Y(.4f), X(.86f), Y(.66f));
                        break;
                    case Gift:      // a wrapped box with a bow
                        R(.16f, .4f, .68f, .48f);
                        L(.12f, .4f, .88f, .4f);
                        g.DrawLine(clayPen, X(.5f), Y(.4f), X(.5f), Y(.88f));
                        g.DrawEllipse(clayPen, X(.32f), Y(.2f), w * .18f, h * .2f);
                        g.DrawEllipse(clayPen, X(.5f), Y(.2f), w * .18f, h * .2f);
                        break;
                    case Heart:     // a heart
                        using (var path = new GraphicsPath())
                        {
                            path.AddBezier(X(.5f), Y(.86f), X(.08f), Y(.56f), X(.12f), Y(.12f), X(.5f), Y(.3f));
                            path.AddBezier(X(.5f), Y(.3f), X(.88f), Y(.12f), X(.92f), Y(.56f), X(.5f), Y(.86f));
                            g.FillPath(clayFill, path);
                            g.DrawPath(clayPen, path);
                        }
                        break;
                    case Coffee:    // a cup with steam
                        P(new[] { .2f, .42f, .26f, .84f, .66f, .84f, .72f, .42f, .2f, .42f });
                        E(.66f, .5f, .18f, .2f);
                        g.DrawBezier(tealPen, X(.36f), Y(.34f), X(.3f), Y(.26f), X(.42f), Y(.2f), X(.36f), Y(.1f));
                        g.DrawBezier(tealPen, X(.54f), Y(.34f), X(.48f), Y(.26f), X(.6f), Y(.2f), X(.54f), Y(.1f));
                        break;
                    case Dining:    // a fork and a knife
                        L(.32f, .12f, .32f, .9f); L(.22f, .12f, .22f, .34f); L(.42f, .12f, .42f, .34f);
                        P(new[] { .22f, .34f, .32f, .42f, .42f, .34f });
                        P(new[] { .66f, .9f, .66f, .12f, .78f, .32f, .78f, .5f, .66f, .52f });
                        break;
                    case Dumbbell:  // a dumbbell
                        L(.26f, .5f, .74f, .5f);
                        R(.14f, .32f, .1f, .36f); R(.76f, .32f, .1f, .36f);
                        R(.06f, .4f, .08f, .2f); R(.86f, .4f, .08f, .2f);
                        break;
                    case Paw:       // a paw print
                        g.FillEllipse(clayFill, X(.3f), Y(.48f), w * .4f, h * .34f); g.DrawEllipse(clayPen, X(.3f), Y(.48f), w * .4f, h * .34f);
                        foreach (var t in new[] { new[] { .14f, .34f }, new[] { .32f, .14f }, new[] { .54f, .14f }, new[] { .72f, .34f } })
                        {
                            g.FillEllipse(clayFill, X(t[0]), Y(t[1]), w * .15f, h * .17f);
                            g.DrawEllipse(clayPen, X(t[0]), Y(t[1]), w * .15f, h * .17f);
                        }
                        break;
                    case Shirt:     // a T-shirt
                        P(new[] { .36f, .14f, .1f, .28f, .2f, .46f, .3f, .4f, .3f, .88f, .7f, .88f, .7f, .4f, .8f, .46f, .9f, .28f, .64f, .14f });
                        g.DrawArc(pen, X(.38f), Y(.06f), w * .24f, h * .18f, 20, 140);
                        break;
                    case Scissors:  // a pair of scissors
                        E(.12f, .58f, .24f, .24f); E(.64f, .58f, .24f, .24f);
                        L(.32f, .6f, .74f, .1f); L(.68f, .6f, .26f, .1f);
                        break;
                    case Wrench:    // an open-end wrench: a handle, and a jaw open at the top right
                        using (var handle = new Pen(pen.Color, pen.Width * 2.2f) { StartCap = LineCap.Round, EndCap = LineCap.Round })
                            g.DrawLine(handle, X(.2f), Y(.8f), X(.56f), Y(.44f));
                        g.DrawArc(pen, X(.48f), Y(.14f), w * .36f, h * .36f, 0, 270);   // the gap faces up and right
                        break;
                    case Baby:      // a baby bottle: a wide bottle, a collar, and a round nipple on top
                        R(.28f, .44f, .44f, .46f);
                        g.FillRectangle(clayFill, X(.24f), Y(.34f), w * .52f, h * .1f);
                        g.DrawRectangle(clayPen, X(.24f), Y(.34f), w * .52f, h * .1f);
                        E(.38f, .1f, .24f, .24f);
                        for (int i = 0; i < 2; i++) g.DrawLine(tealPen, X(.36f), Y(.58f + i * .14f), X(.5f), Y(.58f + i * .14f));
                        break;
                    case Plane:     // an airplane, seen from above
                        L(.5f, .08f, .5f, .9f);
                        P(new[] { .1f, .52f, .5f, .38f, .9f, .52f });
                        P(new[] { .34f, .86f, .5f, .78f, .66f, .86f });
                        break;
                    case Piggy:     // a piggy bank with a coin slot
                        E(.14f, .3f, .66f, .5f);
                        L(.42f, .34f, .56f, .34f);
                        E(.78f, .46f, .12f, .14f);
                        L(.28f, .76f, .28f, .88f); L(.62f, .76f, .62f, .88f);
                        g.DrawEllipse(clayPen, X(.42f), Y(.12f), w * .14f, h * .14f);
                        break;
                    case Paycheck:  // a check with a line to sign
                        R(.08f, .28f, .84f, .46f);
                        L(.16f, .42f, .5f, .42f);
                        L(.52f, .62f, .84f, .62f);
                        g.DrawLine(tealPen, X(.66f), Y(.4f), X(.8f), Y(.4f));
                        g.DrawLine(tealPen, X(.73f), Y(.34f), X(.73f), Y(.48f));
                        break;
                    case Coins:     // a stack of coins
                        for (int i = 0; i < 4; i++)
                        {
                            float v = .66f - i * .16f;
                            g.FillEllipse(clayFill, X(.22f), Y(v), w * .56f, h * .18f);
                            g.DrawEllipse(clayPen, X(.22f), Y(v), w * .56f, h * .18f);
                        }
                        break;
                    case Percent:   // a percent sign
                        L(.24f, .84f, .76f, .16f);
                        E(.16f, .16f, .2f, .2f); E(.64f, .64f, .2f, .2f);
                        break;
                    case Envelope:  // an envelope
                        R(.1f, .26f, .8f, .5f);
                        P(new[] { .1f, .26f, .5f, .56f, .9f, .26f });
                        break;
                    case Book:      // an open book
                        P(new[] { .5f, .26f, .28f, .18f, .08f, .22f, .08f, .8f, .28f, .76f, .5f, .84f, .72f, .76f, .92f, .8f, .92f, .22f, .72f, .18f, .5f, .26f });
                        L(.5f, .26f, .5f, .84f);
                        break;
                    case Game:      // a game controller
                        using (var path = new GraphicsPath())
                        {
                            path.AddArc(X(.06f), Y(.28f), w * .36f, h * .52f, 90, 180);
                            path.AddLine(X(.24f), Y(.28f), X(.76f), Y(.28f));
                            path.AddArc(X(.58f), Y(.28f), w * .36f, h * .52f, 270, 180);
                            path.CloseFigure();
                            g.DrawPath(pen, path);
                        }
                        L(.2f, .54f, .36f, .54f); L(.28f, .46f, .28f, .62f);
                        g.DrawEllipse(tealPen, X(.64f), Y(.44f), w * .07f, h * .07f);
                        g.DrawEllipse(clayPen, X(.72f), Y(.54f), w * .07f, h * .07f);
                        break;
                    case Refund:    // an arrow curving back
                        g.DrawArc(tealPen, X(.2f), Y(.24f), w * .6f, h * .56f, 200, 250);
                        g.DrawLine(tealPen, X(.21f), Y(.43f), X(.14f), Y(.24f));
                        g.DrawLine(tealPen, X(.21f), Y(.43f), X(.4f), Y(.38f));
                        break;
                    case Calculator:// a calculator: a screen, and keys as dots with space between them
                        R(.22f, .08f, .56f, .84f);
                        g.DrawRectangle(tealPen, X(.32f), Y(.17f), w * .36f, h * .15f);
                        using (var key = new SolidBrush(pen.Color))
                            for (int i = 0; i < 3; i++) for (int j = 0; j < 3; j++) g.FillEllipse(key, X(.33f + j * .14f), Y(.45f + i * .14f), w * .07f, h * .07f);
                        break;
                    case Laundry:   // a washing machine
                        R(.18f, .1f, .64f, .8f);
                        L(.18f, .26f, .82f, .26f);
                        E(.3f, .36f, .4f, .42f);
                        g.DrawArc(tealPen, X(.38f), Y(.48f), w * .24f, h * .2f, 0, 180);
                        break;
                    case Soap:      // a pump soap bottle
                        R(.3f, .36f, .4f, .54f);
                        L(.44f, .36f, .44f, .22f); L(.56f, .36f, .56f, .22f);
                        L(.4f, .2f, .74f, .2f); L(.74f, .2f, .74f, .26f);
                        g.FillEllipse(tealFill, X(.42f), Y(.54f), w * .16f, h * .16f);
                        g.DrawEllipse(tealPen, X(.42f), Y(.54f), w * .16f, h * .16f);
                        break;
                    case Loan:      // a sheet of paper with a dollar sign and a signature line
                        P(new[] { .24f, .08f, .64f, .08f, .78f, .22f, .78f, .92f, .24f, .92f, .24f, .08f });
                        P(new[] { .64f, .08f, .64f, .22f, .78f, .22f });
                        using (var f = new Font(FontFamily.GenericSansSerif, Math.Max(6f, h * .34f), FontStyle.Bold, GraphicsUnit.Pixel))
                        using (var sf = new StringFormat { Alignment = StringAlignment.Center, LineAlignment = StringAlignment.Center })
                        using (var tb = new SolidBrush(teal))
                            g.DrawString("$", f, tb, new RectangleF(X(.24f), Y(.26f), w * .54f, h * .4f), sf);
                        L(.34f, .78f, .68f, .78f);
                        break;
                    case Sprout:    // a sprout: two leaves on a short stem, coming up from the ground
                        L(.2f, .86f, .8f, .86f);
                        g.DrawLine(tealPen, X(.5f), Y(.86f), X(.5f), Y(.46f));
                        using (var leaf = new GraphicsPath())
                        {
                            leaf.AddBezier(X(.5f), Y(.5f), X(.36f), Y(.28f), X(.16f), Y(.3f), X(.14f), Y(.42f));
                            leaf.AddBezier(X(.14f), Y(.42f), X(.24f), Y(.56f), X(.42f), Y(.56f), X(.5f), Y(.5f));
                            g.FillPath(tealFill, leaf); g.DrawPath(tealPen, leaf);
                        }
                        using (var leaf = new GraphicsPath())
                        {
                            leaf.AddBezier(X(.5f), Y(.46f), X(.6f), Y(.2f), X(.82f), Y(.14f), X(.88f), Y(.26f));
                            leaf.AddBezier(X(.88f), Y(.26f), X(.82f), Y(.42f), X(.62f), Y(.48f), X(.5f), Y(.46f));
                            g.FillPath(tealFill, leaf); g.DrawPath(tealPen, leaf);
                        }
                        break;
                    case Basket:    // a woven basket with a handle
                    case Basket0: case Basket1: case Basket2: case Basket3:
                    {
                        int fruit = id == Basket1 ? 1 : id == Basket2 ? 2 : id == Basket3 ? 3 : 0;
                        if (id == Basket) fruit = 0;
                        // fruit first, so the basket's rim sits in front of it
                        // apart, with a dark outline each, so they can be counted
                        var spots = new[] { new[] { .12f, .2f }, new[] { .4f, .1f }, new[] { .68f, .2f } };
                        using (var solid = new SolidBrush(hc ? Color.Transparent : clay))
                        using (var edge = new Pen(ink, Math.Max(1f, pen.Width * .6f)))
                            for (int i = 0; i < fruit; i++)
                            {
                                g.FillEllipse(solid, X(spots[i][0]), Y(spots[i][1]), w * .2f, h * .2f);
                                g.DrawEllipse(edge, X(spots[i][0]), Y(spots[i][1]), w * .2f, h * .2f);
                            }
                        P(new[] { .1f, .46f, .2f, .88f, .8f, .88f, .9f, .46f, .1f, .46f });
                        L(.15f, .62f, .85f, .62f); L(.18f, .76f, .82f, .76f);
                        L(.36f, .46f, .38f, .88f); L(.64f, .46f, .62f, .88f);
                        if (fruit == 0) g.DrawArc(pen, X(.26f), Y(.14f), w * .48f, h * .6f, 180, 180);
                        break;
                    }
                    case Umbrella:  // an umbrella
                        using (var path = new GraphicsPath())
                        {
                            path.AddArc(X(.1f), Y(.14f), w * .8f, h * .64f, 180, 180);
                            path.CloseFigure();
                            g.FillPath(tealFill, path); g.DrawPath(tealPen, path);
                        }
                        L(.5f, .46f, .5f, .82f);
                        g.DrawArc(pen, X(.5f), Y(.74f), w * .16f, h * .16f, 0, 180);
                        break;
                    case Bell:      // a bell
                        using (var path = new GraphicsPath())
                        {
                            path.AddBezier(X(.2f), Y(.72f), X(.28f), Y(.6f), X(.24f), Y(.18f), X(.5f), Y(.18f));
                            path.AddBezier(X(.5f), Y(.18f), X(.76f), Y(.18f), X(.72f), Y(.6f), X(.8f), Y(.72f));
                            path.CloseFigure();
                            g.FillPath(clayFill, path); g.DrawPath(clayPen, path);
                        }
                        L(.5f, .08f, .5f, .18f);
                        using (var clapper = new SolidBrush(clay)) g.FillEllipse(clapper, X(.42f), Y(.74f), w * .16f, h * .14f);
                        break;
                    case Pause:     // two pause bars
                        using (var bar = new SolidBrush(ink))
                        {
                            g.FillRectangle(bar, X(.26f), Y(.2f), w * .16f, h * .6f);
                            g.FillRectangle(bar, X(.58f), Y(.2f), w * .16f, h * .6f);
                        }
                        break;
                    case Seed:      // a seed resting on the ground
                        L(.14f, .78f, .86f, .78f);
                        g.FillEllipse(clayFill, X(.36f), Y(.5f), w * .28f, h * .24f);
                        g.DrawEllipse(clayPen, X(.36f), Y(.5f), w * .28f, h * .24f);
                        break;
                    case FullTree:  // a full tree with fruit
                        L(.5f, .9f, .5f, .58f);
                        L(.24f, .9f, .76f, .9f);
                        g.FillEllipse(tealFill, X(.12f), Y(.06f), w * .76f, h * .58f);
                        g.DrawEllipse(tealPen, X(.12f), Y(.06f), w * .76f, h * .58f);
                        foreach (var f in new[] { new[] { .28f, .24f }, new[] { .54f, .16f }, new[] { .58f, .4f } })
                        {
                            g.FillEllipse(clayFill, X(f[0]), Y(f[1]), w * .14f, h * .14f);
                            g.DrawEllipse(clayPen, X(f[0]), Y(f[1]), w * .14f, h * .14f);
                        }
                        break;
                    case Pond:      // a pond: water in a bank
                        g.FillEllipse(tealFill, X(.08f), Y(.36f), w * .84f, h * .44f);
                        g.DrawEllipse(tealPen, X(.08f), Y(.36f), w * .84f, h * .44f);
                        g.DrawArc(pen, X(.28f), Y(.5f), w * .2f, h * .1f, 200, 140);
                        break;
                    case Tree:      // a small tree
                        L(.5f, .88f, .5f, .5f);
                        g.FillEllipse(tealFill, X(.22f), Y(.1f), w * .56f, h * .48f);
                        g.DrawEllipse(tealPen, X(.22f), Y(.1f), w * .56f, h * .48f);
                        L(.3f, .88f, .7f, .88f);
                        break;
                    default:
                        return false;
                }
            }
            return true;
        }
    }
}
