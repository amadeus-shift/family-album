#!/usr/bin/env python3
"""Leer, ohne Netz, Speicher voll, Rückfragen und QR-Scanner im gewählten Design."""
import importlib

from entwuerfe import CSS, OUT, photo, phone, grid

W = importlib.import_module("design-weitere")

MORE = """
body{width:2480px}
.empty{position:absolute;left:30px;right:30px;top:230px;text-align:center}.empty p{font-size:15px;padding:8px 0 20px}.empty h3{font-size:22px;margin:22px 0 0}
.slot{width:170px;height:150px;margin:0 auto;border:3px dashed var(--mut);border-radius:14px;opacity:.55;transform:rotate(-3deg)}
.note{margin:0 16px 4px;background:var(--box);border-radius:18px;padding:12px 16px;font-size:13.5px}.note b{display:block;font-size:15px}
.note.warn{background:var(--on)}
.dlg{position:absolute;left:28px;right:28px;top:250px;background:var(--bg);border-radius:30px;padding:24px 22px 18px}
.dlg h3{margin:0 0 10px;font-size:22px}.dlg p{padding:0 0 12px;font-size:14.5px}
.dlg .btn{height:50px;line-height:50px;font-size:16px}
.cam{position:absolute;inset:0;background:#23282b;color:#fff;text-align:center}
.cam .x{z-index:1;position:absolute;left:22px;top:52px;font-size:24px}
.frame{position:absolute;left:50%;top:200px;width:240px;height:240px;margin-left:-120px;border-radius:28px;box-shadow:0 0 0 999px #000a;border:4px solid #f3b59b}
.cam p{position:absolute;left:30px;right:30px;top:480px;color:#fff;font-size:16px;z-index:1}
"""


def empty():
    return ('<h1>Fotos</h1><div class="empty"><div class="slot"></div><h3>Noch leer</h3>'
            '<p>Legt die ersten Bilder hinein oder holt die Familie dazu.</p>'
            '<span class="btn fill">Bilder hineinlegen</span><span class="btn">Einladen</span></div>')


def offline():
    return ('<h1>Fotos</h1><div class="note"><b>Kein Netz</b>3 Bilder gehen raus, sobald du wieder verbunden bist.</div>'
            '<h2>August 2026</h2>' + grid([11, 12, 13, 14, 15, 16, 17, 18, 19]))


def full():
    return ('<h1>Fotos</h1><div class="note warn"><b>Speicher fast voll</b>Es fehlen 1,2 GB. Neue Originale warten, bis Platz ist.'
            '<span class="btn fill">Platz ansehen</span></div>'
            '<h2>August 2026</h2>' + grid([11, 12, 13, 14, 15, 16]))


def dialog(behind, title, text, yes):
    return (behind + f'<div class="dim"></div><div class="dlg"><h3>{title}</h3><p>{text}</p>'
            f'<span class="btn fill">{yes}</span><span class="btn">Abbrechen</span></div>')


def members():
    mem = "".join(f'<div class="note"><b>{n}</b></div>' for n in ("Mama", "Papa", "Lina"))
    return "<h1>Familie</h1>" + mem


def scanner():
    return ('<div class="cam"><i class="x">✕</i><div class="frame"></div>'
            '<p>Halte den Code von der anderen Person ins Feld.</p></div>')


phones = (phone("Leeres Album", empty(), "Fotos", "d", fab=False)
          + phone("Kein Netz", offline(), "Fotos", "d", fab=True)
          + phone("Speicher voll", full(), "Fotos", "d", fab=True)
          + phone("Jemanden entfernen", dialog(members(), "Lina entfernen?",
                  "Lina bekommt keine neuen Bilder mehr. Was schon auf Linas Handy ist, bleibt dort.", "Entfernen"), None, "d")
          + phone("Album löschen (Admin)", dialog("<h1>Speicher</h1>" + grid([64, 41, 21, 63, 62, 81]), "«Bretagne» für alle löschen?",
                  "402 Bilder verschwinden bei allen in der Familie. Admins können es 30 Tage lang zurückholen.", "Für alle löschen"), None, "d")
          + phone("QR-Scanner", scanner(), None, "d"))
if __name__ == "__main__":
    (OUT / "rand.html").write_text(
        f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{MORE}</style>'
        f'<header><b>Randfälle</b><span>Leer, ohne Netz, voll, Rückfragen, Scanner</span></header><div class="all">{phones}</div>', encoding="utf-8")
