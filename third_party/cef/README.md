# CEF binary slot

Chromium Embedded Framework **is not vendored** in git. Place the platform distribution here:

```
third_party/cef/
  RELEASES
  libcef.so   # or libcef.dll / Chromium Embedded Framework.framework
  ...
```

Verify: `node scripts/verify-cef.mjs` or `LERTIVAINT_CEF_ROOT=... cargo test -p lertiva-bridge`.

Download: https://cef-builds.spotifycdn.com/index.html
