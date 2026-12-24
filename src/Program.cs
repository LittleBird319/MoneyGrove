// Money Grove - grow your own way.
// Program start.

using System;
using System.Windows.Forms;

[assembly: System.Reflection.AssemblyTitle("Money Grove")]
[assembly: System.Reflection.AssemblyProduct("Money Grove")]
[assembly: System.Reflection.AssemblyDescription("A budgeting app that leaves every choice with you. Grow your own way.")]
[assembly: System.Reflection.AssemblyVersion("4.12.0.0")]
[assembly: System.Reflection.AssemblyFileVersion("4.12.0.0")]

namespace MoneyGrove
{
    static class Program
    {
        // Version numbers go 0.1, 0.2 ... 0.9, then 1.0, 1.1 ... 1.9, then 2.0, and so on:
        // one digit after the point, and after .9 the number before the point goes up.
        // Keep AssemblyVersion above in step (0.2 is written 0.2.0.0 there).
        public const string VersionNumber = "4.12";
        public const string Version = VersionNumber + " (stage 14)";

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        static extern bool SetProcessDPIAware();

        [STAThread]
        static void Main()
        {
            // Sharp text on high-resolution screens and when Windows text is made larger.
            try { if (Environment.OSVersion.Platform == PlatformID.Win32NT) SetProcessDPIAware(); } catch { }
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.ThreadException += (s, e) => ShowCrash(e.Exception);
            AppDomain.CurrentDomain.UnhandledException += (s, e) => ShowCrash(e.ExceptionObject as Exception);
            var app = Storage.LoadAppSettings();
            Theme.Mode = app.DarkMode ?? Theme.FollowWindows;
            // One Money Grove at a time, unless the user allows more in Settings.
            bool first;
            var running = new System.Threading.Mutex(true, RunningName, out first);
            if (!first && !app.AllowManyCopies && !AskAboutAnotherCopy()) return;
            Sounds.Attach(app);
            // Money Grove's own voice, when chosen (or when no screen reader is running, if that's chosen).
            SelfVoicing.Start(app);
            // The bird song greets the user before the window appears and the screen reader starts talking.
            Sounds.Play(SoundId.Startup);
            Application.Run(new MainForm(app));
            GC.KeepAlive(running);
        }

        // Local\ keeps it to this Windows sign-in, so another person signed in on the same computer isn't affected.
        const string RunningName = @"Local\MoneyGrove.Running";

        /// <summary>
        /// Money Grove is already open: says so, and asks whether to go to it (the default) or open another copy.
        /// True means open another copy.
        /// </summary>
        static bool AskAboutAnotherCopy()
        {
            int choice;
            using (var d = new ChoiceDialog(S.AlreadyOpenTitle, S.AlreadyOpenQuestion, new[] { S.AlreadyOpenGoThere, S.AlreadyOpenAnother }, 0, false, S.OkButton))
            {
                d.ShowInTaskbar = true;
                d.StartPosition = FormStartPosition.CenterScreen;
                d.TopMost = true;
                choice = d.ShowDialog() == DialogResult.OK ? d.Choice : ChoiceDialog.Cancelled;
            }
            if (choice == 1) return true;
            if (choice == 0) GoToOtherCopy();
            return false;
        }

        [System.Runtime.InteropServices.DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr hWnd);
        [System.Runtime.InteropServices.DllImport("user32.dll")] static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
        [System.Runtime.InteropServices.DllImport("user32.dll")] static extern bool IsIconic(IntPtr hWnd);

        static void GoToOtherCopy()
        {
            try
            {
                var me = System.Diagnostics.Process.GetCurrentProcess();
                foreach (var p in System.Diagnostics.Process.GetProcessesByName(me.ProcessName))
                {
                    if (p.Id == me.Id || p.MainWindowHandle == IntPtr.Zero) continue;
                    if (IsIconic(p.MainWindowHandle)) ShowWindow(p.MainWindowHandle, 9);   // 9: restore from minimized
                    SetForegroundWindow(p.MainWindowHandle);
                    return;
                }
            }
            catch { }   // couldn't bring it forward: it's still open, just not in front
        }

        static void ShowCrash(Exception ex)
        {
            try
            {
                MessageBox.Show(S.Crash(ex == null ? "" : ex.Message), S.AppName, MessageBoxButtons.OK, MessageBoxIcon.Warning);
            }
            catch { }
        }
    }
}
