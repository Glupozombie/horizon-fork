#!/usr/bin/env python3
"""Screenshots of the launcher's designs (`launcher/src/designs`) on made-up data.

Builds a demo profile (instances, worlds, servers that answer the status ping, screenshots drawn
here by a small voxel renderer: nothing of Mojang's, nothing of the player's), then opens the
launcher once per design and page on a virtual display and saves what it shows.

    python3 tools/launcher_designs.py --exe ~/horizon-target/debug/horizon-launcher --out shots
    python3 tools/launcher_designs.py --exe ... --out shots --only atlas,prompt --pages home

Needs Xvfb, ImageMagick's `import`, a Vulkan driver (lavapipe will do), numpy and Pillow. The
servers get names under `.example` when /etc/hosts can be written, else loopback addresses.
"""
import argparse
import base64
import concurrent.futures as cf
import gzip
import io
import json
import os
import shutil
import socket
import struct
import subprocess
import threading
import time
from pathlib import Path

import numpy as np
from PIL import Image

DESIGNS = [
    "overhaul", "dock", "workbench", "gazette", "prompt", "shelf",
    "hotbar", "poster", "departures", "journal", "atlas",
    "scrapbook", "scrapbook-dark", "nightfall", "logbook", "skyline",
]
TAG = "nightly-2026-12-20-c666da0"
NOW = time.time()
HOUR, DAY = 3600, 86400

# id, name, hours played, last played, mods
INSTANCES = [
    ("horizon", "Horizon", 212, NOW - 2 * HOUR),
    ("skylands", "Skylands", 86, NOW - 1 * DAY),
    ("redstone-lab", "Redstone Lab", 41, NOW - 3 * DAY),
    ("hardcore", "Hardcore Winter", 19, NOW - 6 * DAY),
    ("shader-test", "Shader Test", 4, NOW - 15 * DAY),
]
# name, game type, last played, size in MB, art seed
WORLDS = [
    ("Copper Harbor", 0, NOW - 2 * HOUR, 48, 3),
    ("The Long Valley", 0, NOW - 26 * HOUR, 31, 8),
    ("Creative Plot", 1, NOW - 2 * DAY, 12, 14),
    ("Frostpeak", 0, NOW - 4 * DAY, 26, 21),
    ("Mushroom Isles", 0, NOW - 9 * DAY, 17, 34),
    ("Archive 2025", 3, NOW - 40 * DAY, 9, 55),
]
# name, host, players, room
SERVERS = [
    ("Harbor SMP", "play.harbor.example", 42, 200),
    ("Block Party", "party.blocks.example", 318, 1000),
    ("Quiet Realm", "quiet.realm.example", 3, 20),
    ("Old Friends", "old.friends.example", None, None),
]


# --- NBT -------------------------------------------------------------------------------------

# Joined servers: address, port, hours ago. The last isn't in the list, as one joined directly.
JOINED = [("play.harbor.example", 25565, 5.2), ("party.blocks.example", 25565, 21),
          ("play.playhorizon.dev", 25565, 52), ("quiet.realm.example", 25565, 98),
          ("mc.lantern.example", 25570, 170)]


def nbt(value):
    """(tag id, payload) of a Python value: dict, list, str, ("l", n) long, ("b", n) byte, int."""
    if isinstance(value, dict):
        out = b""
        for k, v in value.items():
            tid, body = nbt(v)
            out += bytes([tid]) + struct.pack(">H", len(k)) + k.encode() + body
        return 10, out + b"\0"
    if isinstance(value, list):
        items = [nbt(v) for v in value]
        return 9, bytes([items[0][0] if items else 0]) + struct.pack(">i", len(items)) + b"".join(
            b for _, b in items)
    if isinstance(value, str):
        return 8, struct.pack(">H", len(value.encode())) + value.encode()
    if isinstance(value, tuple):
        return (4, struct.pack(">q", value[1])) if value[0] == "l" else (1, struct.pack(">b", value[1]))
    return 3, struct.pack(">i", value)


def nbt_file(root):
    return b"\x0a\x00\x00" + nbt(root)[1]


