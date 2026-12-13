# No network

2026-12-13, installed release build (`/Applications/Out loud.app`, v0.1.0), macOS 27.2.

The app was started under a kernel sandbox profile that denies every network
operation:

```sh
sandbox-exec -p '(version 1)(allow default)(deny network*)' \
  "/Applications/Out loud.app/Contents/MacOS/out-loud"
```

Results:

- **Read this** spoke the sample paragraph: first word at 227 ms (Kokoro Heart,
  audio device opened cold), logged as generation 1 in `timings.jsonl`.
- The unified log recorded no sandbox `deny` events for `out-loud`, so the app
  never attempted a connection.
- `lsof -i` on the app process: no sockets. Its WebKit networking helper
  (pid started with the app at 17:51:27): 0 sockets.
- The engine on its own, `bench latency` for Swift F4 under the same profile,
  produced normal timings (p50 111 ms over 5 runs).
