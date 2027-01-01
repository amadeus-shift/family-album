#!/usr/bin/env python3
"""Einstellungen, Weg dorthin und Familie verlassen."""
import importlib

from entwuerfe import CSS, OUT, phone

W = importlib.import_module("design-weitere")
F = importlib.import_module("design-fehlend")
R = importlib.import_module("design-rand")

MORE = """body{width:1664px}
.set{display:flex;align-items:center;gap:14px;margin:4px 16px;padding:14px 18px;background:var(--box);border-radius:20px}
.set p{flex:1;padding:0;color:var(--fg);font-size:17px}.set p span{display:block;font-size:13px;color:var(--mut)}
.sw{width:52px;height:30px;border-radius:15px;background:var(--acc);position:relative;flex:none}.sw:after{content:"";position:absolute;right:4px;top:4px;width:22px;height:22px;border-radius:50%;background:var(--bg)}
.sw.off{background:var(--mut);opacity:.5}.sw.off:after{right:auto;left:4px}
.gear{margin:10px 20px 0 0}
"""
GEAR = ('<svg viewBox="0 0 24 24" width="27" height="27" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round">'
        '<circle cx="12" cy="12" r="3.5"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/></svg>')


def row(title, sub, end="›"):
    return f'<div class="set"><p>{title}<span>{sub}</span></p>{end}</div>'


def family():
    body = F.family()
    body = body.replace("<h1>Familie</h1>", f'<div class="bar1" style="display:flex;align-items:center"><h1 style="flex:1">Familie</h1><i class="gear">{GEAR}</i></div>')
    return body.replace('<span class="btn">Speicher · 8,4 GB</span>', "")


def settings():
    return ('<div class="head">←<b>Einstellungen</b></div>'
            + row("Dein Name", "Mama")
            + row("Deine Geräte", "Dieses Handy und Tablet")
            + row("Über mobile Daten", "Sonst nur im WLAN", '<i class="sw off"></i>')
            + row("Speicher", "8,4 GB belegt · 31 GB frei")
            + row("Mitteilungen", "In Android einstellen")
            + row("Automatisch aktualisieren", "Von GitHub, im WLAN", '<i class="sw"></i>')
            + row("Über Family Album", "Version 1.0 · Lizenzen")
            + '<div class="pad24" style="padding-top:18px"><span class="btn">Familie verlassen</span></div>')


def leave():
    return (settings() + '<div class="dim"></div><div class="dlg"><h3>Familie verlassen?</h3>'
            '<p>Das Album verschwindet von diesem Handy. Deine Bilder bleiben bei der Familie.</p>'
            '<span class="btn fill">Verlassen</span><span class="btn">Abbrechen</span></div>')


phones = (phone("Familie mit Zahnrad", family(), "Familie", "d") + phone("Einstellungen", settings(), None, "d")
          + phone("Familie verlassen", leave(), None, "d") + phone("Einstellungen dunkel", settings(), None, "d", dark=True))
if __name__ == "__main__":
  (OUT / "einstellungen.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{F.MORE}{R.MORE}{MORE}.phone.d.dark{{--bg:#14130f;--box:#24221c;--acc:#f3b59b;--on:#4a3227;--nav:#201e19}}</style>'
    f'<header><b>Einstellungen</b><span>nur was nötig ist</span></header><div class="all">{phones}</div>', encoding="utf-8")
