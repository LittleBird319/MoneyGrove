using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text.RegularExpressions;

namespace MoneyGrove
{
    /// <summary>One transaction as a statement shows it.</summary>
    public class StatementLine
    {
        public DateTime Date;
        public string Description = "", Details = "";
        public decimal Amount;              // signed: positive is money in
        public bool Pending;
        public int Page;
        public bool IsFee;
        /// <summary>The bank's own id for the transaction (OFX FITID), when the file has one.</summary>
        public string Id;
        /// <summary>A category the file gives (QIF, or a CSV category column).</summary>
        public string Category;
        /// <summary>QIF: the other account of a transfer, as written in the file ("[Savings]").</summary>
        public string TransferAccountName;
        /// <summary>The file says it hasn't cleared yet (QIF or Money Talks "C" left blank).</summary>
        public bool NotCleared;
        /// <summary>Pending at the bank, or not cleared: either way it comes in without being marked cleared.</summary>
        public bool Unsettled { get { return Pending || NotCleared; } }
    }

    /// <summary>A statement as read: its lines, balances, and how it was read.</summary>
    public class Statement
    {
        public List<StatementLine> Lines = new List<StatementLine>();
        public decimal? StartBalance, EndBalance;
        public string Period;               // such as "October 2026"
        public bool UnsignedIsOut;          // amounts with no sign are money out
        public bool DayFirst;               // 03/04 is 3 April
        public bool HasNumericDates;        // whether the day/month order matters at all
        public bool HasUnsigned, HasSigned;
        /// <summary>"PDF statement", "OFX file", and so on, for what's said about it.</summary>
        public string FileKind = "statement";
        public decimal MoneyIn { get { return Lines.Where(l => l.Amount > 0).Sum(l => l.Amount); } }
        public decimal MoneyOut { get { return -Lines.Where(l => l.Amount < 0).Sum(l => l.Amount); } }
        /// <summary>Start plus every line, less the end: zero when the statement adds up. Null without both balances.</summary>
        public decimal? Difference
        {
            get
            {
                if (!StartBalance.HasValue || !EndBalance.HasValue) return null;
                return StartBalance.Value + Lines.Sum(l => l.Amount) - EndBalance.Value;
            }
        }
        public bool AddsUp { get { return Difference.HasValue && Math.Abs(Difference.Value) < 0.005m; } }
    }

    /// <summary>
    /// Turns the lines of a PDF statement into transactions. It finds the column headings, reads each row that
    /// starts with a date, and works out signs and dates from the statement itself, so most statements need no setup.
    /// </summary>
    public static class StatementReader
    {
        static readonly string Months = "jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?";
        static readonly Regex NamedDate = new Regex(@"^(?<m>" + Months + @")\.?\s+(?<d>\d{1,2})(?:st|nd|rd|th)?(?:,?\s+(?<y>\d{4}))?\b", RegexOptions.IgnoreCase);
        static readonly Regex DayMonthDate = new Regex(@"^(?<d>\d{1,2})\s+(?<m>" + Months + @")\.?(?:,?\s+(?<y>\d{4}))?\b", RegexOptions.IgnoreCase);
        static readonly Regex NumericDate = new Regex(@"^(?<a>\d{1,2})[/\-.](?<b>\d{1,2})(?:[/\-.](?<y>\d{2,4}))?\b");
        static readonly Regex IsoDate = new Regex(@"^(?<y>\d{4})[-/.](?<m>\d{1,2})[-/.](?<d>\d{1,2})\b");
        static readonly Regex MoneyText = new Regex(@"^(?<sign>[+\-−–])?\s*(?<open>\()?\s*(?<sign2>[+\-−–])?\s*\$?\s*(?<num>\d{1,3}(?:,\d{3})*(?:\.\d{2})|\d+\.\d{2})\s*(?<close>\))?\s*(?<suffix>CR|DR|-)?$", RegexOptions.IgnoreCase);
        static readonly Regex PeriodText = new Regex(@"\b(?<m>" + Months + @")\.?\s+(?<y>\d{4})\b", RegexOptions.IgnoreCase);

        public static int MonthNumber(string m)
        {
            string k = m.Substring(0, 3).ToLowerInvariant();
            return Array.IndexOf(new[] { "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec" }, k) + 1;
        }

