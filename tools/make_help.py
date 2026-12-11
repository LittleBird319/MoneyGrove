#!/usr/bin/env python3
"""Makes help/Money Grove Help.html from README.txt (its "== Heading ==" sections) and the What's new text in src/Strings.cs.
Run it after changing either, then commit the result."""
import os, re, sys, html
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from helpcore import *

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
readme = open(os.path.join(root, 'README.txt'), encoding='utf-8').read().replace('\r', '')
strings = open(os.path.join(root, 'src', 'Strings.cs'), encoding='utf-8').read()

head, *rest = re.split(r'^== (.+?) ==\s*$', readme, flags=re.M)
sections = []
intro_lines = [l for l in head.split('\n') if l.strip()]
intro = blocks_to_html('\n'.join(intro_lines[2:]) if len(intro_lines) > 2 else '')
for i in range(0, len(rest), 2):
    title, body = rest[i], rest[i + 1]
    if title.startswith('Building') or title.startswith('Making a new version') or title.startswith('Version numbers'):
        continue
    sections.append((slug(title), title, blocks_to_html(body, keys=(title == 'Keys')), []))

# what's new
m = re.search(r'public const string WhatsNewText =\s*((?:"(?:[^"\\]|\\.)*"\s*\+?\s*)+);', strings)
text = ''.join(p.encode().decode('unicode_escape') for p in re.findall(r'"((?:[^"\\]|\\.)*)"', m.group(1)))
parts = re.split(r'^(Version [0-9.]+[^\n]*)\n', text, flags=re.M)
subs, body = [], []
for i in range(1, len(parts), 2):
    t = parts[i]; b = parts[i + 1]
    subs.append((slug(t), t))
    body.append('<h3 id="%s">%s</h3>\n%s' % (slug(t), html.escape(t), blocks_to_html(b)))
sections.append(('whats-new', "What's new", '\n'.join(body), subs))

intro = '<p>Grow your own way. Money Grove is a budgeting app for Windows, made to work well with screen readers and for sighted users. In a screen reader, press H to move from heading to heading.</p>'
out = page('Money Grove help', intro, sections)
os.makedirs(os.path.join(root, 'help'), exist_ok=True)
open(os.path.join(root, 'help', 'Money Grove Help.html'), 'w', encoding='utf-8').write(out)
print('wrote help/Money Grove Help.html', len(out), 'bytes,', len(sections), 'sections')
