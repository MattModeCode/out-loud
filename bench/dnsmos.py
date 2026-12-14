import sys, glob, os, json, collections, librosa, numpy as np
from speechmos import dnsmos
by = collections.defaultdict(list)
for p in sorted(glob.glob(os.path.join(sys.argv[1], "*.wav"))):
    y, _ = librosa.load(p, sr=16000)
    peak = float(np.abs(y).max()); y = np.clip(y, -1, 1)
    r = dnsmos.run(y, 16000, return_df=False)
    voice = os.path.basename(p).rsplit("-", 1)[0].replace("_", ":", 1)
    by[voice].append((r["ovrl_mos"], r["p808_mos"], peak))
for v, rows in by.items():
    a = np.array(rows)
    print(json.dumps({"voice": v, "clips": len(rows), "dnsmos_ovrl": round(float(a[:,0].mean()), 3), "dnsmos_p808": round(float(a[:,1].mean()), 3), "max_peak": round(float(a[:,2].max()), 3)}))
