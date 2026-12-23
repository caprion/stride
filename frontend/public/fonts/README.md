# Inter — the app's own copy

The app is set in **Inter**, and the repository carries its own copy of the
font. Nothing is fetched from a CDN: the desktop app is a self-hosted
program and the phone is a webview, and both must draw the same face with
no network at all. The font files are shipped in the repository, copied
into the bundle by the build, and loaded by the app's own CSS.

## Which files are here

Five weights, one file each, in the Web Open Font Format:

| File | Weight |
|------|--------|
| `Inter-Regular.woff2` | 400 |
| `Inter-Medium.woff2` | 500 |
| `Inter-SemiBold.woff2` | 600 |
| `Inter-Bold.woff2` | 700 |
| `Inter-ExtraBold.woff2` | 800 |

## How they are loaded

`frontend/src/index.css` declares them with `@font-face`. The build copies
them into the bundle, so the desktop binary and the phone's webview both
get them from the bundle they already carry.

## Where they came from

The official [Inter](https://github.com/rsms/inter) release, version 4.1
(`Inter-4.1.zip`, the `web/` directory). Two things were done to it:

- **Subset** to Latin, Latin-Extended and the Greek delta the app writes.
  The subsetting changed nothing but the glyphs that were never used.
- **Renamed** so that all five weights are one family.

## The licence

Inter is licensed under the **SIL Open Font License, Version 1.1**. The
licence is in `OFL.txt`, beside these files, and it applies to them.

## What to check

- The font is not referenced from a CDN anywhere; both surfaces load it
  from the bundle.
- All five `.woff2` files are still declared in `frontend/src/index.css`
  and still copied into the bundle by the build.
- `OFL.txt` is still beside the font files.
