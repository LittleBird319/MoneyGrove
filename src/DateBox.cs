// Money Grove - a date field you type into like any text field.
// The Windows date picker splits a date into separate parts (weekday, month, day, year) and typing goes into
// whichever part has focus, so typing 12/01/27 could come out as June 12, 2001. This is a plain text box:
// type the date any common way, and it's read when you leave the field (or save) and shown written out in full.

using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Windows.Forms;

namespace MoneyGrove
{
    public class DateBox : TextBox
    {
        DateTime _value = Schedule.Today;
        bool _setting;

        public event EventHandler ValueChanged;

        public DateBox()
        {
            AccessibleDescription = S.DateBoxHint;
            Text = Show(_value);
        }

        /// <summary>The date shown. Reading it also takes in anything typed that hasn't been read yet.</summary>
        public DateTime Value
        {
            get
            {
                DateTime d;
                if (!_setting && TryRead(out d)) return d;
                return _value;
            }
            set
            {
                var d = value.Date;
                bool changed = d != _value;
                _value = d;
                _setting = true;
                Text = Show(d);
                _setting = false;
                if (changed && ValueChanged != null) ValueChanged(this, EventArgs.Empty);
            }
        }

        /// <summary>True when the text in the field is a date Money Grove can read.</summary>
        public bool IsValid { get { DateTime d; return TryRead(out d); } }

        bool TryRead(out DateTime d) { return TryParse(Text, Schedule.Today, DayFirst, out d); }

        static string Show(DateTime d) { return d.ToString("dddd, MMMM d, yyyy", CultureInfo.CurrentCulture); }

        /// <summary>Whether this computer writes the day before the month (as in 1/12/2027 for 1 December).</summary>
        public static bool DayFirst
        {
            get
            {
                var p = CultureInfo.CurrentCulture.DateTimeFormat.ShortDatePattern.ToLowerInvariant();
                int d = p.IndexOf('d'), m = p.IndexOf('m');
                return d >= 0 && m >= 0 && d < m;
            }
        }

        /// <summary>Reads what was typed and writes it out in full; returns false (leaving the text) if it can't be read.</summary>
        public bool Commit()
        {
            DateTime d;
            if (!TryRead(out d)) return false;
            if (d != _value || Text != Show(d)) Value = d;
            return true;
        }

        protected override void OnEnter(EventArgs e)
        {
            base.OnEnter(e);
            // Select everything, so typing replaces the date. After a mouse click Windows places the caret, so do it once things settle.
            SelectAll();
            if (IsHandleCreated) BeginInvoke((Action)(() => { if (Focused) SelectAll(); }));
        }

        protected override void OnLeave(EventArgs e)
        {
            base.OnLeave(e);
            if (!Commit()) Speech.Say(S.DateNotRead(Text), false);
        }

        protected override void OnKeyDown(KeyEventArgs e)
        {
            int days = 0, months = 0;
            switch (e.KeyCode)
            {
                case Keys.Up: if (e.Control) months = 12; else days = 1; break;
                case Keys.Down: if (e.Control) months = -12; else days = -1; break;
                case Keys.PageUp: months = 1; break;
                case Keys.PageDown: months = -1; break;
            }
            if ((days != 0 || months != 0) && !e.Alt && !e.Shift)
            {
                e.Handled = true;
                e.SuppressKeyPress = true;
                DateTime d;
                if (!TryRead(out d)) { Speech.Say(S.DateNotRead(Text)); return; }
                try { d = days != 0 ? d.AddDays(days) : d.AddMonths(months); } catch (ArgumentOutOfRangeException) { return; }
                Value = d;
                SelectAll();
                Speech.Say(Show(d));
                return;
            }
            base.OnKeyDown(e);
        }

        static readonly string[] MonthNames = { "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december" };
        static readonly string[] DayNames = { "sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday" };

