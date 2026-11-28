// Money Grove - a password for a budget. A locked budget file is encrypted (AES-256, with an HMAC-SHA256 check so a
// wrong password or a damaged file is noticed), with a key made from the password (PBKDF2, SHA-256, many rounds, so
// guessing is slow). The file starts with a short plain line saying it's a locked Money Grove budget, and the budget's
// id, so a hint or a remembered password on this computer can be found for it. Nothing else is readable without
// the password.
//
// There's no way round a forgotten password: that's what makes it a real lock. Money Grove suggests writing it down,
// can keep a hint on this computer (never in the budget file), and can remember the password on this computer in
// Windows' protected storage for the signed-in Windows account.

using System;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Text;

namespace MoneyGrove
{
    public class WrongPasswordException : Exception
    {
        public WrongPasswordException() : base(S.WrongPassword) { }
    }

    /// <summary>The key a password makes, kept in memory while the budget is open (the password itself isn't).</summary>
    public class LockKey
    {
        public byte[] Salt, Enc, Mac;
        public int Rounds;
    }

    public static class Lock
    {
        const string Magic = "MONEYGROVE LOCKED 1";
        public const int Rounds = 200000;

        /// <summary>A new key from a password, with a new salt.</summary>
        public static LockKey NewKey(string password)
        {
            var salt = new byte[16];
            using (var rng = RandomNumberGenerator.Create()) rng.GetBytes(salt);
            return Derive(password, salt, Rounds);
        }

        public static LockKey Derive(string password, byte[] salt, int rounds)
        {
            using (var kdf = new Rfc2898DeriveBytes(Encoding.UTF8.GetBytes(password ?? ""), salt, rounds, HashAlgorithmName.SHA256))
            {
                var bytes = kdf.GetBytes(64);
                return new LockKey { Salt = salt, Rounds = rounds, Enc = bytes.Take(32).ToArray(), Mac = bytes.Skip(32).ToArray() };
            }
        }

        /// <summary>Is this a locked budget file? (Reads only its first line.)</summary>
        public static bool IsLocked(string path)
        {
            try
            {
                using (var f = File.OpenRead(path))
                {
                    var head = new byte[Magic.Length];
                    return f.Read(head, 0, head.Length) == head.Length && Encoding.ASCII.GetString(head) == Magic;
                }
            }
            catch { return false; }
        }

        public static bool IsLocked(byte[] data)
        {
            return data != null && data.Length > Magic.Length && Encoding.ASCII.GetString(data, 0, Magic.Length) == Magic;
        }

        /// <summary>The budget id in a locked file's first line (for its hint or remembered password), or null.</summary>
        public static string BudgetId(byte[] data)
        {
            if (!IsLocked(data)) return null;
            int nl = Array.IndexOf(data, (byte)'\n');
            if (nl < 0) return null;
            string line = Encoding.ASCII.GetString(data, 0, nl);
            var parts = line.Split(' ');
            return parts.Length >= 4 ? parts[3] : null;
        }

        /// <summary>Locks a budget's text: "MONEYGROVE LOCKED 1 id rounds\n" + salt + iv + encrypted text + check.</summary>
        public static byte[] Seal(string text, LockKey key, string budgetId)
        {
            var iv = new byte[16];
            using (var rng = RandomNumberGenerator.Create()) rng.GetBytes(iv);
            byte[] cipher;
            using (var aes = Aes.Create())
            {
                aes.Key = key.Enc; aes.IV = iv; aes.Mode = CipherMode.CBC; aes.Padding = PaddingMode.PKCS7;
                using (var enc = aes.CreateEncryptor())
                {
                    var plain = Encoding.UTF8.GetBytes(text);
                    cipher = enc.TransformFinalBlock(plain, 0, plain.Length);
                }
            }
            var header = Encoding.ASCII.GetBytes(Magic + " " + (budgetId ?? "-") + " " + key.Rounds + "\n");
            var body = header.Concat(key.Salt).Concat(iv).Concat(cipher).ToArray();
            using (var h = new HMACSHA256(key.Mac)) return body.Concat(h.ComputeHash(body)).ToArray();
        }

        /// <summary>The salt and rounds a locked file was made with (to make its key from a password).</summary>
        static void Parts(byte[] data, out int start, out byte[] salt, out int rounds)
        {
            int nl = Array.IndexOf(data, (byte)'\n');
            if (nl < 0 || data.Length < nl + 1 + 32 + 32 + 16) throw new WrongPasswordException();
            var line = Encoding.ASCII.GetString(data, 0, nl).Split(' ');
            if (line.Length < 5 || !int.TryParse(line[4], out rounds) || rounds < 1000) rounds = Rounds;
            start = nl + 1;
            salt = new byte[16];
            Array.Copy(data, start, salt, 0, 16);
        }

        /// <summary>The key for this file from a password.</summary>
        public static LockKey KeyFor(byte[] data, string password)
        {
            int start, rounds; byte[] salt;
            Parts(data, out start, out salt, out rounds);
            return Derive(password, salt, rounds);
        }

        /// <summary>Does this key open this file (same salt and the check matches)?</summary>
        public static bool Fits(byte[] data, LockKey key)
        {
            try { Open(data, key); return true; } catch { return false; }
        }

        /// <summary>Unlocks a file's text. Throws WrongPasswordException for a wrong password or a damaged file.</summary>
        public static string Open(byte[] data, LockKey key)
        {
            int start, rounds; byte[] salt;
            Parts(data, out start, out salt, out rounds);
            if (key == null || !salt.SequenceEqual(key.Salt)) throw new WrongPasswordException();
            int macAt = data.Length - 32;
            var body = data.Take(macAt).ToArray();
            using (var h = new HMACSHA256(key.Mac))
            {
                var want = h.ComputeHash(body);
                int diff = 0;
                for (int i = 0; i < 32; i++) diff |= want[i] ^ data[macAt + i];
                if (diff != 0) throw new WrongPasswordException();
            }
            var iv = new byte[16];
            Array.Copy(data, start + 16, iv, 0, 16);
            int cStart = start + 32;
            using (var aes = Aes.Create())
            {
                aes.Key = key.Enc; aes.IV = iv; aes.Mode = CipherMode.CBC; aes.Padding = PaddingMode.PKCS7;
                using (var dec = aes.CreateDecryptor())
                    return Encoding.UTF8.GetString(dec.TransformFinalBlock(data, cStart, macAt - cStart));
            }
        }

        // ----- on this computer only: hints and remembered passwords -----

        /// <summary>Keeps a password in Windows' protected storage for this Windows account.</summary>
        public static string Protect(string password)
        {
            var bytes = ProtectedData.Protect(Encoding.UTF8.GetBytes(password), Encoding.UTF8.GetBytes("Money Grove"), DataProtectionScope.CurrentUser);
            return Convert.ToBase64String(bytes);
        }

        public static string Unprotect(string stored)
        {
            try
            {
                var bytes = ProtectedData.Unprotect(Convert.FromBase64String(stored), Encoding.UTF8.GetBytes("Money Grove"), DataProtectionScope.CurrentUser);
                return Encoding.UTF8.GetString(bytes);
            }
            catch { return null; }
        }
    }
}
