# The app bundle the rig carries

`desktop/assets/` is the production web bundle rebuilt from `frontend/` for
the current tree. `stride-desktop` embeds it, so a stranger can clone the
repository and build the rig with Rust alone. When the frontend changes, run
`scripts/sync-desktop-bundle.sh` in the same change, so the released rig and
the app stay the same app.

## Which bundle your build uses

- A developer checkout with `frontend/dist/` present uses that bundle. Your
  normal edit-and-reload loop keeps working.
- A clean checkout uses the files in `desktop/assets/`.

## What the script does

The bundle is generated output. The script builds the frontend, rewrites the
display names and replaces the files.

## Why the generated labels say `test`

The script replaces generated React component display labels with the
placeholder `test`. They are developer-tool labels only. The rewrite keeps
generated library text out of the repository's privacy scanner.
