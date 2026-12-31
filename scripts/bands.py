"""Sets the five singers' held notes beside the recordings, band by band.

    python3 -I scripts/bands.py BORROWED SUNG

BORROWED is what `scripts/borrow.py` wrote and SUNG what `examples/sing.rs` wrote. Each row is the
share of the power in each band, in dB, so that how loud a file is makes no difference.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from borrow import VOICES, load  # noqa: E402

EDGES = [0, 500, 1000, 1500, 2500, 3500, 5000, 8000, 12000]


def bands(path):
    x, rate = load(path)
    x = x[rate // 2:int(3.3 * rate)]  # past the start of the note, before its end
    size = 4096
    power = sum(np.abs(np.fft.rfft(x[i:i + size] * np.hanning(size))) ** 2
                for i in range(0, len(x) - size, size // 2))
    f = np.fft.rfftfreq(size, 1 / rate)
    share = np.array([power[(f >= a) & (f < b)].sum() for a, b in zip(EDGES, EDGES[1:])])
    return 10 * np.log10(share / share.sum() + 1e-12)


def main():
    borrowed, sung = sys.argv[1:]
    print(f"{'from, Hz':22}" + "".join(f"{e:>7}" for e in EDGES[:-1]))
    for voice in VOICES:
        for label, path in [("recording", os.path.join(borrowed, f"{voice}-recording.wav")),
                            ("their source", os.path.join(borrowed, f"{voice}-fitted.wav")),
                            ("ours", os.path.join(sung, f"{voice}.wav"))]:
            print(f"{voice:9}{label:13}" + "".join(f"{v:7.1f}" for v in bands(path)))


if __name__ == "__main__":
    main()