# --- Pictures: a voxel landscape ---------------------------------------------------------------

def noise(rng, n, cells):
    """Smooth value noise, n by n, that wraps."""
    g = rng.random((cells, cells))
    x = np.arange(n) * cells / n
    i, f = x.astype(int), x % 1
    f = f * f * (3 - 2 * f)
    a, b = g[i % cells], g[(i + 1) % cells]
    rows = a * (1 - f[:, None]) + b * f[:, None]
    p, q = rows[:, i % cells], rows[:, (i + 1) % cells]
    return p * (1 - f) + q * f


SKIES = {
    "day": ((0.42, 0.65, 0.95), (0.78, 0.88, 0.98), (1.0, 0.98, 0.92), (0.5, 0.8, 0.35)),
    "dusk": ((0.23, 0.20, 0.45), (0.98, 0.60, 0.38), (1.0, 0.74, 0.52), (-0.75, 0.28, 0.6)),
    "dawn": ((0.45, 0.55, 0.80), (0.99, 0.82, 0.72), (1.0, 0.88, 0.78), (0.8, 0.35, 0.45)),
    "night": ((0.03, 0.05, 0.13), (0.10, 0.16, 0.30), (0.40, 0.50, 0.78), (0.3, 0.8, -0.5)),
    "snow": ((0.62, 0.70, 0.80), (0.86, 0.90, 0.94), (0.92, 0.95, 1.0), (0.4, 0.8, 0.4)),
}


