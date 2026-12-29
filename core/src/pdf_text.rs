//! A small PDF text reader: enough of the format to pull positioned text out of bank statements, read
//! locally. It handles compressed streams, object streams, Type0 and simple fonts with ToUnicode maps,
//! and form XObjects. Scanned statements (pictures of text) have no text to read. A port of the C#
//! Money Grove's PdfText, which it matches line for line.

use std::collections::HashMap;
use std::io::Read;
use std::rc::Rc;

use regex::Regex;
use std::sync::LazyLock;

use crate::s;

/// A piece of text on a page and where it sits (PDF points, y going up).
#[derive(Clone, Debug)]
pub struct PdfRun {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub end_x: f64,
    pub size: f64,
}

/// One line of a page: its cells left to right. A cell is text with no wide gap inside it.
#[derive(Clone, Debug, Default)]
pub struct PdfLine {
    pub page: i32,
    pub y: f64,
    pub cells: Vec<PdfCell>,
}

impl PdfLine {
    pub fn text(&self) -> String {
        self.cells.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join("  ")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PdfCell {
    pub text: String,
    pub x: f64,
    pub end_x: f64,
}

/// The PDF could not be read; the message says why, in plain words.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadError(pub String);

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ReadError {}

// ---------------------------------------------------------------------- object model

type Dict = Rc<HashMap<String, Obj>>;

#[derive(Clone, Debug)]
enum Obj {
    Null,
    Bool(#[allow(dead_code)] bool),
    Num(f64),
    Name(String),
    Str(Vec<u8>),
    Arr(Rc<Vec<Obj>>),
    Dict(Dict),
    Stream(Rc<Stream>),
    Ref(i32),
    Op(String),
}

#[derive(Debug)]
struct Stream {
    dict: Dict,
    raw: Vec<u8>,
}

/// Something that went wrong reading: a kind of compression not handled (said to the user), or anything else.
#[derive(Debug)]
enum Fail {
    Unsupported,
    Other,
}

fn get<'a>(d: Option<&'a Dict>, key: &str) -> Option<&'a Obj> {
    d.and_then(|d| d.get(key))
}

fn name_of(o: Option<&Obj>) -> Option<&str> {
    match o {
        Some(Obj::Name(n)) => Some(n),
        _ => None,
    }
}

pub struct PdfText {
    data: Vec<u8>,
    objects: HashMap<i32, Obj>,
    /// Object numbers in the order they were first found, as the C# Dictionary keeps them.
    order: Vec<i32>,
    fonts: std::cell::RefCell<HashMap<usize, Rc<Font>>>,
}

impl PdfText {
    pub fn new(data: Vec<u8>) -> Result<Self, ReadError> {
        let head = &data[..data.len().min(1024)];
        if data.len() < 8 || !head.windows(4).any(|w| w == b"%PDF") {
            return Err(ReadError(s::PDF_NOT_PDF.into()));
        }
        let mut me = PdfText { data, objects: HashMap::new(), order: Vec::new(), fonts: Default::default() };
        me.load_objects();
        Ok(me)
    }

    pub fn open(path: &std::path::Path) -> Result<Self, ReadError> {
        let data = std::fs::read(path).map_err(|_| ReadError(s::PDF_NOT_PDF.into()))?;
        Self::new(data)
    }

    fn put(&mut self, num: i32, o: Obj) {
        if self.objects.insert(num, o).is_none() {
            self.order.push(num);
        }
    }

    fn resolve<'a>(&'a self, o: Option<&'a Obj>) -> Option<&'a Obj> {
        let mut o = o;
        for _ in 0..32 {
            match o {
                Some(Obj::Ref(n)) => o = self.objects.get(n),
                _ => break,
            }
        }
        match o {
            Some(Obj::Ref(_)) | Some(Obj::Null) | None => o.filter(|x| !matches!(x, Obj::Ref(_))),
            _ => o,
        }
    }

    fn dict(&self, o: Option<&Obj>) -> Option<Dict> {
        match self.resolve(o) {
            Some(Obj::Dict(d)) => Some(d.clone()),
            _ => None,
        }
    }

    fn dict_of(&self, o: Option<&Obj>) -> Option<Dict> {
        match self.resolve(o) {
            Some(Obj::Stream(s)) => Some(s.dict.clone()),
            Some(Obj::Dict(d)) => Some(d.clone()),
            _ => None,
        }
    }

    fn num(&self, o: Option<&Obj>, fallback: f64) -> f64 {
        match self.resolve(o) {
            Some(Obj::Num(v)) => *v,
            _ => fallback,
        }
    }

    // ------------------------------------------------------------------ loading

