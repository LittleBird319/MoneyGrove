// Money Grove - files: the budget file, backups and the app's own settings.
// The budget file is plain indented JSON. Saving writes a temporary file first and then swaps it in,
// so a power cut while saving never leaves a half-written budget.

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Json;
using System.Text;

namespace MoneyGrove
{
    /// <summary>Asked for a password and given none (Cancel).</summary>
    public class PasswordCancelledException : Exception { }

    public class BudgetFileException : Exception
    {
        public BudgetFileException(string message) : base(message) { }
    }

    [DataContract]
    public class AppSettings
    {
        public const string StartupNothing = "nothing";
        public const string StartupLast = "last";

        [DataMember(Order = 1)] public bool FirstRunDone;
        [DataMember(Order = 2)] public string DataFolder;
        [DataMember(Order = 3)] public List<string> Recent = new List<string>();
        [DataMember(Order = 4)] public string Startup = StartupNothing;
        [DataMember(Order = 5)] public string LastBudget;
        [DataMember(Order = 6)] public bool CheckUpdatesAtStart;      // off by default
        [DataMember(Order = 7)] public string SkippedVersion;
        [DataMember(Order = 8)] public string UpdateFeedUrl;          // empty: use the built-in address
        [DataMember(Order = 9)] public string LastVersion;            // to mention What's new once after an update
        [DataMember(Order = 10)] public bool SoundsMuted;             // sounds are on unless this is set
        [DataMember(Order = 11)] public bool AltSounds;               // the alternate set for hearing difficulties
        [DataMember(Order = 12)] public List<string> SoundsOff = new List<string>();
        [DataMember(Order = 13)] public string LastImportFolder;
        /// <summary>Speak a report's summary as soon as it opens, rather than waiting for S.</summary>
        [DataMember(Order = 14)] public bool ReportSummaryAuto;
        // Pictures, for sighted users. Each is on unless its "off" is set.
        [DataMember(Order = 15)] public bool PicturesOff;
        [DataMember(Order = 16)] public bool PicturesSilent;     // don't speak picture names
        [DataMember(Order = 17)] public bool MotionOff;
        [DataMember(Order = 18)] public bool BirdOff;
        [DataMember(Order = 19)] public bool TreeNumbersOnly;
        [DataMember(Order = 20)] public string BirdName;
        [DataMember(Order = 21)] public bool LargerPictures;
        /// <summary>Dark colors: empty follows Windows, "dark" always, "light" never.</summary>
        [DataMember(Order = 22)] public string DarkMode;
        /// <summary>Let more than one Money Grove run at once. Off by default: opening a second asks first.</summary>
        [DataMember(Order = 23)] public bool AllowManyCopies;
        /// <summary>View menu: how an account's transactions are sorted (TxnSorts), and whether that order is reversed.</summary>
        [DataMember(Order = 24)] public string TxnSort;
        [DataMember(Order = 25)] public bool TxnSortReversed;
        /// <summary>View menu: how accounts are sorted on the Home screen (AccountSorts), and whether reversed.</summary>
        [DataMember(Order = 26)] public string AccountSort;
        [DataMember(Order = 27)] public bool AccountSortReversed;
        /// <summary>View, Columns: the account screen's columns, in order. Empty: the default set.</summary>
        [DataMember(Order = 28)] public List<string> RegisterColumns = new List<string>();
        /// <summary>When a sound plays: say everything (empty), leave out words that only repeat the sound ("brief"), or the sound only ("none").</summary>
        [DataMember(Order = 29)] public string SoundWords;
        /// <summary>Each sound's volume, as "money-in=150" (percent). A sound not listed plays at 100.</summary>
        [DataMember(Order = 30)] public List<string> SoundVolumes = new List<string>();
        /// <summary>Speak with: the screen reader (empty), Money Grove's own voice ("own"), or its own voice when no screen reader is running ("auto").</summary>
        [DataMember(Order = 31)] public string VoiceMode;
        /// <summary>Money Grove's own voice: which Windows voice (empty: Windows' default), how fast (-10 to 10) and how loud (0 to 100).</summary>
        [DataMember(Order = 32)] public string VoiceName;
        [DataMember(Order = 33)] public int VoiceRate;
        [DataMember(Order = 34)] public int VoiceVolume = 100;
        /// <summary>The voice to use when the chosen one can't speak (an online voice with no internet, or one that stopped working). Empty: Windows' default.</summary>
        [DataMember(Order = 35)] public string BackupVoiceName;
        /// <summary>On this computer only, by budget id: password hints ("id=hint") and remembered passwords ("id=protected").</summary>
        [DataMember(Order = 36)] public List<string> PasswordHints = new List<string>();
        [DataMember(Order = 37)] public List<string> SavedPasswords = new List<string>();
        /// <summary>The name for this computer's person: shown when the budget is open here, and as who entered transactions.</summary>
        [DataMember(Order = 38)] public string YourName;
        /// <summary>Each budget's style on this computer ("id=baskets"), so people sharing a budget can each use their own.</summary>
        [DataMember(Order = 39)] public List<string> StyleByBudget = new List<string>();

