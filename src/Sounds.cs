// Money Grove - sounds.
// Every sound is built into the program (made by sounds/make_sounds.py). Rules from the design:
// each is under about a second and never loops; a sound plays before Money Grove speaks, never over it;
// only one sound plays for one moment, however many things happened; sound is never the only way
// something is told: the same information is always spoken and shown.

using System;
using System.Linq;
using System.Text;
using System.Collections.Generic;
using System.IO;
using System.Media;
using System.Windows.Forms;

namespace MoneyGrove
{
    public enum SoundId { Startup, MoneyIn, MoneyOut, Transfer, BillDue, Overdraw, Cleared, GoalReached, FruitPluck, LeafRustle, BirdChirp, Saved, SaveFailed, BillAdded, IncomeAdded, VoiceBackup, VoiceBack }

    public static class Sounds
    {
        public static readonly SoundId[] All = (SoundId[])Enum.GetValues(typeof(SoundId));
        static AppSettings _app;

        public static void Attach(AppSettings app) { _app = app; }

        public static string FileName(SoundId id)
        {
            switch (id)
            {
                case SoundId.Startup: return "startup";
                case SoundId.MoneyIn: return "money-in";
                case SoundId.MoneyOut: return "money-out";
                case SoundId.Transfer: return "transfer";
                case SoundId.BillDue: return "bill-due";
                case SoundId.Overdraw: return "overdraw";
                case SoundId.Cleared: return "cleared";
                case SoundId.GoalReached: return "goal-reached";
                case SoundId.FruitPluck: return "fruit-pluck";
                case SoundId.LeafRustle: return "leaf-rustle";
                case SoundId.Saved: return "saved";
                case SoundId.SaveFailed: return "save-failed";
                case SoundId.BillAdded: return "bill-added";
                case SoundId.IncomeAdded: return "income-added";
                case SoundId.VoiceBackup: return "voice-backup";
                case SoundId.VoiceBack: return "voice-back";
                default: return "bird-chirp";
            }
        }

        public static bool IsOn(SoundId id)
        {
            if (_app == null) return true;
            return !_app.SoundsMuted && !_app.SoundsOff.Contains(FileName(id));
        }

        /// <summary>Plays a sound and waits for it to finish, so speech that follows never talks over it.</summary>
        public static void Play(SoundId id)
        {
            if (_app != null && _app.SoundsMuted) { Log(id, "not played: all sounds are off"); return; }
            if (!IsOn(id)) { Log(id, "not played: this sound is switched off in Choose sounds"); return; }
            // Only one of a sound for one moment: the same sound asked for again straight after it played is skipped.
            lock (_log)
            {
                DateTime last;
                if (_lastPlayed.TryGetValue(id, out last) && (DateTime.Now - last).TotalMilliseconds < 1500) { Log(id, "not played again: it had just played"); return; }
            }
            PlayNow(id, _app != null && _app.AltSounds);
            lock (_log) { _lastPlayed[id] = DateTime.Now; }
        }

        static readonly Dictionary<SoundId, DateTime> _lastPlayed = new Dictionary<SoundId, DateTime>();

        /// <summary>The volumes offered for each sound, in percent.</summary>
        public static readonly int[] Volumes = { 10, 25, 50, 75, 100, 150, 200, 300 };

        /// <summary>A copy of a WAV file with its samples made louder or softer (16-bit only; others are left as they are).</summary>
        public static byte[] WithVolume(byte[] wav, int percent)
        {
            if (percent == 100 || wav == null || wav.Length < 44) return wav;
            try
            {
                if (BitConverter.ToInt16(wav, 34) != 16) return wav;
                var copy = (byte[])wav.Clone();
                int i = 12;
                while (i + 8 <= copy.Length)
                {
                    string chunk = Encoding.ASCII.GetString(copy, i, 4);
                    int size = BitConverter.ToInt32(copy, i + 4);
                    if (chunk == "data")
                    {
                        int end = Math.Min(copy.Length, i + 8 + size);
                        for (int p = i + 8; p + 1 < end; p += 2)
                        {
                            int v = BitConverter.ToInt16(copy, p) * percent / 100;
                            v = Math.Max(short.MinValue, Math.Min(short.MaxValue, v));
                            copy[p] = (byte)(v & 0xFF);
                            copy[p + 1] = (byte)((v >> 8) & 0xFF);
                        }
                        return copy;
                    }
                    i += 8 + size + (size & 1);
                }
            }
            catch { }
            return wav;
        }