    fn load_objects(&mut self) {
        static OBJ: LazyLock<regex::bytes::Regex> = LazyLock::new(|| regex::bytes::Regex::new(r"(?-u)(\d+)\s+(\d+)\s+obj\b").unwrap());
        // Every "n g obj" in the file, last one wins (later updates replace earlier ones).
        let found: Vec<(i32, usize)> = OBJ
            .captures_iter(&self.data)
            .filter_map(|c| {
                let m = c.get(0).unwrap();
                if m.start() > 0 && self.data[m.start() - 1].is_ascii_digit() {
                    return None;
                }
                let num = std::str::from_utf8(&c[1]).ok()?.parse::<i64>().ok()?;
                Some((num as i32, m.end()))
            })
            .collect();
        for (num, end) in found {
            let mut p = Parser::new(&self.data, end);
            let Ok(mut obj) = p.read_object() else { continue };
            if let Obj::Dict(d) = &obj {
                let save = p.pos;
                p.skip_space();
                if p.peek_keyword(b"stream") {
                    let at = p.pos + 6;
                    obj = Obj::Stream(Rc::new(self.read_stream(d.clone(), at)));
                } else {
                    p.pos = save;
                }
            }
            self.put(num, obj);
        }
        // Objects packed inside object streams.
        let streams: Vec<Rc<Stream>> = self
            .order
            .iter()
            .filter_map(|n| match self.objects.get(n) {
                Some(Obj::Stream(s)) if name_of(s.dict.get("Type")) == Some("ObjStm") => Some(s.clone()),
                _ => None,
            })
            .collect();
        for s in streams {
            let Ok(d) = self.decode(&s) else { continue };
            let n = self.num(s.dict.get("N"), 0.0) as i32;
            let first = self.num(s.dict.get("First"), 0.0) as i32;
            let mut header = Parser::new(&d, 0);
            let mut pairs = Vec::new();
            let mut ok = true;
            for _ in 0..n.max(0) {
                match (header.read_object(), header.read_object()) {
                    (Ok(Obj::Num(a)), Ok(Obj::Num(b))) => pairs.push((a as i32, b as i32)),
                    _ => {
                        ok = false;
                        break;
                    }
                }
            }
            if !ok {
                continue;
            }
            for (num, off) in pairs {
                if self.objects.contains_key(&num) {
                    continue;
                }
                let at = (first + off).max(0) as usize;
                match Parser::new(&d, at).read_object() {
                    Ok(o) => self.put(num, o),
                    Err(_) => break,
                }
            }
        }
    }

    fn read_stream(&self, dict: Dict, mut pos: usize) -> Stream {
        let data = &self.data;
        // The data starts after the end of line that follows "stream".
        if pos < data.len() && data[pos] == b'\r' {
            pos += 1;
        }
        if pos < data.len() && data[pos] == b'\n' {
            pos += 1;
        }
        let length = match dict.get("Length") {
            Some(Obj::Num(v)) => *v as i64,
            _ => -1,
        };
        let end = if length >= 0 && pos + length as usize <= data.len() && self.looks_like_end_stream(pos + length as usize) {
            pos + length as usize
        } else {
            let mut end = index_of(data, b"endstream", pos).unwrap_or(data.len());
            while end > pos && (data[end - 1] == b'\n' || data[end - 1] == b'\r') {
                end -= 1;
            }
            end
        };
        let raw = if pos <= end { data[pos..end].to_vec() } else { Vec::new() };
        Stream { dict, raw }
    }

    fn looks_like_end_stream(&self, mut at: usize) -> bool {
        let d = &self.data;
        while at < d.len() && (d[at] == b'\r' || d[at] == b'\n' || d[at] == b' ') {
            at += 1;
        }
        at + 9 <= d.len() && &d[at..at + 9] == b"endstream"
    }

    // ------------------------------------------------------------------ stream filters

    fn decode(&self, s: &Stream) -> Result<Vec<u8>, Fail> {
        let mut filters: Vec<Option<String>> = Vec::new();
        match self.resolve(s.dict.get("Filter")) {
            Some(Obj::Name(n)) => filters.push(Some(n.clone())),
            Some(Obj::Arr(a)) => filters.extend(a.iter().map(|x| name_of(self.resolve(Some(x))).map(str::to_owned))),
            _ => {}
        }
        let mut d = s.raw.clone();
        for name in filters {
            d = match name.as_deref() {
                Some("FlateDecode" | "Fl") => inflate(&d),
                Some("ASCIIHexDecode" | "AHx") => ascii_hex(&d),
                Some("ASCII85Decode" | "A85") => ascii85(&d),
                _ => return Err(Fail::Unsupported),
            };
        }
        Ok(d)
    }

    // ------------------------------------------------------------------ fonts

    fn load_font(&self, font_ref: Option<&Obj>) -> Rc<Font> {
        let key = match font_ref {
            Some(Obj::Ref(n)) => Some(*n as usize),
            Some(Obj::Dict(d)) => Some(Rc::as_ptr(d) as usize | 1 << 63),
            _ => None,
        };
        if let Some(k) = key
            && let Some(f) = self.fonts.borrow().get(&k)
        {
            return f.clone();
        }
        let f = Rc::new(self.make_font(font_ref));
        if let Some(k) = key {
            self.fonts.borrow_mut().insert(k, f.clone());
        }
        f
    }