        public static string LocalGet(List<string> list, string id)
        {
            if (list == null || string.IsNullOrEmpty(id)) return null;
            string start = id + "=";
            var line = list.FirstOrDefault(x => x.StartsWith(start, StringComparison.Ordinal));
            return line == null ? null : line.Substring(start.Length);
        }

        public static void LocalSet(List<string> list, string id, string value)
        {
            if (list == null || string.IsNullOrEmpty(id)) return;
            list.RemoveAll(x => x.StartsWith(id + "=", StringComparison.Ordinal));
            if (!string.IsNullOrEmpty(value)) list.Add(id + "=" + value);
        }

        public int VolumeOf(string sound)
        {
            foreach (var v in SoundVolumes ?? new List<string>())
            {
                int eq = v.IndexOf('=');
                int pct;
                if (eq > 0 && v.Substring(0, eq) == sound && int.TryParse(v.Substring(eq + 1), out pct)) return Math.Max(0, Math.Min(400, pct));
            }
            return 100;
        }

        public void SetVolume(string sound, int percent)
        {
            if (SoundVolumes == null) SoundVolumes = new List<string>();
            if (PasswordHints == null) PasswordHints = new List<string>();
            if (SavedPasswords == null) SavedPasswords = new List<string>();
            if (StyleByBudget == null) StyleByBudget = new List<string>();
            if (Array.IndexOf(VoiceModes.All, VoiceMode ?? "") < 0) VoiceMode = VoiceModes.ScreenReader;
            if (VoiceVolume <= 0 || VoiceVolume > 100) VoiceVolume = 100;
            VoiceRate = Math.Max(-10, Math.Min(10, VoiceRate));
            SoundVolumes.RemoveAll(v => v.StartsWith(sound + "=", StringComparison.Ordinal));
            if (percent != 100) SoundVolumes.Add(sound + "=" + percent);
        }

        public void FixUp()
        {
            if (Recent == null) Recent = new List<string>();
            if (SoundsOff == null) SoundsOff = new List<string>();
            if (SoundVolumes == null) SoundVolumes = new List<string>();
            if (PasswordHints == null) PasswordHints = new List<string>();
            if (SavedPasswords == null) SavedPasswords = new List<string>();
            if (StyleByBudget == null) StyleByBudget = new List<string>();
            if (Array.IndexOf(VoiceModes.All, VoiceMode ?? "") < 0) VoiceMode = VoiceModes.ScreenReader;
            if (VoiceVolume <= 0 || VoiceVolume > 100) VoiceVolume = 100;
            VoiceRate = Math.Max(-10, Math.Min(10, VoiceRate));
            if (RegisterColumns == null) RegisterColumns = new List<string>();
            if (Array.IndexOf(TxnSorts.All, TxnSort) < 0) TxnSort = TxnSorts.Date;
            if (Array.IndexOf(AccountSorts.All, AccountSort) < 0) AccountSort = AccountSorts.Mine;
            if (Startup != StartupLast) Startup = StartupNothing;
        }

        public void RememberRecent(string path)
        {
            Recent.RemoveAll(p => string.Equals(p, path, StringComparison.OrdinalIgnoreCase));
            Recent.Insert(0, path);
            while (Recent.Count > 8) Recent.RemoveAt(Recent.Count - 1);
            LastBudget = path;
        }
    }

    public static class Storage
    {
        public const string Extension = ".moneygrove";
        public const int BackupsToKeep = 10;

        public static string Serialize<T>(T value)
        {
            var ser = new DataContractJsonSerializer(typeof(T));
            using (var ms = new MemoryStream())
            {
                using (var w = JsonReaderWriterFactory.CreateJsonWriter(ms, new UTF8Encoding(false), false, true, "  "))
                {
                    ser.WriteObject(w, value);
                    w.Flush();
                }
                return Encoding.UTF8.GetString(ms.ToArray()).Replace("\\/", "/");
            }
        }

        public static T Deserialize<T>(string json)
        {
            var ser = new DataContractJsonSerializer(typeof(T));
            using (var ms = new MemoryStream(Encoding.UTF8.GetBytes(json)))
                return (T)ser.ReadObject(ms);
        }

        public static Budget LoadBudget(string path)
        {
            LockKey key;
            return LoadBudget(path, null, out key);
        }

