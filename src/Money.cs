// Money Grove - writing and reading amounts.
// Formats follow the Windows regional settings. Negative amounts are written "-$12.40"
// on screen and "minus $12.40" in speech, never in accounting brackets, so screen readers say them clearly.

using System;
using System.Globalization;

namespace MoneyGrove
{
    public static class Money
    {
        static NumberFormatInfo _nfi;

        static NumberFormatInfo Nfi
        {
            get
            {
                if (_nfi == null)
                {
                    _nfi = (NumberFormatInfo)CultureInfo.CurrentCulture.NumberFormat.Clone();
                }
                return _nfi;
            }
        }

        /// <summary>Plain positive amount with the currency symbol, e.g. $12.40.</summary>
        public static string Plain(decimal amount)
        {
            return Math.Abs(amount).ToString("C", Nfi);
        }

        /// <summary>For the screen: -$12.40 or $12.40.</summary>
        public static string Show(decimal amount)
        {
            return (amount < 0 ? "-" : "") + Plain(amount);
        }

        /// <summary>For speech: "minus $12.40" or "$12.40".</summary>
        public static string Say(decimal amount)
        {
            return (amount < 0 ? S.Minus + " " : "") + Plain(amount);
        }

        /// <summary>A balance described for its account type. Credit cards say "owed".</summary>
        public static string Balance(Account a, decimal balance, bool speech)
        {
            if (a != null && a.IsCredit)
            {
                if (balance < 0) return S.Owed(Plain(balance));
                if (balance > 0) return S.CreditOnCard(Plain(balance));
                return S.Owed(Plain(0));
            }
            return speech ? Say(balance) : Show(balance);
        }

        /// <summary>Reads what the user typed. Accepts 12, 12.4, $12.40, 1,234.50. Signs are ignored; the kind decides direction.</summary>
        public static bool TryParse(string text, out decimal amount)
        {
            amount = 0;
            if (text == null) return false;
            // Keep only digits and the separators; drop currency symbols, signs, brackets and spaces.
            var sb = new System.Text.StringBuilder();
            foreach (char ch in text.Replace(Nfi.CurrencySymbol, ""))
            {
                if (char.IsDigit(ch) || ch == '.' || ch == ',' || Nfi.NumberDecimalSeparator.IndexOf(ch) >= 0 || Nfi.NumberGroupSeparator.IndexOf(ch) >= 0)
                    sb.Append(ch);
            }
            string t = sb.ToString();
            if (t.Length == 0) return false;
            decimal d;
            if (decimal.TryParse(t, NumberStyles.Number, Nfi, out d) || decimal.TryParse(t, NumberStyles.Number, CultureInfo.InvariantCulture, out d))
            {
                amount = Math.Round(Math.Abs(d), 2);
                return true;
            }
            return false;
        }

        /// <summary>Amount as it should be put back in a text box for editing.</summary>
        public static string ForEditing(decimal amount)
        {
            return Math.Abs(amount).ToString("0.00", Nfi);
        }

        public static string ShowDate(DateTime d)
        {
            return d.ToString("d", CultureInfo.CurrentCulture);
        }

        public static string SayDate(DateTime d)
        {
            return d.ToString("MMMM d, yyyy", CultureInfo.CurrentCulture);
        }
    }
}
