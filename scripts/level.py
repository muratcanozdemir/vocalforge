"""Makes every WAV in the given folders equally loud, as heard.

    python3 -I scripts/level.py DIR...

Loudness is the power after A-weighting, over the parts that are not silent. The files are
rewritten in place.
"""
import glob
import os
import sys
import wave

import numpy as np


# ANCHOR: heard
def heard(x, rate):
    """`x` as the ear weighs its frequencies (the A curve)."""
    f2 = np.fft.rfftfreq(len(x), 1 / rate) ** 2
    a = 12194**2 * f2**2 / ((f2 + 20.6**2) * (f2 + 12194**2) * np.sqrt((f2 + 107.7**2) * (f2 + 737.9**2)))
    return np.fft.irfft(np.fft.rfft(x) * a, len(x))


def loudness(x, rate):
    y, hop = heard(x, rate), rate // 10
    power = np.array([np.mean(y[i:i + hop] ** 2) for i in range(0, len(y) - hop + 1, hop)])
    return np.sqrt(power[power > 0.01 * power.max()].mean())
# ANCHOR_END: heard


def main():
    files = {}
    for path in [p for d in sys.argv[1:] for p in sorted(glob.glob(os.path.join(d, "*.wav")))]:
        with wave.open(path) as w:
            rate = w.getframerate()
            files[path] = np.frombuffer(w.readframes(w.getnframes()), "<i2") / 32768, rate
    # The loudest that lets no file clip.
    target = min(0.9 * loudness(x, rate) / np.abs(x).max() for x, rate in files.values())
    for path, (x, rate) in files.items():
        y = x * target / loudness(x, rate)
        with wave.open(path, "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(rate)
            w.writeframes(np.round(y * 32767).astype("<i2").tobytes())


if __name__ == "__main__":
    main()
