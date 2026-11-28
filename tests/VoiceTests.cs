using System; using System.Linq; using System.Windows.Forms; using MoneyGrove;
static class VoiceTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    if (Environment.OSVersion.Platform == PlatformID.Unix && string.IsNullOrEmpty(Environment.GetEnvironmentVariable("DISPLAY")))
      Console.WriteLine("SKIP describing controls: no display here (run the tests with xvfb-run to include them)");
    else Controls();
    Rest();
    return fails;
  }
  static void Controls(){
    var cb = new CheckBox { Text = "C&leared (the bank already shows it)", Checked = true };
    Check(SelfVoicing.Describe(cb) == "Cleared (the bank already shows it), check box, checked", "a check box: name, kind, state");
    var tb = new TextBox { AccessibleName = "Amount", AccessibleDescription = "How much." };
    Check(SelfVoicing.Describe(tb) == "Amount, edit, blank, How much.", "an empty edit field, with its help");
    tb.Text = "12.50";
    Check(SelfVoicing.Describe(tb) == "Amount, edit, 12.50, How much.", "an edit field with something in it");
    var combo = new ComboBox { AccessibleName = "Kind", DropDownStyle = ComboBoxStyle.DropDownList };
    combo.Items.AddRange(new object[]{ "Money out", "Money in" }); combo.SelectedIndex = 1;
    Check(SelfVoicing.Describe(combo) == "Kind, combo box, Money in, 2 of 2", "a combo box with its place");
    var b = new Button { Text = "&Save", Enabled = false };
    Check(SelfVoicing.Describe(b) == "Save, button, unavailable", "a button that can't be used right now");
    var lv = new ListView { AccessibleName = "Transactions", View = View.Details };
    Check(SelfVoicing.Describe(lv) == "Transactions, list, empty", "an empty list");
  }
  static void Rest(){
    Check(S.CharSaid('A') == "cap A" && S.CharSaid(' ') == "space" && S.CharSaid('.') == "dot" && S.CharSaid('5') == "5", "typed letters echo the way screen readers say them");
    Check(S.DeletedSaid("x") == "x deleted", "Backspace says what it removed");
    var app = new AppSettings(); app.VoiceMode = "nonsense"; app.VoiceVolume = 0; app.VoiceRate = 40; app.FixUp();
    Check(app.VoiceMode == VoiceModes.ScreenReader && app.VoiceVolume == 100 && app.VoiceRate == 10, "voice settings start sensible");
    var round = Storage.Deserialize<AppSettings>(Storage.Serialize(new AppSettings { VoiceMode = VoiceModes.Auto, VoiceName = "Microsoft Zira", VoiceRate = -3, VoiceVolume = 70 }));
    Check(round.VoiceMode == VoiceModes.Auto && round.VoiceName == "Microsoft Zira" && round.VoiceRate == -3 && round.VoiceVolume == 70, "voice settings are saved");
    SelfVoicing.ForTests(true); Voice.Log.Clear();
    Speech.Say("Saved.");
    Check(Voice.Log.LastOrDefault() == "Saved.", "with its own voice on, Money Grove's messages go to its voice");
    SelfVoicing.ForTests(false); Voice.Log.Clear();
    Speech.Say("Saved again.");
    Check(Voice.Log.Count == 0, "with the screen reader, they don't");
    Check(S.RateChoice(0) == "Normal" && S.RateChoice(-3) == "3 slower" && S.RateChoice(2) == "2 faster", "voice speeds are named plainly");
  }
}
static class BackupVoiceTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    Check(Voice.Pick("Microsoft Aria Online", true, true, false, "Microsoft Zira") == "Microsoft Aria Online", "an online voice with the internet up: that voice");
    Check(Voice.Pick("Microsoft Aria Online", true, false, false, "Microsoft Zira") == "Microsoft Zira", "the internet down: the backup voice");
    Check(Voice.Pick("Microsoft David", true, false, false, "Microsoft Zira") == "Microsoft David", "an offline voice keeps speaking with the internet down");
    Check(Voice.Pick("Microsoft Aria Online", false, true, false, "Microsoft Zira") == "Microsoft Zira", "a voice that's gone (the add-on removed): the backup");
    Check(Voice.Pick("Microsoft Aria Online", true, true, true, "") == "", "a voice that just failed: the backup, here Windows' default");
    Check(Voice.Pick("", true, false, false, "Microsoft Zira") == "", "Windows' default voice chosen: always that");
    Check(Voice.IsOnline("Microsoft Ava Online (Natural)") && !Voice.IsOnline("Microsoft Zira Desktop"), "online voices are known by their names");
    Check(S.UsingBackupVoice("Microsoft Aria Online", true).StartsWith("The internet isn't reachable, so Microsoft Aria Online can't speak."), "says why it switched");
    var round = Storage.Deserialize<AppSettings>(Storage.Serialize(new AppSettings { BackupVoiceName = "Microsoft Zira" }));
    Check(round.BackupVoiceName == "Microsoft Zira", "the backup voice is saved");
    return fails;
  }
}