    fn make_font(&self, font_ref: Option<&Obj>) -> Font {
        let mut f = Font::default();
        let Some(d) = self.dict(font_ref) else { return f };
        let subtype = name_of(d.get("Subtype"));
        if subtype == Some("Type0") {
            f.two_byte = true; // Identity-H and similar two-byte encodings, the usual case
            let cid = match self.resolve(d.get("DescendantFonts")) {
                Some(Obj::Arr(a)) if !a.is_empty() => self.dict(Some(&a[0])),
                _ => None,
            };
            if let Some(cid) = cid {
                f.default_width = self.num(cid.get("DW"), 1000.0);
                if let Some(Obj::Arr(w)) = self.resolve(cid.get("W")) {
                    let mut i = 0;
                    while i < w.len() {
                        let first = self.num(Some(&w[i]), 0.0) as i32;
                        let next = self.resolve(w.get(i + 1));
                        if let Some(Obj::Arr(arr)) = next {
                            for (k, x) in arr.iter().enumerate() {
                                f.widths.insert(first + k as i32, self.num(Some(x), 0.0));
                            }
                            i += 2;
                        } else {
                            let last = self.num(next, 0.0) as i32;
                            let width = self.num(w.get(i + 2), 0.0);
                            let mut c = first;
                            while c <= last && c - first < 65536 {
                                f.widths.insert(c, width);
                                c += 1;
                            }
                            i += 3;
                        }
                    }
                }
            }
        } else {
            let first_char = self.num(d.get("FirstChar"), 0.0) as i32;
            if let Some(Obj::Arr(widths)) = self.resolve(d.get("Widths")) {
                for (i, x) in widths.iter().enumerate() {
                    f.widths.insert(first_char + i as i32, self.num(Some(x), 0.0));
                }
            }
            if let Some(Obj::Dict(enc)) = self.resolve(d.get("Encoding"))
                && let Some(Obj::Arr(diffs)) = self.resolve(enc.get("Differences"))
            {
                let mut code = 0;
                for item in diffs.iter() {
                    match self.resolve(Some(item)) {
                        Some(Obj::Num(v)) => code = *v as i32,
                        Some(Obj::Name(n)) => {
                            f.differences.insert(code, glyph_text(n));
                            code += 1;
                        }
                        _ => {}
                    }
                }
            }
        }
        if let Some(Obj::Stream(tu)) = self.resolve(d.get("ToUnicode"))
            && let Ok(data) = self.decode(tu)
        {
            read_cmap(&data, &mut f);
        }
        f
    }

    // ------------------------------------------------------------------ pages and content

    fn pages(&self) -> Vec<Dict> {
        let mut pages = Vec::new();
        let catalog = self.order.iter().find_map(|n| match self.objects.get(n) {
            Some(Obj::Dict(d)) if name_of(d.get("Type")) == Some("Catalog") => Some(d.clone()),
            _ => None,
        });
        if let Some(root) = catalog.and_then(|c| self.dict(c.get("Pages"))) {
            self.walk(&root, None, &mut pages, 0);
        }
        if pages.is_empty() {
            // No usable page tree: take page objects in file order.
            let mut nums: Vec<&i32> = self.objects.keys().collect();
            nums.sort();
            pages = nums
                .into_iter()
                .filter_map(|n| match self.objects.get(n) {
                    Some(Obj::Dict(d)) if name_of(d.get("Type")) == Some("Page") => Some(d.clone()),
                    _ => None,
                })
                .collect();
        }
        pages
    }

    fn walk(&self, node: &Dict, inherited: Option<&Obj>, pages: &mut Vec<Dict>, depth: i32) {
        if depth > 32 {
            return;
        }
        let res = node.get("Resources").or(inherited).cloned();
        if name_of(node.get("Type")) == Some("Page") || node.get("Kids").is_none() {
            if node.get("Resources").is_none()
                && let Some(r) = res
            {
                let mut d = (**node).clone();
                d.insert("Resources".into(), r);
                pages.push(Rc::new(d));
            } else {
                pages.push(node.clone());
            }
            return;
        }
        if let Some(Obj::Arr(kids)) = self.resolve(node.get("Kids")) {
            for k in kids.iter() {
                if let Some(kd) = self.dict(Some(k)) {
                    self.walk(&kd, res.as_ref(), pages, depth + 1);
                }
            }
        }
    }

    fn page_content(&self, page: &Dict) -> Result<Vec<u8>, Fail> {
        let mut all = Vec::new();
        match self.resolve(page.get("Contents")) {
            Some(Obj::Stream(s)) => {
                all.extend(self.decode(s)?);
                all.push(b'\n');
            }
            Some(Obj::Arr(a)) => {
                for x in a.iter() {
                    if let Some(Obj::Stream(s)) = self.resolve(Some(x)) {
                        all.extend(self.decode(s)?);
                        all.push(b'\n');
                    }
                }
            }
            _ => {}
        }
        Ok(all)
    }

    /// The text runs of one page, in the order they're drawn.
    fn runs(&self, page: &Dict) -> Result<Vec<PdfRun>, Fail> {
        let mut runs = Vec::new();
        let content = self.page_content(page)?;
        self.read_content(&content, self.dict_of(page.get("Resources")), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &mut runs, 0);
        Ok(runs)
    }

