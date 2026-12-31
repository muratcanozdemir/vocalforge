"""Mixes each piece that `examples/pieces.rs` wrote, every singer equally loud as heard.

    python3 -I scripts/mix.py DIR

Each folder DIR/PIECE of single voices becomes DIR/PIECE.wav.
"""
import glob
import os
import runpy
import sys
import wave

import numpy as np

level = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), "level.py"))


def main():
    for folder in sorted(p for p in glob.glob(os.path.join(sys.argv[1], "*")) if os.path.isdir(p)):
        # ANCHOR: mix
        total = 0
        for path in sorted(glob.glob(os.path.join(folder, "*.wav"))):
            with wave.open(path) as w:
                rate = w.getframerate()
                x = np.frombuffer(w.readframes(w.getnframes()), "<i2") / 32768
            total = total + x / level["loudness"](x, rate)
        total = total * 0.9 / np.abs(total).max()
        # ANCHOR_END: mix
        with wave.open(folder + ".wav", "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(rate)
            w.writeframes(np.round(total * 32767).astype("<i2").tobytes())
        print(f"{os.path.basename(folder)}: {len(total) / rate:.0f} s")


if __name__ == "__main__":
    main()
