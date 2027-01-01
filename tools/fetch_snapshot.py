"""Download the newest snapshot of a VIZ node over its snapshot protocol.

Usage: fetch_snapshot.py <host> <port> [out-dir]    without out-dir only prints what the peer has
"""

import socket, struct, sys, hashlib, time
def rx(s, n):
    b = bytearray()
    while len(b) < n:
        c = s.recv(min(1 << 20, n - len(b)))
        if not c: raise EOFError(f"closed after {len(b)}/{n}")
        b += c
    return bytes(b)
def msg(s, limit):
    size, typ = struct.unpack("<II", rx(s, 8))
    if size > limit: raise ValueError(f"message too large: {size}")
    return typ, rx(s, size)
def send(s, typ, payload=b""):
    s.sendall(struct.pack("<II", len(payload), typ) + payload)
def info(host, port):
    s = socket.create_connection((host, port), timeout=30)
    s.settimeout(120)
    send(s, 1)
    typ, p = msg(s, 256 * 1024)
    if typ != 2: raise RuntimeError(f"type {typ} payload {p.hex()}")
    num, = struct.unpack_from("<I", p, 0)
    size, = struct.unpack_from("<Q", p, 56)
    return s, num, p[4:24].hex(), p[24:56].hex(), size
def varint(b, i):
    v = sh = 0
    while True:
        c = b[i]; i += 1
        v |= (c & 0x7f) << sh; sh += 7
        if c < 0x80: return v, i
host, port = sys.argv[1], int(sys.argv[2])
s, num, bid, chk, size = info(host, port)
print("info", num, bid, chk, size, flush=True)
if len(sys.argv) < 4: sys.exit()
if size > 2 << 30: sys.exit("too large")
h = hashlib.sha256(); off = 0; t = time.time()
path = f"{sys.argv[3]}/snapshot-block-{num}.vizjson"
with open(path, "wb") as f:
    while off < size:
        send(s, 3, struct.pack("<IQI", num, off, 1 << 20))
        typ, p = msg(s, 64 << 20)
        if typ != 4: raise RuntimeError(f"type {typ}")
        n, i = varint(p, 8)
        d = p[i:i + n]; f.write(d); h.update(d); off += len(d)
        if p[i + n] or not d: break
print("done", path, off, h.hexdigest() == chk, round(time.time() - t, 1))
