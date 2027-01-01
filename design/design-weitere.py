#!/usr/bin/env python3
"""Start, Beitreten, Teilen, Betrachter und Speicher im gewählten Design."""
from entwuerfe import CSS, OUT, photo, phone, grid

EXTRA = """
body{width:2480px}
.screen:last-child{bottom:0}
.d{--bg:#fbf7f0;--box:#f0e8da;--acc:#8a4b32;--on:#f6dccd;--nav:#f2eadd}
.start{display:flex;flex-direction:column;height:100%;padding:0 24px 26px}
.fan{position:relative;flex:1}.fan .print{width:190px;height:170px;margin-left:-95px;top:90px}
.start h1{padding:0 0 6px;text-align:center}.start p{text-align:center;font-size:16px;padding:0 0 22px}
.btn{display:block;height:56px;line-height:56px;border-radius:28px;text-align:center;font-weight:700;font-size:17px;background:var(--box);margin-top:10px}
.btn.fill{background:var(--acc);color:var(--bg)}
.tk{margin:6px 18px;border-radius:26px;overflow:hidden;background:var(--box)}
.tk header{background:var(--acc);color:var(--bg);padding:14px 22px}.tk header small{display:block;font-size:11px;letter-spacing:2px}.tk header b{font-size:23px}
.facts{padding:8px 22px 14px;border-top:3px dashed var(--bg)}.fact{display:flex;justify-content:space-between;padding:11px 0;font-size:15px}.fact span{color:var(--mut)}
.pad24{padding:4px 24px}
.dim{position:absolute;inset:0;background:#0008}
.sheetb{position:absolute;left:0;right:0;bottom:0;background:var(--bg);border-radius:30px 30px 0 0;padding:12px 16px 22px}
.handle{width:40px;height:4px;border-radius:2px;background:var(--mut);opacity:.5;margin:0 auto 14px}
.sheetb h3{margin:0 4px 12px}.thumbs{display:flex;gap:6px;margin:0 4px 14px}.thumbs div{width:64px;height:64px;border-radius:10px;overflow:hidden}
.pick{display:flex;align-items:center;gap:14px;padding:8px;border-radius:18px;margin-top:4px;background:var(--box)}
.pick>div{width:52px;height:52px;border-radius:12px;overflow:hidden;flex:none;display:flex;align-items:center;justify-content:center;font-size:28px;background:var(--on)}
.pick b{display:block;font-size:17px}.pick span{font-size:13px;color:var(--mut)}
.view{position:absolute;inset:0;background:#000;color:#fff}
.view .top{position:absolute;top:46px;left:20px;right:20px;display:flex;gap:16px;align-items:center}
.view .top i{font-size:26px}.view .top b{display:block;font-size:17px}.view .top span{font-size:13px;opacity:.7}
.view .img{position:absolute;left:0;right:0;top:150px;height:420px}
.wait{position:absolute;left:50%;transform:translateX(-50%);top:586px;white-space:nowrap;background:#fff2;border-radius:18px;padding:9px 16px;font-size:13.5px}
.bar{height:5px;border-radius:3px;background:#fff4;margin-top:7px}.bar u{display:block;width:62%;height:100%;border-radius:3px;background:#f3b59b}
.load{position:absolute;left:0;right:0;top:300px;text-align:center;font-size:15px}
.ring{width:96px;height:96px;margin:0 auto 18px;border-radius:50%;background:conic-gradient(#f3b59b 62%,#fff2 0);display:flex;align-items:center;justify-content:center}
.ring b{width:80px;height:80px;border-radius:50%;background:#000;line-height:80px;font-size:19px}
.acts.two{justify-content:center;gap:70px}
.acts{position:absolute;left:0;right:0;bottom:34px;display:flex;justify-content:space-around;font-size:12.5px;text-align:center}
.acts i{display:block;width:56px;height:36px;border-radius:18px;background:#fff2;margin:0 auto 6px;line-height:36px;font-size:19px}
.meter{margin:4px 16px;background:var(--box);border-radius:26px;padding:18px 20px}.meter b{font-size:30px}.meter span{display:block;font-size:13.5px;color:var(--mut)}
.track{height:14px;border-radius:7px;background:var(--bg);margin:12px 0 4px;overflow:hidden;display:flex}.track u{height:100%;background:var(--acc)}
.alb{display:flex;align-items:center;gap:14px;padding:7px 24px}.alb>div{width:50px;height:50px;border-radius:12px;overflow:hidden}
.alb p{flex:1;padding:0;color:var(--fg);font-size:16px}.alb p span{display:block;font-size:13px;color:var(--mut)}
"""


