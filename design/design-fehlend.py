#!/usr/bin/env python3
"""Album, Auswählen, Neues Album, Info, Familie und Video im gewählten Design."""
import importlib

from entwuerfe import CSS, OUT, photo, phone, grid

W = importlib.import_module("design-weitere")

MORE = """
.head{display:flex;align-items:center;gap:14px;padding:12px 18px;font-size:22px}.head b{flex:1;font-size:21px}
.cov{position:relative;height:210px}.cov .scrim b{font-size:30px}
.vid{position:relative}.vid em{position:absolute;right:6px;bottom:6px;background:#000a;color:#fff;border-radius:9px;padding:2px 7px;font:600 11.5px sans-serif}
.tiles{display:grid;grid-template-columns:repeat(3,1fr);gap:4px;padding:0 16px}.tiles>div{aspect-ratio:1;border-radius:10px;overflow:hidden;position:relative}
.tiles .sel{border:5px solid var(--acc);border-radius:18px}.tiles .sel:after{content:"✓";position:absolute;left:5px;top:5px;width:24px;height:24px;border-radius:50%;background:var(--acc);color:var(--bg);text-align:center;line-height:24px;font-size:14px}
.tools{position:absolute;left:0;right:0;bottom:0;height:96px;background:var(--nav);border-radius:26px 26px 0 0;display:flex;justify-content:space-around;padding-top:16px;font-size:12.5px;text-align:center}
.tools i{display:block;font-size:22px;height:30px}
.field{margin:6px 18px;border:2px solid var(--acc);border-radius:16px;padding:10px 16px}.field small{display:block;font-size:12px;color:var(--acc);font-weight:700}.field b{font-size:19px}
.mem{display:flex;align-items:center;gap:14px;margin:6px 16px;padding:12px 14px;background:var(--box);border-radius:20px}
.mem i{width:44px;height:44px;border-radius:50%;color:#fff;font-weight:700;line-height:44px;text-align:center;font-style:normal}
.mem p{flex:1;padding:0;color:var(--fg);font-size:17px;font-weight:700}.mem p span{display:block;font-size:13px;font-weight:400;color:var(--mut)}
.hint{text-align:center;font-size:13px;color:var(--mut);padding:8px 26px}
.seek{position:absolute;left:22px;right:22px;bottom:128px;font-size:12.5px}.seek .bar{margin:0 0 8px}.seek span{float:right}
.play{position:absolute;left:50%;top:345px;margin-left:-36px;width:72px;height:72px;border-radius:50%;background:#000a;font-size:28px;line-height:72px;text-align:center}
"""


def tiles(seeds, videos=(), selected=()):
    out = []
    for s in seeds:
        badge = f"<em>▶ {videos[s]}</em>" if s in (videos or {}) else ""
        out.append(f'<div class="vid {"sel" if s in selected else ""}">{photo(s)}{badge}</div>')
    return '<div class="tiles">' + "".join(out) + "</div>"


def album():
    return (f'<div class="cov">{photo(21, 360, 210, "see")}<div class="scrim"><b>Tessin</b><span>4. bis 11. August · 209 Bilder · 5 Videos</span></div></div>'
            '<h2>Samstag, 8. August</h2>' + tiles([21, 22, 23, 24, 25, 26], {23: "0:42"})
            + '<h2>Sonntag, 9. August</h2>' + tiles([81, 82, 83], {82: "1:15"}))


def select():
    tool = lambda i, t: f"<div><i>{i}</i>{t}</div>"
    return ('<div class="head">✕<b>3 ausgewählt</b></div><h2>Samstag, 8. August</h2>'
            + tiles([21, 22, 23, 24, 25, 26, 27, 28, 29, 81, 82, 83], {23: "0:42"}, (22, 23, 26))
            + '<div class="tools">' + tool("▣", "In Album") + tool("↗", "Teilen") + tool("🗑", "Löschen") + "</div>")


def new_album():
    return ('<div class="head">←<b>Neues Album</b></div><div class="field"><small>Name</small><b>Tessin|</b></div>'
            '<h2>Titelbild</h2>' + tiles([21, 22, 23, 24, 25, 26], None, (21,))
            + '<p class="hint">Aus den Bildern ergibt sich der Zeitraum:<br>4. bis 11. August</p>'
            '<div class="pad24"><span class="btn fill">Album anlegen</span></div>')


def info():
    fact = lambda a, b: f'<div class="fact"><span>{a}</span><b>{b}</b></div>'
    return (f'<div class="view">{photo(21, 360, 760, "see")}</div><div class="dim"></div><div class="sheetb"><div class="handle"></div>'
            + fact("Aufgenommen", "8. August, 17:42") + fact("Hineingelegt von", "Papa") + fact("Album", "Tessin")
            + fact("Grösse", "4,8 MB · 4080 × 3072") + '<span class="btn">Anderes Album</span><span class="btn">Für alle löschen</span></div>')


def family():
    mem = lambda n, c, sub, you="": f'<div class="mem"><i style="background:{c}">{n[0]}</i><p>{n}{you}<span>{sub}</span></p></div>'
    return ('<h1>Familie</h1>' + mem("Mama", "#9c4f3d", "Admin · alles da", " (du)") + mem("Papa", "#4a6590", "12 Bilder unterwegs")
            + mem("Lina", "#3f6f6a", "Seit 5 Tagen nicht gesehen")
            + '<p class="hint">Lange auf eine Person drücken, um sie zu verwalten.</p><div class="pad24"><span class="btn fill">Einladen</span>'
            '<span class="btn">Speicher · 8,4 GB</span></div>')


def video():
    act = lambda i, t: f"<div><i>{i}</i>{t}</div>"
    return ('<div class="view"><div class="top"><i>←</i><div><b>Sonntag, 9. August</b><span>Lina · Tessin</span></div></div>'
            f'<div class="img">{photo(82, 360, 420, "meer")}</div><div class="play">▶</div>'
            '<div class="seek"><div class="bar"><u style="width:35%"></u></div>0:26<span>1:15</span></div>'
            '<div class="acts">' + act("↗", "Teilen") + act("💬", "Kommentare") + act("ⓘ", "Info") + "</div></div>")


phones = (phone("Album geöffnet", album(), "Alben", "d") + phone("Auswählen (lange drücken)", select(), None, "d")
          + phone("Neues Album", new_album(), None, "d") + phone("Info", info(), None, "d")
          + phone("Familie", family(), "Familie", "d") + phone("Video", video(), None, "d"))
if __name__ == "__main__":
    (OUT / "fehlend.html").write_text(
        f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{W.EXTRA}{MORE}</style>'
        f'<header><b>Was noch fehlte</b><span>Album, Auswählen, Anlegen, Info, Familie, Video</span></header><div class="all">{phones}</div>', encoding="utf-8")
