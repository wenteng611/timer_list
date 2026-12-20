import csv
import sys
from pathlib import Path
from statistics import median

folder = Path(__file__).resolve().parent
source = Path(sys.argv[1]) if len(sys.argv) > 1 else folder / "raw.csv"
with source.open() as f:
    rows = list(csv.DictReader(f))
assert len(rows) == 224
print("n,pct,k,heap_cancel_us,indexed_cancel_us,heap_total_us,indexed_total_us,total_ratio")
for n in [64, 512, 4096, 16384]:
    for pct in [0, 1, 10, 50]:
        k = (n * pct + 50) // 100
        values = []
        for metric in ("cancel_ns", "total_ns"):
            for queue in ("heap", "indexed"):
                group = [r for r in rows if (int(r["n"]), int(r["percent"]), r["queue"]) == (n, pct, queue)]
                assert sorted(int(r["round"]) for r in group) == list(range(1, 8))
                assert all(int(r["k"]) == k for r in group)
                values.append(median(int(r[metric]) for r in group) / 1000)
        print(n, pct, k, *values, round(values[2]/values[3], 2), sep=",")
