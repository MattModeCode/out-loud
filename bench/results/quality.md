# Voice quality

2026-12-13. Every voice rendered the 20 sentences in `bench/sentences.txt`
(`bench render`, 500 clips), scored offline with Microsoft's DNSMOS
(`speechmos` 0.0.1, ONNX models bundled in the package) by
[`bench/dnsmos.py`](../dnsmos.py). Scores are means over the 20 clips.

UTMOS, the planned metric, was not run: its weights load through `torch.hub`
from GitHub, which was not allowed on this machine. DNSMOS P.808 predicts the
same 1 to 5 listener rating, but from a different model, so the numbers are not
interchangeable with UTMOS.

| Voice | DNSMOS P.808 | DNSMOS overall |
|---|---|---|
| Bella | 3.85 | 3.22 |
| Heart | 4.03 | 3.39 |
| Kore | 3.95 | 3.32 |
| Nicole | 3.71 | 2.25 |
| Nova | 3.83 | 3.34 |
| Sarah | 4.03 | 3.39 |
| Echo | 3.88 | 3.29 |
| Fenrir | 4.07 | 3.36 |
| Michael | 4.03 | 3.29 |
| Puck | 4.22 | 3.25 |
| Emma | 3.92 | 3.35 |
| Isabella | 3.85 | 3.33 |
| Fable | 4.03 | 3.31 |
| George | 3.94 | 3.27 |
| Lewis | 3.87 | 3.19 |
| Swift F1 | 3.85 | 3.33 |
| Swift F2 | 3.77 | 3.30 |
| Swift F3 | 3.96 | 3.33 |
| Swift F4 | 3.85 | 3.23 |
| Swift F5 | 4.02 | 3.29 |
| Swift M1 | 3.94 | 3.30 |
| Swift M2 | 3.99 | 3.36 |
| Swift M3 | 3.95 | 3.41 |
| Swift M4 | 4.00 | 3.33 |
| Swift M5 | 4.08 | 3.39 |

24 of 25 voices score 3.77 or higher on P.808. Nicole, a deliberately breathy
close-mic voice, scores 3.71, and her overall score (2.25) is low because DNSMOS
reads the breath as background noise.
