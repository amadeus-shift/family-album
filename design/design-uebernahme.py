#!/usr/bin/env python3
"""Haupt-Admin übernehmen (21 Tage still, dann 7 Tage Frist) und Mitteilungen."""
import importlib

from entwuerfe import CSS, OUT, phone

W = importlib.import_module("design-weitere")
F = importlib.import_module("design-fehlend")
R = importlib.import_module("design-rand")

MORE = """body{width:1664px}
.note .btn{height:48px;line-height:48px;font-size:15px}
.lock{position:absolute;inset:0;background:linear-gradient(#3b4a5a,#1d252e);color:#fff;text-align:center}
.lock h4{font:300 64px/1 sans-serif;margin:110px 0 4px}.lock small{opacity:.75}
.push{margin:14px 16px 0;background:#f5f2ee;color:#222;border-radius:22px;padding:12px 16px;text-align:left;font-size:13.5px}
.push i{display:block;font-style:normal;font-size:11.5px;color:#777}.push b{display:block;font-size:15px}
"""


def mem(n, c, sub):
    return f'<div class="mem"><i style="background:{c}">{n[0]}</i><p>{n}<span>{sub}</span></p></div>'


def people(mama, papa):
    return mem("Mama", "#9c4f3d", mama) + mem("Papa", "#4a6590", papa) + mem("Lina", "#3f6f6a", "Alles da")


def possible():
    return ('<h1>Familie</h1><div class="note"><b>Mama ist seit 23 Tagen nicht da</b>Als Admin kannst du die Haupt-Rolle beantragen.'
            '<span class="btn fill">Haupt-Admin übernehmen</span></div>' + people("Haupt-Admin", "Admin (du)"))


def running():
    return ('<h1>Familie</h1><div class="note warn"><b>Übernahme beantragt</b>Papa wird in 7 Tagen Haupt-Admin, wenn Mama nicht abbricht.'
            '<span class="btn">Antrag zurückziehen</span></div>' + people("Haupt-Admin", "Admin (du)"))


def cancel():
    return (F.family() + '<div class="dim"></div><div class="dlg"><h3>Du bist wieder da</h3>'
            '<p>Papa hat beantragt, Haupt-Admin zu werden. Ohne dein Nein geschieht das in 4 Tagen.</p>'
            '<span class="btn fill">Abbrechen, ich bleibe</span><span class="btn">Papa übernehmen lassen</span></div>')


def push():
    note = lambda t, sub: f'<div class="push"><i>Family Album</i><b>{t}</b>{sub}</div>'
    return ('<div class="lock"><h4>9:41</h4><small>Mittwoch, 30. Dezember</small>'
            + note("Lina will dazu", "Eingeladen von Papa. Antippen zum Bestätigen.")
            + note("Haupt-Admin-Übernahme", "Papa hat sie beantragt. Antippen zum Ansehen.") + "</div>")


phones = (phone("Admin, nach 21 Tagen", possible(), "Familie", "d") + phone("7 Tage Frist", running(), "Familie", "d")
          + phone("Haupt-Admin meldet sich", cancel(), None, "d") + phone("Mitteilungen", push(), None, "d"))
(OUT / "uebernahme.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{F.MORE}{R.MORE}{MORE}</style>'
    f'<header><b>Übernahme</b><span>21 Tage still, dann 7 Tage Frist</span></header><div class="all">{phones}</div>', encoding="utf-8")
