// Money Grove - checking for and installing updates.
// Money Grove only goes online when the user asks it to check, or has turned on the check at opening (off by default).
// An update is installed only when the user chooses "Install now". The installer is checked against its
// published SHA-256 fingerprint before it runs, and it never touches budget files or settings.

using System;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Runtime.Serialization;
using System.Security.Cryptography;
using System.Text;

namespace MoneyGrove
{
    /// <summary>What the update address returns (update.json).</summary>
    [DataContract]
    public class UpdateInfo
    {
        [DataMember(Order = 1)] public string Version;
        [DataMember(Order = 2)] public string Notes;
        [DataMember(Order = 3)] public string InstallerUrl;
        [DataMember(Order = 4)] public string Sha256;

        public Version Parsed
        {
            get
            {
                Version v;
                return System.Version.TryParse(Version ?? "", out v) ? v : new Version(0, 0);
            }
        }
    }

    public static class Updater
    {
        /// <summary>When false, the Help menu has no update choices and nothing goes online.</summary>
        public const bool Enabled = true;

        /// <summary>
        /// Where update.json is published: it is attached to each release on GitHub, and "latest" always
        /// points at the newest release. For testing, "UpdateFeedUrl" in the app's settings.json overrides it.
        /// </summary>
        public const string DefaultFeedUrl = "https://github.com/LittleBird319/MoneyGrove/releases/latest/download/update.json";

        public static Version Current { get { return typeof(Updater).Assembly.GetName().Version; } }

        public static string FeedUrl(AppSettings app)
        {
            return string.IsNullOrWhiteSpace(app.UpdateFeedUrl) ? DefaultFeedUrl : app.UpdateFeedUrl.Trim();
        }

        static WebClient Client()
        {
            ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
            var c = new WebClient();
            c.Headers[HttpRequestHeader.UserAgent] = "MoneyGrove/" + Current;
            c.Encoding = Encoding.UTF8;
            return c;
        }

        /// <summary>Fetches update.json. Returns null with an error message when it can't.</summary>
        public static UpdateInfo Check(string feedUrl, out string error)
        {
            error = null;
            try
            {
                if (!feedUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase)) { error = S.UpdateNeedsHttps; return null; }
                string json;
                using (var c = Client()) json = c.DownloadString(feedUrl);
                var info = Storage.Deserialize<UpdateInfo>(json);
                if (info == null || string.IsNullOrEmpty(info.Version) || string.IsNullOrEmpty(info.InstallerUrl) || string.IsNullOrEmpty(info.Sha256))
                {
                    error = S.UpdateFeedUnreadable;
                    return null;
                }
                return info;
            }
            catch (WebException ex)
            {
                error = ex.Message;
                return null;
            }
            catch (Exception)
            {
                error = S.UpdateFeedUnreadable;
                return null;
            }
        }

        public static bool IsNewer(UpdateInfo info)
        {
            return info != null && info.Parsed > Current;
        }

        /// <summary>Downloads the installer to a temporary folder and checks its fingerprint. Returns the file, or null.</summary>
        public static string Download(UpdateInfo info, out string error)
        {
            error = null;
            try
            {
                if (!info.InstallerUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase)) { error = S.UpdateNeedsHttps; return null; }
                string folder = Path.Combine(Path.GetTempPath(), "Money Grove update");
                Directory.CreateDirectory(folder);
                string file = Path.Combine(folder, "Money Grove Setup " + info.Version + ".exe");
                using (var c = Client()) c.DownloadFile(info.InstallerUrl, file);
                if (!string.Equals(Sha256Of(file), info.Sha256.Trim(), StringComparison.OrdinalIgnoreCase))
                {
                    try { File.Delete(file); } catch { }
                    error = S.UpdateFingerprintWrong;
                    return null;
                }
                return file;
            }
            catch (Exception ex)
            {
                error = ex.Message;
                return null;
            }
        }

        public static string Sha256Of(string file)
        {
            using (var sha = SHA256.Create())
            using (var f = File.OpenRead(file))
            {
                var sb = new StringBuilder();
                foreach (var b in sha.ComputeHash(f)) sb.Append(b.ToString("x2"));
                return sb.ToString();
            }
        }

        /// <summary>Starts the installer quietly. It waits for Money Grove to close, installs, and opens Money Grove again.</summary>
        public static bool StartInstaller(string file, out string error)
        {
            error = null;
            try
            {
                Process.Start(new ProcessStartInfo(file, "/S /UPDATE") { UseShellExecute = true });
                return true;
            }
            catch (Exception ex)
            {
                error = ex.Message;
                return false;
            }
        }
    }
}