    fn read_content(&self, content: &[u8], resources: Option<Dict>, start_ctm: [f64; 6], runs: &mut Vec<PdfRun>, depth: i32) {
        if depth > 8 {
            return;
        }
        let mut p = Parser::new(content, 0);
        let mut operands: Vec<Obj> = Vec::new();
        let mut ctm_stack: Vec<[f64; 6]> = Vec::new();
        let mut ctm = start_ctm;
        let ident = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
        let (mut tm, mut tlm) = (ident, ident);
        let mut font = Rc::new(Font::default());
        let (mut size, mut tc, mut tw, mut tz, mut tl, mut rise) = (10.0, 0.0, 0.0, 100.0, 0.0, 0.0);
        let fonts_dict = self.dict_of(get(resources.as_ref(), "Font"));
        let xobjects = self.dict_of(get(resources.as_ref(), "XObject"));

        let show = |s: &[u8], tm: &mut [f64; 6], font: &Font, size: f64, tc: f64, tw: f64, tz: f64, rise: f64, ctm: &[f64; 6], runs: &mut Vec<PdfRun>| {
            let mut sb = String::new();
            let start = mul(&[size * tz / 100.0, 0.0, 0.0, size, 0.0, rise], &mul(tm, ctm));
            for code in font.codes(s) {
                sb.push_str(&font.text_of(code));
                let adv = (font.width(code) / 1000.0 * size + tc + if !font.two_byte && code == 32 { tw } else { 0.0 }) * tz / 100.0;
                *tm = mul(&[1.0, 0.0, 0.0, 1.0, adv, 0.0], tm);
            }
            let end = mul(&[size * tz / 100.0, 0.0, 0.0, size, 0.0, rise], &mul(tm, ctm));
            let scale = (start[2] * start[2] + start[3] * start[3]).sqrt();
            if !sb.is_empty() {
                runs.push(PdfRun { text: sb, x: start[4], y: start[5], end_x: end[4], size: if scale > 0.0 { scale } else { size } });
            }
        };

        loop {
            if p.at_end() {
                break;
            }
            let Ok(o) = p.read_object() else { break };
            let Obj::Op(op) = o else {
                operands.push(o);
                continue;
            };
            let n = operands.len();
            let last_str = || match operands.last() {
                Some(Obj::Str(s)) => Some(s.clone()),
                _ => None,
            };
            let six = |ops: &[Obj]| -> [f64; 6] {
                let mut a = [0.0; 6];
                for (i, x) in ops[ops.len() - 6..].iter().enumerate() {
                    a[i] = self.num(Some(x), 0.0);
                }
                a
            };
            match op.as_str() {
                "q" => ctm_stack.push(ctm),
                "Q" => {
                    if let Some(c) = ctm_stack.pop() {
                        ctm = c;
                    }
                }
                "cm" if n >= 6 => ctm = mul(&six(&operands), &ctm),
                "BT" => {
                    tm = ident;
                    tlm = tm;
                }
                "Tf" if n >= 2 => {
                    size = self.num(Some(&operands[n - 1]), 0.0);
                    let nm = name_of(Some(&operands[n - 2]));
                    font = self.load_font(nm.and_then(|nm| get(fonts_dict.as_ref(), nm)));
                }
                "Tc" if n > 0 => tc = self.num(operands.last(), 0.0),
                "Tw" if n > 0 => tw = self.num(operands.last(), 0.0),
                "Tz" if n > 0 => tz = self.num(operands.last(), 0.0),
                "TL" if n > 0 => tl = self.num(operands.last(), 0.0),
                "Ts" if n > 0 => rise = self.num(operands.last(), 0.0),
                "Td" | "TD" if n >= 2 => {
                    let tx = self.num(Some(&operands[n - 2]), 0.0);
                    let ty = self.num(Some(&operands[n - 1]), 0.0);
                    if op == "TD" {
                        tl = -ty;
                    }
                    tlm = mul(&[1.0, 0.0, 0.0, 1.0, tx, ty], &tlm);
                    tm = tlm;
                }
                "Tm" if n >= 6 => {
                    tlm = six(&operands);
                    tm = tlm;
                }
                "T*" => {
                    tlm = mul(&[1.0, 0.0, 0.0, 1.0, 0.0, -tl], &tlm);
                    tm = tlm;
                }
                "Tj" => {
                    if let Some(s) = last_str() {
                        show(&s, &mut tm, &font, size, tc, tw, tz, rise, &ctm, runs);
                    }
                }
                "'" => {
                    tlm = mul(&[1.0, 0.0, 0.0, 1.0, 0.0, -tl], &tlm);
                    tm = tlm;
                    if let Some(s) = last_str() {
                        show(&s, &mut tm, &font, size, tc, tw, tz, rise, &ctm, runs);
                    }
                }
                "\"" => {
                    if n >= 3 {
                        tw = self.num(Some(&operands[n - 3]), 0.0);
                        tc = self.num(Some(&operands[n - 2]), 0.0);
                    }
                    tlm = mul(&[1.0, 0.0, 0.0, 1.0, 0.0, -tl], &tlm);
                    tm = tlm;
                    if let Some(s) = last_str() {
                        show(&s, &mut tm, &font, size, tc, tw, tz, rise, &ctm, runs);
                    }
                }
                "TJ" => {
                    if let Some(Obj::Arr(arr)) = operands.last() {
                        for item in arr.iter() {
                            match item {
                                Obj::Str(s) => show(s, &mut tm, &font, size, tc, tw, tz, rise, &ctm, runs),
                                Obj::Num(v) => {
                                    let adj = -v / 1000.0 * size * tz / 100.0;
                                    tm = mul(&[1.0, 0.0, 0.0, 1.0, adj, 0.0], &tm);
                                }
                                _ => {}
                            }
                        }
                    }
                }
                "Do" => {
                    let xname = if n > 0 { name_of(operands.last()) } else { None };
                    if let Some(Obj::Stream(xs)) = self.resolve(xname.and_then(|x| get(xobjects.as_ref(), x)))
                        && name_of(xs.dict.get("Subtype")) == Some("Form")
                    {
                        let fm = match self.resolve(xs.dict.get("Matrix")) {
                            Some(Obj::Arr(m)) if m.len() == 6 => six(m),
                            _ => ident,
                        };
                        let res = self.dict_of(xs.dict.get("Resources")).or_else(|| resources.clone());
                        if let Ok(d) = self.decode(xs) {
                            self.read_content(&d, res, mul(&fm, &ctm), runs, depth + 1);
                        }
                    }
                }
                "BI" => p.skip_inline_image(),
                _ => {}
            }
            operands.clear();
        }
    }

