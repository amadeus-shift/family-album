#!/usr/bin/env python3
"""Jemand hat deinen Text angepasst."""
import importlib

from entwuerfe import CSS, OUT, photo, phone, grid

W = importlib.import_module("design-weitere")
F = importlib.import_module("design-fehlend")

MORE = """body{width:1248px}
.news{display:flex;align-items:center;gap:12px;margin:0 16px 6px;padding:10px;background:var(--on);border-radius:20px}
.news>div{width:54px;height:54px;border-radius:12px;overflow:hidden;flex:none}.news p{flex:1;padding:0;color:var(--fg);font-size:14px;font-weight:700}.news p span{display:block;font-weight:400;font-size:13px;color:var(--mut)}
.day{display:flex;align-items:center;justify-content:space-between;padding-right:20px}.day i{font-style:normal;font-size:19px;color:var(--acc)}
.txt{padding:0 20px 8px;font-size:14px;line-height:1.4;color:var(--mut)}
.chg{margin:0 16px 10px;padding:9px 14px;border-radius:14px;background:var(--on);font-size:13.5px;display:flex;justify-content:space-between}.chg b{color:var(--acc)}
.diff{margin:6px 16px;background:var(--box);border-radius:20px;padding:14px 18px;font-size:16px;line-height:1.5}
.diff s{color:var(--mut)}.diff u{text-decoration:none;background:var(--on);border-radius:5px;padding:1px 3px;font-weight:700}
"""


def home():
    return ('<h1>Fotos</h1>'
            f'<div class="news"><div>{photo(21, 54, 54, "see")}</div><p>Papa hat deinen Text angepasst<span>Schau dir die Änderungen an</span></p>✕</div>'
            '<h2>August 2026</h2>' + grid([11, 12, 13, 14, 15, 16, 17, 18, 19]))


def album():
    return (f'<div class="cov">{photo(21, 360, 210, "see")}<div class="scrim"><b>Tessin</b><span>4. bis 11. August · 209 Bilder · 5 Videos</span></div></div>'
            '<div class="day"><h2>Samstag, 8. August</h2><i>✎</i></div>'
            '<p class="txt">Mit dem Schiff nach Brissago. Lina ist ins Wasser gefallen und hat gelacht.</p>'
            '<div class="chg">Papa hat deinen Text angepasst<b>Ansehen</b></div>' + F.tiles([21, 22, 23, 24, 25, 26], {23: "0:42"}))


def diff():
    return ('<div class="head">←<b>Änderungen</b></div><h2>Samstag, 8. August · von Papa, heute</h2>'
            '<div class="diff">Mit dem <s>Boot</s> <u>Schiff</u> nach Brissago. Lina ist ins Wasser gefallen <u>und hat gelacht</u>.</div>'
            '<div class="pad24" style="padding-top:16px"><span class="btn fill">Passt so</span><span class="btn">Meinen Text zurückholen</span></div>')


phones = (phone("Hinweis beim Verfasser", home(), "Fotos", "d", fab=True) + phone("Beim Text", album(), "Alben", "d")
          + phone("Änderungen", diff(), None, "d"))
(OUT / "aenderungen.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{F.MORE}{MORE}</style>'
    f'<header><b>Angepasst</b><span>was der Verfasser sieht</span></header><div class="all">{phones}</div>', encoding="utf-8")
