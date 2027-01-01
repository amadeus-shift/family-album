#!/usr/bin/env python3
"""Zusammengeführter Entwurf: Zeitleiste aus A, Alben aus B, Einladen aus C."""
from entwuerfe import CSS, OUT, a_time, b_album, c_invite, grid, photo, phone

EXTRA = """
body{width:2072px}
.d{--bg:#fbf7f0;--box:#f0e8da;--acc:#8a4b32;--on:#f6dccd;--nav:#f2eadd;--tint:#f4e4d6}
.phone.d.dark{--bg:#14130f;--box:#24221c;--acc:#f3b59b;--on:#4a3227;--nav:#201e19;--tint:#2b211c}
.d .thead{color:var(--bg)}
.group{margin:10px 8px 0;border-left:12px solid var(--acc);border-radius:6px 22px 22px 6px;background:var(--tint);padding-bottom:4px}
.ghead{display:flex;align-items:center;padding:12px 14px 10px}
.ghead div{flex:1}.ghead small{display:block;font-size:11px;letter-spacing:2px;color:var(--acc);font-weight:700}
.ghead b{display:block;font-size:22px}.ghead span{font-size:13px;color:var(--mut)}
.ghead i{width:36px;height:36px;border-radius:50%;background:var(--bg);display:flex;align-items:center;justify-content:center}
.ghead i:after{content:"";width:9px;height:9px;border-left:2.5px solid currentColor;border-top:2.5px solid currentColor;transform:rotate(45deg) translate(2px,2px)}
.group .g3{padding:0 8px}.day2{font-size:12.5px;color:var(--mut);padding:2px 12px 6px}
.gend{display:flex;align-items:center;gap:10px;padding:10px 12px 8px;font-size:12px;color:var(--acc);font-weight:700}
.gend:before,.gend:after{content:"";flex:1;height:2px;background:var(--acc);opacity:.35}
"""


def open_group():
    return ('<h1>Fotos</h1><h2>August 2026</h2>' + grid([11, 12, 13])
            + '<div class="group"><div class="ghead"><div><small>REISE</small><b>Tessin</b><span>4. bis 11. August · 214 Bilder</span></div><i></i></div>'
            + '<div class="day2">Samstag, 8. August</div>' + grid([21, 22, 23, 24, 25, 26])
            + '<div class="gend">Ende Tessin</div></div><h2>Juli 2026</h2>' + grid([31, 32, 33]))


phones = (phone("Reise zugeklappt", a_time(), extra="d", fab=True)
          + phone("Reise ausgeklappt", open_group(), extra="d", fab=True)
          + phone("Alben", b_album(), "Alben", "d")
          + phone("Einladen", c_invite(), "Familie", "d")
          + phone("Ausgeklappt dunkel", open_group(), extra="d", fab=True, dark=True))
(OUT / "neu.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{EXTRA}</style><header><b>Neues Design</b>'
    f'<span>Zeitleiste aus A, Alben aus B, Einladen aus C</span></header><div class="all">{phones}</div>', encoding="utf-8")
