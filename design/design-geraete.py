#!/usr/bin/env python3
"""Mehrere Geräte pro Person und Umzug auf ein neues Handy."""
import importlib

from entwuerfe import CSS, OUT, phone, qr

W = importlib.import_module("design-weitere")
F = importlib.import_module("design-fehlend")
R = importlib.import_module("design-rand")
S = importlib.import_module("design-einstellungen")

MORE = """body{width:2072px}
.code{margin:10px 24px 18px;background:var(--box);border-radius:28px;padding:24px 18px;text-align:center}.code p{padding:14px 0 0}
.who{display:flex;justify-content:center;margin:0 0 12px}.who i{width:72px;height:72px;border-radius:50%;background:#9c4f3d;color:#fff;font:700 28px/72px sans-serif;text-align:center}
.load2{height:12px;border-radius:6px;background:var(--box);overflow:hidden;margin:6px 0 10px}.load2 u{display:block;height:100%;width:38%;background:var(--acc)}
"""


def devices():
    return ('<div class="head">←<b>Deine Geräte</b></div>' + S.row("Handy", "Dieses Gerät · alles da", "")
            + S.row("Tablet", "Alles da · heute gesehen") + '<div class="pad24" style="padding-top:18px"><span class="btn fill">Gerät hinzufügen</span></div>')


def add():
    return ('<div class="head">←<b>Gerät hinzufügen</b></div><div class="code">' + qr(11)
            + '<p>Installiere Family Album auf dem neuen Gerät, tippe auf «Beitreten» und scanne diesen Code.</p></div>'
            '<p class="hint">Nur für deine eigenen Geräte.<br>Andere holst du unter «Familie» dazu.</p>')


def welcome():
    return ('<div class="empty" style="top:170px"><div class="who"><i>M</i></div><h3>Hallo Mama</h3>'
            '<p>Dein Name, deine Rolle und deine Bilder sind auch hier.</p><div class="load2"><u></u></div>'
            '<p style="padding-top:0">3,2 von 8,4 GB<br>Lass beide Geräte im selben WLAN.</p><span class="btn fill">Zum Album</span></div>')


def done():
    return R.dialog(devices().replace("Tablet", "Neues Handy"), "Altes Handy abmelden?",
                    "Auf dem neuen Gerät ist alles da. Das Album verschwindet vom alten Handy.", "Abmelden").replace("Abbrechen", "Beide behalten")


phones = (phone("Einstellungen", S.settings(), None, "d") + phone("Deine Geräte", devices(), None, "d")
          + phone("Altes Handy zeigt Code", add(), None, "d") + phone("Neues Handy", welcome(), None, "d")
          + phone("Erst wenn alles da ist", done(), None, "d"))
(OUT / "geraete.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{F.MORE}{R.MORE}{S.MORE}{MORE}</style>'
    f'<header><b>Geräte und Umzug</b><span>eine Person, mehrere Geräte</span></header><div class="all">{phones}</div>', encoding="utf-8")