        /// <summary>
        /// Opens a budget. A locked one is opened with the key given (when it fits), or a password asked for: ask is given
        /// the budget's id and how many tries have failed, and returns the password, or null to give up.
        /// </summary>
        public static Budget LoadBudget(string path, Func<string, int, string> ask, out LockKey key, LockKey tryFirst = null)
        {
            key = null;
            if (!File.Exists(path)) throw new BudgetFileException(S.FileMissing(path));
            byte[] data;
            try { data = File.ReadAllBytes(path); }
            catch (Exception) { throw new BudgetFileException(S.FileUnreadable(Path.GetFileName(path))); }
            string text;
            if (Lock.IsLocked(data))
            {
                if (tryFirst != null && Lock.Fits(data, tryFirst)) { key = tryFirst; text = Lock.Open(data, key); }
                else
                {
                    if (ask == null) throw new BudgetFileException(S.FileLocked(Path.GetFileName(path)));
                    string id = Lock.BudgetId(data);
                    for (int attempt = 0; ; attempt++)
                    {
                        string pw = ask(id, attempt);
                        if (pw == null) throw new PasswordCancelledException();
                        var k = Lock.KeyFor(data, pw);
                        try { text = Lock.Open(data, k); key = k; break; }
                        catch (WrongPasswordException) { }
                    }
                }
            }
            else text = new UTF8Encoding(false).GetString(data).TrimStart('\uFEFF');
            Budget b;
            try
            {
                b = Deserialize<Budget>(text);
            }
            catch (Exception)
            {
                throw new BudgetFileException(S.FileUnreadable(Path.GetFileName(path)));
            }
            if (b == null) throw new BudgetFileException(S.FileUnreadable(Path.GetFileName(path)));
            if (b.FormatVersion > Budget.CurrentFormatVersion) throw new BudgetFileException(S.FileTooNew);
            b.FixUp();
            return b;
        }

        /// <param name="key">The budget's password key, to save it locked; null saves it unlocked.</param>
        public static void SaveBudget(string path, Budget b, LockKey key = null)
        {
            string dir = Path.GetDirectoryName(path);
            if (!string.IsNullOrEmpty(dir)) Directory.CreateDirectory(dir);
            string tmp = path + ".saving";
            string text = Serialize(b);
            File.WriteAllBytes(tmp, key == null ? new UTF8Encoding(false).GetBytes(text) : Lock.Seal(text, key, b.Id));
            if (File.Exists(path)) File.Replace(tmp, path, null);
            else File.Move(tmp, path);
        }

        public static string BackupFolder(string budgetPath)
        {
            return Path.Combine(Path.GetDirectoryName(budgetPath) ?? "", "Backups");
        }

        /// <summary>Copies the saved budget into the Backups folder and keeps the newest few.</summary>
        public static string MakeBackup(string budgetPath)
        {
            if (!File.Exists(budgetPath)) return null;
            string folder = BackupFolder(budgetPath);
            Directory.CreateDirectory(folder);
            string name = Path.GetFileNameWithoutExtension(budgetPath);
            string target = Path.Combine(folder, name + " " + DateTime.Now.ToString("yyyy-MM-dd HH-mm-ss") + Extension);
            File.Copy(budgetPath, target, true);
            var old = ListBackups(budgetPath).Skip(BackupsToKeep).ToList();
            foreach (var f in old) { try { File.Delete(f); } catch { } }
            return target;
        }

        /// <summary>
        /// After the password is set, changed or removed: the backups get the same lock (or none), so an old backup can't
        /// be opened another way. Returns how many couldn't be opened to change (locked with an even older password).
        /// </summary>
        public static int RelockBackups(string budgetPath, LockKey oldKey, LockKey newKey, string budgetId)
        {
            int skipped = 0;
            foreach (var f in ListBackups(budgetPath))
            {
                try
                {
                    var data = File.ReadAllBytes(f);
                    string text;
                    if (Lock.IsLocked(data))
                    {
                        if (oldKey != null && Lock.Fits(data, oldKey)) text = Lock.Open(data, oldKey);
                        else if (newKey != null && Lock.Fits(data, newKey)) continue;   // already done
                        else { skipped++; continue; }
                    }
                    else text = new UTF8Encoding(false).GetString(data).TrimStart('\uFEFF');
                    var stamp = File.GetLastWriteTime(f);
                    File.WriteAllBytes(f, newKey == null ? new UTF8Encoding(false).GetBytes(text) : Lock.Seal(text, newKey, budgetId));
                    File.SetLastWriteTime(f, stamp);   // backups are listed by when they were made
                }
                catch { skipped++; }
            }
            return skipped;
        }

        /// <summary>Backups of this budget, newest first.</summary>
        public static List<string> ListBackups(string budgetPath)
        {
            string folder = BackupFolder(budgetPath);
            if (!Directory.Exists(folder)) return new List<string>();
            string name = Path.GetFileNameWithoutExtension(budgetPath);
            return Directory.GetFiles(folder, name + " *" + Extension)
                            .OrderByDescending(f => File.GetLastWriteTime(f)).ToList();
        }

