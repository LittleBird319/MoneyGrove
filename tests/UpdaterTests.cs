using System; using MoneyGrove;
static class UpdaterTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static UpdateInfo Info(string v){ return new UpdateInfo{ Version=v, InstallerUrl="https://example.test/x.exe", Sha256="00" }; }
  public static int Run(){
    var cur = Updater.Current;
    Check(cur.Major == int.Parse(Program.VersionNumber.Split('.')[0]) && cur.Minor == int.Parse(Program.VersionNumber.Split('.')[1]), "assembly version matches VersionNumber " + Program.VersionNumber);
    Check(!Updater.IsNewer(Info(Program.VersionNumber)), "same version is not newer");
    Check(!Updater.IsNewer(Info("0.1")) && !Updater.IsNewer(Info("4.8")), "older versions are not newer");
    Check(Updater.IsNewer(Info("9.9")), "a later version is newer");
    Check(Updater.IsNewer(Info("5.0")) || cur.Major >= 5, "5.0 follows 4.9");
    Check(!Updater.IsNewer(Info("")) && !Updater.IsNewer(Info("junk")) && !Updater.IsNewer(null), "empty, unreadable and missing info are never newer");
    Check(Info("4.10").Parsed > Info("4.9").Parsed, "versions compare as numbers, not text");
    // fingerprint of a known file
    string f = System.IO.Path.GetTempFileName();
    System.IO.File.WriteAllText(f, "abc");
    Check(Updater.Sha256Of(f) == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", "SHA-256 of 'abc' is right");
    System.IO.File.Delete(f);
    // the built-in address is a secure GitHub address and the feed can be overridden for testing
    Check(Updater.DefaultFeedUrl.StartsWith("https://github.com/LittleBird319/MoneyGrove/releases/latest/download/"), "default feed is the GitHub latest release");
    Check(Updater.FeedUrl(new AppSettings{ UpdateFeedUrl = " https://t.test/u.json " }) == "https://t.test/u.json", "feed override is used, trimmed");
    Check(Updater.FeedUrl(new AppSettings()) == Updater.DefaultFeedUrl, "no override uses the default feed");
    string err; Check(Updater.Check("http://insecure.test/u.json", out err) == null && err == S.UpdateNeedsHttps, "plain http feed is refused");
    // a download whose fingerprint is wrong is refused
    var bad = Info("9.9"); bad.InstallerUrl = "http://insecure.test/x.exe";
    Check(Updater.Download(bad, out err) == null && err == S.UpdateNeedsHttps, "plain http installer is refused");
    return fails;
  }
}