        // ----- Help, Sound check: what happened the last few times a sound was asked for -----
        static readonly List<string> _log = new List<string>();
        static void Log(SoundId id, string what)
        {
            lock (_log)
            {
                _log.Add(DateTime.Now.ToString("h:mm:ss tt") + ", " + S.SoundName(id) + ": " + what);
                if (_log.Count > 20) _log.RemoveAt(0);
            }
        }

        /// <summary>A report for Help, Sound check (newest first).</summary>
        public static string CheckReport()
        {
            var sb = new StringBuilder();
            sb.AppendLine("Money Grove " + Program.VersionNumber + " sound check");
            sb.AppendLine("All sounds: " + (_app != null && _app.SoundsMuted ? "off" : "on") + ". Set: " + (_app != null && _app.AltSounds ? "alternate" : "standard") + ".");
            var off = All.Where(i => _app != null && _app.SoundsOff.Contains(FileName(i))).Select(S.SoundName).ToList();
            sb.AppendLine("Switched off in Choose sounds: " + (off.Count == 0 ? "none" : string.Join(", ", off)) + ".");
            sb.AppendLine("Words with sounds: " + (_app == null || string.IsNullOrEmpty(_app.SoundWords) ? "all" : _app.SoundWords) + ".");
            sb.AppendLine();
            lock (_log)
            {
                if (_log.Count == 0) sb.AppendLine("No sounds have been asked for since Money Grove started.");
                else { sb.AppendLine("Last sounds, newest first:"); for (int i = _log.Count - 1; i >= 0; i--) sb.AppendLine(_log[i]); }
            }
            return sb.ToString();
        }

        /// <summary>Plays a sound whatever the settings say (for trying sounds out).</summary>
        public static void PlayNow(SoundId id, bool alternate) { PlayNow(id, alternate, _app == null ? 100 : _app.VolumeOf(FileName(id))); }

        /// <summary>Plays a sound at a volume, in percent (for trying a volume before it's saved).</summary>
        public static void PlayNow(SoundId id, bool alternate, int volume)
        {
            try
            {
                string name = "MoneyGrove.Sounds." + (alternate ? "alt-" : "") + FileName(id) + ".wav";
                byte[] data;
                using (var stream = typeof(Sounds).Assembly.GetManifestResourceStream(name))
                {
                    if (stream == null) return;
                    data = new byte[stream.Length];
                    stream.Read(data, 0, data.Length);
                }
                data = WithVolume(data, volume);
                // Play on a helper thread and wait for it, but never longer than two seconds: if a computer's
                // sound device is missing or stuck, Money Grove carries on instead of hanging.
                var done = new System.Threading.ManualResetEvent(false);
                string error = null;
                var th = new System.Threading.Thread(() =>
                {
                    try { using (var ms = new MemoryStream(data)) using (var player = new SoundPlayer(ms)) player.PlaySync(); }
                    catch (Exception ex) { error = ex.GetType().Name + ": " + ex.Message; }
                    finally { done.Set(); }
                }) { IsBackground = true };
                var started = DateTime.Now;
                th.Start();
                bool finished = done.WaitOne(2000);
                int ms2 = (int)(DateTime.Now - started).TotalMilliseconds;
                Log(id, error != null ? "couldn't play (" + error + ")" : !finished ? "still playing after 2 seconds, so Money Grove moved on"
                    : "played for " + ms2 + " milliseconds (the sound is " + (int)Math.Round(Length(data)) + ")");
            }
            catch (Exception ex) { Log(id, "couldn't play (" + ex.GetType().Name + ": " + ex.Message + ")"); }   // carry on quietly
        }

