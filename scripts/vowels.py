"""Gives each singer the other vowels: moves their "a" resonances by the ratios between vowels
(the table in `src/tract.rs`, from Peterson and Barney), fits a shape to each and prints them for
`examples/shared/singers.rs`. These are derived, not measured from the singers.

    cargo build --release --example through
    python3 -I scripts/vowels.py
"""
import os
import re
import subprocess
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The first three resonances of each vowel, in Hz.
TABLE = {"a": (730, 1090, 2440), "e": (530, 1840, 2480), "i": (270, 2290, 3010), "o": (570, 840, 2410), "u": (300, 870, 2240)}
# How narrow a place may get, in cm². "u" pinched as far as the fit allows sounded synthetic.
NARROWEST = {"u": 0.8}
# Tube length in cm, the held note in Hz and the resonances of "a" that `borrow.py` uses.
SINGERS = {
    "soprano": (14.5, 698.5, (721, 1384, 2871, 3466)),
    "alto": (15.5, 261.6, (650, 1064, 2657, 3636)),
    "tenor": (17.0, 261.6, (553, 972, 2487, 3332)),
    "baritone": (17.5, 130.8, (511, 996, 2706, 3293)),
    "bass": (18.5, 130.8, (577, 974, 2184, 2719)),
}


def main():
    with tempfile.TemporaryDirectory() as tmp:
        silent, out = os.path.join(tmp, "in"), os.path.join(tmp, "out")
        with open(silent, "wb") as f:
            f.write(bytes(8))
        for voice, (length, note, a) in SINGERS.items():
            print(f'    // {voice}', flush=True)
            # ANCHOR: derive
            for vowel, to in TABLE.items():
                f1, f2, f3 = (hz * v / ah for hz, v, ah in zip(a, to, TABLE["a"]))
                f4 = a[3]
                # A singer does not let the pitch pass the first resonance, and two cannot cross.
                f3 = min(f3, 0.92 * f4)
                wanted = [max(f1, note), min(f2, 0.85 * f3), f3, f4]
                if vowel == "a":
                    wanted = list(a)
                # ANCHOR_END: derive
                said = subprocess.check_output([os.path.join(ROOT, "target/release/examples/through"), "48000", str(length), silent, out, *map(str, wanted)], text=True, env=os.environ | {"NARROWEST": str(NARROWEST.get(vowel, 0.2))})
                areas, got = re.findall(r"\[(.*?)\]", said)
                off = max(abs(float(g) / w - 1) for g, w in zip(got.split(","), wanted))
                print(f"    [{areas}], // {vowel}: wanted {[round(w) for w in wanted]}, off by up to {100 * off:.0f}%", flush=True)


if __name__ == "__main__":
    main()
