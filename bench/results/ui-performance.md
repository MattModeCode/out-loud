# Overlay frames and idle CPU

2026-12-13, installed release build, 60 Hz built-in display.

## Overlay frame times

The overlay records the interval between animation frames while it reads and
writes p50/p95/p99/max per read to `frames.jsonl` when `OUTLOUD_BENCH=1`. Raw
data: [overlay-frames.jsonl](overlay-frames.jsonl).

| Read | Frames | p50 | p95 | p99 | Max |
|---|---|---|---|---|---|
| Sample paragraph, network denied | 443 | 17 ms | 18 ms | 18 ms | 18 ms |
| Redesigned player, sample passage | 327 | 17 ms | 18 ms | 18 ms | 18 ms |
| Short reads (4 runs) | 94–98 | 17 ms | 17–18 ms | 18 ms | 18 ms |

WebKit rounds `performance.now()` to whole milliseconds, so a perfect 60 Hz
frame (16.7 ms) records as 17. A dropped frame would record as 33 or more; none
did. The target of p99 at or under 16.7 ms cannot be read more finely than this
timer allows; the evidence is that no frame missed its vsync.

## Idle CPU

CPU time used by the app and its WebKit helper processes over 60 seconds, from
`ps` before and after.

| State | CPU time in 60 s | Share of one core |
|---|---|---|
| Menu bar only (the normal idle state) | 0.01 s | 0.02% |
| Main window open, nothing playing | 0.09 s | 0.15% |

The menu bar row was measured on the first design, the window row on the
current one (the first design's animated orb cost 12% with the window open;
the current window only animates while it reads).
