# Voice quality

2026-12-13. Heart rendered the 20 sentences in `bench/sentences.txt`
(`bench render`, 20 clips), scored offline with Microsoft's DNSMOS
(`speechmos` 0.0.1, ONNX models bundled in the package) by
[`bench/dnsmos.py`](../dnsmos.py). Scores are means over the 20 clips.

UTMOS, the planned metric, was not run: its weights load through `torch.hub`
from GitHub, which was not allowed on this machine. DNSMOS P.808 predicts the
same 1 to 5 listener rating, but from a different model, so the numbers are not
interchangeable with UTMOS.

| Voice | DNSMOS P.808 | DNSMOS overall |
|---|---|---|
| Heart | 4.03 | 3.39 |
