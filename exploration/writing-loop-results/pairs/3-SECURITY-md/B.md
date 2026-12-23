# Security policy

Stride is local-first: no Stride account, no hosted Stride data store, and your
data stays in a database on your device. Android runs the Rust core in-process;
desktop serves it over local HTTP. The only external services are Garmin sync
and the OpenStreetMap tiles you explicitly enable.

## What leaves your machine

- **Two things leave, and you turn both on.** Garmin sync sends your activity
  data to Garmin. The Street map requests tiles from OpenStreetMap.
- **The Street map tells OpenStreetMap where you are looking.** It discloses the
  area you are viewing. The local outline requests no tiles.

## Where your keys and your data live

| What | Where it lives |
|---|---|
| **Your Garmin key on Android** | You type it into a native screen. Stride wraps it with a non-exportable Keystore key and stores it in `noBackupFilesDir`. It never enters the WebView and never enters the database. |
| **Your Garmin key on desktop** | Setup stores an accepted key in the host's private `garmin.key` file, mode `0600` on POSIX. A key injected from the environment is process-scoped instead. |
| **Your data** | In a SQLCipher database. Android wraps its database key with Keystore. Desktop persists its separate live `db.key` in the private data directory. |

No endpoint returns a credential or a live database key, and none is logged.
Garmin credentials and tokens still need protection even though Stride has no
account.

## Who can reach the desktop app over the network

- Loopback is always allowed.
- Other networks are opt-in through `STRIDE_TRUSTED_NETWORKS`, a CIDR list.
- Everything else is refused.
- There are no pairing codes, no QR codes, no device tokens. This is deliberate.

## Exports and backups you are responsible for

- **The plaintext copy from the first-run conversion.** The desktop's first-run
  migration encrypts a plaintext database in place and leaves the plaintext copy
  beside it, at `<database>.plaintext-backup`. The file was plaintext before, so
  the copy is the recovery path if the conversion is wrong. It is your file:
  delete it once the encrypted database opens.
- **Desktop export bundles.** The encrypted database travels beside its
  export-only `db.key`, plus a manifest. Anyone with the complete folder can open
  it, so keep the whole directory private. It is not the native passphrase-archive
  format.
- **Readable exports.** Explicit, dated CSV/JSON delivery to a destination you
  choose. These files are not encrypted and are not recovery backups. Routes,
  names, notes and credentials are excluded.
- **The recovery passphrase.** A recovery backup is an explicit native export to
  an Android document destination, encrypted with a passphrase-derived key that is
  independent of the original phone. Stride does not save that passphrase. The ZIP
  metadata and manifest are readable; the database is encrypted. For the archive
  format and acceptance boundaries, see
  [`android/README.md`](android/README.md).

## Report a vulnerability privately

**Do not open a public issue.** Use GitHub's private reporting:

> <https://github.com/caprion/stride/security/advisories/new>

Please include:

- the request or the code path that reaches it;
- the version or commit;
- what an attacker gains.

Reports are reviewed privately, without a response-time guarantee. We will credit
you in an advisory unless you would rather we did not.

If private reporting is not available to you, open an issue that says only
"security report available on request", with no details.

## Which versions get security fixes

The project is pre-1.0 and moving quickly. Security fixes land on `master` and in
the latest release. There is no long-term support branch; there is one product,
and it is maintained by one person.

---

## Reference: what Stride promises to keep true

The implementation must preserve these five properties. Reports of violations are
welcome through the private channel above.

- Android Garmin credentials do not enter the WebView or database.
- No endpoint or log discloses a credential or live database key.
- Untrusted network callers cannot read the API.
- File operations cannot escape their intended directories.
- Diagnostics do not disclose secrets or your notes.

## Reference: the threats Stride treats as real

- Network callers reaching the desktop app.
- Someone with your unlocked device, or with its private files.
- Disclosure through exports, or through an external map request.

Public demonstration media uses fabricated observations rather than a real
person's history.

## Reference: how these claims are checked on every change

On every pull request, CI runs:

- **the Rust test suite**, with `unwrap`, `expect` and `panic` denied in library
  code;
- **corpus integrity** — the frozen FIT files match their recorded SHA-256, the
  privacy gate decodes every FIT position, and the corpus's SHA-256s are checked;
- **a secret scan** — no key, token, keystore or database file may be tracked or
  printed;
- **a privacy scan** — no real coordinates, real names, device names or notes in
  tracked files;
- **the viewport matrix** — the UI checks at six widths, in a real browser. This
  is a gate too.

Release-only: the check that the published APK carries the Rust core it was built
with, and that it is signed with the certificate published in
`android/assetlinks.json`. Both exist — `scripts/check_apk.py` and the
release workflow — and apply to the current signed candidate as well. The live
check against the trust model is the rig's test in `desktop/tests/`; it is not a
release step.

## Reference: credentials for development

Development credentials never belong in source, shell history or transcripts.
Use synthetic fixtures or a runtime secret-manager injection. See
[CONTRIBUTING.md](CONTRIBUTING.md#credentials-for-development).