def landscape(seed, sky="day", snow=False, size=(1280, 720)):
    """A block world seen from a hill: rays walked through a 192-block voxel grid."""
    rng = np.random.default_rng(seed)
    n, top, sea = 192, 72, 22
    h = sum(noise(rng, n, c) * a for c, a in ((3, 1.0), (6, 0.55), (13, 0.24), (29, 0.10)))
    h = (h - h.min()) / (h.max() - h.min())
    height = (8 + 50 * h ** 1.7).astype(int)
    AIR, GRASS, DIRT, STONE, SAND, WATER, LOG, LEAF, SNOW, PLANK, GLOW = range(11)
    vox = np.zeros((n, n, top), np.uint8)
    z = np.arange(top)
    vox[z < height[..., None]] = STONE
    vox[(z < height[..., None]) & (z >= height[..., None] - 3)] = DIRT
    X, Y = np.meshgrid(np.arange(n), np.arange(n), indexing="ij")
    cap = np.where(height <= sea + 1, SAND, np.where(height > 46, SNOW if snow else STONE,
                                                     SNOW if snow else GRASS))
    vox[X, Y, height - 1] = cap
    vox[(vox == AIR) & (z < sea)] = WATER
    # The camera: a high spot looking to the grid's middle.
    ring = (np.hypot(X - n / 2, Y - n / 2) > 62) & (np.hypot(X - n / 2, Y - n / 2) < 80)
    at = np.argwhere(ring & (height > sea + 4) & (height < 40))
    cx, cy = at[rng.integers(len(at))]
    for _ in range(420):
        x, y = rng.integers(4, n - 4, 2)
        g = height[x, y]
        if not sea + 2 < g < 44 or np.hypot(x - cx, y - cy) < 17:
            continue
        t = int(rng.integers(4, 7))
        r = 2
        block = vox[x - r:x + r + 1, y - r:y + r + 1, g + t - 2:g + t]
        block[block == AIR] = LEAF
        block = vox[x - 1:x + 2, y - 1:y + 2, g + t:g + t + 2]
        block[block == AIR] = SNOW if snow else LEAF
        vox[x, y, g:g + t] = LOG
    # A small lit house on dry land ahead of it.
    for f in (0.36, 0.42, 0.3, 0.5, 0.25):
        hx, hy = int(cx + (n / 2 - cx) * f), int(cy + (n / 2 - cy) * f)
        g = height[hx, hy]
        if g > sea + 1:
            vox[hx - 3:hx + 4, hy - 3:hy + 4, g:g + 14] = AIR
            vox[hx - 3:hx + 4, hy - 3:hy + 4, g - 2:g] = STONE
            vox[hx - 3:hx + 4, hy - 3:hy + 4, g:g + 4] = PLANK
            for k in range(4):
                vox[hx - 4 + k:hx + 5 - k, hy - 4:hy + 5, g + 4 + k] = LOG
            for d in (-3, 3):
                vox[hx + d, hy - 1:hy + 2, g + 1:g + 3] = GLOW
                vox[hx - 1:hx + 2, hy + d, g + 1:g + 3] = GLOW
            break
    w, hh = size[0] // 2, size[1] // 2
    eye = np.array([cx + 0.5, cy + 0.5, height[cx, cy] + 9.5])
    fwd = np.array([n / 2 - cx, n / 2 - cy, -13.0])
    fwd /= np.linalg.norm(fwd)
    right = np.cross(fwd, [0, 0, 1.0])
    right /= np.linalg.norm(right)
    up = np.cross(right, fwd)
    u = (np.arange(w) + 0.5) / w * 2 - 1
    v = 1 - (np.arange(hh) + 0.5) / hh * 2
    d = (fwd + right * (u[None, :, None] * 0.80) + up * (v[:, None, None] * 0.45)).reshape(-1, 3)
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    zen, hor, sun, sdir = (np.array(c, float) for c in SKIES[sky])
    sdir = sdir / np.linalg.norm(sdir)
    t = np.clip(d[:, 2] * 2.2 + 0.12, 0, 1)[:, None] ** 0.7
    back = hor * (1 - t) + zen * t
    glow = np.clip(d @ sdir, 0, 1)[:, None]
    back = back + sun * (0.35 * glow ** 12 + (glow > 0.9965) * 0.9)
    color = back.copy()
    # DDA, all rays at once.
    cell = np.tile(np.floor(eye).astype(int), (len(d), 1))
    step = np.sign(d).astype(int)
    safe = np.where(np.abs(d) < 1e-9, 1e-9, d)
    delta = np.abs(1 / safe)
    side = (np.where(step > 0, cell + 1 - eye, eye - cell)) * delta
    live = np.arange(len(d))
    base = np.array([(0, 0, 0), (.42, .64, .27), (.50, .36, .25), (.50, .50, .53), (.86, .80, .60),
                     (.20, .40, .75), (.38, .28, .18), (.24, .46, .18), (.94, .96, 1.0),
                     (.70, .53, .32), (1.0, .82, .42)])
    grain = rng.random((16, 16, 16))
    for _ in range(300):
        if not len(live):
            break
        ax = np.argmin(side[live], axis=1)
        dist = side[live, ax]
        cell[live, ax] += step[live, ax]
        side[live, ax] += delta[live, ax]
        c = cell[live]
        inside = (c[:, 0] >= 0) & (c[:, 0] < n) & (c[:, 1] >= 0) & (c[:, 1] < n) & (c[:, 2] >= 0)
        low = c[:, 2] < top
        kind = np.zeros(len(live), np.uint8)
        ok = inside & low
        kind[ok] = vox[c[ok, 0], c[ok, 1], c[ok, 2]]
        hit = kind > 0
        if hit.any():
            r, k, a, dd = live[hit], kind[hit], ax[hit], dist[hit]
            p = eye + d[r] * dd[:, None]
            nrm = np.zeros((len(r), 3))
            nrm[np.arange(len(r)), a] = -step[r, a]
            tex = np.floor((p - nrm * 0.01) * 8).astype(int) % 16
            g = grain[tex[:, 0], tex[:, 1], tex[:, 2]][:, None]
            col = base[k] * (0.86 + 0.24 * g)
            grass_side = (k == GRASS) & (a != 2) & ((p[:, 2] % 1) < 0.78)
            col[grass_side] = base[DIRT] * (0.86 + 0.24 * g[grass_side])
            face = np.choose(a, [0.74, 0.86, 1.0])[:, None]
            lit = 0.52 + 0.62 * np.clip(nrm @ sdir, 0, 1)[:, None]
            shade = face * lit * (0.55 + 0.45 * sun) * (0.42 if sky == "night" else 1.0)
            out = np.where((k == GLOW)[:, None], base[GLOW] * 1.05, col * shade)
            wet = k == WATER
            out[wet] = out[wet] * 0.45 + (hor * 0.55 + zen * 0.45) * 0.55
            fog = np.clip((dd[:, None] - 45) / 105, 0, 1) ** 1.3
            color[r] = out * (1 - fog) + back[r] * fog
        live = live[~hit & (inside | (c[:, 2] >= top)) & (dist < 190)]
    img = (np.clip(color, 0, 1) ** 0.95 * 255).astype(np.uint8).reshape(hh, w, 3)
    return Image.fromarray(img).resize(size, Image.NEAREST)


