"""Optional ten-second XDamage probe. No monitoring process during playback."""
import ctypes as c
import json
import os
import select
import socket
import time
from pathlib import Path

import sys


def on_error(kind, value, trace):
    print('Statistik tidak tersedia. Periksa apakah wallpaper masih berjalan.', file=sys.stderr)


sys.excepthook = on_error
ipc = socket.socket(socket.AF_UNIX)
ipc.settimeout(2)
ipc.connect(os.environ['XDG_RUNTIME_DIR'] + '/mintlive.sock')
stream = ipc.makefile('rb')


def get(name):
    ipc.sendall(json.dumps({'command': ['get_property', name]}).encode() + b'\n')
    for line in stream:
        reply = json.loads(line)
        if 'error' in reply:
            return reply.get('data')
    raise SystemExit('Pemutar berhenti.')


def proc(pid):
    fields = Path(f'/proc/{pid}/stat').read_text().rsplit(')', 1)[1].split()
    return int(fields[1]), int(fields[11]) + int(fields[12]), int(fields[21])


player = get('pid')
owner = proc(player)[0]


def sample():
    _, a, b = proc(player)
    _, d, e = proc(owner)
    return (a + d) / os.sysconf('SC_CLK_TCK'), (b + e) * os.sysconf('SC_PAGE_SIZE') / 2**20


print(f"Video {get('width')}×{get('height')} • {get('container-fps')} FPS • "
      f"{get('video-codec')} • HW {get('hwdec-current')} • {get('current-vo')}")
if get('pause'):
    raise SystemExit('Video dijeda. Perkecil terminal atau lanjutkan pemutaran.')
# Software X11 can emit multiple damage events per frame.
gpu = get('current-vo') == 'gpu'
if gpu:
    x = c.CDLL('libX11.so.6')
    damage = c.CDLL('libXdamage.so.1')
    x.XOpenDisplay.restype = c.c_void_p
    display = c.c_void_p(x.XOpenDisplay(None))
    base, err = c.c_int(), c.c_int()
    if not display or not damage.XDamageQueryExtension(display, c.byref(base), c.byref(err)):
        raise SystemExit('XDamage tidak tersedia.')
    children = c.POINTER(c.c_ulong)()
    root, parent, count = c.c_ulong(), c.c_ulong(), c.c_uint()
    x.XQueryTree(display, c.c_ulong(int(get('wid'))), c.byref(root), c.byref(parent),
                 c.byref(children), c.byref(count))
    if not count.value:
        raise SystemExit('Jendela video belum tersedia.')
    target = damage.XDamageCreate(display, c.c_ulong(children[count.value - 1]), 3)
    x.XFree(children)
    fd = x.XConnectionNumber(display)
    event = (c.c_long * 24)()
print('Mengukur pembaruan jendela selama 10 detik…', flush=True)
drops = get('frame-drop-count') or 0
cpu, _ = sample()
start = time.monotonic()
bins = [0] * 10
if not gpu:
    time.sleep(10)
else:
    while True:
        remaining = 10 - (time.monotonic() - start)
        if remaining <= 0:
            break
        if not x.XPending(display) and not select.select([fd], [], [], remaining)[0]:
            break
        x.XNextEvent(display, c.byref(event))
        if c.c_int(event[0]).value == base.value:
            damage.XDamageSubtract(display, target, 0, 0)
            x.XFlush(display)
            bins[min(9, int(time.monotonic() - start))] += 1
elapsed = time.monotonic() - start
end, rss = sample()
lost = (get('frame-drop-count') or 0) - drops
if gpu:
    print('Pembaruan X11 per detik', *bins)
    print(f"Rata-rata {sum(bins)/elapsed:.1f}/s (perkiraan, bukan FPS panel)")
else:
    print("Pengukuran pembaruan tidak tersedia untuk driver X11 perangkat lunak.")
print(f"Drop mpv {lost if lost >= 0 else 'penghitung direset'}"
      f" • CPU {(end-cpu)*100/elapsed:.1f}% (100% = 1 inti logis) • RSS {rss:.0f} MiB")
