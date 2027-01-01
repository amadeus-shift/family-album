#!/usr/bin/env python3
"""Zeichnet die Design-Entwürfe als HTML. Alle «Fotos» sind erfundene Zeichnungen."""
import pathlib
import random

OUT = pathlib.Path(__file__).parent

SKIES = [("#8ec5ea", "#e8f4fb"), ("#f6b17a", "#fde7c8"), ("#6b7fb8", "#f1b9a4"),
         ("#9fd4cf", "#eef8ef"), ("#3d5a80", "#98c1d9")]
LAND = [("#4f7d5a", "#2f5540"), ("#7a8f4c", "#4d6132"), ("#5d7285", "#33475c"),
        ("#b9825a", "#7c5137"), ("#3f6f6a", "#24484a")]


def photo(seed, w=100, h=100, kind=None, cls="ph"):
    """Eine gezeichnete Landschaft; gleiche Zahl, gleiches Bild."""
    r = random.Random(seed)
    kind = kind or r.choice(["berg", "see", "meer", "wald", "stadt", "berg", "see"])
    sky, land = r.choice(SKIES), r.choice(LAND)
    g = f"g{seed}_{w}_{h}"
    s = [f'<svg class="{cls}" viewBox="0 0 {w} {h}" preserveAspectRatio="xMidYMid slice">'
         f'<defs><linearGradient id="{g}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{sky[0]}"/>'
         f'<stop offset="1" stop-color="{sky[1]}"/></linearGradient></defs><rect width="{w}" height="{h}" fill="url(#{g})"/>',
         f'<circle cx="{r.uniform(.15, .85) * w}" cy="{r.uniform(.15, .35) * h}" r="{min(w, h) * .08}" fill="#fff3c4"/>']

    def ridge(base, amp, colour, n=6, snow=False):
        pts = [(i * w / n, base - r.uniform(0, amp) - (amp * .5 if i % 2 else 0)) for i in range(n + 1)]
        path = " ".join(f"L{x:.1f} {y:.1f}" for x, y in pts)
        s.append(f'<path d="M0 {h} {path} L{w} {h}Z" fill="{colour}"/>')
        if snow:
            for x, y in pts[1:-1:2]:
                d = amp * .22
                s.append(f'<path d="M{x - d} {y + d} L{x} {y} L{x + d} {y + d} L{x} {y + d * .7}Z" fill="#fff"/>')

    if kind == "berg":
        ridge(h * .66, h * .28, "#8595a8", 5, True)
        ridge(h * .82, h * .16, land[0])
        ridge(h * .96, h * .10, land[1])
    elif kind in ("see", "meer"):
        if kind == "see":
            ridge(h * .58, h * .20, land[1], 7)
        s.append(f'<rect y="{h * .58}" width="{w}" height="{h * .42}" fill="#3f86a8"/>')
        for i in range(7):
            y = h * (.63 + i * .05)
            s.append(f'<rect x="{r.uniform(0, w * .7)}" y="{y}" width="{r.uniform(w * .08, w * .3)}" height="{h * .008}" fill="#fff" opacity=".5"/>')
        if kind == "meer":
            s.append(f'<path d="M0 {h} L0 {h * .84} Q{w * .5} {h * .74} {w} {h * .9} L{w} {h}Z" fill="#e8cf9a"/>')
        else:
            x = r.uniform(.3, .6) * w
            s.append(f'<path d="M{x} {h * .6} l0 {-h * .14} l{w * .1} {h * .14}Z" fill="#fff"/><path d="M{x - w * .05} {h * .61} h{w * .2} l{-w * .03} {h * .04} h{-w * .14}Z" fill="#8c3b32"/>')
    elif kind == "wald":
        ridge(h * .72, h * .14, land[0])
        for i in range(14):
            x, y, t = r.uniform(0, w), r.uniform(h * .62, h), r.uniform(.14, .3) * h
            s.append(f'<path d="M{x} {y - t} l{t * .32} {t} h{-t * .64}Z" fill="{land[1]}"/>')
    else:
        x = 0
        while x < w:
            bw, bh = r.uniform(.1, .2) * w, r.uniform(.25, .55) * h
            colour = r.choice(["#c8694f", "#d9a05b", "#8a5a6d", "#54728c", "#e4c59e"])
            s.append(f'<rect x="{x}" y="{h - bh}" width="{bw}" height="{bh}" fill="{colour}"/>'
                     f'<path d="M{x} {h - bh} l{bw / 2} {-h * .06} l{bw / 2} {h * .06}Z" fill="#7d3f36"/>')
            for row in range(3):
                for col in range(2):
                    s.append(f'<rect x="{x + bw * (.2 + col * .4)}" y="{h - bh + bh * (.15 + row * .25)}" width="{bw * .2}" height="{bh * .1}" fill="#fdf3d8"/>')
            x += bw + 1
    s.append("</svg>")
    return "".join(s)


