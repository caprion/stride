# The FFI seam

The phone runs the Rust core in this process. This crate is the seam between the core and the Kotlin shell.

If you change it, three things are yours: an exported function, the panic boundary, and the phone's native build. Break a rule below and the build or the contract fails.

## What this crate is

This is the crate the Kotlin shell calls, and the place where a panic in the core stops instead of killing the process.

Every call across the boundary is wrapped: the panic is caught, turned into `{"ok": false, "status": 500, ...}`, and handed back as an ordinary answer.

It is the one crate in the workspace allowed to hold `unsafe`.

## Which file to open

| file | what it is |
|---|---|
| `src/stride.udl` | the current exported functions, each answering with a JSON envelope |
| `src/seam.rs` | the trait the core has to meet, and the envelope helpers |
| `src/boundary.rs` | the panic boundary: a panic becomes an error the app can show |
| `src/real.rs` | the core: `stride-api`'s router, in this process |
| `src/stub.rs` | the core that is not there, for the builds that ask for it |
| `build.rs` | the UniFFI scaffolding |
| `../stride-bindgen` | the generator that writes the Kotlin bindings |

`src/stride.udl` is authoritative for the public UniFFI surface.

## The rules the seam keeps

* **The Garmin key is an argument.** It is passed in, used and dropped. No function here returns it, and nothing here logs it.
* **The database key is an argument.** It is never written anywhere but the file the Keystore key protects.
* **A panic is an error.** The panic's *payload* is not logged: a payload is whatever the failing code was holding, and that might be the key.
* **The location is logged; the message is not.**
* **The routes are the frozen ones.** The route table is [the API contract](../../../../../../docs/contract/api-paths.md).
* **The router names the route.** This crate does not decide which route a path names, and it does not add one.
* **`unsafe` is allowed here and nowhere else.** `scripts/check-contract-greps.sh` enforces it: no `unsafe` outside the FFI crate.
* **A `#[allow]` does not get past that check.**

## What a call answers with

The envelope is the one the desktop's router answers with, so the phone and the desktop cannot disagree about a number:

```text
{"ok": true,  "status": 200, "body": { ... }}
{"ok": false, "status": 404, "error": {"detail": "..."}}
```

The router matches on the path **without** the query string, so the query string never changes which route is called.

The body crosses the boundary as **the bytes the core wrote**. The seam carries it as text, and the shell hands it to the app as it stands.

`src/stride.udl` also exposes UTC-offset refresh and native backup/history-export functions. Those are not additional WebView routes.

## Garmin sync: the shell makes the second attempt

`stride_garmin_sync` is one bounded sync attempt, not one HTTP request. Activity listings, FIT files and wellness can require multiple endpoint calls.

When the token has expired, the answer is the typed failure `needs_reconnect`:

```text
{"ok": false, "status": 401, "error": {"code": "needs_reconnect", "detail": "..."}}
```

The **caller** may make exactly **one** more attempt, and that attempt performs one fresh token exchange. A second failure stops: the caller surfaces the error and the next scheduled sync tries again.

This is the contract's rule, not this crate's invention: [core-contract section 7](../../../../../../docs/contract/core-contract.md#7-the-retry-rule-and-who-owns-it).

## Build and check it

The crate is a member of the repository's workspace, so the root gate sees it:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

From the repository root, Gradle cross-compiles it for the phone:

```bash
(cd android && ./gradlew :app:assembleDebug)
```

That runs two cargo steps, in order — see *The two cargo steps Gradle runs* below.

A build without the `real-core` feature runs the stub. Every route answers with:

> the Rust core is not in this build. Nothing is shown until it is.

The release build refuses to be assembled against the stub. A published APK whose core is the stub would be a product that does nothing.

---

# Detail

Each section below stands alone.

## What the core has to provide (seam::Core)

The core is `crates/stride-api`, in the workspace above this directory. It satisfies `seam::Core` through `src/real.rs`:

```rust
pub trait Core: Send + Sync {
    fn open(&self, db_path: &str, db_key_hex: &str) -> Result<Value, String>;
    fn call(&self, method: &str, path: &str, body: Option<&str>) -> Value;
    fn garmin_sync(&self, key: &str, days: i64) -> Value;
    fn garmin_backfill(&self, key: &str, days: i64) -> Value;
    fn set_garmin_key(&self, key: &str) -> Value;
    fn set_garmin_connected(&self, connected: bool) -> Value;
    fn status(&self) -> Value;
}
```

## How the seam reaches the core

The seam calls the core through the api's FFI surface. The router's `ffi.rs` is the other side of the seam's `stride_call`. The phone's answer is the router's answer, and so is the desktop's.

## Why the body crosses as bytes

A body that was parsed and written out again on the way past would not be the bytes the core wrote. The numbers would lose their decimals and the slashes would gain their escapes.

## Why the lint table says `allow`

The workspace's lint table sets `unsafe_code = "allow"`. Setting it to `"warn"` would make `unsafe` denied everywhere, including this one place.

## Why the client does not retry

The ingest client does not add a hidden credential re-exchange/retry loop. If both did, the phone would exchange and retry twice, and "exactly one" would be a coincidence.

## The shell's side of the retry rule

The shell's side of it is `PullPolicy` and `SyncEngine`, and the shell's test asserts one retry per sync.

## Why the stub is still here

A stub can refuse; it cannot be wrong.

## The two cargo steps Gradle runs

Gradle runs, in order:

```bash
cargo run --release --manifest-path android/app/src/main/rust/stride-bindgen/Cargo.toml \
    -- android/app/src/main/rust/stride-ffi/src/stride.udl <the generated directory>
cargo ndk -t arm64-v8a build --release \
    --manifest-path android/app/src/main/rust/stride-ffi/Cargo.toml
```