SCENES = [
    (3, "dusk", False), (8, "day", False), (14, "dawn", False), (21, "snow", True),
    (34, "day", False), (55, "night", False), (61, "dusk", False), (72, "dawn", False),
    (89, "night", True), (97, "day", False),
]


def tile(kind):
    """A 16 by 16 picture for an instance."""
    rng = np.random.default_rng(len(kind))
    p = np.zeros((16, 16, 3))
    y, x = np.mgrid[0:16, 0:16]
    g = rng.random((16, 16, 1)) * 0.22 + 0.84
    if kind == "skylands":
        p[:] = (.48, .74, .95)
        isle = (y > 7) & (np.abs(x - 7.5) < 7.5 - (y - 8) * 1.1)
        p[isle] = (.52, .40, .30)
        p[(y > 5) & (y < 9) & (np.abs(x - 7.5) < 7)] = (.42, .70, .30)
        p[(y > 1) & (y < 6) & (np.abs(x - 9) < 2.6)] = (.24, .50, .22)
    elif kind == "redstone-lab":
        p[:] = (.30, .30, .33)
        p[(np.abs(x - 7.5) < 1.2) | (np.abs(y - 7.5) < 1.2)] = (.86, .12, .08)
        p[(np.abs(x - 7.5) < 3) & (np.abs(y - 7.5) < 3)] = (1.0, .32, .20)
    elif kind == "hardcore":
        p[:] = (.55, .68, .82)
        p[y > 15 - np.abs(((x + 2) % 11) - 5) * 1.9 + 1] = (.36, .42, .54)
        p[(y > 15 - (5 - np.abs(((x + 3) % 11) - 5)) * 2.6) & (y < 9)] = (.95, .97, 1.0)
        p[y > 12] = (.93, .95, 1.0)
    else:
        p[..., 0], p[..., 1], p[..., 2] = x / 15 * .9, .35 + y / 40, 1 - x / 22
        p[(x + y) % 8 < 2] = (1, .92, .6)
    return Image.fromarray((np.clip(p * g, 0, 1) * 255).astype(np.uint8)).resize((128, 128), Image.NEAREST)


# --- The profile -------------------------------------------------------------------------------

def picture(art, seed):
    """A server's picture as servers.dat keeps it."""
    out = io.BytesIO()
    Image.open(art / f"{seed}.png").crop((280, 0, 1000, 720)).resize((64, 64)).save(out, "PNG")
    return base64.b64encode(out.getvalue()).decode()


