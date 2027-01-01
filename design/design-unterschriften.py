#!/usr/bin/env python3
"""Fotobuch: ausgewählte Kommentare als Bildunterschrift."""
import importlib

from entwuerfe import CSS, OUT, photo, phone

W = importlib.import_module("design-weitere")
E = importlib.import_module("design-export")

MORE = """body{width:832px}
.cap{display:flex;gap:12px;align-items:center;margin:6px 16px;padding:10px;background:var(--box);border-radius:18px}
.cap>div{width:58px;height:58px;border-radius:12px;overflow:hidden;flex:none}.cap p{flex:1;padding:0;color:var(--fg);font-size:14.5px}.cap p span{display:block;font-size:12px;color:var(--mut)}
.box{width:26px;height:26px;border-radius:8px;border:2.5px solid var(--mut);flex:none;text-align:center;line-height:26px}.box.on{background:var(--acc);border-color:var(--acc);color:var(--bg)}
.page em{font-style:italic;font-size:9.5px;text-align:center;color:#555}
"""


def choose():
    cap = lambda s, text, who, on: (f'<div class="cap"><div>{photo(s, 58, 58, "see")}</div><p>{text}<span>{who}</span></p>'
                                    f'<i class="box {"on" if on else ""}">{"✓" if on else ""}</i></div>')
    return ('<div class="head">←<b>Bildunterschriften</b></div>'
            + cap(21, "Das war der schönste Abend.", "Mama", True) + cap(22, "Da bin ich ins Wasser gefallen!", "Lina", True)
            + cap(23, "Kannst du mir das schicken?", "Papa", False) + cap(24, "Unser Boot für eine Woche.", "Papa", False)
            + '<div class="pad24" style="padding-top:18px"><span class="btn fill">Weiter · 2 ausgewählt</span></div>')


def book():
    page = lambda s, text: f'<div class="page"><div>{photo(s, 150, 190, "see")}</div><em>{text}</em></div>'
    return ('<div class="head">←<b>Fotobuch</b></div><div class="sheets">' + page(21, "Das war der schönste Abend.")
            + page(22, "Da bin ich ins Wasser gefallen!") + '</div><p class="hint">24 Seiten · A4 · nach Tagen geordnet</p>'
            '<div class="pad24"><span class="btn fill">PDF speichern</span></div>')


phones = phone("Kommentare auswählen", choose(), None, "d") + phone("Fotobuch ansehen", book(), None, "d")
(OUT / "unterschriften.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{E.F.MORE}{E.MORE}{MORE}</style>'
    f'<header><b>Bildunterschriften</b><span>nur ausgewählte</span></header><div class="all">{phones}</div>', encoding="utf-8")
