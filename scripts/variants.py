"""Changes one thing at a time in our folds' source, played through the singer's mouth.

    python3 -I scripts/variants.py REFERENCE_DIR OUT_DIR VOICE

Each amount is set from the recording: breath until as much lies between the harmonics, the
irregularity until cycles differ as much, the softening until the source is as bright.
"""
import os
import runpy
import sys
import tempfile

import numpy as np

c = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), "compare.py"))


def between(x, rate, f0):
    """Share of the power from 1 to 5 kHz that lies between the harmonics."""
    size = 4096
    power = sum(np.abs(np.fft.rfft(x[i:i + size] * np.hanning(size))) ** 2 for i in range(0, len(x) - size, size // 2))
    f = np.fft.rfftfreq(size, 1 / rate)
    band = (f > 1000) & (f < 5000)
    gap = np.abs(f / f0 - np.round(f / f0)) > 0.3
    return power[band & gap].sum() / power[band].sum()


def cycles(x, rate, f0):
    """Change from one cycle to the next, of the period and of the peak, by matching each cycle
    with the one before."""
    k = int(rate / f0 / 4) | 1
    low = np.convolve(x, np.hanning(k) / np.hanning(k).sum(), "same")
    period = rate / f0
    at, periods, peaks = int(period), [], []
    while at + int(2.3 * period) < len(low):
        ref = low[at:at + int(period)]
        lags = np.arange(int(0.93 * period), int(1.07 * period) + 2)
        like = np.array([np.corrcoef(ref, low[at + j:at + j + len(ref)])[0, 1] for j in lags])
        i = int(np.clip(np.argmax(like), 1, len(like) - 2))
        bend = like[i - 1] - 2 * like[i] + like[i + 1]
        periods.append(lags[i] + (0.5 * (like[i - 1] - like[i + 1]) / bend if bend else 0))
        peaks.append(np.abs(x[at:at + int(period)]).max())
        at += int(lags[i])
    change = lambda v: np.median(np.abs(np.diff(v))) / np.mean(v)
    return change(np.array(periods)), change(np.array(peaks))


def uneven(source, rate, f0, jitter, shimmer, seed=1):
    """Each cycle a little longer or shorter and stronger or weaker than it was."""
    rng = np.random.default_rng(seed)
    period = rate / f0
    edges = np.arange(0, len(source) + 2 * period, period)
    lengths = period * (1 + jitter * rng.standard_normal(len(edges) - 1))
    out_edges = np.r_[0, np.cumsum(lengths)]
    n = np.arange(len(source))
    warped = np.interp(np.interp(n, out_edges, edges), n, source)
    gain = 1 + shimmer * rng.standard_normal(len(edges))
    return warped * np.interp(n, out_edges, gain)


def breathy(source, flow, amount, seed=2):
    """Noise that comes and goes with the flow through the folds."""
    noise = np.random.default_rng(seed).standard_normal(len(source))
    gate = np.clip(flow, 0, None) / max(flow.max(), 1e-9)
    return source + amount * np.sqrt(np.mean(source ** 2)) * np.r_[0, np.diff(noise)] * (0.2 + gate)


def softened(source, rate, hz):
    """A gentle low-pass, 6 dB an octave."""
    if hz is None:
        return source
    take, held = 1 - np.exp(-2 * np.pi * hz / rate), 0.0
    out = np.empty_like(source)
    for i, s in enumerate(source):
        held += take * (s - held)
        out[i] = held
    return out


def brightness(source, rate, f0):
    db = c["harmonics"](source, rate, f0)
    return db[int(1000 / f0):int(6000 / f0)].mean() - db[:int(1000 / f0)].mean()


def main():
    reference, out, voice = sys.argv[1:]
    name, length, note = c["VOICES"][voice]
    x, rate = c["load"](os.path.join(reference, name))
    x = x / np.abs(x).max() * 0.7
    start, n, target = c["steady"](x, rate, note)
    hop = rate // 100
    frames = n // hop
    real = x[start:start + frames * hop]
    loud = c["levels"](real, hop, frames)
    lungs = np.clip(8 * (loud / np.median(loud)) ** 0.7, 5, 14)
    a = c["mouths"](real, rate, frames)
    f0 = float(np.median(target))
    with tempfile.TemporaryDirectory() as tmp:
        flow = c["sing"](tmp, rate, length, target, lungs, hop)[2][:frames * hop]
    ours = np.r_[0.0, np.diff(flow)]
    theirs = c["inverse"](real, a, hop)
    mouth = lambda s: c["through"](s, a, hop)
    pitch = lambda s: c["pitch"](s, rate, len(s) // 2, f0) or f0

    # Softening: the cut-off that brings the source's brightness nearest to theirs.
    want = brightness(theirs, rate, pitch(theirs))
    cuts = [None, 8000, 5000, 3500, 2500, 1800, 1200, 800, 500]
    cut = min(cuts, key=lambda hz: abs(brightness(softened(ours, rate, hz), rate, pitch(ours)) - want))
    # Irregularity: as much as brings the cycles' change up to the recording's, within what a
    # healthy voice has.
    real_jitter, real_shimmer = cycles(real, rate, f0)
    jitter, shimmer = min(real_jitter, 0.015), min(real_shimmer, 0.06)
    # Breath: the level that leaves as much between the harmonics as the recording has.
    gap = between(real, rate, pitch(real))
    amounts = [0.0, 0.02, 0.05, 0.1, 0.18, 0.3, 0.5, 0.8, 1.2]
    heard = lambda v: between(mouth(breathy(ours, flow, v)), rate, pitch(ours))
    amount = min(amounts, key=lambda v: abs(np.log(heard(v) / gap)))

    everything = softened(ours, rate, cut)
    everything = breathy(uneven(everything, rate, f0, jitter, shimmer), uneven(flow, rate, f0, jitter, 0), amount)
    takes = {
        "0-real": real,
        "1-as-before": mouth(ours),
        "2-breath": mouth(breathy(ours, flow, amount)),
        "3-uneven": mouth(uneven(ours, rate, f0, jitter, shimmer)),
        "4-softer": mouth(softened(ours, rate, cut)),
        "5-all-three": mouth(everything),
    }
    takes = {k: (v if k == "0-real" else c["matched"](v, real, hop)) for k, v in takes.items()}
    os.makedirs(out, exist_ok=True)
    gain = 0.9 / max(np.abs(y).max() for y in takes.values())
    fade = np.minimum(1, np.minimum(np.arange(len(real)), np.arange(len(real))[::-1]) / (0.02 * rate))
    joined = []
    for label, y in takes.items():
        y = y[:len(real)] * fade * gain
        c["save"](os.path.join(out, f"{voice}-{label}.wav"), y, rate)
        joined += [y, np.zeros(int(0.7 * rate))]
    c["save"](os.path.join(out, f"{voice}-all.wav"), np.concatenate(joined), rate)
    print(f"{voice}: breath {amount} (between harmonics, theirs {gap:.3f}, without {heard(0):.3f}, with {heard(amount):.3f}); "
          f"uneven: period {100 * jitter:.2f}% peak {100 * shimmer:.1f}% (measured {100 * real_jitter:.2f}%, {100 * real_shimmer:.1f}%); "
          f"softer: {cut} Hz")


if __name__ == "__main__":
    main()
