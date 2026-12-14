# Overlay frames and idle CPU

2026-12-13, installed release build, 60 Hz built-in display.

## Overlay frame times

The overlay records the interval between animation frames while it reads and
writes p50/p95/p99/max per read to `frames.jsonl` when `OUTLOUD_BENCH=1`. Raw
data: [overlay-frames.jsonl](overlay-frames.jsonl).

Every read recorded on this Mac is in the file: 34 reads, 7,486 frames,
from debug builds, the first release build and the redesigned release build
(the last line).

| | Reads | p99 | Longest frame |
|---|---|---|---|
| All reads | 34 | 18 ms in every read | 826 ms |
| Reads with no frame over 18 ms | 30 | 18 ms | 18 ms |
| Reads with a frame over 18 ms | 4 | 18 ms | 20, 21, 34 and 826 ms |
| Redesigned player, sample passage | 1 (327 frames) | 18 ms | 18 ms |

WebKit rounds `performance.now()` to whole milliseconds, so a perfect 60 Hz
frame (16.7 ms) records as 17. The p99 target of 16.7 ms cannot be read more
finely than that, and every read's p99 is 18 ms. Four reads had at least one frame
over 18 ms; the file keeps only each read's longest frame. The 826 ms stall
was on a debug build and its cause was not traced. No read on a release build
went over 34 ms.

## Idle CPU

CPU time used by the app and its WebKit helper processes over 60 seconds, from
`ps` before and after.

| State | CPU time in 60 s | Share of one core |
|---|---|---|
| Menu bar only (the normal idle state), first build | 0.01 s | 0.02% |
| Menu bar only, redesigned build | 0.01 s | 0.02% |
| Main window open, nothing playing | 0.09 s | 0.15% |

The window row is the redesigned build (the first design's animated orb cost 12% with the window open;
the current window only animates while it reads).