def make_profile(root: Path, art: Path):
    shutil.rmtree(root, ignore_errors=True)
    launcher, game = root / "launcher", root / "game"
    version = launcher / "versions" / TAG
    prepared = version / ".local/horizon-client/26.4.1"
    prepared.mkdir(parents=True)
    (version / ".installed").touch()
    (version / "research-lock.json").write_text('{"minecraft":{"version":"26.4.1"}}')
    (prepared / "horizon-resources.json").write_text("{}")
    game.mkdir(parents=True)
    (game / "telemetry").mkdir()
    (game / "telemetry/consent.json").write_text(json.dumps({"version": 99, "answered": int(NOW)}))
    (launcher / "settings.json").write_text(json.dumps({
        "welcomed": True, "owner_notice_seen": True, "selected": TAG,
        "instance_versions_migrated": True, "install_new_versions": False,
    }))
    uuid = "5f8eb73b25be4c5aa50fd27d65e30ca0"
    (launcher / "accounts.json").write_text(json.dumps({
        "accounts": [{"uuid": uuid, "name": "wren_builds"}], "selected": uuid}))
    metas = {}
    for i, (key, name, hours, last) in enumerate(INSTANCES):
        home = game if key == "horizon" else game / "instances" / key
        metas[key] = {"name": name, "version": TAG, "played_secs": hours * HOUR + 900,
                      "last_played": int(last)}
        (home / "saves").mkdir(parents=True, exist_ok=True)
        if key != "horizon":
            tile(key).save(home / "icon.png")
        for j, (world, mode, when, size, seed) in enumerate(WORLDS if i == 0 else WORLDS[i:i + 2]):
            path = home / "saves" / world
            path.mkdir()
            (path / "level.dat").write_bytes(gzip.compress(nbt_file({"Data": {
                "LevelName": world, "GameType": mode, "LastPlayed": ("l", int(when * 1000)),
                "Version": {"Name": "26.3" if j < 4 else "26.2", "Id": 4700}}})))
            Image.open(art / f"{seed}.png").crop((280, 0, 1000, 720)).resize((64, 64)).save(path / "icon.png")
            with open(path / "region.bin", "wb") as f:
                f.truncate(size << 20)
        shots = home / "screenshots"
        shots.mkdir()
        for j, (seed, *_) in enumerate(SCENES if i == 0 else SCENES[i:i + 3]):
            when = NOW - 2.4 * HOUR - j * 0.62 * DAY
            file = shots / (time.strftime("%Y-%m-%d_%H.%M.%S", time.localtime(when)) + ".png")
            shutil.copy(art / f"{seed}.png", file)
            os.utime(file, (when, when))
        (home / "servers.dat").write_bytes(nbt_file({"servers": [
            {"name": n, "ip": ip, "hidden": ("b", 0)} | ({"icon": picture(art, seed)} if seed else {})
            for (n, ip, *_), seed in zip(SERVERS, (34, 21, None, None))]}))
        # The game's logs, which say when a server was joined.
        logs = home / "logs"
        logs.mkdir()
        for n, (address, port, ago) in enumerate(JOINED if i == 0 else JOINED[i - 1:i + 1], 1):
            when = time.localtime(NOW - ago * HOUR)
            line = time.strftime("[%H:%M:%S]", when) + f" [Server Connector #1/INFO]: Connecting to {address}, {port}\n"
            (logs / f"{time.strftime('%Y-%m-%d', when)}-{n}.log.gz").write_bytes(gzip.compress(line.encode()))
        packs = home / "resourcepacks"
        packs.mkdir()
        for pack in ("Faithful Meadow", "Quiet Interface", "Low Fire"):
            (packs / pack).mkdir()
            (packs / pack / "pack.mcmeta").write_text(json.dumps(
                {"pack": {"pack_format": 84, "description": "A demo pack"}}))
    (launcher / "instances.json").write_text(json.dumps({"instances": metas}))


def status_server(address, players, room):
    """Answers the game's status ping with how many play."""
    def varint(n):
        out = b""
        while True:
            out += bytes([n & 127 | (128 if n > 127 else 0)])
            n >>= 7
            if not n:
                return out
    text = json.dumps({"version": {"name": "26.3", "protocol": 800},
                       "players": {"online": players, "max": room}, "description": "A demo server"}).encode()
    body = b"\0" + varint(len(text)) + text
    s = socket.socket()
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind((address, 25565))
    s.listen()

    def serve():
        while True:
            c, _ = s.accept()
            try:
                c.settimeout(2)
                c.recv(1024)
                c.sendall(varint(len(body)) + body)
                time.sleep(0.05)
                c.recv(1024)
            except OSError:
                pass
            c.close()
    threading.Thread(target=serve, daemon=True).start()


