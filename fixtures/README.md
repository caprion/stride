# The frozen golden corpus

## Read this first: what is frozen, and what you may change

This directory freezes the observable behaviour of Stride's domain logic as **data**, so that the v2 Rust core can be *proved* equal to the old core instead of believed equal to it.

- The corpus is **frozen data**. It is **not generated at build time**.
- Ordinary builds and tests use the committed corpus.
- The original oracle files came from the previous implementation and were **sanitised before they were committed**. New scanner fixtures and the v2 synthetic regression fixture are identified below.
- The gates that keep it clean are `scripts/scan-privacy.sh` and `scripts/scan-secrets.sh`. `scripts/scan-privacy.sh` runs in CI on every push and PR.
- **Never overwrite accepted goldens to make tests pass.**

So: you may read everything here, and you may add a fixture only if it obeys the rules below and you accept that the index hash and the ordering assumptions move with it.

## If you add or change a fixture, what fails

**The privacy scan.** No committed file may point at a real place, carry a real name, or carry a Garmin identifier. `scripts/scan-privacy.sh` enforces the same standard the old repo's privacy guard enforced.

**The secrets scan.** `scripts/scan-secrets.sh` fails on private-key blocks, `GCDC_` Garmin keys, AWS key ids, and authorization headers. No Garmin tokens, keys, emails or account credentials were present anywhere in the corpus; this scan asserts that stays true.

**Values that are safe to write**

| kind | safe value |
|---|---|
| any position in a FIT file or golden JSON | the synthetic anchor `-35.0, -140.0` (South Pacific, far from any coast and any real route); a position may stray no more than 1.0° from it |
| names | `ATHLETE` for `displayName`, `fullName`, `nickName`, `athlete_name`; `athlete` for `userName` |
| identifiers | `0` for `id`, `userProfileId`; synthetic FIT serial numbers and device names (the old repo documents that product ids and serial numbers are invented) |
| dates | the corpus's fixed synthetic calendar — a week in March 2026, the literal values the old generator wrote; `stride-api/api_golden.json` uses `2026-03-15` |

**Values that are not safe**

- Any coordinate that is not the anchor and falls in the **plausible-real band** — lat `14–16 N`, lon `76–78 E`. This is a fictional populated region, chosen to stand in for "somewhere real" without naming where the athlete runs. Its canonical example coordinate is `15.0000° N, 78.0000° E`. The scan fails on it.
- Any real wall-clock time.
- Any real name, Garmin user id, token, key, email or credential.

## Which file you need, and where it came from

| path | source in the previous implementation | what it is |
|---|---|---|
| `fit/*.fit` | `backend/tests/golden/fixtures/*.fit` plus one v2 synthetic regression | the 16 synthetic FIT inputs |
| `golden/cases.json` | `backend/tests/golden/cases.json` | the frozen index of every input (sha256, size, sport, device, dates) |
| `golden/scenarios/readiness.json` | `backend/tests/golden/scenarios/readiness.json` | the physiology rows and day for the readiness scenario |
| `golden/scenarios/plan.json` | `backend/tests/golden/scenarios/plan.json` | the plan-engine inputs |
| `golden/golden/*.json` | `backend/tests/golden/golden/*.json` | the golden outputs (15 FIT cases + `plan` + `readiness`) |
| `stride-api/api_golden.json` | `crates/stride-api/tests/fixtures/api_golden.json` | the recorded API responses over the seeded corpus |
| `stride-api/sync.json`, `plan_import.json`, `openapi_paths.json` | `crates/stride-api/tests/fixtures/` | the sync, plan-import and OpenAPI-path fixtures |
| `stride-core/plan_sources/inputs.json`, `expected.json` | `crates/stride-core/tests/fixtures/plan_sources/` | the plan-source import inputs and the reference output |
| `stride-garmin/*.json` | `crates/stride-garmin/tests/fixtures/*.json` | the Garmin Personal API payloads and the reference output |
| `scan-tests/*` | new (not from the old repo) | the deliberate bad/good fixtures that prove the scanners work |

The old repo's generator scripts (`make_fixtures.py`, `fit_writer.py`, `make_expected.py`, `record_*.py`) were **not copied**. They are historical oracle tooling, not runtime dependencies. This does not prohibit current host tooling such as `scripts/check_apk.py`.

