"""Plays each singer's own source through the tract's tube, to hear what our source lacks.

    cargo build --release --example through
    python3 -I scripts/borrow.py REFERENCE_DIR OUT_DIR

The mouth is taken out of a held note by linear prediction; what is left goes through our tube.
Writes VOICE-ah.wav through the tract's "ah", VOICE-fitted.wav through a tube fitted to the
singer's resonances and, to compare, the same stretch as VOICE-recording.wav.
"""
import os
import subprocess
import sys
import tempfile
import wave

import numpy as np

# File, the length of tube in cm to suit the voice (assumed, not measured), and the note to take.
VOICES = {
    "soprano": ("soprano-a-straight.wav", 14.5, 523.25),
    "alto": ("alto-a4.wav", 15.5, 263.0),
    "tenor": ("tenor-c4.wav", 17.0, 261.63),
    "baritone": ("baritone-a-straight.wav", 17.5, 130.81),
    "bass": ("bass-a-straight.wav", 18.5, 130.81),
}
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def load(path):
    data = open(path, "rb").read()
    at = 12
    while at + 8 <= len(data):
        tag, n = data[at:at + 4], int.from_bytes(data[at + 4:at + 8], "little")
        if tag == b"fmt ":
            fmt = data[at + 8:at + 8 + n]
        if tag == b"data":
            body = data[at + 8:at + 8 + n]
        at += 8 + n + (n & 1)
    ch, rate = int.from_bytes(fmt[2:4], "little"), int.from_bytes(fmt[4:8], "little")
    bits = int.from_bytes(fmt[14:16], "little")
    if bits == 32:  # floating point
        x = np.frombuffer(body, "<f4").astype(float)
    elif bits == 16:
        x = np.frombuffer(body, "<i2") / 32768
    elif bits == 24:
        u = np.frombuffer(body, np.uint8).reshape(-1, 3).astype(np.int32)
        x = ((u[:, 0] << 8 | u[:, 1] << 16 | u[:, 2] << 24) >> 8) / 2**23
    else:
        raise SystemExit(f"{path}: {bits} bits")
    return x.reshape(-1, ch)[:, 0].astype(float), rate