    // ------------------------------------------------------------------ lines

    /// Every page as lines of cells, top to bottom, left to right.
    pub fn lines(&self) -> Result<Vec<PdfLine>, ReadError> {
        static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
        let mut result = Vec::new();
        for (pi, page) in self.pages().iter().enumerate() {
            let runs = match self.runs(page) {
                Ok(r) => r,
                Err(Fail::Unsupported) => return Err(ReadError(s::PDF_UNSUPPORTED.into())),
                Err(Fail::Other) => continue,
            };
            let mut sorted: Vec<PdfRun> = runs.into_iter().filter(|r| !cs_trim(&r.text).is_empty() || r.text == " ").collect();
            // Group runs into lines by their baseline.
            sorted.sort_by(|a, b| b.y.partial_cmp(&a.y).unwrap_or(std::cmp::Ordering::Equal).then(a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal)));
            let mut lines: Vec<Vec<PdfRun>> = Vec::new();
            for r in sorted {
                match lines.last_mut() {
                    Some(line) if (line[0].y - r.y).abs() <= 2.0f64.max(line[0].size.min(r.size) * 0.4) => line.push(r),
                    _ => lines.push(vec![r]),
                }
            }
            for mut line in lines {
                let mut pl = PdfLine { page: pi as i32 + 1, y: line[0].y, cells: Vec::new() };
                line.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
                for r in line {
                    let joined = match pl.cells.last_mut() {
                        Some(cell) => {
                            let gap = r.x - cell.end_x;
                            let space = 1.0f64.max(r.size * 0.15);
                            if gap < r.size * 0.9 {
                                if gap > space && !cell.text.ends_with(' ') && !r.text.starts_with(' ') {
                                    cell.text.push(' ');
                                }
                                cell.text.push_str(&r.text);
                                cell.end_x = cell.end_x.max(r.end_x);
                                true
                            } else {
                                false
                            }
                        }
                        None => false,
                    };
                    if !joined {
                        pl.cells.push(PdfCell { text: r.text, x: r.x, end_x: r.end_x });
                    }
                }
                for c in &mut pl.cells {
                    c.text = cs_trim(&SPACES.replace_all(&c.text, " ")).to_owned();
                }
                pl.cells.retain(|c| !c.text.is_empty());
                if !pl.cells.is_empty() {
                    result.push(pl);
                }
            }
        }
        Ok(result)
    }
}

/// Trims as C#'s string.Trim does (its whitespace, which Rust's trim matches closely enough here).
fn cs_trim(s: &str) -> &str {
    s.trim()
}

fn mul(a: &[f64; 6], b: &[f64; 6]) -> [f64; 6] {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ]
}

fn index_of(hay: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    if needle.len() > hay.len() {
        return None;
    }
    (start..=hay.len() - needle.len()).find(|&i| &hay[i..i + needle.len()] == needle)
}

fn inflate(d: &[u8]) -> Vec<u8> {
    // zlib: a two-byte header, then raw deflate data.
    let skip = if d.len() > 2 && (d[0] & 0x0F) == 8 { 2 } else { 0 };
    let mut z = flate2::read::DeflateDecoder::new(&d[skip..]);
    let mut out = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match z.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => out.extend_from_slice(&buf[..n]),
            Err(_) => break, // keep what came out before the damage
        }
    }
    out
}

fn hex_val(b: u8) -> i32 {
    match b {
        b'0'..=b'9' => (b - b'0') as i32,
        b'a'..=b'f' => (b - b'a' + 10) as i32,
        b'A'..=b'F' => (b - b'A' + 10) as i32,
        _ => -1,
    }
}

