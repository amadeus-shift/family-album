#!/usr/bin/env python3
"""Weitere Admins und Papierkorb."""
import importlib

from entwuerfe import CSS, OUT, photo, phone

W = importlib.import_module("design-weitere")
F = importlib.import_module("design-fehlend")
R = importlib.import_module("design-rand")

MORE = """body{width:1248px}.card{margin:8px 34px;background:#fff;color:#222;border-radius:14px;padding:22px;text-align:center;box-shadow:0 4px 14px #0003}
.card b{font-size:19px}.card p{color:#555;font-size:13px;padding:8px 0 0}
.away{position:relative;margin:0 16px 10px;height:170px;border-radius:24px;overflow:hidden}.away>svg{filter:grayscale(1);opacity:.45}.away .scrim b{font-size:22px}"""


def pick(i, t, sub):
    return f'<div class="pick"><div>{i}</div><p style="padding:0;color:var(--fg)"><b>{t}</b><span>{sub}</span></p></div>'


def appoint():
    return (F.family() + '<div class="dim"></div><div class="sheetb"><div class="handle"></div><h3>Papa</h3>'
            + pick("★", "Zum Admin machen", "Darf bestätigen und für alle löschen")
            + pick("✕", "Aus der Familie entfernen", "Bekommt nichts Neues mehr") + "</div>")


def bin_():
    return ('<h1>Alben</h1>'
            f'<div class="away">{photo(64, 360, 170, "meer")}<div class="scrim"><b>Bretagne</b><span>Wird in 30 Tagen gelöscht</span></div></div>'
            '<div class="pad24" style="margin-top:-6px"><span class="btn">Zurückholen</span></div>'
            f'<div class="cov" style="margin:10px 16px;border-radius:24px;overflow:hidden;height:190px">{photo(41, 360, 190, "berg")}<div class="scrim"><b>Engadin</b><span>Sept. 2026 · 326</span></div></div>')


phones = (phone("Lange auf eine Person drücken", appoint(), None, "d")
          + phone("Papierkorb (nur Admins)", bin_(), "Alben", "d"))
(OUT / "admin.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{F.MORE}{R.MORE}{MORE}</style>'
    f'<header><b>Admins</b><span>Weitere Admins, Papierkorb</span></header><div class="all">{phones}</div>', encoding="utf-8")
