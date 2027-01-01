#!/usr/bin/env python3
"""Ein Text pro Album und pro Tag."""
import importlib

from entwuerfe import CSS, OUT, photo, phone

W = importlib.import_module("design-weitere")
F = importlib.import_module("design-fehlend")
E = importlib.import_module("design-export")

MORE = """body{width:1664px}
.story{padding:14px 20px 0;font-size:15.5px;line-height:1.45;color:var(--fg)}
.day{display:flex;align-items:center;justify-content:space-between;padding-right:20px}.day i{font-style:normal;font-size:19px;color:var(--acc)}
.txt{padding:0 20px 10px;font-size:14px;line-height:1.4;color:var(--mut)}
.area{border:2px solid var(--acc);border-radius:18px;padding:12px 16px;font-size:16px;line-height:1.45;min-height:110px}
.kb{height:250px;margin:14px -16px -22px;background:var(--box);display:grid;grid-template-columns:repeat(10,1fr);grid-auto-rows:46px;gap:6px;padding:14px 6px}.kb i{background:var(--bg);border-radius:6px}
.page em{font-size:9px;line-height:1.35;color:#444}.page b{font-size:15px}
"""


def album():
    day = lambda t: f'<div class="day"><h2>{t}</h2><i>✎</i></div>'
    return (f'<div class="cov">{photo(21, 360, 210, "see")}<div class="scrim"><b>Tessin</b><span>4. bis 11. August · 209 Bilder · 5 Videos</span></div></div>'
            '<p class="story">Unsere erste Woche am Lago Maggiore. Sieben Tage Sonne und ein Gewitter.</p>'
            + day("Samstag, 8. August") + '<p class="txt">Mit dem Boot nach Brissago. Lina ist ins Wasser gefallen.</p>' + F.tiles([21, 22, 23], {23: "0:42"})
            + day("Sonntag, 9. August") + F.tiles([81, 82, 83], {82: "1:15"}))


def write():
    return (album() + '<div class="dim"></div><div class="sheetb"><div class="handle"></div><h3>Samstag, 8. August</h3>'
            '<div class="area">Mit dem Boot nach Brissago. Lina ist ins Wasser gefallen.|</div><span class="btn fill">Fertig</span>'
            '<div class="kb">' + "<i></i>" * 40 + "</div></div>")


def book():
    first = f'<div class="page"><b>Tessin</b><em>Unsere erste Woche am Lago Maggiore. Sieben Tage Sonne und ein Gewitter.</em><div>{photo(21, 150, 170, "see")}</div></div>'
    second = (f'<div class="page"><em><strong>Samstag, 8. August</strong><br>Mit dem Boot nach Brissago. Lina ist ins Wasser gefallen.</em>'
              f'<div>{photo(22, 150, 90, "see")}</div><div>{photo(23, 150, 90, "see")}</div></div>')
    return ('<div class="head">←<b>Fotobuch</b></div><div class="sheets">' + first + second
            + '</div><p class="hint">24 Seiten · A4 · nach Tagen geordnet</p><div class="pad24"><span class="btn fill">PDF speichern</span></div>')


phones = (phone("Album mit Texten", album(), "Alben", "d") + phone("Schreiben", write(), None, "d")
          + phone("Im Fotobuch", book(), None, "d") + phone("Dunkel", album(), "Alben", "d", dark=True))
(OUT / "texte.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{F.MORE}{E.MORE}{MORE}.phone.d.dark{{--bg:#14130f;--box:#24221c;--acc:#f3b59b;--on:#4a3227;--nav:#201e19}}</style>'
    f'<header><b>Texte</b><span>zum Album und zu jedem Tag</span></header><div class="all">{phones}</div>', encoding="utf-8")