TL = '<svg viewBox="0 0 24 24" width="28" height="28" fill="currentColor"><path d="M4 4h16v7H4Zm0 9h7v7H4Zm9 0h7v7h-7Z"/></svg>'


def thumbs():
    return '<div class="thumbs">' + "".join(f"<div>{photo(s)}</div>" for s in (71, 72, 73)) + "</div>"


def start():
    cards = "".join(f'<div class="print p{i}">{photo(s, 190, 150, k)}</div>' for i, s, k in ((2, 64, "meer"), (1, 62, "stadt"), (0, 21, "see")))
    return (f'<div class="start"><div class="fan">{cards}</div><h1>Family Album</h1>'
            '<p>Eure Fotos, nur auf euren Geräten.</p><span class="btn fill">Familie gründen</span><span class="btn">Beitreten</span></div>')


def join():
    fact = lambda a, b: f'<div class="fact"><span>{a}</span><b>{b}</b></div>'
    return ('<h1>Beitreten</h1><div class="tk"><header><small>EINLADUNG VON MAMA</small><b>Familie Muster</b></header><div class="facts">'
            + fact("Bilder", "2 140") + fact("Das Album braucht", "8,4 GB") + fact("Frei auf diesem Handy", "31 GB")
            + '</div></div><div class="pad24"><p>Die Bilder kommen nach und nach, am schnellsten im WLAN.</p>'
            '<span class="btn fill">Dabei sein</span><span class="btn">Abbrechen</span></div>')


def share():
    pick = lambda img, t, sub: f'<div class="pick"><div>{img}</div><p style="padding:0;color:var(--fg)"><b>{t}</b><span>{sub}</span></p></div>'
    return (f'<h1>Fotos</h1>{grid([11, 12, 13, 14, 15, 16])}<div class="dim"></div><div class="sheetb"><div class="handle"></div>'
            '<h3>3 Bilder hineinlegen</h3>' + thumbs()
            + pick(photo(21, 52, 52, "see"), "Tessin", "Passt zum Datum") + pick(photo(41, 52, 52, "berg"), "Engadin", "Zuletzt benutzt")
            + pick("+", "Neues Album", "Reise oder Anlass") + pick(TL, "Nur Zeitleiste", "In kein Album legen") + "</div>")


def viewer():
    act = lambda i, t: f"<div><i>{i}</i>{t}</div>"
    return (f'<div class="view"><div class="top"><i>←</i><div><b>Samstag, 8. August</b><span>Papa · Tessin</span></div></div>'
            '<div class="load"><div class="ring"><b>62 %</b></div>Original wird geladen</div>'
            '<div class="acts">' + act("↗", "Teilen") + act("💬", "Kommentare") + act("ⓘ", "Info") + "</div></div>")


def storage():
    row = lambda s, k, t, n, g: f'<div class="alb"><div>{photo(s, 50, 50, k)}</div><p>{t}<span>{n} Bilder</span></p><b>{g}</b></div>'
    return ('<h1>Speicher</h1><div class="meter"><b>8,4 GB</b><span>braucht das Album auf diesem Handy</span>'
            '<div class="track"><u style="width:21%"></u></div><span>31 GB frei</span></div><h2>Nach Album</h2>'
            + row(64, "meer", "Bretagne", "402", "1,6 GB") + row(41, "berg", "Engadin", "326", "1,3 GB")
            + row(21, "see", "Tessin", "214", "0,9 GB") + row(63, "wald", "Skiferien", "171", "0,7 GB")
            + '<div class="pad24"><p>Antippen, um ein Album von diesem Handy zu nehmen. Die Familie behält es.</p>'
            '</div>')


phones = (phone("Erster Start", start(), None, "d")
          + phone("Beitreten", join(), None, "d")
          + phone("Teilen", share(), None, "d")
          + phone("Betrachter", viewer(), None, "d")
          + phone("Speicher", storage(), "Familie", "d")
          + phone("Speicher dunkel", storage(), "Familie", "d", dark=True))
if __name__ == "__main__":
  (OUT / "weitere.html").write_text(
    f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}{EXTRA}.phone.d.dark{{--bg:#14130f;--box:#24221c;--acc:#f3b59b;--on:#4a3227;--nav:#201e19}}</style>'
    f'<header><b>Weitere Bildschirme</b><span>im gewählten Design</span></header><div class="all">{phones}</div>', encoding="utf-8")
