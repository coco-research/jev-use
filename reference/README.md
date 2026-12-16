# reference/

This directory is **not** the code. It is a pointer to the working system this repo is
porting from, plus the notes needed to trust it.

## What lives outside this repo

| Thing | Path | Why it is not vendored |
| --- | --- | --- |
| Python desktop driver | `~/code/jev-computeruse/` | Historical *reference implementation* that `crates/jev-ax` was ported from. Its exact hash and metadata stay recorded in `reference/PINNED.json`. |
| Jev decision layer | `~/code/jev-ultrafast/` | Upstream, kept pristine. Imported, never forked or modified. |
| The CLI shipped today | `~/.local/bin/jev-use` | Installed artifact, not source. |

## Why the reference matters

`jev_desktop` **already works and is measured**. That is what makes this port
verifiable rather than hopeful:

```
python jev_desktop --table --app Terminal --json   ->  20 addressable of 878 nodes
cargo run -p jev-ax -- --table --app Terminal      ->  must match, exactly
```

Same element count, same order, same roles, labels, values, and fingerprint. Any
divergence is a port bug, caught mechanically instead of by feel.

This is a luxury most rewrites do not get. Use it.

## Known-good measurements to port against

Recorded 2026-09-19 on this machine (M1, 16 GB, macOS 26.5.2):

| App | Addressable | Nodes seen | Observation |
| --- | --- | --- | --- |
| Terminal | 20 | 878 | ~470 ms |
| Finder | 11 | 916 | ~200 ms |
| PI-Desktop (Electron) | 229 | 2000 (capped) | ~300 ms |
| Google Chrome (toolbar only) | 17 | 1246 | ~380 ms |

A future PR that changes these numbers is changing behaviour, and must say so.


## Historical specification pin (`PINNED.json`)

The original reference lived in a directory with **no version control**, so its identity was recorded in `reference/PINNED.json`:

```
sha256  ecef65ff2ed12c9598a5a12379cc3c60756e004b2df1c7652ceab6425c3918fa
bytes   21269   (ax.py, mtime 2026-09-19 21:24:35)
```

Both the vendored copy (`reference/vendor/ax.py`) and the legacy Python parity script (`scripts/parity`) have been retired from this repository. `reference/PINNED.json` and the JSON captures in `reference/fixtures/` remain committed for historical provenance, and golden-vector verification runs in Rust via `cargo test --locked --workspace`.

## The numbers above are evidence with a date, not targets

Measured on 2026-09-19, same machine, minutes apart, same app: Finder reported **12**, then **15**,
then **12** addressable elements. A window's selection and the frontmost window change what
is on screen, so a count is a fact about a moment. That is why the historical captures in
`fixtures/` each record their own screen state rather than relying on a single table count.

### Fixtures in `fixtures/`

| File | App | What it captures |
| --- | --- | --- |
| `finder.json` | Finder | 12 addressable, 878 counted nodes, fingerprint `8cd813583638dbd4` |
| `pi-desktop.json` | PI-Desktop | 10 addressable, 436 counted (Electron) |
| `terminal.json` | Terminal | **0 addressable**, fingerprint `e3b0c44298fc1c14` |

The Terminal capture is the empty case and it is not a mistake: Terminal was running with no
window open, so the reference observed nothing. Its fingerprint is exactly `sha256("")[:16]`,
which is the same value the Rust golden-vector test asserts for an empty table
(`crates/jev-ax/src/lib.rs`, `fingerprint_matches_the_reference_vectors`). Two
implementations, one hash, checked from both ends.
