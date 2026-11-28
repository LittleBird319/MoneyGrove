using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace MoneyGrove
{
    /// <summary>A piece of text on a page and where it sits (PDF points, y going up).</summary>
    public class PdfRun
    {
        public string Text;
        public double X, Y, EndX, Size;
    }

    /// <summary>One line of a page: its cells left to right. A cell is text with no wide gap inside it.</summary>
    public class PdfLine
    {
        public int Page;
        public double Y;
        public List<PdfCell> Cells = new List<PdfCell>();
        public string Text { get { return string.Join("  ", Cells.Select(c => c.Text)); } }
    }

    public class PdfCell
    {
        public string Text;
        public double X, EndX;
    }

    /// <summary>The PDF could not be read; the message says why, in plain words.</summary>
    public class PdfReadException : Exception
    {
        public PdfReadException(string message) : base(message) { }
    }

    /// <summary>
    /// A small PDF text reader: enough of the format to pull positioned text out of bank statements, read
    /// locally. It handles compressed streams, object streams, Type0 and simple fonts with ToUnicode maps,
    /// and form XObjects. Scanned statements (pictures of text) have no text to read.
    /// </summary>
    public class PdfText
    {
        // ------------------------------------------------------------------ object model

        public class Name { public string N; public Name(string n) { N = n; } public override string ToString() { return "/" + N; } }
        public class Ref { public int Num, Gen; }
        public class Stream { public Dictionary<string, object> Dict; public byte[] Raw; }
        public class Operator { public string Op; public Operator(string op) { Op = op; } }

        readonly byte[] _data;
        readonly Dictionary<int, object> _objects = new Dictionary<int, object>();

        public PdfText(byte[] data)
        {
            _data = data;
            if (data.Length < 8 || Encoding.ASCII.GetString(data, 0, Math.Min(1024, data.Length)).IndexOf("%PDF", StringComparison.Ordinal) < 0)
                throw new PdfReadException(S.PdfNotPdf);
            LoadObjects();
        }

        public static PdfText Open(string path) { return new PdfText(File.ReadAllBytes(path)); }

        object Resolve(object o)
        {
            for (int guard = 0; guard < 32 && o is Ref; guard++)
            {
                object v;
                o = _objects.TryGetValue(((Ref)o).Num, out v) ? v : null;
            }
            return o;
        }

        Dictionary<string, object> Dict(object o) { return Resolve(o) as Dictionary<string, object>; }
        static object Get(Dictionary<string, object> d, string key) { object v; return d != null && d.TryGetValue(key, out v) ? v : null; }
        Dictionary<string, object> DictOf(object o)
        {
            o = Resolve(o);
            var s = o as Stream;
            return s != null ? s.Dict : o as Dictionary<string, object>;
        }
        double Num(object o, double fallback = 0)
        {
            o = Resolve(o);
            return o is double ? (double)o : fallback;
        }
        static string NameOf(object o) { var n = o as Name; return n == null ? null : n.N; }

        // ------------------------------------------------------------------ loading

        void LoadObjects()
        {
            // Every "n g obj" in the file, last one wins (later updates replace earlier ones).
            string latin = Encoding.GetEncoding(28591).GetString(_data);
            foreach (Match m in Regex.Matches(latin, @"(?<![0-9])(\d+)\s+(\d+)\s+obj\b"))
            {
                int num = int.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture);
                try
                {
                    var p = new Parser(_data, m.Index + m.Length);
                    var obj = p.ReadObject();
                    if (obj is Dictionary<string, object>)
                    {
                        int save = p.Pos;
                        p.SkipSpace();
                        if (p.PeekKeyword("stream")) obj = ReadStream((Dictionary<string, object>)obj, p.Pos + 6);
                        else p.Pos = save;
                    }
                    _objects[num] = obj;
                }
                catch (Exception) { /* a damaged object: skip it and read the rest */ }
            }
            // Objects packed inside object streams.
            foreach (var s in _objects.Values.OfType<Stream>().Where(s => NameOf(Get(s.Dict, "Type")) == "ObjStm").ToList())
            {
                try
                {
                    byte[] d = Decode(s);
                    int n = (int)Num(Get(s.Dict, "N")), first = (int)Num(Get(s.Dict, "First"));
                    var header = new Parser(d, 0);
                    var pairs = new List<int[]>();
                    for (int i = 0; i < n; i++)
                    {
                        int objNum = (int)(double)header.ReadObject();
                        int off = (int)(double)header.ReadObject();
                        pairs.Add(new[] { objNum, off });
                    }
                    foreach (var pr in pairs)
                        if (!_objects.ContainsKey(pr[0]))
                            _objects[pr[0]] = new Parser(d, first + pr[1]).ReadObject();
                }
                catch (Exception) { }
            }
        }

        Stream ReadStream(Dictionary<string, object> dict, int pos)
        {
            // The data starts after the end of line that follows "stream".
            if (pos < _data.Length && _data[pos] == '\r') pos++;
            if (pos < _data.Length && _data[pos] == '\n') pos++;
            int length = -1;
            var lenObj = Get(dict, "Length");
            if (lenObj is double) length = (int)(double)lenObj;
            int end;
            if (length >= 0 && pos + length <= _data.Length && LooksLikeEndStream(pos + length)) end = pos + length;
            else
            {
                end = IndexOf(_data, Encoding.ASCII.GetBytes("endstream"), pos);
                if (end < 0) end = _data.Length;
                while (end > pos && (_data[end - 1] == '\n' || _data[end - 1] == '\r')) end--;
            }
            var raw = new byte[end - pos];
            Array.Copy(_data, pos, raw, 0, raw.Length);
            return new Stream { Dict = dict, Raw = raw };
        }

        bool LooksLikeEndStream(int at)
        {
            while (at < _data.Length && (_data[at] == '\r' || _data[at] == '\n' || _data[at] == ' ')) at++;
            return at + 9 <= _data.Length && Encoding.ASCII.GetString(_data, at, 9) == "endstream";
        }

        static int IndexOf(byte[] hay, byte[] needle, int start)
        {
            for (int i = start; i <= hay.Length - needle.Length; i++)
            {
                int j = 0;
                while (j < needle.Length && hay[i + j] == needle[j]) j++;
                if (j == needle.Length) return i;
            }
            return -1;
        }

        // ------------------------------------------------------------------ stream filters

        byte[] Decode(Stream s)
        {
            var f = Resolve(Get(s.Dict, "Filter"));
            var filters = new List<string>();
            if (f is Name) filters.Add(((Name)f).N);
            else if (f is List<object>) filters.AddRange(((List<object>)f).Select(x => NameOf(Resolve(x))));
            byte[] d = s.Raw;
            foreach (var name in filters)
            {
                switch (name)
                {
                    case "FlateDecode": case "Fl": d = Inflate(d); break;
                    case "ASCIIHexDecode": case "AHx": d = AsciiHex(d); break;
                    case "ASCII85Decode": case "A85": d = Ascii85(d); break;
                    default: throw new PdfReadException(S.PdfUnsupported);
                }
            }
            return d;
        }

        static byte[] Inflate(byte[] d)
        {
            // zlib: a two-byte header, then raw deflate data.
            int skip = d.Length > 2 && (d[0] & 0x0F) == 8 ? 2 : 0;
            using (var input = new MemoryStream(d, skip, d.Length - skip))
            using (var z = new DeflateStream(input, CompressionMode.Decompress))
            using (var output = new MemoryStream())
            {
                var buf = new byte[8192];
                try
                {
                    int n;
                    while ((n = z.Read(buf, 0, buf.Length)) > 0) output.Write(buf, 0, n);
                }
                catch (InvalidDataException) { /* keep what came out before the damage */ }
                return output.ToArray();
            }
        }

        static byte[] AsciiHex(byte[] d)
        {
            var o = new List<byte>();
            int hi = -1;
            foreach (byte b in d)
            {
                if (b == '>') break;
                int v = HexVal(b);
                if (v < 0) continue;
                if (hi < 0) hi = v; else { o.Add((byte)(hi * 16 + v)); hi = -1; }
            }
            if (hi >= 0) o.Add((byte)(hi * 16));
            return o.ToArray();
        }

        static byte[] Ascii85(byte[] d)
        {
            var o = new List<byte>();
            var group = new List<int>();
            for (int i = 0; i < d.Length; i++)
            {
                byte b = d[i];
                if (b == '~') break;
                if (b == 'z' && group.Count == 0) { o.AddRange(new byte[4]); continue; }
                if (b < '!' || b > 'u') continue;
                group.Add(b - '!');
                if (group.Count == 5)
                {
                    long v = 0; foreach (int g in group) v = v * 85 + g;
                    o.Add((byte)(v >> 24)); o.Add((byte)(v >> 16)); o.Add((byte)(v >> 8)); o.Add((byte)v);
                    group.Clear();
                }
            }
            if (group.Count > 1)
            {
                int n = group.Count;
                while (group.Count < 5) group.Add(84);
                long v = 0; foreach (int g in group) v = v * 85 + g;
                var bytes = new[] { (byte)(v >> 24), (byte)(v >> 16), (byte)(v >> 8), (byte)v };
                for (int k = 0; k < n - 1; k++) o.Add(bytes[k]);
            }
            return o.ToArray();
        }

        static int HexVal(int b)
        {
            if (b >= '0' && b <= '9') return b - '0';
            if (b >= 'a' && b <= 'f') return b - 'a' + 10;
            if (b >= 'A' && b <= 'F') return b - 'A' + 10;
            return -1;
        }

        // ------------------------------------------------------------------ parser

        class Parser
        {
            readonly byte[] _d;
            public int Pos;
            public Parser(byte[] d, int pos) { _d = d; Pos = pos; }
            public bool AtEnd { get { SkipSpace(); return Pos >= _d.Length; } }

            static bool IsSpace(int b) { return b == ' ' || b == '\n' || b == '\r' || b == '\t' || b == '\f' || b == 0; }
            static bool IsDelim(int b) { return b == '(' || b == ')' || b == '<' || b == '>' || b == '[' || b == ']' || b == '{' || b == '}' || b == '/' || b == '%'; }

            public void SkipSpace()
            {
                while (Pos < _d.Length)
                {
                    if (IsSpace(_d[Pos])) Pos++;
                    else if (_d[Pos] == '%') { while (Pos < _d.Length && _d[Pos] != '\n' && _d[Pos] != '\r') Pos++; }
                    else break;
                }
            }

            public bool PeekKeyword(string k)
            {
                if (Pos + k.Length > _d.Length) return false;
                for (int i = 0; i < k.Length; i++) if (_d[Pos + i] != k[i]) return false;
                return true;
            }

            string Token()
            {
                int start = Pos;
                while (Pos < _d.Length && !IsSpace(_d[Pos]) && !IsDelim(_d[Pos])) Pos++;
                return Encoding.ASCII.GetString(_d, start, Pos - start);
            }

            /// <summary>Reads one object, or an Operator for a bare keyword (inside content streams).</summary>
            public object ReadObject()
            {
                SkipSpace();
                if (Pos >= _d.Length) throw new EndOfStreamException();
                byte c = _d[Pos];
                if (c == '/') { Pos++; return new Name(ReadNameChars()); }
                if (c == '(') { Pos++; return ReadLiteral(); }
                if (c == '<')
                {
                    if (Pos + 1 < _d.Length && _d[Pos + 1] == '<') { Pos += 2; return ReadDict(); }
                    Pos++; return ReadHex();
                }
                if (c == '[')
                {
                    Pos++;
                    var list = new List<object>();
                    while (true)
                    {
                        SkipSpace();
                        if (Pos >= _d.Length) break;
                        if (_d[Pos] == ']') { Pos++; break; }
                        list.Add(ReadObject());
                    }
                    return list;
                }
                if (c == ']' || c == '>' || c == ')' || c == '}' || c == '{') { Pos++; return new Operator(((char)c).ToString()); }
                string t = Token();
                if (t.Length == 0) { Pos++; return new Operator(((char)c).ToString()); }
                double num;
                if (IsNumber(t) && double.TryParse(t, NumberStyles.Float, CultureInfo.InvariantCulture, out num))
                {
                    // "n g R" is a reference.
                    int save = Pos;
                    SkipSpace();
                    string t2 = Pos < _d.Length && char.IsDigit((char)_d[Pos]) ? Token() : null;
                    if (t2 != null)
                    {
                        SkipSpace();
                        if (Pos < _d.Length && _d[Pos] == 'R' && (Pos + 1 >= _d.Length || IsSpace(_d[Pos + 1]) || IsDelim(_d[Pos + 1])))
                        {
                            Pos++;
                            return new Ref { Num = (int)num, Gen = int.Parse(t2, CultureInfo.InvariantCulture) };
                        }
                    }
                    Pos = save;
                    return num;
                }
                if (t == "true") return true;
                if (t == "false") return false;
                if (t == "null") return null;
                return new Operator(t);
            }

            static bool IsNumber(string t)
            {
                foreach (char ch in t) if (!(char.IsDigit(ch) || ch == '.' || ch == '-' || ch == '+')) return false;
                return true;
            }

            string ReadNameChars()
            {
                var sb = new StringBuilder();
                while (Pos < _d.Length && !IsSpace(_d[Pos]) && !IsDelim(_d[Pos]))
                {
                    if (_d[Pos] == '#' && Pos + 2 < _d.Length && HexVal(_d[Pos + 1]) >= 0 && HexVal(_d[Pos + 2]) >= 0)
                    {
                        sb.Append((char)(HexVal(_d[Pos + 1]) * 16 + HexVal(_d[Pos + 2])));
                        Pos += 3;
                    }
                    else sb.Append((char)_d[Pos++]);
                }
                return sb.ToString();
            }

            Dictionary<string, object> ReadDict()
            {
                var d = new Dictionary<string, object>();
                while (true)
                {
                    SkipSpace();
                    if (Pos >= _d.Length) break;
                    if (_d[Pos] == '>' && Pos + 1 < _d.Length && _d[Pos + 1] == '>') { Pos += 2; break; }
                    var k = ReadObject() as Name;
                    if (k == null) continue;
                    SkipSpace();
                    if (Pos < _d.Length && _d[Pos] == '>' && Pos + 1 < _d.Length && _d[Pos + 1] == '>') { d[k.N] = null; continue; }
                    d[k.N] = ReadObject();
                }
                return d;
            }

            byte[] ReadLiteral()
            {
                var o = new List<byte>();
                int depth = 1;
                while (Pos < _d.Length)
                {
                    byte b = _d[Pos++];
                    if (b == '\\' && Pos < _d.Length)
                    {
                        byte e = _d[Pos++];
                        switch (e)
                        {
                            case (byte)'n': o.Add(10); break;
                            case (byte)'r': o.Add(13); break;
                            case (byte)'t': o.Add(9); break;
                            case (byte)'b': o.Add(8); break;
                            case (byte)'f': o.Add(12); break;
                            case (byte)'\r': if (Pos < _d.Length && _d[Pos] == '\n') Pos++; break;
                            case (byte)'\n': break;
                            default:
                                if (e >= '0' && e <= '7')
                                {
                                    int v = e - '0';
                                    for (int k = 0; k < 2 && Pos < _d.Length && _d[Pos] >= '0' && _d[Pos] <= '7'; k++) v = v * 8 + (_d[Pos++] - '0');
                                    o.Add((byte)v);
                                }
                                else o.Add(e);
                                break;
                        }
                    }
                    else if (b == '(') { depth++; o.Add(b); }
                    else if (b == ')') { if (--depth == 0) break; o.Add(b); }
                    else o.Add(b);
                }
                return o.ToArray();
            }

            byte[] ReadHex()
            {
                var o = new List<byte>();
                int hi = -1;
                while (Pos < _d.Length)
                {
                    byte b = _d[Pos++];
                    if (b == '>') break;
                    int v = HexVal(b);
                    if (v < 0) continue;
                    if (hi < 0) hi = v; else { o.Add((byte)(hi * 16 + v)); hi = -1; }
                }
                if (hi >= 0) o.Add((byte)(hi * 16));
                return o.ToArray();
            }

            /// <summary>For inline images: skip to the end of the image data.</summary>
            public void SkipInlineImage()
            {
                while (Pos + 2 < _d.Length)
                {
                    if (IsSpace(_d[Pos]) && _d[Pos + 1] == 'E' && _d[Pos + 2] == 'I' && (Pos + 3 >= _d.Length || IsSpace(_d[Pos + 3]))) { Pos += 3; return; }
                    Pos++;
                }
                Pos = _d.Length;
            }
        }

        // ------------------------------------------------------------------ fonts

        class Font
        {
            public bool TwoByte;
            public Dictionary<int, string> ToUnicode = new Dictionary<int, string>();
            public Dictionary<int, string> Differences = new Dictionary<int, string>();
            public Dictionary<int, double> Widths = new Dictionary<int, double>();
            public double DefaultWidth = 500;

            public IEnumerable<int> Codes(byte[] s)
            {
                if (TwoByte) { for (int i = 0; i + 1 < s.Length; i += 2) yield return s[i] * 256 + s[i + 1]; }
                else foreach (byte b in s) yield return b;
            }

            public string TextOf(int code)
            {
                string t;
                if (ToUnicode.TryGetValue(code, out t)) return t;
                if (Differences.TryGetValue(code, out t)) return t;
                if (TwoByte) return "";
                return WinAnsi(code);
            }

            public double Width(int code) { double w; return Widths.TryGetValue(code, out w) ? w : DefaultWidth; }
        }

        static string WinAnsi(int code)
        {
            if (code >= 32 && code < 127) return ((char)code).ToString();
            if (code >= 160) return ((char)code).ToString();
            switch (code)
            {
                case 0x80: return "€"; case 0x85: return "…"; case 0x91: return "‘"; case 0x92: return "’";
                case 0x93: return "“"; case 0x94: return "”"; case 0x95: return "•"; case 0x96: return "–"; case 0x97: return "—";
            }
            return "";
        }

        static readonly Dictionary<string, string> GlyphNames = new Dictionary<string, string>
        {
            { "space", " " }, { "exclam", "!" }, { "quotedbl", "\"" }, { "numbersign", "#" }, { "dollar", "$" }, { "percent", "%" },
            { "ampersand", "&" }, { "quotesingle", "'" }, { "quoteright", "’" }, { "parenleft", "(" }, { "parenright", ")" }, { "asterisk", "*" },
            { "plus", "+" }, { "comma", "," }, { "hyphen", "-" }, { "minus", "-" }, { "period", "." }, { "slash", "/" },
            { "zero", "0" }, { "one", "1" }, { "two", "2" }, { "three", "3" }, { "four", "4" }, { "five", "5" }, { "six", "6" },
            { "seven", "7" }, { "eight", "8" }, { "nine", "9" }, { "colon", ":" }, { "semicolon", ";" }, { "less", "<" },
            { "equal", "=" }, { "greater", ">" }, { "question", "?" }, { "at", "@" }, { "bracketleft", "[" }, { "backslash", "\\" },
            { "bracketright", "]" }, { "underscore", "_" }, { "braceleft", "{" }, { "bar", "|" }, { "braceright", "}" },
            { "endash", "–" }, { "emdash", "—" }, { "bullet", "•" }, { "quoteleft", "‘" }, { "quotedblleft", "“" }, { "quotedblright", "”" },
        };

        static string GlyphText(string glyph)
        {
            if (glyph.Length == 1) return glyph;
            string t;
            if (GlyphNames.TryGetValue(glyph, out t)) return t;
            if (glyph.StartsWith("uni") && glyph.Length == 7)
            {
                int v;
                if (int.TryParse(glyph.Substring(3), NumberStyles.HexNumber, CultureInfo.InvariantCulture, out v)) return ((char)v).ToString();
            }
            return "";
        }

        readonly Dictionary<object, Font> _fonts = new Dictionary<object, Font>();

        Font LoadFont(object fontRef)
        {
            object key = fontRef is Ref ? (object)((Ref)fontRef).Num : fontRef ?? new object();
            Font f;
            if (_fonts.TryGetValue(key, out f)) return f;
            f = new Font();
            _fonts[key] = f;
            var d = Dict(fontRef);
            if (d == null) return f;
            string subtype = NameOf(Get(d, "Subtype"));
            if (subtype == "Type0")
            {
                f.TwoByte = true;   // Identity-H and similar two-byte encodings, the usual case
                var desc = Resolve(Get(d, "DescendantFonts")) as List<object>;
                var cid = desc != null && desc.Count > 0 ? Dict(desc[0]) : null;
                if (cid != null)
                {
                    f.DefaultWidth = Num(Get(cid, "DW"), 1000);
                    var w = Resolve(Get(cid, "W")) as List<object>;
                    if (w != null)
                    {
                        for (int i = 0; i < w.Count; )
                        {
                            int first = (int)Num(w[i]);
                            var next = Resolve(i + 1 < w.Count ? w[i + 1] : null);
                            if (next is List<object>)
                            {
                                var arr = (List<object>)next;
                                for (int k = 0; k < arr.Count; k++) f.Widths[first + k] = Num(arr[k]);
                                i += 2;
                            }
                            else
                            {
                                int last = (int)Num(next);
                                double width = Num(i + 2 < w.Count ? w[i + 2] : null);
                                for (int c = first; c <= last && c - first < 65536; c++) f.Widths[c] = width;
                                i += 3;
                            }
                        }
                    }
                }
            }
            else
            {
                int firstChar = (int)Num(Get(d, "FirstChar"));
                var widths = Resolve(Get(d, "Widths")) as List<object>;
                if (widths != null) for (int i = 0; i < widths.Count; i++) f.Widths[firstChar + i] = Num(widths[i]);
                var enc = Resolve(Get(d, "Encoding"));
                var encDict = enc as Dictionary<string, object>;
                if (encDict != null)
                {
                    var diffs = Resolve(Get(encDict, "Differences")) as List<object>;
                    if (diffs != null)
                    {
                        int code = 0;
                        foreach (var item in diffs)
                        {
                            var r = Resolve(item);
                            if (r is double) code = (int)(double)r;
                            else if (r is Name) f.Differences[code++] = GlyphText(((Name)r).N);
                        }
                    }
                }
            }
            var tu = Resolve(Get(d, "ToUnicode")) as Stream;
            if (tu != null)
            {
                try { ReadCMap(Decode(tu), f); } catch (Exception) { }
            }
            return f;
        }

        static void ReadCMap(byte[] data, Font f)
        {
            var p = new Parser(data, 0);
            var stack = new List<object>();
            while (!p.AtEnd)
            {
                object o;
                try { o = p.ReadObject(); } catch (Exception) { break; }
                var op = o as Operator;
                if (op == null) { stack.Add(o); continue; }
                if (op.Op == "endbfchar")
                {
                    for (int i = 0; i + 1 < stack.Count; i += 2)
                    {
                        var src = stack[i] as byte[];
                        var dst = stack[i + 1] as byte[];
                        if (src != null && dst != null) f.ToUnicode[CodeOf(src)] = Utf16(dst);
                    }
                }
                else if (op.Op == "endbfrange")
                {
                    for (int i = 0; i + 2 < stack.Count; i += 3)
                    {
                        var lo = stack[i] as byte[]; var hi = stack[i + 1] as byte[];
                        if (lo == null || hi == null) continue;
                        int a = CodeOf(lo), b = CodeOf(hi);
                        if (b - a > 65535) continue;
                        if (stack[i + 2] is byte[])
                        {
                            var dst = (byte[])stack[i + 2];
                            string start = Utf16(dst);
                            for (int c = a; c <= b; c++)
                            {
                                if (start.Length == 0) break;
                                f.ToUnicode[c] = start.Substring(0, start.Length - 1) + (char)(start[start.Length - 1] + (c - a));
                            }
                        }
                        else if (stack[i + 2] is List<object>)
                        {
                            var arr = (List<object>)stack[i + 2];
                            for (int c = a; c <= b && c - a < arr.Count; c++)
                                if (arr[c - a] is byte[]) f.ToUnicode[c] = Utf16((byte[])arr[c - a]);
                        }
                    }
                }
                stack.Clear();
            }
        }

        static int CodeOf(byte[] b) { int v = 0; foreach (byte x in b) v = v * 256 + x; return v; }
        static string Utf16(byte[] b)
        {
            if (b.Length == 1) return ((char)b[0]).ToString();
            return Encoding.BigEndianUnicode.GetString(b, 0, b.Length - b.Length % 2);
        }

        // ------------------------------------------------------------------ pages and content

        public List<Dictionary<string, object>> Pages()
        {
            var pages = new List<Dictionary<string, object>>();
            var catalog = _objects.Values.OfType<Dictionary<string, object>>().FirstOrDefault(d => NameOf(Get(d, "Type")) == "Catalog");
            var root = catalog == null ? null : Dict(Get(catalog, "Pages"));
            if (root != null) Walk(root, null, pages, 0);
            if (pages.Count == 0)   // no usable page tree: take page objects in file order
                pages = _objects.OrderBy(kv => kv.Key).Select(kv => kv.Value).OfType<Dictionary<string, object>>().Where(d => NameOf(Get(d, "Type")) == "Page").ToList();
            return pages;
        }

        void Walk(Dictionary<string, object> node, object inheritedResources, List<Dictionary<string, object>> pages, int depth)
        {
            if (depth > 32) return;
            var res = Get(node, "Resources") ?? inheritedResources;
            if (NameOf(Get(node, "Type")) == "Page" || Get(node, "Kids") == null)
            {
                if (Get(node, "Resources") == null && res != null) node["Resources"] = res;
                pages.Add(node);
                return;
            }
            var kids = Resolve(Get(node, "Kids")) as List<object>;
            if (kids != null) foreach (var k in kids) { var kd = Dict(k); if (kd != null) Walk(kd, res, pages, depth + 1); }
        }

        byte[] PageContent(Dictionary<string, object> page)
        {
            var c = Resolve(Get(page, "Contents"));
            var parts = new List<byte[]>();
            if (c is Stream) parts.Add(Decode((Stream)c));
            else if (c is List<object>) foreach (var x in (List<object>)c) { var s = Resolve(x) as Stream; if (s != null) parts.Add(Decode(s)); }
            var all = new MemoryStream();
            foreach (var p in parts) { all.Write(p, 0, p.Length); all.WriteByte((byte)'\n'); }
            return all.ToArray();
        }

        /// <summary>The text runs of one page, in the order they're drawn.</summary>
        public List<PdfRun> Runs(Dictionary<string, object> page)
        {
            var runs = new List<PdfRun>();
            ReadContent(PageContent(page), DictOf(Get(page, "Resources")), new[] { 1.0, 0, 0, 1, 0, 0 }, runs, 0);
            return runs;
        }

        static double[] Mul(double[] a, double[] b)
        {
            return new[]
            {
                a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3],
                a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3],
                a[4] * b[0] + a[5] * b[2] + b[4], a[4] * b[1] + a[5] * b[3] + b[5]
            };
        }

        void ReadContent(byte[] content, Dictionary<string, object> resources, double[] startCtm, List<PdfRun> runs, int depth)
        {
            if (depth > 8) return;
            var p = new Parser(content, 0);
            var operands = new List<object>();
            var ctmStack = new Stack<double[]>();
            double[] ctm = startCtm;
            double[] tm = { 1, 0, 0, 1, 0, 0 }, tlm = { 1, 0, 0, 1, 0, 0 };
            Font font = new Font();
            double size = 10, tc = 0, tw = 0, tz = 100, tl = 0, rise = 0;
            var fontsDict = DictOf(Get(resources, "Font"));
            var xobjects = DictOf(Get(resources, "XObject"));

            Action<byte[]> show = s =>
            {
                var sb = new StringBuilder();
                double[] start = Mul(new[] { size * tz / 100, 0, 0, size, 0, rise }, Mul(tm, ctm));
                foreach (int code in font.Codes(s))
                {
                    sb.Append(font.TextOf(code));
                    double adv = (font.Width(code) / 1000.0 * size + tc + (!font.TwoByte && code == 32 ? tw : 0)) * tz / 100;
                    tm = Mul(new[] { 1.0, 0, 0, 1, adv, 0 }, tm);
                }
                double[] end = Mul(new[] { size * tz / 100, 0, 0, size, 0, rise }, Mul(tm, ctm));
                double scale = Math.Sqrt(start[2] * start[2] + start[3] * start[3]);
                if (sb.Length > 0) runs.Add(new PdfRun { Text = sb.ToString(), X = start[4], Y = start[5], EndX = end[4], Size = scale > 0 ? scale : size });
            };

            while (true)
            {
                object o;
                try
                {
                    if (p.AtEnd) break;
                    o = p.ReadObject();
                }
                catch (Exception) { break; }
                var op = o as Operator;
                if (op == null) { operands.Add(o); continue; }
                try
                {
                    switch (op.Op)
                    {
                        case "q": ctmStack.Push(ctm); break;
                        case "Q": if (ctmStack.Count > 0) ctm = ctmStack.Pop(); break;
                        case "cm": if (operands.Count >= 6) ctm = Mul(operands.Skip(operands.Count - 6).Select(x => Num(x)).ToArray(), ctm); break;
                        case "BT": tm = new double[] { 1, 0, 0, 1, 0, 0 }; tlm = tm; break;
                        case "Tf":
                            if (operands.Count >= 2)
                            {
                                size = Num(operands[operands.Count - 1]);
                                var nm = NameOf(operands[operands.Count - 2]);
                                font = LoadFont(nm == null ? null : Get(fontsDict, nm));
                            }
                            break;
                        case "Tc": if (operands.Count > 0) tc = Num(operands.Last()); break;
                        case "Tw": if (operands.Count > 0) tw = Num(operands.Last()); break;
                        case "Tz": if (operands.Count > 0) tz = Num(operands.Last()); break;
                        case "TL": if (operands.Count > 0) tl = Num(operands.Last()); break;
                        case "Ts": if (operands.Count > 0) rise = Num(operands.Last()); break;
                        case "Td":
                        case "TD":
                            if (operands.Count >= 2)
                            {
                                double tx = Num(operands[operands.Count - 2]), ty = Num(operands[operands.Count - 1]);
                                if (op.Op == "TD") tl = -ty;
                                tlm = Mul(new[] { 1.0, 0, 0, 1, tx, ty }, tlm); tm = tlm;
                            }
                            break;
                        case "Tm": if (operands.Count >= 6) { tlm = operands.Skip(operands.Count - 6).Select(x => Num(x)).ToArray(); tm = tlm; } break;
                        case "T*": tlm = Mul(new[] { 1.0, 0, 0, 1, 0, -tl }, tlm); tm = tlm; break;
                        case "Tj": if (operands.Count > 0 && operands.Last() is byte[]) show((byte[])operands.Last()); break;
                        case "'":
                            tlm = Mul(new[] { 1.0, 0, 0, 1, 0, -tl }, tlm); tm = tlm;
                            if (operands.Count > 0 && operands.Last() is byte[]) show((byte[])operands.Last());
                            break;
                        case "\"":
                            if (operands.Count >= 3) { tw = Num(operands[operands.Count - 3]); tc = Num(operands[operands.Count - 2]); }
                            tlm = Mul(new[] { 1.0, 0, 0, 1, 0, -tl }, tlm); tm = tlm;
                            if (operands.Count > 0 && operands.Last() is byte[]) show((byte[])operands.Last());
                            break;
                        case "TJ":
                            var arr = operands.Count > 0 ? operands.Last() as List<object> : null;
                            if (arr != null)
                                foreach (var item in arr)
                                {
                                    if (item is byte[]) show((byte[])item);
                                    else if (item is double)
                                    {
                                        double adj = -(double)item / 1000.0 * size * tz / 100;
                                        tm = Mul(new[] { 1.0, 0, 0, 1, adj, 0 }, tm);
                                    }
                                }
                            break;
                        case "Do":
                            var xname = operands.Count > 0 ? NameOf(operands.Last()) : null;
                            var xs = xname == null ? null : Resolve(Get(xobjects, xname)) as Stream;
                            if (xs != null && NameOf(Get(xs.Dict, "Subtype")) == "Form")
                            {
                                var m = Resolve(Get(xs.Dict, "Matrix")) as List<object>;
                                double[] fm = m != null && m.Count == 6 ? m.Select(x => Num(x)).ToArray() : new double[] { 1, 0, 0, 1, 0, 0 };
                                var res = DictOf(Get(xs.Dict, "Resources")) ?? resources;
                                ReadContent(Decode(xs), res, Mul(fm, ctm), runs, depth + 1);
                            }
                            break;
                        case "BI": p.SkipInlineImage(); break;
                    }
                }
                catch (PdfReadException) { }
                catch (Exception) { }
                operands.Clear();
            }
        }

        // ------------------------------------------------------------------ lines

        /// <summary>Every page as lines of cells, top to bottom, left to right.</summary>
        public List<PdfLine> Lines()
        {
            var result = new List<PdfLine>();
            var pages = Pages();
            for (int pi = 0; pi < pages.Count; pi++)
            {
                List<PdfRun> runs;
                try { runs = Runs(pages[pi]); }
                catch (PdfReadException) { throw; }
                catch (Exception) { continue; }
                runs = runs.Where(r => r.Text.Trim().Length > 0 || r.Text == " ").ToList();
                // Group runs into lines by their baseline.
                var sorted = runs.OrderByDescending(r => r.Y).ThenBy(r => r.X).ToList();
                var lines = new List<List<PdfRun>>();
                foreach (var r in sorted)
                {
                    var line = lines.LastOrDefault();
                    if (line != null && Math.Abs(line[0].Y - r.Y) <= Math.Max(2.0, Math.Min(line[0].Size, r.Size) * 0.4)) line.Add(r);
                    else lines.Add(new List<PdfRun> { r });
                }
                foreach (var line in lines)
                {
                    var pl = new PdfLine { Page = pi + 1, Y = line[0].Y };
                    PdfCell cell = null;
                    foreach (var r in line.OrderBy(r => r.X))
                    {
                        double gap = cell == null ? double.MaxValue : r.X - cell.EndX;
                        double space = Math.Max(1.0, r.Size * 0.15);
                        if (cell != null && gap < r.Size * 0.9)
                        {
                            if (gap > space && !cell.Text.EndsWith(" ") && !r.Text.StartsWith(" ")) cell.Text += " ";
                            cell.Text += r.Text;
                            cell.EndX = Math.Max(cell.EndX, r.EndX);
                        }
                        else
                        {
                            cell = new PdfCell { Text = r.Text, X = r.X, EndX = r.EndX };
                            pl.Cells.Add(cell);
                        }
                    }
                    foreach (var c in pl.Cells) c.Text = Regex.Replace(c.Text, @"\s+", " ").Trim();
                    pl.Cells.RemoveAll(c => c.Text.Length == 0);
                    if (pl.Cells.Count > 0) result.Add(pl);
                }
            }
            return result;
        }
    }
}
