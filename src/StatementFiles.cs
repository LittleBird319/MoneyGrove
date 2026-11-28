using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace MoneyGrove
{
    public enum StatementFileType { Pdf, Csv, Ofx, Qif, Mtf }

    /// <summary>Reads the simpler statement files: OFX and QFX, QIF, and CSV. Each gives the same Statement as a PDF.</summary>
    public static class StatementFiles
    {
        /// <summary>What kind of file this is, from its contents first and its name second.</summary>
        public static StatementFileType Detect(string path, byte[] data)
        {
            string head = Encoding.ASCII.GetString(data, 0, Math.Min(data.Length, 2048));
            if (head.Contains("%PDF")) return StatementFileType.Pdf;
            if (head.IndexOf("OFXHEADER", StringComparison.OrdinalIgnoreCase) >= 0 || head.IndexOf("<OFX>", StringComparison.OrdinalIgnoreCase) >= 0 || head.IndexOf("<?OFX", StringComparison.OrdinalIgnoreCase) >= 0) return StatementFileType.Ofx;
            string trimmed = head.TrimStart('\uFEFF', ' ', '\r', '\n', '\t');
            if (trimmed.StartsWith("{", StringComparison.Ordinal) && trimmed.Contains("#ver")) return StatementFileType.Mtf;
            if (trimmed.StartsWith("!", StringComparison.Ordinal)) return StatementFileType.Qif;
            string ext = Path.GetExtension(path).ToLowerInvariant();
            if (ext == ".ofx" || ext == ".qfx") return StatementFileType.Ofx;
            if (ext == ".qif") return StatementFileType.Qif;
            if (ext == ".mtf") return StatementFileType.Mtf;
            return StatementFileType.Csv;
        }

        public static string Text(byte[] data)
        {
            // UTF-8 when it's valid, otherwise the Windows code page most banks use.
            try { return new UTF8Encoding(false, true).GetString(data).TrimStart('﻿'); }
            catch (DecoderFallbackException) { return Encoding.GetEncoding(1252).GetString(data); }
        }

        /// <summary>Money written loosely: "-1,234.56", "(12.40)", "1.234,56" with a comma decimal, "$5".</summary>
        public static decimal? Money(string text, bool commaDecimal = false)
        {
            if (text == null) return null;
            string t = text.Trim().Replace("−", "-").Replace("$", "").Replace("€", "").Replace("£", "").Replace(" ", "").Replace(" ", "");
            if (t.Length == 0) return null;
            bool negative = false;
            if (t.StartsWith("(") && t.EndsWith(")")) { negative = true; t = t.Substring(1, t.Length - 2); }
            if (t.EndsWith("-")) { negative = true; t = t.Substring(0, t.Length - 1); }
            if (t.StartsWith("-")) { negative = !negative; t = t.Substring(1); }
            else if (t.StartsWith("+")) t = t.Substring(1);
            if (t.EndsWith("CR", StringComparison.OrdinalIgnoreCase)) t = t.Substring(0, t.Length - 2);
            else if (t.EndsWith("DR", StringComparison.OrdinalIgnoreCase)) { negative = true; t = t.Substring(0, t.Length - 2); }
            if (commaDecimal) t = t.Replace(".", "").Replace(",", ".");
            else t = t.Replace(",", "");
            decimal v;
            if (!Regex.IsMatch(t, @"^\d+(\.\d+)?$") || !decimal.TryParse(t, NumberStyles.AllowDecimalPoint, CultureInfo.InvariantCulture, out v)) return null;
            return negative ? -v : v;
        }

        static string PeriodOf(IEnumerable<DateTime> dates)
        {
            var list = dates.ToList();
            if (list.Count == 0) return null;
            DateTime first = list.Min(), last = list.Max();
            if (first.Year == last.Year && first.Month == last.Month) return first.ToString("MMMM yyyy", CultureInfo.CurrentCulture);
            return first.ToString(first.Year == last.Year ? "MMMM d" : "MMMM d, yyyy", CultureInfo.CurrentCulture) + " to " + last.ToString("MMMM d, yyyy", CultureInfo.CurrentCulture);
        }

        // ------------------------------------------------------------------ OFX and QFX

        static string Tag(string block, string name)
        {
            // SGML OFX leaves tags unclosed: the value runs to the next "<" or the end of the line.
            var m = Regex.Match(block, "<" + name + @">\s*([^<\r\n]*)", RegexOptions.IgnoreCase);
            return m.Success ? System.Net.WebUtility.HtmlDecode(m.Groups[1].Value.Trim()) : null;
        }

        static DateTime? OfxDate(string s)
        {
            if (string.IsNullOrEmpty(s) || s.Length < 8) return null;
            DateTime d;
            return DateTime.TryParseExact(s.Substring(0, 8), "yyyyMMdd", CultureInfo.InvariantCulture, DateTimeStyles.None, out d) ? d : (DateTime?)null;
        }

        public static Statement ReadOfx(string text)
        {
            var st = new Statement { FileKind = "OFX file", UnsignedIsOut = false };
            var blocks = Regex.Matches(text, @"<STMTTRN>(.*?)(?:</STMTTRN>|(?=<STMTTRN>)|(?=</BANKTRANLIST>))", RegexOptions.IgnoreCase | RegexOptions.Singleline);
            foreach (Match m in blocks)
            {
                string b = m.Groups[1].Value;
                var date = OfxDate(Tag(b, "DTPOSTED")) ?? OfxDate(Tag(b, "DTUSER"));
                string amt = Tag(b, "TRNAMT");
                var amount = Money(amt, amt != null && amt.Contains(",") && !amt.Contains("."));
                if (!date.HasValue || !amount.HasValue) throw new PdfReadException(S.FileBadRow("transaction", st.Lines.Count + 1));
                string name = Tag(b, "NAME") ?? "";
                string memo = Tag(b, "MEMO") ?? "";
                string check = Tag(b, "CHECKNUM");
                if (name.Length == 0) { name = memo; memo = ""; }
                if (!string.IsNullOrEmpty(check)) memo = (S.CheckNumber(check) + " " + memo).Trim();
                st.Lines.Add(new StatementLine { Date = date.Value, Description = name, Details = memo, Amount = amount.Value, Id = Tag(b, "FITID") });
            }
            if (st.Lines.Count == 0) throw new PdfReadException(S.FileNoTransactions);
            var ledger = Regex.Match(text, @"<LEDGERBAL>(.*?)(?:</LEDGERBAL>|<AVAILBAL>|</STMTRS>|</CCSTMTRS>)", RegexOptions.IgnoreCase | RegexOptions.Singleline);
            if (ledger.Success)
            {
                var end = Money(Tag(ledger.Groups[1].Value, "BALAMT"));
                if (end.HasValue) st.EndBalance = end;
            }
            var start = OfxDate(Tag(text, "DTSTART")); var stop = OfxDate(Tag(text, "DTEND"));
            st.Lines = st.Lines.OrderBy(l => l.Date).ToList();
            st.Period = start.HasValue && stop.HasValue ? PeriodOf(new[] { start.Value, stop.Value.AddDays(stop.Value.TimeOfDay == TimeSpan.Zero && stop.Value.Day == 1 ? -1 : 0) }) : PeriodOf(st.Lines.Select(l => l.Date));
            st.HasSigned = true;
            return st;
        }

        // ------------------------------------------------------------------ QIF

        /// <summary>The dates of a QIF file, for working out their order before reading it.</summary>
        public static List<string> QifDates(string text)
        {
            return text.Split('\n').Select(l => l.TrimEnd('\r')).Where(l => l.StartsWith("D")).Select(l => l.Substring(1)).ToList();
        }

        public static Statement ReadQif(string text, bool? dayFirst) { return ReadQif(text, dayFirst, false); }

        static Statement ReadQif(string text, bool? dayFirst, bool numberIsText)
        {
            var st = new Statement { FileKind = "QIF file", UnsignedIsOut = false };
            var dates = QifDates(text);
            st.DayFirst = dayFirst ?? StatementReader.DayFirstFrom(dates) ?? false;
            string section = "";
            StatementLine cur = null;
            bool haveDate = false, haveAmount = false;
            int record = 0;
            string typeText = null;
            foreach (var raw in text.Split('\n'))
            {
                string line = raw.TrimEnd('\r');
                if (line.Length == 0) continue;
                if (line.StartsWith("!"))
                {
                    section = line.ToLowerInvariant();
                    continue;
                }
                // Only transaction sections: not account lists, categories, classes or memorized items.
                if (!(section.StartsWith("!type:bank") || section.StartsWith("!type:ccard") || section.StartsWith("!type:cash") || section.StartsWith("!type:oth"))) continue;
                char code = line[0];
                string val = line.Substring(1).Trim();
                if (cur == null) { cur = new StatementLine(); haveDate = haveAmount = false; }
                switch (code)
                {
                    case 'D':
                    {
                        DateTime d; bool amb;
                        if (!StatementReader.TryParseDate(val, st.DayFirst, Schedule.Today.Year, 0, out d, out amb)) throw new PdfReadException(S.FileBadDate(val, record + 1));
                        if (amb) st.HasNumericDates = true;
                        cur.Date = d; haveDate = true;
                        break;
                    }
                    case 'T':
                    case 'U':
                    {
                        if (haveAmount && code == 'U') break;
                        var a = Money(val, Regex.IsMatch(val, @",\d{2}$"));
                        if (!a.HasValue) throw new PdfReadException(S.FileBadAmount(val, record + 1));
                        cur.Amount = a.Value; haveAmount = true;
                        break;
                    }
                    case 'P': cur.Description = val; break;
                    case 'M': cur.Details = (cur.Details.StartsWith("Check ") ? cur.Details + " " : "") + val; break;
                    case 'N':
                        if (val.Length > 0 && val.All(char.IsDigit)) cur.Details = (S.CheckNumber(val) + " " + cur.Details).Trim();
                        else if (numberIsText && val.Length > 0) typeText = val;
                        break;
                    case 'C': cur.NotCleared = val.Length == 0; break;
                    case 'L':
                        if (val.StartsWith("[") && val.EndsWith("]")) cur.TransferAccountName = val.Substring(1, val.Length - 2).Trim();
                        else if (val.Length > 0) cur.Category = val.Replace(":", ": ").Replace("  ", " ");
                        break;
                    case '^':
                        record++;
                        if (typeText != null)
                        {
                            // Money Talks keeps a word like "bill" or "deposit" in the number field: keep it with the memo.
                            cur.Details = cur.Details.Length == 0 ? typeText : typeText + ": " + cur.Details;
                            typeText = null;
                        }
                        if (haveDate && haveAmount)
                        {
                            if (cur.Description.Length == 0) { cur.Description = cur.Details; cur.Details = ""; }
                            st.Lines.Add(cur);
                        }
                        cur = null;
                        break;
                }
            }
            if (cur != null && haveDate && haveAmount) st.Lines.Add(cur);
            if (st.Lines.Count == 0) throw new PdfReadException(S.FileNoTransactions);
            st.Lines = st.Lines.OrderBy(l => l.Date).ToList();   // oldest first, whatever order the file used
            st.Period = PeriodOf(st.Lines.Select(l => l.Date));
            st.HasSigned = true;
            return st;
        }

        // ------------------------------------------------------------------ Money Talks

        /// <summary>A Money Talks (APH) data file: a few settings between braces, then QIF-style transactions.</summary>
        public class MtfInfo { public decimal StartBalance, MinBalance; public string Institution; }

        public static MtfInfo MtfHeader(string text)
        {
            var info = new MtfInfo();
            var m = Regex.Match(text, @"^\s*\{(.*?)\}", RegexOptions.Singleline);
            if (!m.Success) return info;
            foreach (var raw in m.Groups[1].Value.Split('\n'))
            {
                var line = raw.Trim();
                if (!line.StartsWith("#")) continue;
                int sp = line.IndexOf(' ');
                string key = (sp < 0 ? line.Substring(1) : line.Substring(1, sp - 1)).ToLowerInvariant(), val = sp < 0 ? "" : line.Substring(sp + 1).Trim();
                if (key == "startbal") info.StartBalance = Money(val) ?? 0;
                else if (key == "minbal") info.MinBalance = Money(val) ?? 0;
                else if (key == "inst") info.Institution = val;
                // The account number is left alone on purpose: Money Grove doesn't keep it.
            }
            return info;
        }

        public static Statement ReadMtf(string text, bool? dayFirst)
        {
            var info = MtfHeader(text);
            string body = Regex.Replace(text, @"^\s*\{.*?\}", "", RegexOptions.Singleline);
            var st = ReadQif("!Type:Bank\n" + body, dayFirst, true);
            st.FileKind = "Money Talks file";
            st.StartBalance = info.StartBalance;
            return st;
        }

        // ------------------------------------------------------------------ CSV

        public static List<List<string>> CsvRows(string text)
        {
            // The separator: whichever of comma, semicolon and tab splits the first lines most evenly.
            var sample = text.Split('\n').Take(15).ToList();
            char sep = new[] { ',', ';', '\t' }.OrderByDescending(c => sample.Count(l => l.Count(ch => ch == c) > 0) * 100 + sample.Sum(l => l.Count(ch => ch == c))).First();
            var rows = new List<List<string>>();
            var row = new List<string>();
            var cell = new StringBuilder();
            bool quoted = false;
            for (int i = 0; i < text.Length; i++)
            {
                char c = text[i];
                if (quoted)
                {
                    if (c == '"' && i + 1 < text.Length && text[i + 1] == '"') { cell.Append('"'); i++; }
                    else if (c == '"') quoted = false;
                    else cell.Append(c);
                }
                else if (c == '"') quoted = true;
                else if (c == sep) { row.Add(cell.ToString().Trim()); cell.Clear(); }
                else if (c == '\n' || c == '\r')
                {
                    if (c == '\r' && i + 1 < text.Length && text[i + 1] == '\n') i++;
                    row.Add(cell.ToString().Trim()); cell.Clear();
                    if (row.Any(x => x.Length > 0)) rows.Add(row);
                    row = new List<string>();
                }
                else cell.Append(c);
            }
            row.Add(cell.ToString().Trim());
            if (row.Any(x => x.Length > 0)) rows.Add(row);
            return rows;
        }

        static bool LooksLikeDate(string s) { DateTime d; bool a; return StatementReader.TryParseDate(s, false, 2000, 0, out d, out a) || StatementReader.TryParseDate(s, true, 2000, 0, out d, out a); }
        static bool LooksLikeMoney(string s) { return s.Trim().Length > 0 && Money(s) != null; }

        /// <summary>The row with the column headings: the last row before the data that isn't data itself.</summary>
        public static int HeaderRow(List<List<string>> rows)
        {
            // The first row that has a date in it and is followed by another like it is where the data starts.
            for (int i = 0; i < rows.Count; i++)
            {
                bool isData = rows[i].Any(LooksLikeDate) && rows[i].Any(c => LooksLikeMoney(c) && !LooksLikeDate(c));
                if (!isData) continue;
                if (i + 1 < rows.Count && !(rows[i + 1].Any(LooksLikeDate))) continue;
                return i == 0 ? -1 : i - 1;
            }
            return 0;
        }

        static readonly string[][] Names =
        {
            new[] { "date", "transaction date", "trans date", "trans. date", "date of transaction", "booking date", "posting date", "posted date", "post date", "value date", "date posted" },
            new[] { "description", "payee", "name", "merchant", "merchant name", "transaction description", "narrative", "details", "transaction" },
            new[] { "amount", "transaction amount", "amt", "amount (usd)", "value" },
            new[] { "debit", "debits", "withdrawal", "withdrawals", "money out", "paid out", "debit amount", "charges", "outflow" },
            new[] { "credit", "credits", "deposit", "deposits", "money in", "paid in", "credit amount", "inflow" },
            new[] { "type", "transaction type", "credit/debit", "debit/credit", "dr/cr", "cr/dr" },
            new[] { "memo", "notes", "note", "reference", "additional info", "extended description" },
            new[] { "category" },
        };

        /// <summary>Works out which column is which, from the headings if there are any, otherwise from the values.</summary>
        public static CsvMap Guess(List<List<string>> rows)
        {
            var map = new CsvMap();
            int header = HeaderRow(rows);
            map.HeaderRow = header;
            int cols = rows.Max(r => r.Count);
            var data = rows.Skip(header + 1).Take(40).ToList();
            if (header >= 0)
            {
                var heads = rows[header].Select(h => h.Trim().ToLowerInvariant().TrimEnd(':', '.')).ToList();
                Func<int, int> find = kind =>
                {
                    foreach (var name in Names[kind])
                    {
                        int i = heads.IndexOf(name);
                        if (i >= 0) return i;
                    }
                    return -1;
                };
                map.Date = find(0); map.Description = find(1); map.Amount = find(2); map.Out = find(3); map.In = find(4);
                map.Type = find(5); map.Memo = find(6); map.Category = find(7);
                // Chase calls its DEBIT/CREDIT column "Details": a column of only debit and credit is the type, not the description.
                if (map.Description >= 0 && data.All(r => r.Count <= map.Description || Regex.IsMatch(r[map.Description], @"^(debit|credit|dr|cr|check|dslip|deposit)?$", RegexOptions.IgnoreCase)))
                {
                    if (map.Type < 0) map.Type = map.Description;
                    map.Description = -1;
                    for (int i = 0; i < heads.Count && map.Description < 0; i++)
                        if (i != map.Type && Names[1].Contains(heads[i])) map.Description = i;
                }
                if (map.Amount >= 0) { map.Out = map.Out == map.Amount ? -1 : map.Out; }
            }
            // Fill in what the headings didn't say, from the values.
            if (map.Date < 0)
            {
                var dateCols = Enumerable.Range(0, cols).Where(i => data.Count > 0 && data.All(r => i < r.Count && LooksLikeDate(r[i]))).ToList();
                map.Date = dateCols.Count > 0 ? dateCols[0] : -1;
            }
            if (map.Amount < 0 && map.Out < 0 && map.In < 0)
            {
                var money = Enumerable.Range(0, cols).Where(i => i != map.Date && data.Count > 0 && data.All(r => i < r.Count && LooksLikeMoney(r[i]))).ToList();
                if (money.Count > 0) map.Amount = money[0];
            }
            if (map.Description < 0)
            {
                var used = new[] { map.Date, map.Amount, map.Out, map.In, map.Type, map.Memo, map.Category };
                var text = Enumerable.Range(0, cols).Where(i => !used.Contains(i) && data.Any(r => i < r.Count && r[i].Length > 0 && !LooksLikeMoney(r[i]) && !LooksLikeDate(r[i])))
                                     .OrderByDescending(i => data.Sum(r => i < r.Count ? r[i].Length : 0)).ToList();
                if (text.Count > 0) map.Description = text[0];
            }
            map.CommaDecimal = data.Any(r => r.Any(c => Regex.IsMatch(c.Trim(), @"^-?[\d.]*\d,\d{2}$"))) && !data.Any(r => r.Any(c => Regex.IsMatch(c.Trim(), @"^-?\$?[\d,]*\d\.\d{2}$")));
            var dates = map.Date < 0 ? new List<string>() : data.Where(r => map.Date < r.Count).Select(r => r[map.Date]).ToList();
            map.DayFirst = StatementReader.DayFirstFrom(dates) ?? false;
            return map;
        }

        /// <summary>
        /// Whether the guessed columns are sure enough to use without asking: the headings name the date, the description
        /// and the amount (or money in and out), and every row reads with them.
        /// </summary>
        public static bool Confident(List<List<string>> rows, CsvMap guess)
        {
            if (guess == null || guess.HeaderRow < 0 || guess.Date < 0 || guess.Description < 0) return false;
            if (guess.Amount < 0 && (guess.Out < 0 || guess.In < 0)) return false;
            try { return ReadCsv(rows, guess, true, guess.DayFirst).Lines.Count > 0; }
            catch (PdfReadException) { return false; }
        }

        /// <summary>Reads a CSV file with the given columns. Errors name the row, counting from the top of the file.</summary>
        public static Statement ReadCsv(List<List<string>> rows, CsvMap map, bool unsignedIsOut, bool dayFirst)
        {
            var st = new Statement { FileKind = "CSV file", UnsignedIsOut = unsignedIsOut, DayFirst = dayFirst };
            if (map.Date < 0 || (map.Amount < 0 && map.Out < 0 && map.In < 0)) throw new PdfReadException(S.CsvNeedColumns);
            Func<List<string>, int, string> at = (r, i) => i >= 0 && i < r.Count ? r[i].Trim() : "";
            for (int ri = map.HeaderRow + 1; ri < rows.Count; ri++)
            {
                var r = rows[ri];
                string dateText = at(r, map.Date);
                if (dateText.Length == 0 && r.All(c => !LooksLikeMoney(c))) continue;   // a blank or note row
                DateTime date; bool amb;
                if (!StatementReader.TryParseDate(dateText, dayFirst, Schedule.Today.Year, 0, out date, out amb))
                {
                    // Totals and notes at the end of the file have no date: skip them; anything else is a real problem.
                    if (!LooksLikeDate(dateText) && ri > map.HeaderRow + 1) continue;
                    throw new PdfReadException(S.FileBadDate(dateText, ri + 1));
                }
                if (amb) st.HasNumericDates = true;
                decimal amount;
                if (map.Amount >= 0 ? at(r, map.Amount).Length == 0 : at(r, map.Out).Length == 0 && at(r, map.In).Length == 0)
                    continue;   // no amount: a balance line, such as "Beginning balance as of 10/01"
                if (map.Amount >= 0)
                {
                    string t = at(r, map.Amount);
                    var a = Money(t, map.CommaDecimal);
                    if (!a.HasValue) throw new PdfReadException(S.FileBadAmount(t, ri + 1));
                    bool explicitSign = Regex.IsMatch(t.Trim(), @"^[\-+(−]|[\-)]$|CR$|DR$", RegexOptions.IgnoreCase);
                    string type = at(r, map.Type).ToLowerInvariant();
                    if (type.StartsWith("debit") || type == "dr" || type.StartsWith("withdraw") || type == "check") amount = -Math.Abs(a.Value);
                    else if (type.StartsWith("credit") || type == "cr" || type.StartsWith("deposit")) amount = Math.Abs(a.Value);
                    // When plain amounts are money out (a card's charges), a minus marks the exception: money in.
                    else if (explicitSign) amount = unsignedIsOut && a.Value < 0 ? -a.Value : a.Value;
                    else amount = unsignedIsOut ? -a.Value : a.Value;
                    if (explicitSign) st.HasSigned = true; else st.HasUnsigned = true;
                }
                else
                {
                    var o = Money(at(r, map.Out), map.CommaDecimal);
                    var i = Money(at(r, map.In), map.CommaDecimal);
                    if (!o.HasValue && !i.HasValue) throw new PdfReadException(S.FileBadAmount(at(r, map.Out) + at(r, map.In), ri + 1));
                    amount = (i ?? 0m) - Math.Abs(o ?? 0m);
                    if (i.HasValue && i.Value < 0 && !o.HasValue) amount = i.Value;   // some put money out as a negative in the same column
                }
                st.Lines.Add(new StatementLine
                {
                    Date = date, Description = at(r, map.Description), Details = at(r, map.Memo), Amount = amount,
                    Category = map.Category >= 0 ? at(r, map.Category) : null,
                    Pending = at(r, map.Type).IndexOf("pending", StringComparison.OrdinalIgnoreCase) >= 0
                });
            }
            if (st.Lines.Count == 0) throw new PdfReadException(S.FileNoTransactions);
            st.Lines = st.Lines.OrderBy(l => l.Date).ToList();   // oldest first, whatever order the file used
            st.Period = PeriodOf(st.Lines.Select(l => l.Date));
            return st;
        }

        /// <summary>Whether amounts without a sign are money out, before the reader has a choice saved.</summary>
        public static bool GuessUnsignedIsOut(List<List<string>> rows, CsvMap map, Account a)
        {
            if (map.Amount < 0) return false;
            var vals = rows.Skip(map.HeaderRow + 1).Select(r => map.Amount < r.Count ? r[map.Amount].Trim() : "").Where(t => t.Length > 0).ToList();
            bool anyMinus = vals.Any(t => t.StartsWith("-") || t.StartsWith("(") || t.StartsWith("−"));
            bool anyPlus = vals.Any(t => t.StartsWith("+"));
            if (anyPlus && !anyMinus) return true;
            if (anyMinus) return a != null && a.IsCredit && vals.Count(t => t.StartsWith("-")) * 2 < vals.Count;   // cards that show charges as plain numbers
            return true;   // nothing signed at all: most lines are spending
        }
    }

    /// <summary>Which column of a CSV file holds what. -1 for none. Saved with the account.</summary>
    public class CsvMap
    {
        public int HeaderRow = 0;   // -1: no headings
        public int Date = -1, Description = -1, Amount = -1, Out = -1, In = -1, Type = -1, Memo = -1, Category = -1;
        public bool CommaDecimal, DayFirst;

        public override string ToString()
        {
            return string.Join(";", new[] { HeaderRow, Date, Description, Amount, Out, In, Type, Memo, Category }.Select(i => i.ToString(CultureInfo.InvariantCulture))) + ";" + (CommaDecimal ? "1" : "0");
        }

        public static CsvMap Parse(string s)
        {
            if (string.IsNullOrEmpty(s)) return null;
            var p = s.Split(';');
            if (p.Length < 10) return null;
            int[] v = new int[9];
            for (int i = 0; i < 9; i++) if (!int.TryParse(p[i], NumberStyles.Integer, CultureInfo.InvariantCulture, out v[i])) return null;
            return new CsvMap { HeaderRow = v[0], Date = v[1], Description = v[2], Amount = v[3], Out = v[4], In = v[5], Type = v[6], Memo = v[7], Category = v[8], CommaDecimal = p[9] == "1" };
        }

        /// <summary>Does a saved map still fit this file (same number of columns and the date where it was)?</summary>
        public bool Fits(List<List<string>> rows)
        {
            int start = Math.Max(0, HeaderRow + 1);
            if (rows.Count <= start) return false;
            var r = rows[start];
            int max = new[] { Date, Description, Amount, Out, In, Type, Memo, Category }.Max();
            DateTime d; bool a;
            return max < r.Count && Date >= 0 && (StatementReader.TryParseDate(r[Date], false, 2000, 0, out d, out a) || StatementReader.TryParseDate(r[Date], true, 2000, 0, out d, out a));
        }
    }
}
