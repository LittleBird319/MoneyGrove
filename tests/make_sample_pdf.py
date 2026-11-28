"""Writes tests/sample-statement.pdf: a made-up bank statement for testing the PDF reader.
A different layout from Cash App's on purpose: numeric dates, a minus sign for money out,
a running balance column, and balances written beside their labels. Nothing in it is real."""
import zlib, os

rows = [
    ("Beginning Balance", None, "$1,000.00"),
    ("Ending Balance", None, "$1,512.30"),
]
txns = [
    ("10/02/2026", "GREEN MOUNTAIN GROCERY", "-45.20", "954.80"),
    ("10/03/2026", "PAYROLL ACME CO", "1,200.00", "2,154.80"),
    ("10/05/2026", "CITY WATER DEPT", "-38.60", "2,116.20"),
    ("10/05/2026", "COFFEE CORNER", "-4.50", "2,111.70"),
    ("10/06/2026", "COFFEE CORNER", "-4.50", "2,107.20"),
    ("10/09/2026", "TRANSFER TO SAVINGS", "-100.00", "2,007.20"),
    ("10/15/2026", "RENT PAYMENT ONLINE", "-450.00", "1,557.20"),
    ("10/20/2026", "BOOKSHOP", "-44.90", "1,512.30"),
]
ops = []
def text(x, y, s, size=10):
    s = s.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")
    ops.append("BT /F1 %d Tf %d %d Td (%s) Tj ET" % (size, x, y, s))
def right(xr, y, s, size=10):
    text(int(xr - len(s) * size * 0.52), y, s, size)   # close enough to right-aligned for a test
text(50, 760, "Sample Bank Statement", 14)
text(50, 740, "Statement period October 2026")
y = 700
for label, _, amt in rows:
    text(50, y, label); right(250, y, amt); y -= 16
y -= 20
text(50, y, "Date"); text(130, y, "Description"); right(430, y, "Amount"); right(520, y, "Balance"); y -= 18
for d, desc, amt, bal in txns:
    text(50, y, d); text(130, y, desc); right(430, y, amt); right(520, y, bal); y -= 16
content = zlib.compress("\n".join(ops).encode("latin-1"))

objs = []
objs.append(b"<< /Type /Catalog /Pages 2 0 R >>")
objs.append(b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>")
objs.append(b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>")
objs.append(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>")
objs.append(b"<< /Length %d /Filter /FlateDecode >>\nstream\n" % len(content) + content + b"\nendstream")
out = bytearray(b"%PDF-1.4\n")
offsets = []
for i, o in enumerate(objs, 1):
    offsets.append(len(out))
    out += b"%d 0 obj\n" % i + o + b"\nendobj\n"
xref = len(out)
out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1)
for off in offsets: out += b"%010d 00000 n \n" % off
out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)
open(os.path.join(os.path.dirname(__file__), "sample-statement.pdf"), "wb").write(out)
