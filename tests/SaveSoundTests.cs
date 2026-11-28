using System; using System.IO; using System.Linq; using MoneyGrove;
static class SaveSoundTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    var missing = Sounds.All.SelectMany(id => new[]{ Sounds.FileName(id), "alt-" + Sounds.FileName(id) }).Where(n => !File.Exists(Path.Combine("..","sounds", n + ".wav"))).ToList();
    Check(missing.Count == 0, "every sound has a file in both sets" + (missing.Count > 0 ? ": missing " + string.Join(", ", missing) : ""));
    Check(Sounds.FileName(SoundId.Saved) == "saved" && Sounds.FileName(SoundId.SaveFailed) == "save-failed", "the save sounds' files");
    Check(Sounds.All.Select(Sounds.FileName).Distinct().Count() == Sounds.All.Length, "no two sounds share a file");
    Check(S.TxnSavedEcho(true) + " " + S.TxnSavedInfo("Checking", "$5.00") == "Added. Checking total balance $5.00.", "transaction saved: same words as before when everything is said");
    Check(S.ClearedEcho(true) + " " + S.ClearedBalanceInfo(null, "$5.00") == "Cleared. Cleared balance $5.00.", "cleared: same words as before");
    Check(S.SoundWordsValues.Length == S.SoundWordsChoices.Length && S.SoundWordsValues[0] == "", "say everything is the first choice and the default");
    var round = Storage.Deserialize<AppSettings>(Storage.Serialize(new AppSettings{ SoundWords = "brief" }));
    Check(round.SoundWords == "brief" && Storage.Deserialize<AppSettings>("{}").SoundWords == null, "the choice is saved, and older settings say everything");
    return fails;
  }
}