## Which FIT case exercises the behaviour you are testing

Sixteen files, each shaped by what a *port* gets wrong (or by what a real watch writes). Fifteen are frozen parity-oracle inputs; the sixteenth is the v2 compressed-timestamp privacy regression.

| case | why it exists |
|---|---|
| `mixed_run` | walk warm-up + run + 20 s stand + run; stored cadence halved — the segmentation case |
| `hr_gps_run` | plain outdoor run with HR, GPS, six laps — the full metric set |
| `treadmill` | no GPS at all — a port must not assume a position stream |
| `no_cadence` | no cadence sensor — cadence metrics must be `null`, never `0` |
| `short_effort` | one lap — the thirds are empty, drift metrics must be `null`, not invented |
| `cycling` | a non-running sport whose cadence is **not** halved (90 stays 90) |
| `low_resolution` | five-second sampling — intervals are five seconds wide |
| `hilly` | climbs 60 m then descends 60 m |
| `gaps` | a paused watch — two 100-second holes; a hole is charged to the sample before it |
| `real_garmin_run` | a real watch's byte format: protocol 1.0, `enhanced_speed`/`enhanced_altitude`, fields the published FIT profile doesn't describe |
| `real_garmin_gap` | the same format with the 204-second hole real files contain |
| `real_garmin_nulls` | the reserved "no value" sentinels in the fields the importer reads |
| `vendor_strava_export` | Strava re-encoded it: manufacturer 265, no `device_info` |
| `vendor_coros_export` | COROS wrote it: manufacturer 294, product name `COROS DURA` |
| `vendor_wahoo_export` | Wahoo wrote it: manufacturer 32, no product name — named by manufacturer alone |
| `zz_compressed_timestamp` | v2 privacy regression: a compressed-timestamp record whose position must not be skipped |

**The ordering is load-bearing.** The three `vendor_*` ids sort after the other twelve on purpose: the API golden numbers its recorded rows in seed order, and a case that sorted first would renumber every recorded activity. The `zz_` prefix gives the new v2-only case the same ordering property; it is a privacy-reader regression, not another API activity.

## The compressed-timestamp privacy fixture

`zz_compressed_timestamp.fit` is new in v2 and was constructed byte-for-byte from synthetic values; it did not come from the old repository. It contains a normal-header record followed by a compressed-timestamp-header record using local message type two, plus a synthetic running-session summary. Both records carry the corpus anchor position. There is no route, name, device id, serial or other personal data in the file.

Its SHA-256 is frozen in `golden/cases.json`. **Changing one byte requires regenerating that hash and reviewing this provenance note.**

## What exactly was sanitised, and by which rule

1. **Coordinates.** Every position in every FIT file and every golden JSON is the synthetic anchor `-35.0, -140.0`. The guard is `scripts/scan-privacy.sh`, which fails on any coordinate that is not the anchor and falls in the plausible-real band — a fictional populated region, chosen to stand in for "somewhere real" without naming where the athlete runs. The canonical example coordinate is `15.0000° N, 78.0000° E`.
2. **Dates.** The corpus already lives on a fixed synthetic calendar (a week in March 2026, the literal values the old generator wrote). No real athlete dates were present, so no shift was needed; the relative offsets the plan engine is sensitive to are preserved exactly. One exception: `stride-api/api_golden.json` recorded the **wall clock of the recording run** — `recorded_at`, `today` and 26 `updated_at` values, all `2026-10-30` with microsecond precision. Those were replaced with the synthetic calendar (`2026-03-15`) so the tree carries no real wall-clock time.
3. **Names and identifiers.** Two files carried a fabricated-but-plausible personal name and a Garmin user id: `stride-garmin/profile.json` and `stride-garmin/expected.json` (the reference output for that input). The values were replaced **by field**, not by literal:

   | field | sanitised |
   |---|---|
   | `displayName`, `fullName`, `nickName`, `athlete_name` | `ATHLETE` |
   | `userName` | `athlete` |
   | `id`, `userProfileId` | `0` |

