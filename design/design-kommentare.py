#!/usr/bin/env python3
"""Fotos kommentieren."""
import importlib

from entwuerfe import CSS, OUT, photo, phone, grid

W = importlib.import_module("design-weitere")

MORE = """body{width:1248px}
.view .img{top:130px}.cm{display:flex;gap:12px;padding:8px 4px}.cm i{width:36px;height:36px;border-radius:50%;color:#fff;font:700 15px/36px sans-serif;text-align:center;font-style:normal;flex:none}
.cm p{padding:0;color:var(--fg);font-size:15px}.cm p span{display:block;font-size:12px;color:var(--mut)}
.write{display:flex;align-items:center;gap:10px;margin-top:10px}.write div{flex:1;background:var(--box);border-radius:25px;height:50px;line-height:50px;padding:0 18px;color:var(--mut)}
.write b{width:50px;height:50px;border-radius:50%;background:var(--acc);color:var(--bg);text-align:center;line-height:50px;font-size:20px}
.thumb{position:absolute;inset:0;background:#000}.thumb>svg{position:absolute;top:80px;left:0;width:100%;height:330px}
.news{display:flex;align-items:center;gap:12px;margin:0 16px 6px;padding:10px;background:var(--on);border-radius:20px}
.news>div{width:54px;height:54px;border-radius:12px;overflow:hidden;flex:none}.news p{flex:1;padding:0;color:var(--fg);font-size:15px;font-weight:700}.news p span{display:block;font-weight:400;font-size:13px;color:var(--mut)}
"""


def viewer():
    act = lambda i, t: f"<div><i>{i}</i>{t}</div>"
    return (f'<div class="view"><div class="top"><i>←</i><div><b>Samstag, 8. August</b><span>Papa · Tessin</span></div></div>'
            f'<div class="img" style="top:150px">{photo(21, 360, 420, "see")}</div>'
            '<div class="acts">' + act("↗", "Teilen") + act("💬", "2 Kommentare") + act("ⓘ", "Info") + "</div></div>")


def comments():
    cm = lambda n, c, when, text: f'<div class="cm"><i style="background:{c}">{n[0]}</i><p><span>{n} · {when}</span>{text}</p></div>'
    return (f'<div class="thumb">{photo(21, 360, 330, "see")}</div><div class="sheetb"><div class="handle"></div><h3>Kommentare</h3>'
            + cm("Mama", "#9c4f3d", "8. August", "Das war der schönste Abend.")
            + cm("Lina", "#3f6f6a", "gestern", "Da bin ich ins Wasser gefallen!")
            + '<div class="write"><div>Kommentar schreiben</div><b>➤</b></div></div>')


def news():
    return ('<h1>Fotos</h1>'
            f'<div class="news"><div>{photo(21, 54, 54, "see")}</div><p>Neu dabei<span>Lina hat ein Foto kommentiert</span></p>✕</div>'
            '<h2>August 2026</h2>' + grid([11, 12, 13, 14, 15, 16, 17, 18, 19]))


phones = (phone("Betrachter", viewer(), None, "d") + phone("Kommentare", comments(), None, "d")
          + phone("Neu dabei", news(), "Fotos", "d", fab=True))
(OUT / "kommentare.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{MORE}</style>'
    f'<header><b>Kommentare</b><span>zu Fotos und Videos</span></header><div class="all">{phones}</div>', encoding="utf-8")
