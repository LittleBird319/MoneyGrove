using System; using System.IO; using System.Linq; using System.Text; using MoneyGrove;
static class LockTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  public static int Run(){
    var key = Lock.NewKey("Little bird sings");
    var sealedBytes = Lock.Seal("{\"Name\":\"My budget\"}", key, "abc123");
    Check(Lock.IsLocked(sealedBytes) && Lock.BudgetId(sealedBytes) == "abc123", "a locked file says it's locked, and whose it is");
    Check(Encoding.UTF8.GetString(sealedBytes).IndexOf("My budget") < 0, "nothing of the budget can be read in the locked file");
    Check(Lock.Open(sealedBytes, Lock.KeyFor(sealedBytes, "Little bird sings")) == "{\"Name\":\"My budget\"}", "the right password opens it");
    bool wrong = false; try { Lock.Open(sealedBytes, Lock.KeyFor(sealedBytes, "little bird sings")); } catch (WrongPasswordException) { wrong = true; }
    Check(wrong, "a wrong password (even only the case) doesn't");
    var tampered = (byte[])sealedBytes.Clone(); tampered[tampered.Length - 40] ^= 1;
    bool caught = false; try { Lock.Open(tampered, key); } catch (WrongPasswordException) { caught = true; }
    Check(caught, "a changed or damaged file is noticed, not opened as nonsense");
    Check(Lock.Seal("x", key, "a").SequenceEqual(Lock.Seal("x", key, "a")) == false, "each save is scrambled differently");

    string dir = Path.Combine(Path.GetTempPath(), "mglock" + Guid.NewGuid().ToString("N")); Directory.CreateDirectory(dir);
    string path = Path.Combine(dir, "Home budget.moneygrove");
    var b = new Budget { Name = "Home budget" }; b.FixUp(); b.Accounts.Add(new Account { Name = "Checking", StartingBalance = 812.45m });
    Storage.SaveBudget(path, b);
    Storage.MakeBackup(path);
    File.SetLastWriteTime(Storage.ListBackups(path)[0], DateTime.Now.AddMinutes(-5));
    Check(!Lock.IsLocked(path), "a budget starts with no password");
    Storage.SaveBudget(path, b, key);
    Check(Lock.IsLocked(path) && File.ReadAllText(path).IndexOf("812.45") < 0, "with a password, the saved budget is locked");
    int skipped = Storage.RelockBackups(path, null, key, b.Id);
    var backup = Storage.ListBackups(path)[0];
    Check(skipped == 0 && Lock.IsLocked(backup) && File.ReadAllText(backup).IndexOf("812.45") < 0, "the backup made before the password is locked too");
    Check(File.GetLastWriteTime(backup) < DateTime.Now.AddMinutes(-4), "and keeps its date, so backups stay in order");
    bool threw = false; try { Storage.LoadBudget(path); } catch (BudgetFileException) { threw = true; }
    Check(threw, "opening without a password says it's protected");
    int asked = 0; LockKey got;
    var opened = Storage.LoadBudget(path, (id, tries) => { asked++; return tries == 0 ? "wrong guess" : "Little bird sings"; }, out got);
    Check(asked == 2 && opened.Accounts[0].StartingBalance == 812.45m && got != null, "a wrong try asks again; the right one opens it");
    bool cancelled = false; try { Storage.LoadBudget(path, (id, tries) => null, out got); } catch (PasswordCancelledException) { cancelled = true; }
    Check(cancelled, "Cancel gives up quietly");
    Storage.LoadBudget(path, (id, tries) => { Check(id == b.Id, "the budget's id is given, to find its hint on this computer"); return "Little bird sings"; }, out got);
    var key2 = Lock.NewKey("Big bird flies");
    Storage.SaveBudget(path, b, key2);
    Storage.RelockBackups(path, key, key2, b.Id);
    Check(Lock.Fits(File.ReadAllBytes(backup), key2) && !Lock.Fits(File.ReadAllBytes(backup), key), "changing the password changes the backups' too, so the old one opens nothing");
    Storage.SaveBudget(path, b, null);
    Storage.RelockBackups(path, key2, null, b.Id);
    Check(!Lock.IsLocked(path) && !Lock.IsLocked(backup) && Storage.LoadBudget(backup).Accounts.Count == 1, "removing the password unlocks the budget and its backups");
    Check(PasswordUi.Problem("abc", "abc", "") != null && PasswordUi.Problem("bird song", "bird sang", "") != null && PasswordUi.Problem("bird song", "bird song", "my bird song") != null && PasswordUi.Problem("bird song", "bird song", "what we hum") == null, "new passwords: long enough, typed the same twice, and not in the hint");
    var app = new AppSettings(); app.FixUp();
    AppSettings.LocalSet(app.PasswordHints, b.Id, "what we hum");
    Check(AppSettings.LocalGet(app.PasswordHints, b.Id) == "what we hum" && AppSettings.LocalGet(app.PasswordHints, "other") == null, "hints are kept on this computer, by budget");
    Check(Storage.Serialize(b).IndexOf("what we hum") < 0, "and never in the budget file");
    try { Directory.Delete(dir, true); } catch { }
    return fails;
  }
}