4. **Identifiers.** The FIT serial numbers and the device names are synthetic — the old repo documents that product ids and serial numbers are invented. No Garmin tokens, keys, emails or account credentials were present anywhere; `scripts/scan-secrets.sh` asserts that stays true (it fails on private-key blocks, `GCDC_` Garmin keys, AWS key ids, and authorization headers).

### The privacy standard, reproduced

The old repo's privacy guard stated the rule and its reason, and this corpus keeps it, with the specific values replaced by fictional ones:

- **Anchor** = `-35.0, -140.0`; a position may stray no more than 1.0° from it.
- **The plausible-real band** the scan flags = lat `14–16 N`, lon `76–78 E` (fictional — not the athlete's routes). The canonical example coordinate is `15.0000° N, 78.0000° E`.
- **The breach this prevents**: the old repo once seeded synthetic demo data at the athlete's own coordinates. The guard exists so a real coordinate cannot reappear — in the old repo it was a test; here it is `scripts/scan-privacy.sh`, which runs in CI on every push and PR.

## How the corpus is regenerated

The commands below record the original extraction paths, **not a required developer setup**. Only a maintainer with the private parity oracle can repeat them. Use an isolated checkout, and **never overwrite accepted goldens to make tests pass**. The shell procedure below documents re-extraction; it is not part of a normal build.

```bash
mkdir -p fixtures/{fit,golden/golden,golden/scenarios,stride-core/plan_sources,stride-garmin,stride-api}

# FIT samples and golden outputs — copied byte-for-byte, already synthetic
cp /home/sumit/stride/backend/tests/golden/fixtures/*.fit   fixtures/fit/
cp /home/sumit/stride/backend/tests/golden/cases.json        fixtures/golden/
# The old index has no v2-only zz_compressed_timestamp entry: merge that entry
# from this repository's index instead of replacing the index wholesale.
cp /home/sumit/stride/backend/tests/golden/scenarios/*.json  fixtures/golden/scenarios/
cp /home/sumit/stride/backend/tests/golden/golden/*.json     fixtures/golden/golden/

# Rust-core fixtures
cp /home/sumit/stride/crates/stride-core/tests/fixtures/plan_sources/*.json fixtures/stride-core/plan_sources/
cp /home/sumit/stride/crates/stride-api/tests/fixtures/*.json              fixtures/stride-api/

# Garmin fixtures — sanitise the two that carry a name and a user id, by field
for f in /home/sumit/stride/crates/stride-garmin/tests/fixtures/*.json; do
  case "$(basename "$f")" in
    profile.json|expected.json)
      sed -E \
        -e 's/"(displayName|fullName|nickName|athlete_name)": "[^"]*"/"\1": "ATHLETE"/g' \
        -e 's/"(userName)": "[^"]*"/"\1": "athlete"/g' \
        -e 's/"(id|userProfileId)": [0-9]+/"\1": 0/g' \
        "$f" > "fixtures/stride-garmin/$(basename "$f")"
      ;;
    *) cp "$f" fixtures/stride-garmin/ ;;
  esac
done
```

Then verify: `bash scripts/scan-secrets.sh && bash scripts/scan-privacy.sh` must both pass.

### When a hash or an ordering assumption breaks

- **A hash breaks.** `golden/cases.json` freezes the sha256 of every input. If you change a byte of a fixture, regenerate that hash — and review the provenance note that describes the file. A hash change is a deliberate contract change, not a test fix.
- **An ordering assumption breaks.** The API golden numbers its recorded rows in seed order. A new case that sorts before the existing ones renumbers every recorded activity; that is why the `vendor_*` and `zz_` cases are named to sort last. Name a new case so it does not sort first, or accept that `stride-api/api_golden.json` must be re-recorded deliberately.
- **The old index lacks the v2 entry.** The old `cases.json` has no `zz_compressed_timestamp` entry. Merge that entry from this repository's index; do not replace the index wholesale.
- **Never** overwrite an accepted golden to make a test pass.

## Public demonstration media

The [current demo and screenshots](../docs/media/README.md) are a separate, freshly generated dataset, not new golden expectations. They do not replace or modify this corpus. Their illustrative public-park GPS is fabricated rather than copied from an athlete, and map attribution is retained in the captures.
