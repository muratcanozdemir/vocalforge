"""Sets each real voice beside three versions that borrow from it.

    python3 -I scripts/compare.py REFERENCE_DIR OUT_DIR VOICE

1. its pitch and loudness drive our folds and tube
2. its source (what is left after taking its mouth out) goes through our tube
3. our folds, doing as in 1, go through its mouth
4. as 1, with the tube's eight areas fitted to its resonances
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
    "alto": ("alto-a4.wav", 15.5, 440.0),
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


def through(source, a, hop):
    order = len(a[0]) - 1
    y = np.zeros(len(source) + order)
    for n, s in enumerate(source):
        c = a[min(n // hop, len(a) - 1)]
        y[n + order] = s - c[1:] @ y[n:n + order][::-1]
    return y[order:]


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


def follow(tmp, what, rate, length, data, areas=None):
    path, out = os.path.join(tmp, "in"), os.path.join(tmp, "out")
    np.asarray(data, "<f8").tofile(path)
    command = [os.path.join(ROOT, "target/release/examples/follow"), what, str(rate), str(length), path, out]
    if areas is not None:
        np.asarray(areas, "<f8").tofile(os.path.join(tmp, "areas"))
        command.append(os.path.join(tmp, "areas"))
    subprocess.run(command, check=True)
    if what == "fit":
        return np.fromfile(out + ".areas", "<f8"), np.fromfile(out + ".found", "<f8")
    lips = np.fromfile(out + ".lips", "<f8")
    flow = np.fromfile(out + ".flow", "<f8") if what == "folds" else None
    return lips, flow


def matched(y, like, hop):
    """`y` as loud as `like`, every 10 ms."""
    y = y - np.mean(y)
    n = len(like) // hop
    gain = levels(like, hop, n) / np.maximum(levels(y, hop, n), 1e-12)
    return y[:n * hop] * np.interp(np.arange(n * hop) / hop, np.arange(n) + 0.5, gain)


def harmonics(x, rate, f0):
    """Level in dB of each harmonic of `f0` up to 8 kHz, about their mean."""
    size = 4096
    power = sum(np.abs(np.fft.rfft(x[i:i + size] * np.hanning(size), 4 * size)) ** 2 for i in range(0, len(x) - size, size // 2))
    f = np.fft.rfftfreq(4 * size, 1 / rate)
    db = []
    for k in range(1, int(8000 / f0) + 1):
        db.append(10 * np.log10(power[(f > (k - 0.5) * f0) & (f < (k + 0.5) * f0)].max() + 1e-20))
    db = np.array(db)
    return db - db.mean()


def sing(tmp, rate, length, target, lungs, hop, areas=None):
    """Sets the folds' tension until they sing `target`, and gives the best try."""
    frames = len(target)
    n = frames * hop
    tension = np.clip(target / 146, 0.4, 7)
    best = None
    for _ in range(6):
        lips, flow = follow(tmp, "folds", rate, length, np.c_[tension, lungs].ravel(), areas)
        got = np.array([pitch(flow, rate, i * hop, target[i]) for i in range(frames)])
        found = got > 0
        off = np.median(np.abs(1200 * np.log2(got[found] / target[found]))) if found.any() else np.inf
        score = (-round(found.mean(), 1), off)
        if best is None or score < best[0]:
            best = (score, lips, flow, found.mean(), off, tension.copy())
        tension[found] *= (target[found] / got[found]) ** 0.8
        tension = np.clip(tension, 0.4, 7)
    return best


def main():
    reference, out, voice = sys.argv[1:]
    name, length, note = VOICES[voice]
    x, rate = load(os.path.join(reference, name))
    x = x / np.abs(x).max() * 0.7
    start, n, target = steady(x, rate, note)
    real = x[start:start + n]
    hop = rate // 100
    frames = n // hop
    loud = levels(real, hop, frames)
    lungs = np.clip(8 * (loud / np.median(loud)) ** 0.7, 5, 14)
    a = mouths(real, rate, frames)
    with tempfile.TemporaryDirectory() as tmp:
        _, lips, flow, voiced, off, tension = sing(tmp, rate, length, target, lungs, hop)
        wanted = resonances(real, rate)
        areas, got = follow(tmp, "fit", rate, length, wanted)
        _, fitted, _, fit_voiced, fit_off, _ = sing(tmp, rate, length, target, lungs, hop, areas)
        source = inverse(real, a, hop)
        theirs, _ = follow(tmp, "tube", rate, length, source)
    ours = np.r_[0.0, np.diff(flow)]
    takes = {
        "0-real": real[:frames * hop],
        "1-movements": matched(lips[:n], real, hop),
        "2-their-source": matched(theirs[:n], real, hop),
        "3-their-mouth": matched(through(ours[:n], a, hop), real, hop),
        "4-fitted-tube": matched(fitted[:n], real, hop),
    }
    os.makedirs(out, exist_ok=True)
    fade = np.minimum(1, np.minimum(np.arange(frames * hop), np.arange(frames * hop)[::-1]) / (0.02 * rate))
    joined = []
    # One gain for the whole set, so that the takes stay as loud as each other.
    gain = 0.9 / max(np.abs(y).max() for y in takes.values())
    for label, y in takes.items():
        y = y * fade * gain
        save(os.path.join(out, f"{voice}-{label}.wav"), y, rate)
        joined += [y, np.zeros(int(0.7 * rate))]
    save(os.path.join(out, f"{voice}-all.wav"), np.concatenate(joined), rate)

    rebuilt = through(source, a, hop)
    print(f"{voice}: {n / rate:.1f} s from {start / rate:.1f} s, {np.median(target):.0f} Hz, tube {length} cm")
    print(f"  pipeline check, their source through their mouth: error {np.abs(rebuilt - real).max():.1e}")
    print(f"  model: oscillates in {100 * voiced:.0f}% of frames, pitch off by {off:.0f} cents (median), tension {np.median(tension):.2f}")
    print("  resonances, theirs " + " ".join(f"{f:.0f}" for f in wanted) + " Hz, fitted tube " + " ".join(f"{f:.0f}" for f in got[:len(wanted)]))
    print("  fitted areas " + " ".join(f"{v:.1f}" for v in areas) + f" cm2; folds oscillate in {100 * fit_voiced:.0f}%, pitch off by {fit_off:.0f} cents")
    want = harmonics(takes["0-real"], rate, np.median(target))
    for label, y in list(takes.items())[1:]:
        # Each at its own pitch, so that a wrong note is not also counted as a wrong colour.
        own = np.median([f for f in (pitch(y, rate, i * hop, np.median(target)) for i in range(0, frames, 5)) if f] or [np.median(target)])
        got = harmonics(y, rate, own)
        n_h = min(len(got), len(want))
        diff = got[:n_h] - want[:n_h]
        print(f"  {label:<16} harmonics off by {np.sqrt(np.mean((diff - diff.mean()) ** 2)):.1f} dB")


if __name__ == "__main__":
    main()
