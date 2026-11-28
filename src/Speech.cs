// Money Grove - speaking through the user's screen reader.
// JAWS is spoken to directly through its own interface when it is running.
// Otherwise a standard Windows (UI Automation) notification is raised, which NVDA, Narrator and newer JAWS read.
// Every message is also shown in the status line at the bottom of the window, so nothing is speech-only.

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Reflection;
using System.Windows.Forms;
using System.Windows.Forms.Automation;

namespace MoneyGrove
{
    public static class Speech
    {
        static Label _status;
        static object _jaws;
        static bool _jawsChecked;
        static DateTime _jawsCheckedAt;

        /// <summary>Speech can be turned off by a later setting ("no speech").</summary>
        public static bool Enabled = true;

        public static void Attach(Label statusLabel)
        {
            _status = statusLabel;
        }

        static Action _pendingBefore;
        static string _pendingText;

        /// <summary>
        /// Something to add after the next message, with a sound just before it is spoken (for example a goal reached).
        /// If nothing is said straight away, it is spoken on its own. Queuing more before then adds to it: each sound
        /// plays once, one after another, and then all the words are said. Text can be empty, for a sound alone.
        /// </summary>
        public static void QueueAfterNext(Action beforeSpeaking, string text)
        {
            if (beforeSpeaking != null)
            {
                var earlier = _pendingBefore;
                _pendingBefore = earlier == null ? beforeSpeaking : () => { earlier(); beforeSpeaking(); };
            }
            text = text ?? "";
            if (_pendingText == null) _pendingText = text;
            else if (text.Length > 0) _pendingText = _pendingText.Length == 0 ? text : _pendingText + " " + text;
            if (_status != null && !_status.IsDisposed && _status.IsHandleCreated)
                _status.BeginInvoke((Action)(() => { if (_pendingText != null) Say("", true); }));
        }

        static readonly HashSet<SoundId> _queuedSounds = new HashSet<SoundId>();

        /// <summary>A sound to play before the next message, with words to add to it: a sound already waiting isn't queued twice.</summary>
        public static void QueueSoundAfterNext(SoundId sound, string text)
        {
            if (_pendingText == null) _queuedSounds.Clear();
            bool fresh = _queuedSounds.Add(sound);
            QueueAfterNext(fresh ? (Action)(() => Sounds.Play(sound)) : null, text);
        }

        /// <summary>Is anything waiting to be said or played after the next message? (For tests.)</summary>
        public static bool HasPending { get { return _pendingText != null; } }

        /// <summary>Plays and takes what's waiting, without speaking it: returns its words. (For tests.)</summary>
        public static string TakePending(bool play)
        {
            var before = _pendingBefore; string text = _pendingText;
            _pendingBefore = null; _pendingText = null; _queuedSounds.Clear();
            if (play && before != null) before();
            return text;
        }

        /// <summary>Adds words to the end of the next message (or says them on their own if nothing else is said).</summary>
        public static void AddAfterNext(string text)
        {
            if (string.IsNullOrEmpty(text)) return;
            if (_pendingText != null) { _pendingText += " " + text; return; }
            QueueAfterNext(null, text);
        }

        public static void Say(string text) { Say(text, true); }

        /// <param name="interrupt">true stops what the screen reader is saying first; false waits its turn.</param>
        public static void Say(string text, bool interrupt)
        {
            if (_pendingText != null)
            {
                var before = _pendingBefore;
                string extra = _pendingText;
                _pendingBefore = null;
                _pendingText = null;
                _queuedSounds.Clear();
                if (before != null) before();
                text = string.IsNullOrEmpty(text) ? extra : text + " " + extra;
            }
            if (string.IsNullOrEmpty(text)) return;
            if (_status != null && !_status.IsDisposed) _status.Text = text;
            if (!Enabled) return;
            // Speaking for itself: Money Grove's own voice, not the screen reader.
            if (SelfVoicing.Active) { Voice.Speak(text, interrupt, true); return; }
            if (TryJaws(text, interrupt)) return;
            TryUia(text, interrupt);
        }

        static bool TryJaws(string text, bool interrupt)
        {
            try
            {
                if (!_jawsChecked || (DateTime.Now - _jawsCheckedAt).TotalSeconds > 30)
                {
                    _jawsChecked = true;
                    _jawsCheckedAt = DateTime.Now;
                    _jaws = null;
                    if (Process.GetProcessesByName("jfw").Length > 0)
                    {
                        var t = Type.GetTypeFromProgID("FreedomSci.JawsApi");
                        if (t != null) _jaws = Activator.CreateInstance(t);
                    }
                }
                if (_jaws == null) return false;
                _jaws.GetType().InvokeMember("SayString", BindingFlags.InvokeMethod, null, _jaws, new object[] { text, interrupt });
                // JAWS took the message. Never send it a second way too, whatever SayString reported,
                // because JAWS would read both and the user hears it twice.
                return true;
            }
            catch
            {
                _jaws = null;
                return false;
            }
        }

        static bool _uiaMissing;

        static void TryUia(string text, bool interrupt)
        {
            if (_uiaMissing) return;
            try
            {
                if (_status == null || _status.IsDisposed || !_status.IsHandleCreated) return;
                RaiseUia(text, interrupt);
            }
            catch (TypeLoadException) { _uiaMissing = true; }      // older .NET without UIA notifications
            catch (MissingMethodException) { _uiaMissing = true; }
            catch { }
        }

        // Kept in its own method so that, on a .NET without these types, the failure can be caught above.
        [System.Runtime.CompilerServices.MethodImpl(System.Runtime.CompilerServices.MethodImplOptions.NoInlining)]
        static void RaiseUia(string text, bool interrupt)
        {
            _status.AccessibilityObject.RaiseAutomationNotification(
                AutomationNotificationKind.Other,
                interrupt ? AutomationNotificationProcessing.ImportantMostRecent : AutomationNotificationProcessing.All,
                text);
        }
    }
}
