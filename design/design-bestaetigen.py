#!/usr/bin/env python3
"""Neue Person wartet, Admin bestätigt."""
import importlib

from entwuerfe import CSS, OUT, phone

W = importlib.import_module("design-weitere")
F = importlib.import_module("design-fehlend")
R = importlib.import_module("design-rand")

MORE = "body{width:1248px}.who{display:flex;justify-content:center;margin:0 0 12px}.who i{width:72px;height:72px;border-radius:50%;background:#3f6f6a;color:#fff;font:700 28px/72px sans-serif;text-align:center}.dlg.mid{text-align:center}"


def waiting():
    return ('<div class="empty" style="top:200px"><div class="who"><i>L</i></div><h3>Fast dabei</h3>'
            '<p>Mama muss dich noch bestätigen.<br>Du kannst die App schliessen.</p><span class="btn">Abbrechen</span></div>')


def confirm():
    return (F.family() + '<div class="dim"></div><div class="dlg mid" style="top:200px"><div class="who"><i>L</i></div><h3>Lina will dazu</h3>'
            '<p>Eingeladen von Papa. Lina sieht danach alle Fotos der Familie.</p>'
            '<span class="btn fill">Bestätigen</span><span class="btn">Ablehnen</span></div>')


def finger():
    return (confirm() + '<div class="dim"></div><div class="sheetb" style="text-align:center"><div class="handle"></div>'
            '<h3>Mit Fingerabdruck bestätigen</h3><div class="who"><i style="background:var(--on);color:var(--acc);font-size:40px">◉</i></div></div>')


phones = (phone("Lina wartet", waiting(), None, "d") + phone("Admin wird gefragt", confirm(), None, "d")
          + phone("Fingerabdruck", finger(), None, "d"))
(OUT / "bestaetigen.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{F.MORE}{R.MORE}{MORE}</style>'
    f'<header><b>Bestätigen</b><span>Neue Person, Admin</span></header><div class="all">{phones}</div>', encoding="utf-8")