        /// <summary>A money amount, or null. Explicit sign: +1, -1, or 0 when there was none.</summary>
        public static decimal? ParseMoney(string text, out int sign)
        {
            sign = 0;
            var m = MoneyText.Match(text.Trim());
            if (!m.Success) return null;
            decimal v = decimal.Parse(m.Groups["num"].Value.Replace(",", ""), CultureInfo.InvariantCulture);
            string s = m.Groups["sign"].Success ? m.Groups["sign"].Value : m.Groups["sign2"].Success ? m.Groups["sign2"].Value : "";
            if (s == "+") sign = 1;
            else if (s.Length > 0) sign = -1;
            if (m.Groups["open"].Success && m.Groups["close"].Success) sign = -1;
            string suffix = m.Groups["suffix"].Success ? m.Groups["suffix"].Value.ToUpperInvariant() : "";
            if (suffix == "CR") sign = 1;
            else if (suffix == "DR" || suffix == "-") sign = -1;
            return v;
        }

        static bool IsMoney(string text) { int s; return text.Contains(".") && ParseMoney(text, out s).HasValue; }

        class Column { public string Name; public double X, EndX; }

        class Raw
        {
            public string DateText; public int A, B, Year, Month, Day; public bool Numeric, Named;
            public string Description = "", Details = "";
            public string AmountText, DebitText, CreditText, FeeText;
            public List<string> OtherMoney = new List<string>();
            public bool Pending; public int Page; public double Y;
        }

        /// <summary>Reads the statement. Leave the two choices null to have them worked out from the statement.</summary>
        public static Statement Read(List<PdfLine> lines, bool? unsignedIsOut = null, bool? dayFirst = null)
        {
            var st = new Statement();
            if (lines.Count == 0) throw new PdfReadException(S.PdfNoText);

            // The period, from the first "October 2026" style text.
            int periodYear = 0, periodMonth = 0;
            foreach (var l in lines.Take(80))
            {
                var m = PeriodText.Match(l.Text);
                if (m.Success) { periodYear = int.Parse(m.Groups["y"].Value); periodMonth = MonthNumber(m.Groups["m"].Value); st.Period = CultureInfo.CurrentCulture.DateTimeFormat.GetMonthName(periodMonth) + " " + periodYear; break; }
            }

            FindBalances(lines, st);

            var raws = new List<Raw>();
            List<Column> columns = null;
            Raw last = null;
            foreach (var line in lines)
            {
                var hdr = HeaderOf(line);
                if (hdr != null) { columns = hdr; last = null; continue; }
                var first = line.Cells[0];
                var r = DateAtStart(first.Text);
                if (r == null)
                {
                    // A second line of a description, right under it.
                    if (last != null && columns != null && line.Page == last.Page && last.Y - line.Y < 16 && line.Cells.All(c => !IsMoney(c.Text)))
                    {
                        var descCol = columns.FirstOrDefault(c => c.Name == "description");
                        if (descCol != null && line.Cells.Count == 1 && Math.Abs(first.X - descCol.X) < 6) last.Description += " " + first.Text;
                    }
                    else last = null;
                    continue;
                }
                r.Page = line.Page; r.Y = line.Y;
                string rest = first.Text.Substring(r.DateText.Length).Trim();
                var cells = line.Cells.Skip(1).ToList();
                if (rest.Length > 0) cells.Insert(0, new PdfCell { Text = rest, X = first.X + 1, EndX = first.EndX });
                foreach (var c in cells)
                {
                    if (c.Text.IndexOf("pending", StringComparison.OrdinalIgnoreCase) >= 0) r.Pending = true;
                    string col = columns == null ? null : ColumnFor(columns, c);
                    if (IsMoney(c.Text))
                    {
                        if (col == "amount" && r.AmountText == null) r.AmountText = c.Text;
                        else if (col == "debit" && r.DebitText == null) r.DebitText = c.Text;
                        else if (col == "credit" && r.CreditText == null) r.CreditText = c.Text;
                        else if (col == "fee" && r.FeeText == null) r.FeeText = c.Text;
                        else if (col == "balance") { }
                        else r.OtherMoney.Add(c.Text);
                    }
                    else if (col == "details") r.Details = (r.Details + " " + c.Text).Trim();
                    else r.Description = (r.Description + " " + c.Text).Trim();
                }
                // Without headings: the first amount is the transaction; a last one is the running balance.
                if (r.AmountText == null && r.DebitText == null && r.CreditText == null && r.OtherMoney.Count > 0) r.AmountText = r.OtherMoney[0];
                if (r.AmountText == null && r.DebitText == null && r.CreditText == null) { last = null; continue; }
                raws.Add(r);
                last = r;
            }
            if (raws.Count == 0) throw new PdfReadException(S.PdfNoTransactions);

            // Day and month order, for dates like 03/04.
            st.HasNumericDates = raws.Any(r => r.Numeric);
            if (dayFirst.HasValue) st.DayFirst = dayFirst.Value;
            else st.DayFirst = raws.Any(r => r.Numeric && r.A > 12) && !raws.Any(r => r.Numeric && r.B > 12);

            // Signs: amounts in one column with no sign are either all out or all in.
            st.HasSigned = raws.Any(r => r.AmountText != null && SignOf(r.AmountText) != 0);
            st.HasUnsigned = raws.Any(r => r.AmountText != null && SignOf(r.AmountText) == 0);
            if (unsignedIsOut.HasValue) st.UnsignedIsOut = unsignedIsOut.Value;
            else
            {
                // Try both and keep the one that makes the statement add up; failing that, a "+" on some
                // amounts means the others are money out, and a "-" means the others are money in.
                var asOut = Build(raws, st, true, periodYear, periodMonth);
                var asIn = Build(raws, st, false, periodYear, periodMonth);
                bool outAdds = st.StartBalance.HasValue && st.EndBalance.HasValue && Math.Abs(st.StartBalance.Value + asOut.Sum(l => l.Amount) - st.EndBalance.Value) < 0.005m;
                bool inAdds = st.StartBalance.HasValue && st.EndBalance.HasValue && Math.Abs(st.StartBalance.Value + asIn.Sum(l => l.Amount) - st.EndBalance.Value) < 0.005m;
                if (outAdds != inAdds) st.UnsignedIsOut = outAdds;
                else if (raws.Any(r => r.AmountText != null && SignOf(r.AmountText) > 0)) st.UnsignedIsOut = true;
                else if (raws.Any(r => r.AmountText != null && SignOf(r.AmountText) < 0)) st.UnsignedIsOut = false;
                else st.UnsignedIsOut = true;
            }
            st.Lines = Build(raws, st, st.UnsignedIsOut, periodYear, periodMonth);
            return st;
        }

