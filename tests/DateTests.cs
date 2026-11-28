using System; using System.Drawing; using MoneyGrove;
static class DateTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static void Is(string typed, int y, int m, int d, bool dayFirst = false){
    DateTime got; bool ok = DateBox.TryParse(typed, new DateTime(2026,11,22), dayFirst, out got);
    Check(ok && got == new DateTime(y,m,d), "date '" + typed + "' -> " + (ok ? got.ToString("yyyy-MM-dd") : "not read"));
  }
  static void Not(string typed){ DateTime got; Check(!DateBox.TryParse(typed, new DateTime(2026,11,22), false, out got), "date '" + typed + "' isn't read"); }
  static double L(Color c){ Func<double,double> f = v => { v/=255; return v <= 0.03928 ? v/12.92 : Math.Pow((v+0.055)/1.055, 2.4); }; return 0.2126*f(c.R)+0.7152*f(c.G)+0.0722*f(c.B); }
  static double Ratio(Color a, Color b){ double x=L(a), y=L(b); return (Math.Max(x,y)+0.05)/(Math.Min(x,y)+0.05); }
  public static int Run(){
    Is("12/01/27", 2027,12,1); Is("12/1/27", 2027,12,1); Is("12/01/2027", 2027,12,1); Is("12-1-27", 2027,12,1); Is("12.1.27", 2027,12,1);
    Is("120127", 2027,12,1); Is("12012027", 2027,12,1); Is("20271201", 2027,12,1); Is("2027-12-01", 2027,12,1);
    Is("12/1", 2026,12,1); Is("1201", 2026,12,1); Is("Dec 1 2027", 2027,12,1); Is("December 1, 2027", 2027,12,1); Is("1 December 2027", 2027,12,1);
    Is("Wednesday, December 1, 2027", 2027,12,1); Is("dec 1st", 2026,12,1); Is("today", 2026,11,22); Is("Tomorrow", 2026,11,23); Is("yesterday", 2026,11,21);
    Is("1/12/27", 2027,12,1, true); Is("11/30/26", 2026,11,30);
    Not("2/30/27"); Not("13/1/27"); Not(""); Not("next week"); Not("12/1/27/5");
    // Dark colors: text and shapes stand out.
    Check(Ratio(Theme.Text, Theme.Back) >= 7 && Ratio(Theme.Text, Theme.Field) >= 7 && Ratio(Theme.Text, Theme.ButtonBack) >= 7, "dark text is over 7 to 1");
    Check(Ratio(Theme.Border, Theme.Back) >= 3 && Ratio(Theme.Focus, Theme.Back) >= 3, "dark borders and focus outline are over 3 to 1");
    var dc = GardenView.DarkColors; bool all = true; string worst = "";
    for (int i = 1; i < dc.Length; i++) if (Ratio(dc[i], dc[0]) < 3) { all = false; worst += i + " "; }
    Check(all, "every dark picture color is 3 to 1 against the dark background " + worst);
    return fails;
  }
}
