#!/usr/bin/env python3
"""Was zuletzt hineingelegt wurde, und die Suche."""
import importlib

from entwuerfe import CSS, OUT, photo, phone, grid

W = importlib.import_module("design-weitere")
F = importlib.import_module("design-fehlend")

MORE = """body{width:1664px}
.bar1{display:flex;align-items:center}.bar1 h1{flex:1}.lens{margin-right:20px;margin-top:10px}
.news{display:flex;align-items:center;gap:12px;margin:0 16px 6px;padding:10px;background:var(--on);border-radius:20px}
.news>div{width:54px;height:54px;border-radius:12px;overflow:hidden;flex:none}.news p{flex:1;padding:0;color:var(--fg);font-size:15px;font-weight:700}.news p span{display:block;font-weight:400;font-size:13px;color:var(--mut)}
.in{margin:10px 16px;background:var(--box);border-radius:28px;height:54px;line-height:54px;padding:0 20px;font-size:17px}
.in span{color:var(--mut)}
.chips{display:flex;justify-content:flex-start;flex-wrap:wrap;gap:8px;padding:0 16px 6px}.chips b{font-size:14px;font-weight:500;background:var(--box);border-radius:12px;padding:9px 14px}
.chips b.on{background:var(--acc);color:var(--bg)}
"""
LENS = '<svg viewBox="0 0 24 24" width="26" height="26" fill="none" stroke="currentColor" stroke-width="2.4"><circle cx="10" cy="10" r="6.5"/><path d="m15 15 6 6"/></svg>'


def home():
    return (f'<div class="bar1"><h1>Fotos</h1><i class="lens">{LENS}</i></div>'
            f'<div class="news"><div>{photo(71, 54, 54, "meer")}</div><p>Neu dabei<span>15 Bilder von Lina und Papa</span></p>✕</div>'
            '<h2>August 2026</h2>' + grid([11, 12, 13, 14, 15, 16, 17, 18, 19]))


def news():
    return ('<div class="head">←<b>Neu dabei</b></div><h2>Lina · heute · Engadin</h2>' + F.tiles([41, 42, 43])
            + '<h2>Papa · gestern · Tessin</h2>' + F.tiles([21, 22, 23, 24, 25, 26], {23: "0:42"}))


def search():
    chips = lambda *t: '<div class="chips">' + "".join(f"<b>{x}</b>" for x in t) + "</div>"
    return ('<div class="in">←&nbsp; <span>Album, Monat oder Person</span></div>'
            '<h2>Personen</h2>' + chips("Mama", "Papa", "Lina") + '<h2>Jahre</h2>' + chips("2026", "2025", "2024")
            + '<h2>Art</h2>' + chips("Videos"))


def results():
    return ('<div class="in">←&nbsp; Tessin|</div><div class="chips"><b class="on">Lina ✕</b></div>'
            '<h2>Album</h2>'
            f'<div class="pick" style="margin:0 16px"><div>{photo(21, 52, 52, "see")}</div><p style="padding:0;color:var(--fg)"><b>Tessin</b><span>Aug. 2026 · 214</span></p></div>'
            '<h2>38 Bilder in Tessin</h2>' + F.tiles([21, 22, 23, 24, 25, 26, 27, 28, 29], {23: "0:42"}))


phones = (phone("Neues oben in den Fotos", home(), "Fotos", "d", fab=True) + phone("Neu dabei", news(), None, "d")
          + phone("Suche", search(), None, "d") + phone("Treffer", results(), None, "d"))
(OUT / "suche.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{F.MORE}{MORE}</style>'
    f'<header><b>Neues und Suche</b><span>ohne eigenen Reiter</span></header><div class="all">{phones}</div>', encoding="utf-8")