fn ascii_hex(d: &[u8]) -> Vec<u8> {
    let mut o = Vec::new();
    let mut hi = -1;
    for &b in d {
        if b == b'>' {
            break;
        }
        let v = hex_val(b);
        if v < 0 {
            continue;
        }
        if hi < 0 {
            hi = v;
        } else {
            o.push((hi * 16 + v) as u8);
            hi = -1;
        }
    }
    if hi >= 0 {
        o.push((hi * 16) as u8);
    }
    o
}

fn ascii85(d: &[u8]) -> Vec<u8> {
    let mut o = Vec::new();
    let mut group: Vec<i64> = Vec::new();
    for &b in d {
        if b == b'~' {
            break;
        }
        if b == b'z' && group.is_empty() {
            o.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        if !(b'!'..=b'u').contains(&b) {
            continue;
        }
        group.push((b - b'!') as i64);
        if group.len() == 5 {
            let v = group.iter().fold(0i64, |v, g| v * 85 + g);
            o.extend_from_slice(&[(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8]);
            group.clear();
        }
    }
    if group.len() > 1 {
        let n = group.len();
        while group.len() < 5 {
            group.push(84);
        }
        let v = group.iter().fold(0i64, |v, g| v * 85 + g);
        let bytes = [(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8];
        o.extend_from_slice(&bytes[..n - 1]);
    }
    o
}

// ---------------------------------------------------------------------- parser

struct Parser<'a> {
    d: &'a [u8],
    pos: usize,
}

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\n' | b'\r' | b'\t' | 0x0c | 0)
}

fn is_delim(b: u8) -> bool {
    matches!(b, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%')
}

impl<'a> Parser<'a> {
    fn new(d: &'a [u8], pos: usize) -> Self {
        Parser { d, pos }
    }

    fn at_end(&mut self) -> bool {
        self.skip_space();
        self.pos >= self.d.len()
    }

    fn skip_space(&mut self) {
        while self.pos < self.d.len() {
            if is_space(self.d[self.pos]) {
                self.pos += 1;
            } else if self.d[self.pos] == b'%' {
                while self.pos < self.d.len() && self.d[self.pos] != b'\n' && self.d[self.pos] != b'\r' {
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
    }

    fn peek_keyword(&self, k: &[u8]) -> bool {
        self.pos + k.len() <= self.d.len() && &self.d[self.pos..self.pos + k.len()] == k
    }

    fn token(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.d.len() && !is_space(self.d[self.pos]) && !is_delim(self.d[self.pos]) {
            self.pos += 1;
        }
        // As .NET's ASCII decoding: anything past 127 becomes a question mark.
        self.d[start..self.pos].iter().map(|&b| if b < 128 { b as char } else { '?' }).collect()
    }

    /// Reads one object, or an operator for a bare keyword (inside content streams).
    fn read_object(&mut self) -> Result<Obj, Fail> {
        self.skip_space();
        if self.pos >= self.d.len() {
            return Err(Fail::Other);
        }
        let c = self.d[self.pos];
        if c == b'/' {
            self.pos += 1;
            return Ok(Obj::Name(self.read_name_chars()));
        }
        if c == b'(' {
            self.pos += 1;
            return Ok(Obj::Str(self.read_literal()));
        }
        if c == b'<' {
            if self.pos + 1 < self.d.len() && self.d[self.pos + 1] == b'<' {
                self.pos += 2;
                return self.read_dict();
            }
            self.pos += 1;
            return Ok(Obj::Str(self.read_hex()));
        }
        if c == b'[' {
            self.pos += 1;
            let mut list = Vec::new();
            loop {
                self.skip_space();
                if self.pos >= self.d.len() {
                    break;
                }
                if self.d[self.pos] == b']' {
                    self.pos += 1;
                    break;
                }
                list.push(self.read_object()?);
            }
            return Ok(Obj::Arr(Rc::new(list)));
        }
        if matches!(c, b']' | b'>' | b')' | b'}' | b'{') {
            self.pos += 1;
            return Ok(Obj::Op((c as char).to_string()));
        }
        let t = self.token();
        if t.is_empty() {
            self.pos += 1;
            return Ok(Obj::Op((c as char).to_string()));
        }
        if t.chars().all(|ch| ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+')
            && let Some(num) = parse_cs_double(&t)
        {
            // "n g R" is a reference.
            let save = self.pos;
            self.skip_space();
            let t2 = if self.pos < self.d.len() && self.d[self.pos].is_ascii_digit() { Some(self.token()) } else { None };
            if t2.is_some() {
                self.skip_space();
                if self.pos < self.d.len()
                    && self.d[self.pos] == b'R'
                    && (self.pos + 1 >= self.d.len() || is_space(self.d[self.pos + 1]) || is_delim(self.d[self.pos + 1]))
                {
                    self.pos += 1;
                    return Ok(Obj::Ref(num as i32));
                }
            }
            self.pos = save;
            return Ok(Obj::Num(num));
        }
        Ok(match t.as_str() {
            "true" => Obj::Bool(true),
            "false" => Obj::Bool(false),
            "null" => Obj::Null,
            _ => Obj::Op(t),
        })
    }

    fn read_name_chars(&mut self) -> String {
        let mut sb = String::new();
        while self.pos < self.d.len() && !is_space(self.d[self.pos]) && !is_delim(self.d[self.pos]) {
            let b = self.d[self.pos];
            if b == b'#' && self.pos + 2 < self.d.len() && hex_val(self.d[self.pos + 1]) >= 0 && hex_val(self.d[self.pos + 2]) >= 0 {
                sb.push((hex_val(self.d[self.pos + 1]) * 16 + hex_val(self.d[self.pos + 2])) as u8 as char);
                self.pos += 3;
            } else {
                sb.push(b as char);
                self.pos += 1;
            }
        }
        sb
    }

    fn read_dict(&mut self) -> Result<Obj, Fail> {
        let mut d = HashMap::new();
        loop {
            self.skip_space();
            if self.pos >= self.d.len() {
                break;
            }
            if self.d[self.pos] == b'>' && self.pos + 1 < self.d.len() && self.d[self.pos + 1] == b'>' {
                self.pos += 2;
                break;
            }
            let Obj::Name(k) = self.read_object()? else { continue };
            self.skip_space();
            if self.pos < self.d.len() && self.d[self.pos] == b'>' && self.pos + 1 < self.d.len() && self.d[self.pos + 1] == b'>' {
                d.insert(k, Obj::Null);
                continue;
            }
            let v = self.read_object()?;
            d.insert(k, v);
        }
        Ok(Obj::Dict(Rc::new(d)))
    }

    fn read_literal(&mut self) -> Vec<u8> {
        let mut o = Vec::new();
        let mut depth = 1;
        while self.pos < self.d.len() {
            let b = self.d[self.pos];
            self.pos += 1;
            if b == b'\\' && self.pos < self.d.len() {
                let e = self.d[self.pos];
                self.pos += 1;
                match e {
                    b'n' => o.push(10),
                    b'r' => o.push(13),
                    b't' => o.push(9),
                    b'b' => o.push(8),
                    b'f' => o.push(12),
                    b'\r' => {
                        if self.pos < self.d.len() && self.d[self.pos] == b'\n' {
                            self.pos += 1;
                        }
                    }
                    b'\n' => {}
                    b'0'..=b'7' => {
                        let mut v = (e - b'0') as i32;
                        let mut k = 0;
                        while k < 2 && self.pos < self.d.len() && (b'0'..=b'7').contains(&self.d[self.pos]) {
                            v = v * 8 + (self.d[self.pos] - b'0') as i32;
                            self.pos += 1;
                            k += 1;
                        }
                        o.push(v as u8);
                    }
                    _ => o.push(e),
                }
            } else if b == b'(' {
                depth += 1;
                o.push(b);
            } else if b == b')' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                o.push(b);
            } else {
                o.push(b);
            }
        }
        o
    }

    fn read_hex(&mut self) -> Vec<u8> {
        let mut o = Vec::new();
        let mut hi = -1;
        while self.pos < self.d.len() {
            let b = self.d[self.pos];
            self.pos += 1;
            if b == b'>' {
                break;
            }
            let v = hex_val(b);
            if v < 0 {
                continue;
            }
            if hi < 0 {
                hi = v;
            } else {
                o.push((hi * 16 + v) as u8);
                hi = -1;
            }
        }
        if hi >= 0 {
            o.push((hi * 16) as u8);
        }
        o
    }

    /// For inline images: skip to the end of the image data.
    fn skip_inline_image(&mut self) {
        let d = self.d;
        while self.pos + 2 < d.len() {
            if is_space(d[self.pos]) && d[self.pos + 1] == b'E' && d[self.pos + 2] == b'I' && (self.pos + 3 >= d.len() || is_space(d[self.pos + 3])) {
                self.pos += 3;
                return;
            }
            self.pos += 1;
        }
        self.pos = d.len();
    }
}

/// A number as .NET's double.TryParse reads it with NumberStyles.Float (signs and a point only, here).
fn parse_cs_double(t: &str) -> Option<f64> {
    // .NET allows one leading sign and no sign inside; Rust's parser agrees on everything the token can hold
    // except a lone sign or point, which both refuse.
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    if body.is_empty() || body.contains(['+', '-']) || body == "." || body.matches('.').count() > 1 {
        return None;
    }
    t.parse::<f64>().ok()
}

// ---------------------------------------------------------------------- fonts

#[derive(Debug)]
struct Font {
    two_byte: bool,
    to_unicode: HashMap<i32, String>,
    differences: HashMap<i32, String>,
    widths: HashMap<i32, f64>,
    default_width: f64,
}

impl Default for Font {
    fn default() -> Self {
        Font { two_byte: false, to_unicode: HashMap::new(), differences: HashMap::new(), widths: HashMap::new(), default_width: 500.0 }
    }
}

impl Font {
    fn codes(&self, s: &[u8]) -> Vec<i32> {
        if self.two_byte {
            s.chunks_exact(2).map(|p| p[0] as i32 * 256 + p[1] as i32).collect()
        } else {
            s.iter().map(|&b| b as i32).collect()
        }
    }

    fn text_of(&self, code: i32) -> String {
        if let Some(t) = self.to_unicode.get(&code) {
            return t.clone();
        }
        if let Some(t) = self.differences.get(&code) {
            return t.clone();
        }
        if self.two_byte {
            return String::new();
        }
        win_ansi(code)
    }

    fn width(&self, code: i32) -> f64 {
        *self.widths.get(&code).unwrap_or(&self.default_width)
    }
}

fn win_ansi(code: i32) -> String {
    if (32..127).contains(&code) || code >= 160 {
        return char::from_u32(code as u32).map(String::from).unwrap_or_default();
    }
    match code {
        0x80 => "€",
        0x85 => "…",
        0x91 => "‘",
        0x92 => "’",
        0x93 => "“",
        0x94 => "”",
        0x95 => "•",
        0x96 => "–",
        0x97 => "—",
        _ => "",
    }
    .to_owned()
}

fn glyph_text(glyph: &str) -> String {
    if glyph.chars().count() == 1 {
        return glyph.to_owned();
    }
    let named = match glyph {
        "space" => " ",
        "exclam" => "!",
        "quotedbl" => "\"",
        "numbersign" => "#",
        "dollar" => "$",
        "percent" => "%",
        "ampersand" => "&",
        "quotesingle" => "'",
        "quoteright" => "’",
        "parenleft" => "(",
        "parenright" => ")",
        "asterisk" => "*",
        "plus" => "+",
        "comma" => ",",
        "hyphen" | "minus" => "-",
        "period" => ".",
        "slash" => "/",
        "zero" => "0",
        "one" => "1",
        "two" => "2",
        "three" => "3",
        "four" => "4",
        "five" => "5",
        "six" => "6",
        "seven" => "7",
        "eight" => "8",
        "nine" => "9",
        "colon" => ":",
        "semicolon" => ";",
        "less" => "<",
        "equal" => "=",
        "greater" => ">",
        "question" => "?",
        "at" => "@",
        "bracketleft" => "[",
        "backslash" => "\\",
        "bracketright" => "]",
        "underscore" => "_",
        "braceleft" => "{",
        "bar" => "|",
        "braceright" => "}",
        "endash" => "–",
        "emdash" => "—",
        "bullet" => "•",
        "quoteleft" => "‘",
        "quotedblleft" => "“",
        "quotedblright" => "”",
        _ => "",
    };
    if !named.is_empty() {
        return named.to_owned();
    }
    if glyph.len() == 7
        && let Some(hex) = glyph.strip_prefix("uni")
        && let Ok(v) = u32::from_str_radix(hex, 16)
    {
        return String::from_utf16_lossy(&[v as u16]);
    }
    String::new()
}

fn code_of(b: &[u8]) -> i32 {
    b.iter().fold(0i32, |v, &x| v.wrapping_mul(256).wrapping_add(x as i32))
}

fn utf16_units(b: &[u8]) -> Vec<u16> {
    if b.len() == 1 {
        return vec![b[0] as u16];
    }
    b.chunks_exact(2).map(|p| u16::from_be_bytes([p[0], p[1]])).collect()
}

fn read_cmap(data: &[u8], f: &mut Font) {
    let mut p = Parser::new(data, 0);
    let mut stack: Vec<Obj> = Vec::new();
    while !p.at_end() {
        let Ok(o) = p.read_object() else { break };
        let Obj::Op(op) = o else {
            stack.push(o);
            continue;
        };
        if op == "endbfchar" {
            let mut i = 0;
            while i + 1 < stack.len() {
                if let (Obj::Str(src), Obj::Str(dst)) = (&stack[i], &stack[i + 1]) {
                    f.to_unicode.insert(code_of(src), String::from_utf16_lossy(&utf16_units(dst)));
                }
                i += 2;
            }
        } else if op == "endbfrange" {
            let mut i = 0;
            while i + 2 < stack.len() {
                if let (Obj::Str(lo), Obj::Str(hi)) = (&stack[i], &stack[i + 1]) {
                    let (a, b) = (code_of(lo), code_of(hi));
                    if b - a <= 65535 {
                        match &stack[i + 2] {
                            Obj::Str(dst) => {
                                let start = utf16_units(dst);
                                for c in a..=b {
                                    let Some((&last, head)) = start.split_last() else { break };
                                    let mut u = head.to_vec();
                                    u.push(last.wrapping_add((c - a) as u16));
                                    f.to_unicode.insert(c, String::from_utf16_lossy(&u));
                                }
                            }
                            Obj::Arr(arr) => {
                                let mut c = a;
                                while c <= b && ((c - a) as usize) < arr.len() {
                                    if let Obj::Str(d) = &arr[(c - a) as usize] {
                                        f.to_unicode.insert(c, String::from_utf16_lossy(&utf16_units(d)));
                                    }
                                    c += 1;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                i += 3;
            }
        }
        stack.clear();
    }
}