def save(path, x, rate):
    with wave.open(path, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes((np.clip(x, -1, 1) * 32767).astype("<i2").tobytes())


def pitch(x, rate, at, near=None):
    """YIN at sample `at`: the frequency, or 0. `near` narrows the search to an octave."""
    low, high = (near * 0.7, near * 1.4) if near else (70.0, 1000.0)
    size = int(rate * max(3 / low if near else 0.03, 0.012))
    longest = int(rate / low) + 2
    start = max(at - (size + longest) // 2, 0)
    f = x[start:start + size + longest]
    if len(f) < size + longest:
        return 0.0
    d = np.array([np.sum((f[:size] - f[k:k + size]) ** 2) for k in range(1, longest)])
    d = d * np.arange(1, longest) / np.maximum(np.cumsum(d), 1e-30)
    first = max(int(rate / high) - 1, 1)
    under = np.where(d[first:] < 0.25)[0]
    if not len(under):
        return 0.0
    k = under[0] + first
    while k + 1 < len(d) and d[k + 1] < d[k]:
        k += 1
    if 0 < k < len(d) - 1:
        bend = d[k - 1] - 2 * d[k] + d[k + 1]
        shift = 0.5 * (d[k - 1] - d[k + 1]) / bend if bend else 0.0
    else:
        shift = 0.0
    return rate / (k + 1 + shift)


def levels(x, hop, n):
    return np.array([np.sqrt(np.mean(x[max(i * hop - hop, 0):i * hop + 2 * hop] ** 2)) for i in range(n)])


def steady(x, rate, note, seconds=4.0):
    """The longest stretch on `note`, in Hz, and its pitch every 10 ms."""
    hop = rate // 100
    f = np.array([pitch(x, rate, i * hop) for i in range(len(x) // hop)])
    loud = levels(x, hop, len(f))
    good = (f > 0) & (loud > 0.08 * np.percentile(loud, 90))  # low notes can be quiet
    runs = []
    i = 0
    while i < len(f):
        if not good[i]:
            i += 1
            continue
        j, mid = i, f[i]
        while j < len(f) and good[j] and abs(12 * np.log2(f[j] / mid)) < 1.2 and j - i < int(seconds * 100):
            mid = 0.95 * mid + 0.05 * f[j]
            j += 1
        runs.append((i, j))
        i = j if j > i else i + 1
    near_note = [r for r in runs if abs(12 * np.log2(np.median(f[r[0]:r[1]]) / note)) < 1]
    if not near_note:
        raise SystemExit(f"no held note near {note} Hz")
    best = max(near_note, key=lambda r: r[1] - r[0])
    i, j = best
    near = np.median(f[i:j])
    fine = np.array([pitch(x, rate, k * hop, near) for k in range(i, j)])
    fine[fine == 0] = near
    return i * hop, (j - i) * hop, fine


def lpc(frame, order):
    r = np.array([frame[:len(frame) - k] @ frame[k:] for k in range(order + 1)])
    if r[0] <= 0:
        return np.r_[1.0, np.zeros(order)]
    r[0] *= 1 + 1e-6
    a = np.r_[1.0, np.zeros(order)]
    err = r[0]
    for m in range(1, order + 1):
        k = -(a[:m] @ r[m:0:-1]) / err
        a[1:m + 1] += k * a[:m][::-1]
        err *= 1 - k * k
    return a


def mouths(x, rate, n):
    """The mouth's filter every 10 ms, fitted to the pre-emphasised sound."""
    hop, size, order = rate // 100, int(0.03 * rate), rate // 1000 + 4
    bright = np.r_[x[0], x[1:] - 0.97 * x[:-1]]
    out = []
    for i in range(n):
        start = min(max(i * hop - size // 2, 0), len(x) - size)
        out.append(lpc(bright[start:start + size] * np.hanning(size), order))
    return out


def inverse(x, a, hop):
    order = len(a[0]) - 1
    past = np.r_[np.zeros(order), x]
    return np.array([a[min(n // hop, len(a) - 1)] @ past[n:n + order + 1][::-1] for n in range(len(x))])


def resonances(x, rate):
    """Up to four resonances of the held note: the sharp poles of one filter fitted to all of it."""
    size, order = int(0.03 * rate), rate // 1000 + 4
    bright = np.r_[x[0], x[1:] - 0.97 * x[:-1]]
    r = 0
    for start in range(0, len(x) - size, rate // 100):
        f = bright[start:start + size] * np.hanning(size)
        r = r + np.array([f[:size - k] @ f[k:] for k in range(order + 1)])
    a = np.r_[1.0, np.zeros(order)]
    err = r[0]
    for m in range(1, order + 1):
        k = -(a[:m] @ r[m:0:-1]) / err
        a[1:m + 1] += k * a[:m][::-1]
        err *= 1 - k * k
    poles = [z for z in np.roots(a) if z.imag > 0]
    found = sorted((np.angle(z) * rate / (2 * np.pi), -np.log(abs(z)) * rate / np.pi) for z in poles)
    return [f for f, width in found if 200 < f < 5000 and width < 500][:4]


# Where the measured resonances are not to be trusted, others picked by matching: of those tried,
# they bring the tube's spectrum nearest to the recording's. The measurement misses the alto's
# lowest. At the soprano's pitch the harmonics are too far apart to place her lowest.
CHOSEN = {"alto": [650.0, 1064.0, 2657.0, 3636.0], "soprano": [700.0, 1523.0, 3196.0, 3748.0]}


def main():
    reference, out = sys.argv[1:]
    os.makedirs(out, exist_ok=True)
    for voice, (name, length, note) in VOICES.items():
        x, rate = load(os.path.join(reference, name))
        x = x / np.abs(x).max() * 0.7
        start, n, _ = steady(x, rate, note)
        hop = rate // 100
        real = x[start:start + n // hop * hop]
        source = inverse(real, mouths(real, rate, len(real) // hop), hop)
        with tempfile.TemporaryDirectory() as tmp:
            into, back = os.path.join(tmp, "in"), os.path.join(tmp, "out")
            source.astype("<f8").tofile(into)
            command = [os.path.join(ROOT, "target/release/examples/through"), str(rate), str(length), into, back]
            wanted = CHOSEN.get(voice) or resonances(real, rate)
            print(f"{voice}: {len(real) / rate:.1f} s, resonances " + " ".join(f"{f:.0f}" for f in wanted) + " Hz", flush=True)
            takes = {"-recording": real}
            for label, more in [("-ah", []), ("-fitted", [str(f) for f in wanted])]:
                subprocess.run(command + more, check=True)
                takes[label] = np.fromfile(back, "<f8")
        fade = np.minimum(1, np.minimum(np.arange(len(real)), np.arange(len(real))[::-1]) / (0.02 * rate))
        # All equally loud.
        level = {k: y / np.sqrt(np.mean(y**2)) for k, y in takes.items()}
        gain = 0.9 / max(np.abs(y).max() for y in level.values())
        for label, y in level.items():
            save(os.path.join(out, f"{voice}{label}.wav"), y * fade * gain, rate)


if __name__ == "__main__":
    main()