        static int SignOf(string money) { int s; ParseMoney(money, out s); return s; }

        static List<StatementLine> Build(List<Raw> raws, Statement st, bool unsignedIsOut, int periodYear, int periodMonth)
        {
            var list = new List<StatementLine>();
            foreach (var r in raws)
            {
                DateTime date;
                if (!DateOf(r, st.DayFirst, periodYear, periodMonth, out date)) throw new PdfReadException(S.PdfBadDate(r.DateText, r.Page));
                decimal amount = 0;
                int sign;
                if (r.AmountText != null)
                {
                    decimal v = ParseMoney(r.AmountText, out sign).Value;
                    amount = sign > 0 ? v : sign < 0 ? -v : (unsignedIsOut ? -v : v);
                }
                else
                {
                    if (r.DebitText != null) amount -= ParseMoney(r.DebitText, out sign).Value;
                    if (r.CreditText != null) amount += ParseMoney(r.CreditText, out sign).Value;
                }
                list.Add(new StatementLine { Date = date, Description = r.Description, Details = r.Details, Amount = amount, Pending = r.Pending, Page = r.Page });
                if (r.FeeText != null)
                {
                    decimal fee = ParseMoney(r.FeeText, out sign).Value;
                    if (fee != 0) list.Add(new StatementLine { Date = date, Description = S.FeeFor(r.Description), Details = r.Details, Amount = -fee, Pending = r.Pending, Page = r.Page, IsFee = true });
                }
            }
            return list;
        }

        /// <summary>
        /// Reads a date written any of the usual ways. A date without a year takes the statement's year.
        /// <paramref name="ambiguous"/> is set for dates like 03/04 whose order matters.
        /// </summary>
        public static bool TryParseDate(string text, bool dayFirst, int periodYear, int periodMonth, out DateTime date, out bool ambiguous)
        {
            date = default(DateTime);
            ambiguous = false;
            text = Regex.Replace((text ?? "").Trim().Replace("'", "/"), @"\s*/\s*", "/");
            var r = DateAtStart(text);
            if (r == null) return false;
            if (r.Numeric) ambiguous = r.A <= 12 && r.B <= 12 && r.A != r.B;
            return DateOf(r, dayFirst, periodYear, periodMonth, out date);
        }

