# Stride screenshots and demo

## What you are looking at

These are screenshots and a 53-second screen tour of the Stride 2.0.0 app,
captured at desktop width (1600 px) and compact phone width (390 px). Each
capture carries a **FICTIONAL DEMO DATA** banner. They are not mock-ups, and
they are not anyone's personal history.

**Every number is invented.** The app is running in its synthetic fixture
mode, not on a personal database. The fixture set holds **7 runs** (one in
February and six in May 2026), **30 nights** from 14 April to 13 May 2026, a
plan for 11–17 May 2026, one zone model, one race and one threshold.
Distances, times, names, notes, heart rate, HRV, resting heart rate and sleep
observations were generated for the demo. No personal database, FIT file,
Garmin credential, Garmin account or browser profile supplied them.

**These captures do not prove phone acceptance.** The desktop and phone app
share the same React UI, but browser captures do not establish physical-phone
acceptance.

## Short video

[Watch or download the 53-second screen tour](https://github.com/caprion/stride/releases/download/v2.0.0/stride-desktop-demo.mp4).

It shows Today, the run calendar, the run film (pace, heart rate, route and
splits), Body, Progress, My running, Plan week, The whole plan, Settings and
the same Today screen at compact width. There is no audio.

The [dataset and chapter metadata](https://github.com/caprion/stride/releases/download/v2.0.0/demo-info.json)
records the capture period, duration and synthetic-data boundaries.

[![A run film with fictional data and the synthetic route](https://github.com/caprion/stride/releases/download/v2.0.0/stride-run.png)](https://github.com/caprion/stride/releases/download/v2.0.0/stride-desktop-demo.mp4)

## Screens

Select an image to open its full-size release asset.

| Today | Saved runs |
|---|---|
| ![Today with invented weekly activity, latest run and last night](https://github.com/caprion/stride/releases/download/v2.0.0/stride-today.png) | ![Calendar and saved runs](https://github.com/caprion/stride/releases/download/v2.0.0/stride-runs.png) |

| Run film | Body |
|---|---|
| ![A run played back: pace, heart rate, route and splits](https://github.com/caprion/stride/releases/download/v2.0.0/stride-run.png) | ![Sleep, HRV and resting heart rate against your usual](https://github.com/caprion/stride/releases/download/v2.0.0/stride-body.png) |

| Progress | My running |
|---|---|
| ![Saved activity history, training load and weeks](https://github.com/caprion/stride/releases/download/v2.0.0/stride-progress.png) | ![The athlete profile: shape, months, schedule, habit and goals](https://github.com/caprion/stride/releases/download/v2.0.0/stride-profile.png) |

| Plan week | The whole plan |
|---|---|
| ![Plan week: sessions planned, done and not done](https://github.com/caprion/stride/releases/download/v2.0.0/stride-plan.png) | ![The whole plan: every week of the block in one answer](https://github.com/caprion/stride/releases/download/v2.0.0/stride-plan-block.png) |

| Settings | Compact Today |
|---|---|
| ![Data and connection, training preferences, import and about](https://github.com/caprion/stride/releases/download/v2.0.0/stride-settings.png) | <img src="https://github.com/caprion/stride/releases/download/v2.0.0/stride-mobile.png" alt="The same Today screen at a compact width" width="260"> |

## Where the route comes from

The route is an invented loop around the repository's synthetic anchor at
`-35.0, -140.0` (the South Pacific). It is not a recorded run.

These captures show the local GPS outline and make no map tile requests. If
you open **Street map** in the app, it loads OpenStreetMap tiles and discloses
the viewed area to OpenStreetMap. Map imagery is credited to
[OpenStreetMap contributors](https://www.openstreetmap.org/copyright).

## Where the files live

The images, video and metadata are assets on the
[v2.0.0 GitHub release](https://github.com/caprion/stride/releases/tag/v2.0.0),
not binary files in Git. They document the 2.0.0 build; refreshing media does
not replace the signed APK. The capture script is `frontend/scripts/media.mjs`.
The original wireframes remain [historical design material](../plan.html).

## Next steps

- Watch the [53-second video](https://github.com/caprion/stride/releases/download/v2.0.0/stride-desktop-demo.mp4) for the whole app in one pass.
- Read [demo-info.json](https://github.com/caprion/stride/releases/download/v2.0.0/demo-info.json) for the capture period, duration and synthetic-data boundaries.
- Open any screenshot above for its full-size release asset.
- Read the [OpenStreetMap attribution](https://www.openstreetmap.org/copyright) if you reuse map imagery.