        // ----- App settings (not part of any budget) -----

        public static string AppFolder
        {
            get { return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Money Grove"); }
        }

        static string AppSettingsPath { get { return Path.Combine(AppFolder, "settings.json"); } }

        public static AppSettings LoadAppSettings()
        {
            try
            {
                if (File.Exists(AppSettingsPath))
                {
                    var s = Deserialize<AppSettings>(File.ReadAllText(AppSettingsPath, Encoding.UTF8));
                    if (s != null) { s.FixUp(); return s; }
                }
            }
            catch { }
            var fresh = new AppSettings();
            fresh.FixUp();
            return fresh;
        }

        public static void SaveAppSettings(AppSettings s)
        {
            try
            {
                Directory.CreateDirectory(AppFolder);
                File.WriteAllText(AppSettingsPath, Serialize(s), new UTF8Encoding(false));
            }
            catch { }
        }

        public static string DefaultDataFolder
        {
            get { return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments), "Money Grove"); }
        }
    }

    /// <summary>An open budget: the data, where it lives, autosave and undo.</summary>
    public class BudgetSession
    {
        public Budget Budget { get; private set; }
        public string Path { get; private set; }
        public string LastError { get; private set; }

        readonly Stack<KeyValuePair<string, string>> _undo = new Stack<KeyValuePair<string, string>>();
        readonly Stack<KeyValuePair<string, string>> _redo = new Stack<KeyValuePair<string, string>>();
        const int UndoLimit = 100;

        public event EventHandler Changed;

        public BudgetSession(Budget b, string path)
        {
            Budget = b;
            Path = path;
        }

        public bool CanUndo { get { return _undo.Count > 0; } }
        public bool CanRedo { get { return _redo.Count > 0; } }

        /// <summary>Makes a change that can be undone, then saves automatically.</summary>
        /// <summary>Who is entering things on this computer (for budgets that note who entered each transaction).</summary>
        public static Func<string> WhoAmI;

        public bool Change(string description, Action action)
        {
            string before = Storage.Serialize(Budget);
            var had = Budget.Settings.NoteEnteredBy ? new HashSet<string>(Budget.Transactions.Select(t => t.Id)) : null;
            action();
            // New transactions note who entered them, when the budget asks for that.
            if (had != null && Budget.Settings.NoteEnteredBy && WhoAmI != null)
            {
                string who = WhoAmI();
                foreach (var t in Budget.Transactions) if (!had.Contains(t.Id) && string.IsNullOrEmpty(t.EnteredBy)) t.EnteredBy = who;
            }
            _undo.Push(new KeyValuePair<string, string>(description, before));
            Trim(_undo);
            _redo.Clear();
            return AfterChange();
        }

        public string Undo()
        {
            if (_undo.Count == 0) return null;
            var step = _undo.Pop();
            _redo.Push(new KeyValuePair<string, string>(step.Key, Storage.Serialize(Budget)));
            Restore(step.Value);
            return step.Key;
        }

        public string Redo()
        {
            if (_redo.Count == 0) return null;
            var step = _redo.Pop();
            _undo.Push(new KeyValuePair<string, string>(step.Key, Storage.Serialize(Budget)));
            Restore(step.Value);
            return step.Key;
        }

        void Restore(string json)
        {
            var b = Storage.Deserialize<Budget>(json);
            b.FixUp();
            Budget = b;
            AfterChange();
        }

        static void Trim(Stack<KeyValuePair<string, string>> s)
        {
            if (s.Count <= UndoLimit) return;
            var keep = s.Take(UndoLimit).Reverse().ToList();
            s.Clear();
            foreach (var k in keep) s.Push(k);
        }

        bool AfterChange()
        {
            bool ok = Save();
            var h = Changed;
            if (h != null) h(this, EventArgs.Empty);
            return ok;
        }

        /// <summary>The password key while a locked budget is open (null: not locked).</summary>
        public LockKey Key;

        public bool Save()
        {
            try
            {
                Storage.SaveBudget(Path, Budget, Key);
                LastError = null;
                return true;
            }
            catch (Exception ex)
            {
                LastError = S.SaveFailed(ex.Message);
                return false;
            }
        }

        /// <summary>Ctrl+S: save and make a backup copy.</summary>
        public bool SaveWithBackup()
        {
            if (!Save()) return false;
            try { Storage.MakeBackup(Path); return true; }
            catch (Exception ex) { LastError = S.BackupFailed(ex.Message); return false; }
        }

        public void ReplaceWith(Budget b)
        {
            _undo.Clear();
            _redo.Clear();
            Budget = b;
            AfterChange();
        }
    }
}