        /// <summary>For dates like 13/04: is the first number a day (it can't be a month)?</summary>
        public static bool? DayFirstFrom(IEnumerable<string> dates)
        {
            bool dayFirst = false, monthFirst = false;
            foreach (var t in dates)
            {
                var r = DateAtStart((t ?? "").Trim().Replace("'", "/"));
                if (r == null || !r.Numeric) continue;
                if (r.A > 12) dayFirst = true;
                if (r.B > 12) monthFirst = true;
            }
            if (dayFirst && !monthFirst) return true;
            if (monthFirst && !dayFirst) return false;
            return null;
        }

        static Raw DateAtStart(string text)
        {
            Match m;
            if ((m = IsoDate.Match(text)).Success)
                return new Raw { DateText = m.Value, Year = int.Parse(m.Groups["y"].Value), Month = int.Parse(m.Groups["m"].Value), Day = int.Parse(m.Groups["d"].Value) };
            if ((m = NamedDate.Match(text)).Success)
                return new Raw { DateText = m.Value, Named = true, Month = MonthNumber(m.Groups["m"].Value), Day = int.Parse(m.Groups["d"].Value), Year = m.Groups["y"].Success ? int.Parse(m.Groups["y"].Value) : 0 };
            if ((m = DayMonthDate.Match(text)).Success)
                return new Raw { DateText = m.Value, Named = true, Month = MonthNumber(m.Groups["m"].Value), Day = int.Parse(m.Groups["d"].Value), Year = m.Groups["y"].Success ? int.Parse(m.Groups["y"].Value) : 0 };
            if ((m = NumericDate.Match(text)).Success)
            {
                int a = int.Parse(m.Groups["a"].Value), b = int.Parse(m.Groups["b"].Value);
                if (a < 1 || b < 1 || (a > 12 && b > 12) || a > 31 || b > 31) return null;
                int y = 0;
                if (m.Groups["y"].Success) { y = int.Parse(m.Groups["y"].Value); if (y < 100) y += 2000; }
                return new Raw { DateText = m.Value, Numeric = true, A = a, B = b, Year = y };
            }
            return null;
        }

        static bool DateOf(Raw r, bool dayFirst, int periodYear, int periodMonth, out DateTime date)
        {
            int month = r.Month, day = r.Day;
            if (r.Numeric) { month = dayFirst ? r.B : r.A; day = dayFirst ? r.A : r.B; }
            int year = r.Year;
            if (year == 0)
            {
                year = periodYear > 0 ? periodYear : Schedule.Today.Year;
                // A December line on a January statement belongs to the year before.
                if (periodMonth > 0 && month - periodMonth > 6) year--;
                else if (periodMonth > 0 && periodMonth - month > 6) year++;
            }
            date = default(DateTime);
            if (month < 1 || month > 12 || day < 1 || day > DateTime.DaysInMonth(year, month)) return false;
            date = new DateTime(year, month, day);
            return true;
        }

        static List<Column> HeaderOf(PdfLine line)
        {
            var cols = new List<Column>();
            bool hasDate = false, hasMoney = false;
            foreach (var c in line.Cells)
            {
                string t = c.Text.Trim().ToLowerInvariant().TrimEnd(':');
                string name = null;
                if (t == "date" || t == "posted" || t == "post date" || t == "transaction date" || t == "posting date" || t == "trans date") { name = "date"; hasDate = true; }
                else if (t == "description" || t == "transaction" || t == "transaction description" || t == "payee" || t == "merchant" || t == "details of transaction") name = "description";
                else if (t == "details" || t == "type" || t == "memo") name = "details";
                else if (t == "amount" || t == "amount ($)" || t == "transaction amount") { name = "amount"; hasMoney = true; }
                else if (t.StartsWith("withdrawal") || t.StartsWith("debit") || t == "money out" || t == "payments" || t == "charges") { name = "debit"; hasMoney = true; }
                else if (t.StartsWith("deposit") || t.StartsWith("credit") || t == "money in" || t == "additions") { name = "credit"; hasMoney = true; }
                else if (t == "fee" || t == "fees") name = "fee";
                else if (t == "balance" || t == "running balance" || t == "daily balance") name = "balance";
                if (name != null) cols.Add(new Column { Name = name, X = c.X, EndX = c.EndX });
            }
            return hasDate && hasMoney ? cols : null;
        }