def qr(seed, size=25):
    """Sieht aus wie ein QR-Code, ist aber keiner."""
    r = random.Random(seed)
    cells = []
    for y in range(size):
        for x in range(size):
            corner = next(((cx, cy) for cx, cy in ((0, 0), (size - 7, 0), (0, size - 7))
                           if -1 <= x - cx <= 7 and -1 <= y - cy <= 7), None)
            if corner:
                dx, dy = x - corner[0], y - corner[1]
                on = 0 <= dx <= 6 and 0 <= dy <= 6 and (max(abs(dx - 3), abs(dy - 3)) != 2)
            else:
                on = r.random() < .47
            if on:
                cells.append(f'<rect x="{x}" y="{y}" width="1.02" height="1.02"/>')
    return f'<svg class="qr" viewBox="0 0 {size} {size}">{"".join(cells)}</svg>'


ICONS = {
    "Fotos": "M4 4h16a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1Zm2 13h12l-4-5-3 4-2-2Z",
    "Alben": "M5 3h3v18H5Zm5 0h3v18h-3Zm6 .5 2.9-.6 3.1 17.6-3 .6Z",
    "Familie": "M9 11a4 4 0 1 1 0-8 4 4 0 0 1 0 8Zm8 0a3 3 0 1 1 0-6 3 3 0 0 1 0 6ZM2 20c0-4 3-7 7-7s7 3 7 7Zm15.5 0c0-2.5-.8-4.7-2.3-6.2 4-.8 6.8 2 6.8 6.2Z",
}


def nav(active):
    items = "".join(
        f'<div class="ni {"on" if n == active else ""}"><span><svg viewBox="0 0 24 24"><path d="{p}"/></svg></span>{n}</div>'
        for n, p in ICONS.items())
    return f'<div class="nav">{items}</div>'


def phone(label, body, active="Fotos", extra="", fab=False, dark=False):
    plus = '<div class="fab">+</div>' if fab else ""
    return (f'<figure><div class="phone {extra} {"dark" if dark else ""}"><div class="status"><b>9:41</b><i></i></div>'
            f'<div class="screen">{body}</div>{plus}{nav(active) if active else ""}</div><figcaption>{label}</figcaption></figure>')


def grid(seeds, cls="g3"):
    return f'<div class="{cls}">' + "".join(f"<div>{photo(s)}</div>" for s in seeds) + "</div>"


# ---------- A: Regal ----------
def a_time():
    return (f'<h1>Fotos</h1><h2>August 2026</h2>{grid([11, 12, 13])}'
            f'<div class="book"><div class="bookimg">{photo(21, 300, 190, "see")}</div>'
            '<div class="label"><b>Tessin</b><span>4. bis 11. August · 214 Bilder</span></div></div>'
            f'<h2>Juli 2026</h2>{grid([31, 32, 33, 34, 35, 36])}')


def a_album():
    spine = lambda t, c, h: f'<div class="spine" style="background:{c};height:{h}px"><span>{t}</span></div>'
    return ('<h1>Alben</h1><h2>2026</h2><div class="shelf">'
            + spine("Tessin", "#3f6f6a", 190) + spine("Omas 80.", "#9c4f3d", 172) + spine("Skiferien", "#4a6590", 182)
            + spine("Ostern", "#b58a2e", 160) + spine("Alltag", "#6d6a75", 178) + '</div>'
            '<h2>2025</h2><div class="shelf">' + spine("Bretagne", "#2f5d7c", 188) + spine("Einschulung", "#7a5a86", 170)
            + spine("Weihnachten", "#8c3b32", 184) + spine("Alltag", "#6d6a75", 178) + '</div>'
            f'<div class="peek">{photo(21, 110, 110, "see")}<div><b>Tessin</b><span>214 Bilder · 4 haben mitfotografiert</span></div></div>')