def shoot(exe, root, out, design, page, size, display, wait):
    env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "DISPLAY")}
    scratch = root.parent / f"run-{design}-{page}"
    shutil.rmtree(scratch, ignore_errors=True)
    shutil.copytree(root, scratch, symlinks=True)
    env.update({
        "DISPLAY": f":{display}", "HORIZON_HOME": str(scratch / "game"),
        "HORIZON_LAUNCHER_HOME": str(scratch / "launcher"),
        "HORIZON_LAUNCHER_TRASH": str(scratch / "trash"), "HORIZON_LAUNCHER_DESKTOP": str(scratch / "desk"),
        "HORIZON_LAUNCHER_CLIPBOARD": str(scratch / "clip"), "XDG_DATA_HOME": str(scratch / "data"),
        "XDG_CONFIG_HOME": str(scratch / "config"), "HORIZON_LAUNCHER_NO_SELF_UPDATE": "1",
        "HORIZON_NO_AUDIO": "1", "HORIZON_TELEMETRY_URL": "off", "HORIZON_LAUNCHER_PREVIEW_OWNER": "1",
        "HORIZON_LAUNCHER_SIZE": f"{size[0]}x{size[1]}", "HORIZON_LAUNCHER_DESIGN": design,
        "HORIZON_LAUNCHER_PAGE": page,
    })
    screen = subprocess.Popen(["Xvfb", f":{display}", "-screen", "0", f"{size[0]}x{size[1]}x24"],
                              stderr=subprocess.DEVNULL)
    time.sleep(1)
    log = open(out / f"{design}-{page}.log", "w")
    app = subprocess.Popen([exe], env=env, stdout=log, stderr=log)
    # No window manager here: at the corner, with the pointer out of the way.
    time.sleep(3)
    subprocess.run("xdotool search --onlyvisible --name . windowmove 0 0; "
                   f"xdotool mousemove {size[0] - 1} {size[1] // 2 + 60}", shell=True, env=env, check=False,
                   stdout=log, stderr=log)
    time.sleep(wait - 3)
    file = out / f"{design}-{page}.png"
    alive = app.poll() is None
    if alive:
        subprocess.run(["import", "-window", "root", str(file)], env=env, check=False)
    app.kill()
    app.wait()
    screen.terminate()
    shutil.rmtree(scratch, ignore_errors=True)
    return f"{design}-{page}: {'ok' if alive and file.exists() else 'DIED, see its log'}"


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--exe", required=True)
    p.add_argument("--out", required=True, type=Path)
    p.add_argument("--work", type=Path, default=Path.home() / "launcher-designs")
    p.add_argument("--only", default=",".join(DESIGNS))
    p.add_argument("--pages", default="home,worlds,mods")
    p.add_argument("--size", default="1280x800")
    p.add_argument("--wait", type=float, default=14)
    p.add_argument("--jobs", type=int, default=5)
    a = p.parse_args()
    a.out.mkdir(parents=True, exist_ok=True)
    art = a.work / "art"
    art.mkdir(parents=True, exist_ok=True)
    todo = [s for s in SCENES if not (art / f"{s[0]}.png").exists()]
    with cf.ProcessPoolExecutor() as pool:
        for (seed, *_), picture in zip(todo, pool.map(landscape, *zip(*todo)) if todo else []):
            picture.save(art / f"{seed}.png")
    hosts = "".join(f"127.0.0.{i + 2} {host}\n" for i, (_, host, *_) in enumerate(SERVERS))
    if SERVERS[0][1] not in Path("/etc/hosts").read_text():
        subprocess.run(["sudo", "-n", "tee", "-a", "/etc/hosts"], input=hosts.encode(),
                       stdout=subprocess.DEVNULL, check=False)
    for i, (_, _, players, room) in enumerate(SERVERS):
        if players is not None:
            status_server(f"127.0.0.{i + 2}", players, room)
    profile = a.work / "profile"
    make_profile(profile, art)
    size = tuple(int(n) for n in a.size.split("x"))
    jobs = [(d, page) for d in a.only.split(",") for page in a.pages.split(",")]
    with cf.ThreadPoolExecutor(a.jobs) as pool:
        for line in pool.map(lambda j: shoot(os.path.expanduser(a.exe), profile, a.out, *j[1], size,
                                             90 + j[0], a.wait), enumerate(jobs)):
            print(line, flush=True)


if __name__ == "__main__":
    main()