        /// <summary>A WAV file's length in milliseconds (0 if it can't be read).</summary>
        static double Length(byte[] wav)
        {
            try
            {
                int rate = BitConverter.ToInt32(wav, 24), bytesPerSec = BitConverter.ToInt32(wav, 28);
                int i = 12;
                while (i + 8 <= wav.Length)
                {
                    string chunk = Encoding.ASCII.GetString(wav, i, 4);
                    int size = BitConverter.ToInt32(wav, i + 4);
                    if (chunk == "data") return bytesPerSec > 0 ? size * 1000.0 / bytesPerSec : 0;
                    i += 8 + size + (size & 1);
                }
            }
            catch { }
            return 0;
        }

        /// <summary>Plays the sound, then speaks.</summary>
        public static void PlayThenSay(SoundId id, string text)
        {
            Play(id);
            Speech.Say(text);
        }
    }

    /// <summary>Sounds, Choose sounds: turn each sound on or off and try it.</summary>
    public class SoundsDialog : DialogForm
    {
        readonly CheckBox _alternate = new CheckBox { AutoSize = true };
        readonly Dictionary<SoundId, CheckBox> _boxes = new Dictionary<SoundId, CheckBox>();
        readonly Dictionary<SoundId, ComboBox> _volumes = new Dictionary<SoundId, ComboBox>();

        public SoundsDialog(AppSettings app) : base(S.SoundsTitle)
        {
            AddText(S.SoundsIntro);
            _alternate.Text = S.AltSoundsCheck;
            _alternate.Checked = app.AltSounds;
            AddWide(_alternate);
            foreach (var id in Sounds.All)
            {
                var sound = id;
                var row = new FlowLayoutPanel { AutoSize = true, AutoSizeMode = AutoSizeMode.GrowAndShrink, FlowDirection = FlowDirection.LeftToRight, WrapContents = false };
                var box = new CheckBox { AutoSize = true, Checked = !app.SoundsOff.Contains(Sounds.FileName(id)), AccessibleDescription = S.SoundBoxHelp, Margin = new Padding(0, 6, 12, 0) };
                var play = new Button { AutoSize = true, Text = S.PlayButton, AccessibleName = S.PlaySound(S.SoundName(id)) };
                var volume = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList, Width = 170, AccessibleName = S.SoundVolumeName(S.SoundName(id)), AccessibleDescription = S.SoundVolumeHelp, Margin = new Padding(12, 3, 0, 0) };
                foreach (var v in Sounds.Volumes) volume.Items.Add(S.VolumeChoice(v));
                int current = app.VolumeOf(Sounds.FileName(id));
                int vi = Array.IndexOf(Sounds.Volumes, current);
                volume.SelectedIndex = vi >= 0 ? vi : Array.IndexOf(Sounds.Volumes, 100);
                play.Click += (s, e) => { Sounds.PlayNow(sound, _alternate.Checked, Sounds.Volumes[Math.Max(0, volume.SelectedIndex)]); };
                // Changing the volume plays the sound at the new volume, to hear the difference.
                bool loading = true;
                volume.SelectedIndexChanged += (s, e) => { if (!loading) Sounds.PlayNow(sound, _alternate.Checked, Sounds.Volumes[Math.Max(0, volume.SelectedIndex)]); };
                loading = false;
                row.Controls.Add(box);
                row.Controls.Add(play);
                row.Controls.Add(volume);
                _boxes[id] = box;
                _volumes[id] = volume;
                AddWide(row);
            }
            _alternate.CheckedChanged += (s, e) => UpdateLabels();
            UpdateLabels();
            var ok = AddButton(S.SaveButton, DialogResult.OK);
            var cancel = AddButton(S.CancelButton, DialogResult.Cancel);
            AcceptButton = ok;
            CancelButton = cancel;
            ActiveControl = _alternate;
        }

        void UpdateLabels()
        {
            foreach (var kv in _boxes) kv.Value.Text = S.SoundName(kv.Key) + ": " + S.SoundDescription(kv.Key, _alternate.Checked);
            if (IsHandleCreated) Relayout();
        }

        public void Apply(AppSettings app)
        {
            app.AltSounds = _alternate.Checked;
            app.SoundsOff.Clear();
            foreach (var kv in _boxes) if (!kv.Value.Checked) app.SoundsOff.Add(Sounds.FileName(kv.Key));
            foreach (var kv in _volumes) app.SetVolume(Sounds.FileName(kv.Key), Sounds.Volumes[Math.Max(0, kv.Value.SelectedIndex)]);
        }
    }
}