def a_invite():
    avatars = "".join(f'<i style="background:{c}">{n}</i>' for n, c in (("M", "#9c4f3d"), ("P", "#4a6590"), ("L", "#3f6f6a")))
    return ('<h1>Familie</h1><div class="card center"><b class="big">Familie Muster</b>'
            f'<div class="avatars">{avatars}</div>{qr(1)}<p>Das andere Handy scannt diesen Code.<br>Am besten sitzt ihr nebeneinander.</p></div>'
            '<div class="row"><i style="background:#9c4f3d">M</i><div><b>Mama</b><span>Alles da</span></div></div>'
            '<div class="row"><i style="background:#4a6590">P</i><div><b>Papa</b><span>12 Bilder unterwegs</span></div></div>')


# ---------- B: Leuchttisch ----------
def b_time():
    return (f'<div class="hero">{photo(41, 360, 330, "berg")}<div class="scrim"><small>REISE</small><b>Engadin</b><span>12. bis 19. September · 326 Bilder</span></div></div>'
            f'{grid([42, 43, 44, 45, 46, 47, 48, 49, 55], "bento")}<h2 class="pad">August 2026</h2>{grid([50, 51, 52, 53], "g4")}')


def b_album():
    def cover(seed, title, sub, kind, wide=False):
        return (f'<div class="cover {"wide" if wide else ""}">{photo(seed, 360 if wide else 170, 180 if wide else 210, kind)}'
                f'<div class="scrim"><b>{title}</b><span>{sub}</span></div></div>')
    return ('<h1>Alben</h1><div class="covers">' + cover(41, "Engadin", "Sept. 2026 · 326", "berg", True)
            + cover(21, "Tessin", "Aug. 2026", "see") + cover(62, "Omas 80.", "Juni 2026", "stadt")
            + cover(63, "Skiferien", "Febr. 2026", "wald") + cover(64, "Bretagne", "Juli 2025", "meer") + '</div>')


def b_invite():
    return (f'<div class="hero tall">{photo(41, 360, 250, "berg")}<div class="scrim"><b>Familie Muster</b><span>3 Personen · 2 140 Bilder</span></div></div>'
            f'<div class="sheet center"><h3>Jemanden dazuholen</h3>{qr(2)}<p>Mit dem anderen Handy scannen.</p>'
            '<div class="chips"><span>Mama · alles da</span><span>Papa · 12 unterwegs</span><span>Lina · seit 5 Tagen weg</span></div></div>')


# ---------- C: Tagebuch ----------
def stack(seed, kind, title, sub):
    cards = "".join(f'<div class="print p{i}">{photo(seed + i, 150, 120, kind)}</div>' for i in (2, 1, 0))
    return f'<div class="stack">{cards}<b>{title}</b><span>{sub}</span></div>'


def c_time():
    day = lambda d, m, body: f'<div class="day"><div class="date"><b>{d}</b>{m}</div><div class="what">{body}</div></div>'
    return ('<h1>Unser Jahr</h1><div class="line">'
            + day("28", "Sept", f'<p>Lina hat 3 Bilder hineingelegt</p>{grid([71, 72, 73])}')
            + day("12", "Sept", f'<div class="trip">{stack(41, "berg", "Engadin", "8 Tage · 326 Bilder")}</div>')
            + day("30", "Aug", f'<p>Ein Sonntag am See</p>{grid([74, 75], "g2")}') + '</div>')


def c_album():
    return ('<h1>Alben</h1><div class="stacks">' + stack(41, "berg", "Engadin", "2026 · 326")
            + stack(21, "see", "Tessin", "2026 · 214") + stack(62, "stadt", "Omas 80.", "2026 · 98")
            + stack(63, "wald", "Skiferien", "2026 · 171") + stack(64, "meer", "Bretagne", "2025 · 402")
            + stack(90, "see", "Alltag", "2025 · 929") + '</div>')


def c_invite():
    return ('<h1>Familie</h1><div class="ticket"><div class="thead"><small>EINLADUNG</small><b>Familie Muster</b></div>'
            f'<div class="tbody center">{qr(3)}<p>Mit dem anderen Handy scannen.<br>Danach bestätigt der Admin.</p></div></div>'
            '<div class="row"><i style="background:#9c4f3d">M</i><div><b>Mama</b><span>hat die Familie gegründet</span></div></div>'
            '<div class="row"><i style="background:#3f6f6a">L</i><div><b>Lina</b><span>von Mama eingeladen</span></div></div>')


