"""The three changes of `variants.py`, made by the folds themselves.

    python3 -I scripts/built.py REFERENCE_DIR OUT_DIR VOICE
"""
import os
import runpy
import subprocess
import sys
import tempfile

import numpy as np

here = os.path.dirname(os.path.abspath(__file__))
c = runpy.run_path(os.path.join(here, "compare.py"))
v = runpy.run_path(os.path.join(here, "variants.py"))


def render(tmp, rate, length, controls, areas, nature):
    """The folds' source and the sound at the lips."""
    path, out = os.path.join(tmp, "in"), os.path.join(tmp, "out")
    np.asarray(controls, "<f8").tofile(path)
    shape = "-"
    if areas is not None:
        shape = os.path.join(tmp, "areas")
        np.asarray(areas, "<f8").tofile(shape)
    subprocess.run([os.path.join(c["ROOT"], "target/release/examples/follow"), "folds", str(rate), str(length), path, out, shape, *map(str, nature)], check=True)
    return np.fromfile(out + ".source", "<f8"), np.fromfile(out + ".lips", "<f8")


def main():
    reference, out, voice = sys.argv[1:]
    name, length, note = c["VOICES"][voice]
    x, rate = c["load"](os.path.join(reference, name))
    x = x / np.abs(x).max() * 0.7
    start, n, target = c["steady"](x, rate, note)
    hop = rate // 100
    frames = n // hop
    n = frames * hop
    real = x[start:start + n]
    loud = c["levels"](real, hop, frames)
    lungs = np.clip(8 * (loud / np.median(loud)) ** 0.7, 5, 14)
    a = c["mouths"](real, rate, frames)
    f0 = float(np.median(target))
    mouth = lambda s: c["through"](s[:n], a, hop)
    pitch = lambda s: c["pitch"](s, rate, len(s) // 2, f0) or f0
    theirs = c["inverse"](real, a, hop)
    real_jitter, real_shimmer = v["cycles"](real, rate, f0)
    want_jitter, want_shimmer = min(real_jitter, 0.015), min(real_shimmer, 0.06)

    with tempfile.TemporaryDirectory() as tmp:
        wanted = c["resonances"](real, rate)
        areas, _ = c["follow"](tmp, "fit", rate, length, wanted)
        takes = {"0-real": real}
        for where, shape in [("their-mouth", None), ("our-tube", areas)]:
            tension = c["sing"](tmp, rate, length, target, lungs, hop, shape)[5]
            controls = np.c_[tension, lungs].ravel()
            make = lambda *nature: render(tmp, rate, length, controls, shape, nature)
            plain, plain_lips = make(0, 0, 0, 0)
            heard = (lambda s, lips: mouth(s)) if shape is None else (lambda s, lips: lips[:n])
            # The softening that brings the source's brightness nearest to theirs.
            want = v["brightness"](theirs, rate, pitch(theirs))
            cut = min([0, 8000, 5000, 3500, 2500, 1800, 1200, 800, 500],
                      key=lambda hz: abs(v["brightness"](make(0, 0, 0, hz)[0][:n], rate, pitch(plain[:n])) - want))
            # Jitter and shimmer: scaled until the sound's cycles differ as much as theirs do.
            jitter, shimmer = 0.004, 0.04
            for _ in range(5):
                got_jitter, got_shimmer = v["cycles"](heard(*make(0, jitter, shimmer, cut)), rate, f0)
                jitter = float(np.clip(jitter * (want_jitter / max(got_jitter, 1e-5)) ** 0.6, 0, 0.03))
                shimmer = float(np.clip(shimmer * (want_shimmer / max(got_shimmer, 1e-5)) ** 0.6, 0, 0.2))
            # Breath: 15 dB under the voice, as in the variants.
            still = heard(*make(0, 0, 0, cut))
            breath = 0.1
            for _ in range(3):
                noise = heard(*make(breath, 0, 0, cut)) - still
                breath = float(min(breath * 10 ** (-15 / 20) * np.sqrt(np.mean(still ** 2) / np.mean(noise ** 2)), 3))
            all_three = make(breath, jitter, shimmer, cut)
            got_jitter, got_shimmer = v["cycles"](heard(*all_three), rate, f0)
            print(f"{voice} {where}: breath {breath:.2f}, jitter {jitter:.4f}, shimmer {shimmer:.3f}, soft {cut} Hz; "
                  f"cycles differ {100 * got_jitter:.2f}% / {100 * got_shimmer:.1f}% (theirs {100 * want_jitter:.2f}% / {100 * want_shimmer:.1f}%)")
            takes[f"{where}-before"] = heard(plain, plain_lips)
            takes[f"{where}-built-in"] = heard(*all_three)

    takes = {k: (y if k == "0-real" else c["matched"](y, real, hop)) for k, y in takes.items()}
    os.makedirs(out, exist_ok=True)
    gain = 0.9 / max(np.abs(y).max() for y in takes.values())
    fade = np.minimum(1, np.minimum(np.arange(n), np.arange(n)[::-1]) / (0.02 * rate))
    joined = []
    for label in ["0-real", "their-mouth-before", "their-mouth-built-in", "our-tube-before", "our-tube-built-in"]:
        y = takes[label][:n] * fade * gain
        c["save"](os.path.join(out, f"{voice}-{label}.wav"), y, rate)
        joined += [y, np.zeros(int(0.7 * rate))]
    c["save"](os.path.join(out, f"{voice}-all.wav"), np.concatenate(joined), rate)


if __name__ == "__main__":
    main()
