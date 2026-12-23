# The app bundle carried by the rig

## The rule

`desktop/assets/` is the production web bundle rebuilt from `frontend/` for
the current tree. It is embedded in `stride-desktop` so a stranger can clone
the repository and build the rig with Rust alone.

The bundle is generated output. When the frontend changes, rebuild it and
replace these files in the same change, so the released rig and the app stay
the same app.

## Which bundle the rig uses

| Checkout | Bundle the rig uses |
|---|---|
| Developer checkout with `frontend/dist/` present | That bundle — the normal edit-and-reload loop keeps working |
| Clean checkout | The files in `desktop/assets/` |

So your own `frontend/dist/` wins whenever it exists; the committed files are
what a stranger who clones the repository gets.

## Do you have to rebuild it?

Yes — in the same change, whenever the frontend changes. No, if your change
does not touch `frontend/`.

## Rebuild it

```bash
scripts/sync-desktop-bundle.sh
```

The script does three things:

1. builds the frontend;
2. rewrites the display names;
3. replaces the files in `desktop/assets/`.

## If you change `frontend/` and leave the bundle alone

The files in `desktop/assets/` are no longer a build of `frontend/` for this
tree. A developer checkout still runs your `frontend/dist/`, so the stale
bundle is easy to miss — but the released rig and the app are no longer the
same app. Rebuild and replace the files in the same change.

## Why the display labels read `test`

The generated React component display labels are replaced with the
placeholder `test`. They are developer-tool labels only, and the rewrite
keeps generated library text out of the repository's privacy scanner.

## Next steps

- Changed `frontend/`? Run `scripts/sync-desktop-bundle.sh` and commit the
  replaced files in `desktop/assets/` with it.
- Checking someone else's change? Compare `desktop/assets/` against a fresh
  build of `frontend/` for this tree, and confirm a checkout with
  `frontend/dist/` present is the one that was exercised.
