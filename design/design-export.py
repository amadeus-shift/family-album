#!/usr/bin/env python3
"""Export, vom Handy entfernen und für alle löschen im gewählten Design."""
import importlib

from entwuerfe import CSS, OUT, photo, phone

W = importlib.import_module("design-weitere")
F = importlib.import_module("design-fehlend")
R = importlib.import_module("design-rand")

MORE = """
body{width:2480px}
.more{position:absolute;right:14px;top:52px;width:42px;height:42px;border-radius:50%;background:#0007;color:#fff;font-size:22px;line-height:36px;text-align:center}
.sheets{padding:0 22px;display:grid;grid-template-columns:1fr 1fr;gap:14px}
.page{background:#fff;color:#333;aspect-ratio:210/297;box-shadow:0 3px 10px #0003;padding:10px;display:flex;flex-direction:column;gap:6px;font-size:10px}
.page div{flex:1;overflow:hidden;min-height:0}.page b{font-size:15px;text-align:center}
.away{position:relative;margin:0 16px 10px;height:150px;border-radius:24px;overflow:hidden}.away>svg{filter:grayscale(1);opacity:.45}
.away .scrim b{font-size:22px}
"""


def menu():
    pick = lambda i, t, sub: f'<div class="pick"><div>{i}</div><p style="padding:0;color:var(--fg)"><b>{t}</b><span>{sub}</span></p></div>'
    return (F.album() + '<div class="more">⋯</div><div class="dim"></div><div class="sheetb"><div class="handle"></div><h3>Tessin</h3>'
            + pick("⇧", "Exportieren", "Zum Drucken oder Aufbewahren")
            + pick("⇩", "Vom Handy nehmen", "Macht 0,9 GB frei")
            + pick("🗑", "Für alle löschen", "Nur als Admin") + "</div>")


def export():
    pick = lambda i, t, sub: f'<div class="pick"><div>{i}</div><p style="padding:0;color:var(--fg)"><b>{t}</b><span>{sub}</span></p></div>'
    return ('<div class="head">←<b>Tessin exportieren</b></div><div class="pad24">'
            + pick("▤", "Fotobuch (PDF)", "Fertige Seiten zum Drucken")
            + pick("▦", "Originale", "Alle Fotos und Videos in einem Ordner")
            + '<p style="padding-top:18px">Exportierte Dateien sind nicht mehr verschlüsselt.</p></div>')


def book():
    page = lambda *seeds, title="": ('<div class="page">' + (f"<b>{title}</b>" if title else "")
                                     + "".join(f"<div>{photo(s, 150, 190 if len(seeds) == 1 else 100)}</div>" for s in seeds) + "</div>")
    return ('<div class="head">←<b>Fotobuch</b></div><div class="sheets">' + page(21, title="Tessin") + page(22, 23)
            + page(24, 25, 26) + page(81, 82) + '</div><p class="hint">24 Seiten · A4 · nach Tagen geordnet</p>'
            '<div class="pad24"><span class="btn fill">PDF speichern</span></div>')


def take_off():
    return R.dialog(F.album(), "Vom Handy nehmen?", "0,9 GB werden frei. Die Familie behält «Tessin», und du kannst es wieder laden.", "Vom Handy nehmen")


def away():
    return ('<h1>Alben</h1>'
            f'<div class="away">{photo(21, 360, 150, "see")}<div class="scrim"><b>Tessin</b><span>Nicht auf diesem Handy · Antippen lädt 0,9 GB</span></div></div>'
            f'<div class="cov" style="margin:0 16px;border-radius:24px;overflow:hidden;height:190px">{photo(41, 360, 190, "berg")}<div class="scrim"><b>Engadin</b><span>Sept. 2026 · 326</span></div></div>')


def delete_photo():
    fact = lambda a, b: f'<div class="fact"><span>{a}</span><b>{b}</b></div>'
    return (f'<div class="view">{photo(21, 360, 760, "see")}</div><div class="dim"></div><div class="sheetb"><div class="handle"></div>'
            + fact("Aufgenommen", "8. August, 17:42") + fact("Hineingelegt von", "dir") + fact("Album", "Tessin")
            + '<span class="btn">Anderes Album</span><span class="btn fill">Für alle löschen</span></div>')


phones = (phone("Album-Menü (⋯)", menu(), None, "d") + phone("Exportieren", export(), None, "d")
          + phone("Fotobuch ansehen", book(), None, "d") + phone("Vom Handy nehmen", take_off(), None, "d")
          + phone("Danach", away(), "Alben", "d") + phone("Info: eigenes Bild", delete_photo(), None, "d"))
if __name__ == "__main__":
  (OUT / "export.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{F.MORE}{R.MORE}{MORE}</style>'
    f'<header><b>Export und Löschen</b><span>Drucken, Platz freigeben, für alle löschen</span></header><div class="all">{phones}</div>', encoding="utf-8")