        static string ColumnFor(List<Column> cols, PdfCell c)
        {
            if (IsMoney(c.Text))
            {
                // Amounts line up on the right edge of their heading (or at least overlap it).
                var money = cols.Where(k => k.Name == "amount" || k.Name == "debit" || k.Name == "credit" || k.Name == "fee" || k.Name == "balance").ToList();
                if (money.Count == 0) return null;
                return money.OrderBy(k => Math.Min(Math.Abs(k.EndX - c.EndX), Math.Abs(k.X - c.X))).First().Name;
            }
            var text = cols.Where(k => k.Name == "description" || k.Name == "details").ToList();
            if (text.Count == 0) return "description";
            return text.OrderBy(k => Math.Abs(k.X - c.X)).First().Name;
        }

        static readonly Regex StartLabel = new Regex(@"^(beginning|opening|previous|starting|start) balance|^balance forward|^previous statement balance", RegexOptions.IgnoreCase);
        static readonly Regex EndLabel = new Regex(@"^(ending|closing|new|current|end) balance|^balance at end", RegexOptions.IgnoreCase);
        static readonly Regex BalanceOn = new Regex(@"^balance (on|as of)\b", RegexOptions.IgnoreCase);

        static void FindBalances(List<PdfLine> lines, Statement st)
        {
            for (int i = 0; i < lines.Count && (!st.StartBalance.HasValue || !st.EndBalance.HasValue); i++)
            {
                var line = lines[i];
                var labels = line.Cells.Where(c => StartLabel.IsMatch(c.Text) || EndLabel.IsMatch(c.Text) || BalanceOn.IsMatch(c.Text)).ToList();
                if (labels.Count == 0) continue;
                // "Balance on Oct 1 ... Balance on Oct 31": the first is the start and the last the end.
                var onLabels = labels.Where(c => BalanceOn.IsMatch(c.Text)).ToList();
                foreach (var label in labels)
                {
                    bool isStart = StartLabel.IsMatch(label.Text) || (BalanceOn.IsMatch(label.Text) && onLabels.Count >= 2 && label == onLabels.First());
                    bool isEnd = EndLabel.IsMatch(label.Text) || (BalanceOn.IsMatch(label.Text) && onLabels.Count >= 2 && label == onLabels.Last());
                    if (!isStart && !isEnd) continue;
                    // The amount: in the same cell, later on the same line, or in the next line under the label.
                    decimal? v = AmountIn(label.Text.Substring(Math.Min(label.Text.Length, Regex.Match(label.Text, @"balance[^$\d]*", RegexOptions.IgnoreCase).Index + Regex.Match(label.Text, @"balance[^$\d]*", RegexOptions.IgnoreCase).Length)));
                    if (!v.HasValue)
                    {
                        var after = line.Cells.SkipWhile(c => c != label).Skip(1).FirstOrDefault(c => IsMoney(c.Text) && !labels.Any(l => l != label && l.X < c.X && l.X > label.X));
                        if (after != null && labels.Count == 1) v = Signed(after.Text);
                    }
                    if (!v.HasValue && i + 1 < lines.Count && lines[i + 1].Page == line.Page)
                    {
                        double center = (label.X + label.EndX) / 2;
                        var under = lines[i + 1].Cells.Where(c => IsMoney(c.Text)).OrderBy(c => Math.Abs((c.X + c.EndX) / 2 - center)).FirstOrDefault();
                        if (under != null && Math.Abs((under.X + under.EndX) / 2 - center) < 80) v = Signed(under.Text);
                    }
                    if (!v.HasValue) continue;
                    if (isStart && !st.StartBalance.HasValue) st.StartBalance = v;
                    else if (isEnd && !st.EndBalance.HasValue) st.EndBalance = v;
                }
            }
        }

        static decimal? AmountIn(string text)
        {
            var m = Regex.Match(text, @"[+\-−]?\s*\(?\$?\s*\d{1,3}(?:,\d{3})*\.\d{2}\)?");
            return m.Success ? Signed(m.Value) : null;
        }

        static decimal? Signed(string money)
        {
            int sign;
            var v = ParseMoney(money, out sign);
            if (!v.HasValue) return null;
            return sign < 0 ? -v.Value : v.Value;
        }
    }
}
