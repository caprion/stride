# Stride 0.12.0-rc.3

## Should you update? (read this first)

This is a **signed Android testing pre-release**. It does **not** replace the stable
release — **stable remains v0.11.0** — and it does not publish a PWA.

If you are on v0.11.0 and want the stable app, this build is not that. If you are
already testing the rc line, rc.3 is the next step: it addresses the desktop/mobile
interaction gaps found after rc.2.

## Is it safe to install?

**What is unchanged:** the build retains the existing app identity and signing
certificate. There is no database reset, no storage migration, and no change to
your Garmin credentials.

**What you do first:** back up important history before upgrading.

**What you must not do:** do not uninstall the existing app to work around an
upgrade error. Uninstalling removes local history.

## What will look different on the screens you use every day

The layouts use the same compact Azure/amber design and shared navigation, so
this is not a visual redesign — the gaps are in how screens behave.

**Today**
- The named latest run and weekly running history now come before wellness on
  compact screens.
- Each weekday opens its saved runs.
- Body and Plan have direct entry points, including when no plan has been imported.

**Runs**
- Compact rows, real local route previews, and a monthly calendar.
- Inclusive date filters now search **stored history**, not just loaded pages.
- Text search is still explicitly scoped to **loaded results**.
- FIT import stays available in a disclosure, and successful imports refresh
  cached screens.

**Run detail**
- Uses the activity's actual name, opens splits and elevation, and keeps the
  selected history window when you return.
- Splits show core-rendered pace.
- Heart-rate time bars now disclose that their bands use **that run's maximum**,
  not personal training zones.
- Sleep follows run analysis and notes.

**Body**
- Shares date selection through its URL.
- Offers seven clickable dates with previous/next week navigation.
- Links to runs on that date.
- Changing dates preserves the chosen history window.

**Progress**
- Restores the wide two-column layout.
- Shows selected-period distance, moving time, sessions and weeks with saved activity.
- Weekly bars and a week selector open the corresponding stored history.

**Compare**
- Restores desktop columns, aligns its metric table, and renders visible chart
  lines after compact A/B switches.
- Both runs can be explored by heart rate or pace.
- Links back to runs retain the selected history window.

**Data & connection**
- Separates storage, training preferences, import and About.
- Desktop backup opens the working host-owned backup/restore tools.
- Desktop connection and backup pages use the shared Azure styling.
- Native passphrase handling and document delivery stay in the Android host.

**Desktop bundle**
- The checked-in desktop bundle is refreshed too, so a clean Rust-only desktop
  build does not fall back to the older screens.

## Can you trust what the app shows about your training?

This release deliberately does **not** claim more than it knows.

- No new readiness score or matched-effort fitness claim is introduced.
- Zero saved runs is **not** proof of a rest day or complete Garmin coverage.
- Missing wellness observations remain missing.
- Historical import is still bounded and resumable; this release does **not**
  establish that the entire requested history has arrived.

**Route previews and tiles**
- Feed route previews use at most **64 points**, decoded locally from saved FIT files.
- The detailed route remains separately bounded.
- Local outlines make no tile requests.
- The optional Street map action retains its external-tile disclosure and local fallback.

## What has not been checked on a phone yet — watch for these

The shared UI was checked against local desktop history at desktop and compact
widths, including linked date/history journeys, actual route previews, Compare
chart lines, selected-period totals and failed street tiles. The automated release
gate covers the Rust workspace, frontend and responsive viewport matrix.

Still requiring **device acceptance**:
- Physical-phone upgrade and startup
- Background sync
- Map gestures
- Locking
- Document-provider delivery
- Cross-phone recovery

This remains a testing pre-release.

## Next steps

1. Back up important history.
2. Upgrade in place — if an upgrade error appears, do not uninstall the existing app.
3. Keep v0.11.0 in mind as the stable release; rc.3 does not replace it.
4. On a phone, check the device-acceptance items above and report anything that
   does not behave as described.
