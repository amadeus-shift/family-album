#!/usr/bin/env python3
"""Erster Start mit Volla Cloud oder Nachladen, und der spätere Wechsel."""
import importlib

from entwuerfe import CSS, OUT, photo, phone, grid

W = importlib.import_module("design-weitere")
R = importlib.import_module("design-rand")

MORE = """
.start .foot{height:122px}.start h1.q{font-size:27px;line-height:1.2}
.prog{height:12px;border-radius:6px;background:var(--box);overflow:hidden;margin:14px 0 12px}.prog u{display:block;height:100%;background:var(--acc)}
.note .prog{background:var(--bg);margin:10px 0 4px}
.note .two{display:flex;gap:8px}.note .btn{flex:1;height:48px;line-height:48px;font-size:16px}.note .btn:not(.fill){background:var(--bg)}
"""


def first(title, text, foot, cls=""):
    """Always the same picture on top; only the lower part changes, so nothing jumps."""
    cards = "".join(f'<div class="print p{i}">{photo(s, 190, 150, k)}</div>' for i, s, k in ((2, 64, "meer"), (1, 62, "stadt"), (0, 21, "see")))
    return (f'<div class="start"><div class="fan">{cards}</div><h1 class="{cls}">{title}</h1><p>{text}</p><div class="foot">{foot}</div></div>')


def buttons(a, b):
    return f'<span class="btn fill" style="margin-top:0">{a}</span><span class="btn">{b}</span>'


def timeline(note):
    return ("<h1>Fotos</h1>" + note + "<h2>August 2026</h2>" + grid([11, 12, 13, 14, 15, 16, 17, 18, 19]))


SLOGAN = "Eure Fotos, nur auf euren Geräten."
phones = (
    phone("Volla Cloud passt", first("Mit Volla Cloud verbinden?", "Sie läuft schon auf diesem Handy.<br>Das spart Speicher und Akku.",
                                     buttons("Verbinden", "Ohne Volla Cloud"), "q"), None, "d")
    + phone("Sonst: lädt von selbst", first("Family Album", SLOGAN,
            '<div class="prog"><u style="width:40%"></u></div><p style="padding:0">Wird eingerichtet · 12 von 31 MB</p>'), None, "d")
    + phone("Kein Internet", first("Family Album", SLOGAN,
            '<div class="note" style="margin:0;text-align:center"><b>Kein Internet</b>Zum Einrichten braucht es einmal Internet. Danach geht es von selbst weiter.</div>'), None, "d")
    + phone("Bereit", first("Family Album", SLOGAN, buttons("Familie gründen", "Beitreten")), None, "d")
    + phone("Später: Volla Cloud passt", timeline(
        '<div class="note"><b>Volla Cloud ist bereit</b>Dein Album kann umziehen. Das spart Speicher und Akku.'
        '<div class="two"><span class="btn fill">Verbinden</span><span class="btn">Später</span></div></div>'), "Fotos", "d", fab=True)
    + phone("Umzug läuft", timeline(
        '<div class="note"><b>Dein Album zieht um</b><div class="prog"><u style="width:25%"></u></div>3 von 12 Alben. Du kannst alles weiter benutzen.</div>'), "Fotos", "d", fab=True))
(OUT / "start.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{R.MORE}{MORE}</style>'
    f'<header><b>Start und Volla Cloud</b><span>die App klärt selbst, was fehlt</span></header><div class="all">{phones}</div>', encoding="utf-8")
