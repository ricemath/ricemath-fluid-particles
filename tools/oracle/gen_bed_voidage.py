"""Generate independent values for Wen-Yu voidage and fluidized bed balances."""
import argparse
import datetime as dt
from importlib import import_module
from pathlib import Path
import numpy as np

mp = import_module("mpmath")
ROOT = Path(__file__).resolve().parents[2]


def evaluate(name, values, module):
    p = values[0]
    if name.endswith("inertial"):
        return (1.75 * mp.mpf("0.0408") / p) ** (mp.mpf(1) / 3)
    if name.endswith("viscous"):
        return mp.findroot(lambda e: 150 * (1-e) * mp.mpf("0.0408") - 2 * mp.mpf("33.7") * p*p*e**3, (mp.mpf("0.3"), mp.mpf("0.9")))
    if name == "fluidized_bed_pressure_drop":
        h, e, rp, rf, g = values
        return h * (1-e) * (rp-rf) * g
    h, e0, e = values
    return h * (1-e0)/(1-e)


def generate(date, single):
    dtype = np.float32 if single else np.float64
    eps = float(np.finfo(dtype).eps)
    functions = ["wen_yu_voidage_inertial", "wen_yu_voidage_viscous", "fluidized_bed_pressure_drop", "bed_height_at_voidage"]
    rows = []
    with mp.workdps(70):
        for name in functions:
            cases = [[p] for p in (0.2, 0.35, 0.5, 0.7, 0.85, 1.0, 0.99)] if name.startswith("wen_yu") else ([[1, e, 2650, 1000, 9.80665] for e in (0.2, 0.4, 0.6, 0.75, 0.9, 0.99)] if name.startswith("fluidized") else [[2, e, v] for e, v in ((0.4, 0.4), (0.4, 0.6), (0.6, 0.8), (0.2, 0.5), (0.8, 0.9), (0.3, 0.95))])
            for raw in cases:
                vals = [float(dtype(x)) for x in raw]
                oracle = float(evaluate(name, vals, None))
                factor = 16
                rows.append(f"{name}\t" + "\t".join(map(repr, vals)) + f"\t{oracle!r}\t{factor}")
    suffix = "_f32" if single else ""
    header = ["# Generator: tools/oracle/gen_bed_voidage.py version 1", f"# mpmath {mp.__version__}; numpy {np.__version__}; date {date}; O70 digits", "# Bound: |y-o| <= k eps max(|o|, 1)", "# function\targs...\to\tk"]
    (ROOT / "tests/data" / f"bed_voidage{suffix}.tsv").write_text("\n".join(header + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    d = str(parser.parse_args().date)
    generate(d, False)
    generate(d, True)