        /// <summary>
        /// Reads a typed date: 12/1/27, 12/01/2027, 12-1-27, 12.1.27, 12/1 (this year), 120127, 12012027, 2027-12-01,
        /// Dec 1 2027, December 1, 1 December 2027, Wednesday, December 1, 2027, today, tomorrow, yesterday.
        /// Two-digit years are in the 2000s. dayFirst reads 1/12/27 as 1 December.
        /// </summary>
        public static bool TryParse(string text, DateTime today, bool dayFirst, out DateTime date)
        {
            date = today;
            if (text == null) return false;
            var s = text.Trim().ToLowerInvariant();
            if (s.Length == 0) return false;
            if (s == "today" || s == "now") { date = today.Date; return true; }
            if (s == "tomorrow") { date = today.Date.AddDays(1); return true; }
            if (s == "yesterday") { date = today.Date.AddDays(-1); return true; }

            var tokens = new List<string>();
            var cur = new System.Text.StringBuilder();
            Action flush = () => { if (cur.Length > 0) { tokens.Add(cur.ToString()); cur.Clear(); } };
            foreach (char c in s)
            {
                bool digit = char.IsDigit(c), letter = char.IsLetter(c);
                if (!digit && !letter) { flush(); continue; }
                if (cur.Length > 0 && char.IsDigit(cur[cur.Length - 1]) != digit) flush();
                cur.Append(c);
            }
            flush();
            // "1st", "2nd", "3rd", "4th" after a number.
            tokens = tokens.Where(t => !(t == "st" || t == "nd" || t == "rd" || t == "th" || t == "of")).ToList();

            int year = -1, month = -1, day = -1;
            var words = tokens.Where(t => char.IsLetter(t[0])).ToList();
            var numbers = tokens.Where(t => char.IsDigit(t[0])).ToList();
            if (words.Count > 0)
            {
                foreach (var w in words)
                {
                    if (DayNames.Any(dn => w.Length >= 3 && dn.StartsWith(w, StringComparison.Ordinal))) continue;
                    int m = Array.FindIndex(MonthNames, mn => w.Length >= 3 && mn.StartsWith(w, StringComparison.Ordinal));
                    if (m < 0 || month >= 0) return false;
                    month = m + 1;
                }
                if (month < 0) return false;
                foreach (var n in numbers)
                {
                    int v;
                    if (!int.TryParse(n, out v)) return false;
                    if (n.Length <= 2 && day < 0) day = v;
                    else if (year < 0) year = n.Length <= 2 ? 2000 + v : v;
                    else return false;
                }
                if (day < 0) return false;
            }
            else if (numbers.Count == 1)
            {
                var n = numbers[0];
                if (n.Length == 8 && (n.StartsWith("20") || n.StartsWith("21")) && int.Parse(n.Substring(4, 2)) <= 12)
                {
                    // 20271201
                    year = int.Parse(n.Substring(0, 4)); month = int.Parse(n.Substring(4, 2)); day = int.Parse(n.Substring(6, 2));
                }
                else if (n.Length == 4 || n.Length == 6 || n.Length == 8)
                {
                    int a = int.Parse(n.Substring(0, 2)), b = int.Parse(n.Substring(2, 2));
                    if (dayFirst) { day = a; month = b; } else { month = a; day = b; }
                    if (n.Length == 6) year = 2000 + int.Parse(n.Substring(4, 2));
                    else if (n.Length == 8) year = int.Parse(n.Substring(4, 4));
                }
                else return false;
            }
            else if (numbers.Count == 2 || numbers.Count == 3)
            {
                var v = new int[numbers.Count];
                for (int i = 0; i < v.Length; i++) if (numbers[i].Length > 4 || !int.TryParse(numbers[i], out v[i])) return false;
                if (numbers[0].Length == 4)
                {
                    if (v.Length != 3) return false;
                    year = v[0]; month = v[1]; day = v[2];
                }
                else
                {
                    if (dayFirst) { day = v[0]; month = v[1]; } else { month = v[0]; day = v[1]; }
                    if (v.Length == 3) year = numbers[2].Length <= 2 ? 2000 + v[2] : v[2];
                }
            }
            else return false;

            if (year < 0) year = today.Year;
            if (year < 1900 || year > 2200 || month < 1 || month > 12 || day < 1 || day > DateTime.DaysInMonth(year, month)) return false;
            date = new DateTime(year, month, day);
            return true;
        }
    }
}