VARIANTS = {
    "a": ("A · Regal", "Alben als Buchrücken, Reisen als Fotobuch in der Zeitleiste", a_time, a_album, a_invite),
    "b": ("B · Leuchttisch", "Die Bilder sind die Oberfläche, gross und randlos", b_time, b_album, b_invite),
    "c": ("C · Tagebuch", "Eine Linie durch das Jahr, Reisen als Stapel Abzüge", c_time, c_album, c_invite),
}

CSS = """
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:Roboto,'Fira Sans','Noto Sans',sans-serif;background:#d9d6d0;padding:28px 32px;width:1664px}
header b{font-size:30px}header span{font-size:19px;margin-left:16px;color:#4a4742}
.all{display:flex;gap:32px;margin-top:20px}figcaption{text-align:center;font-size:17px;margin-top:10px;color:#3c3a36}
.phone{--bg:#fbf8f3;--fg:#1d1b17;--mut:#6b655c;--box:#efe9df;--acc:#3f6f6a;--on:#cfe8e3;--nav:#f1ece3;
 width:376px;height:800px;background:var(--bg);color:var(--fg);border:8px solid #16161a;border-radius:46px;overflow:hidden;position:relative}
.a{--bg:#fbf7f0;--box:#f0e8da;--acc:#8a4b32;--on:#f6dccd;--nav:#f2eadd}
.b{--bg:#f7f9fb;--box:#e8eef3;--acc:#2f5d7c;--on:#cfe3f2;--nav:#edf2f6}
.c{--bg:#f8f8f2;--box:#ecede0;--acc:#566a35;--on:#dbe8c0;--nav:#eeefe3}
.phone.dark{--bg:#14130f;--fg:#ece6dc;--mut:#a9a296;--box:#24221c;--on:#4a3227;--nav:#201e19;--acc:#f3b59b}
.phone.b.dark{--acc:#a9d0ee;--on:#22445c}.phone.c.dark{--acc:#c3dc93;--on:#3b4a20}
.status{position:absolute;top:0;left:0;right:0;height:34px;padding:9px 26px;font-size:13px;display:flex;justify-content:space-between;z-index:3;background:var(--bg)}
.status i{width:44px;height:11px;border:1.5px solid currentColor;border-radius:4px;opacity:.6}
.screen{position:absolute;top:34px;left:0;right:0;bottom:78px;overflow:hidden}
h1{font-size:32px;padding:14px 20px 8px;font-weight:700}h2{font-size:17px;padding:14px 20px 8px;font-weight:600}.pad{padding-left:16px}
h3{font-size:21px;margin-bottom:14px}
.g2,.g3,.g4{display:grid;gap:4px;padding:0 16px}.g2{grid-template-columns:1fr 1fr}.g3{grid-template-columns:repeat(3,1fr)}.g4{grid-template-columns:repeat(4,1fr);padding:0 3px;gap:3px}
.g2>div,.g3>div,.g4>div,.bento>div{aspect-ratio:1;border-radius:10px;overflow:hidden}.g4>div{border-radius:4px}
.ph{width:100%;height:100%;display:block}
.nav{position:absolute;bottom:0;left:0;right:0;height:78px;background:var(--nav);border-radius:26px 26px 0 0;display:flex;justify-content:space-around;padding-top:10px}
.ni{font-size:12.5px;text-align:center;color:var(--mut)}.ni span{display:block;width:62px;height:32px;border-radius:16px;margin-bottom:4px;padding-top:5px}
.ni svg{width:22px;height:22px;fill:currentColor}.ni.on{color:var(--fg);font-weight:700}.ni.on span{background:var(--on)}
.fab{position:absolute;right:18px;bottom:94px;width:60px;height:60px;border-radius:20px;background:var(--acc);color:var(--bg);font-size:34px;line-height:57px;text-align:center;box-shadow:0 4px 12px #0004}
.book{margin:12px 16px 2px;background:var(--box);border-radius:6px 22px 22px 6px;border-left:14px solid var(--acc);padding:10px}
.bookimg{height:170px;border-radius:4px 14px 14px 4px;overflow:hidden}
.label{padding:10px 4px 2px}.label b,.peek b{display:block;font-size:22px}.label span,.peek span,.row span{font-size:13.5px;color:var(--mut)}
.shelf{display:flex;align-items:flex-end;gap:6px;padding:4px 20px 0;border-bottom:9px solid #a98a68;margin:0 0 4px;height:204px}
.spine{width:54px;border-radius:8px 8px 2px 2px;color:#fff;display:flex;align-items:center;justify-content:center;box-shadow:inset -6px 0 0 #0002}
.spine span{writing-mode:vertical-rl;transform:rotate(180deg);font-size:17px;font-weight:600}
.peek{display:flex;gap:14px;margin:14px 16px;background:var(--box);border-radius:20px;padding:10px;align-items:center}
.peek .ph{width:80px;height:80px;border-radius:12px}
.card{margin:4px 16px 12px;background:var(--box);border-radius:28px;padding:18px}.center{text-align:center}.big{font-size:21px}
.qr{width:190px;height:190px;background:#fff;padding:12px;border-radius:18px;fill:#111}
p{font-size:14px;color:var(--mut);line-height:1.4;padding:10px 0}
.avatars{margin:10px 0 14px}i{font-style:normal}.avatars i,.row i{display:inline-block;width:38px;height:38px;border-radius:50%;color:#fff;font-weight:700;line-height:38px;text-align:center}
.avatars i{margin:0 -4px;border:2px solid var(--box);line-height:34px}
.row{display:flex;gap:14px;align-items:center;padding:8px 24px}.row b{display:block;font-size:16px}
.hero{position:relative;height:300px;margin-bottom:3px}.hero.tall{height:250px}
.scrim{position:absolute;left:0;right:0;bottom:0;padding:54px 18px 14px;background:linear-gradient(#0000,#000b);color:#fff}
.scrim b{display:block;font-size:28px}.scrim span{font-size:13.5px}.scrim small{font-size:11px;letter-spacing:2px}
.bento{display:grid;grid-template-columns:repeat(4,1fr);gap:3px;padding:0 3px}.bento>div{border-radius:4px}.bento>div:first-child{grid-column:span 2;grid-row:span 2}
.covers{display:grid;grid-template-columns:1fr 1fr;gap:10px;padding:6px 12px}
.cover{position:relative;height:200px;border-radius:24px;overflow:hidden}.cover.wide{grid-column:span 2;height:180px}.cover b{font-size:20px}.cover .scrim{padding:40px 14px 12px}
.sheet{padding:20px 18px}
.chips{display:flex;flex-wrap:wrap;gap:8px;justify-content:center;margin-top:6px}.chips span{background:var(--box);border-radius:12px;padding:7px 12px;font-size:13px}
.line{position:relative;padding-right:14px}.line:before{content:"";position:absolute;left:39px;top:8px;bottom:0;width:3px;background:var(--on)}
.day{display:flex;margin-top:8px}.date{width:80px;text-align:center;font-size:12px;color:var(--mut);position:relative;flex:none}
.date b{display:block;width:44px;height:44px;line-height:44px;margin:0 auto 3px;border-radius:16px;background:var(--on);color:var(--fg);font-size:18px}
.what{flex:1}.what p{padding:4px 0 8px}.what .g3,.what .g2{padding:0}
.stack{position:relative;text-align:center;padding-top:142px}.stack b{display:block;font-size:18px}.stack span{font-size:13px;color:var(--mut)}
.print{position:absolute;top:8px;left:50%;width:138px;height:118px;margin-left:-69px;background:#fff;padding:6px 6px 16px;box-shadow:0 3px 9px #0004;border-radius:3px}
.p0{transform:rotate(-2deg)}.p1{transform:rotate(6deg)}.p2{transform:rotate(-8deg)}
.trip{background:var(--box);border-radius:24px;padding:12px 8px 14px}
.stacks{display:grid;grid-template-columns:1fr 1fr;gap:20px 6px;padding:8px 10px}
.ticket{margin:4px 18px 14px;border-radius:26px;overflow:hidden;background:var(--box)}.thead{background:var(--acc);color:#fff;padding:14px 22px}
.thead small{display:block;font-size:11px;letter-spacing:2px}.thead b{font-size:23px}.tbody{padding:18px;border-top:3px dashed var(--bg)}
"""

if __name__ == "__main__":
    for key, (name, claim, time, album, invite) in VARIANTS.items():
        phones = (phone("Zeitleiste", time(), extra=key, fab=True)
                  + phone("Alben", album(), "Alben", key)
                  + phone("Einladen", invite(), "Familie", key)
                  + phone("Zeitleiste dunkel", time(), extra=key, fab=True, dark=True))
        (OUT / f"{key}.html").write_text(
            f'<!DOCTYPE html><meta charset="utf-8"><style>{CSS}</style><header><b>{name}</b><span>{claim}</span></header><div class="all">{phones}</div>',
            encoding="utf-8")
