# Awesome-OS capability recipe for pacwiz (upstream-provided)

This recipe comes from rootcoder007, the maintainer of PACWIZ, so `cap-pacwiz` can build the binary.

## What to copy where

| file here | destination in the capability repo |
| :--- | :--- |
| `scripts/build-native.mts` | `scripts/build-native.mts` |
| `tests/capability.test.mts` | `tests/capability.test.mts` |
| `NOTICE.txt` | `NOTICE`, appended to the existing one |
| this `README.md` | keep it under `packaging/community/awesome-os/`, or fold it into your own |

## Running it

```bash
node scripts/build-native.mts            # build, stage, hash, write prebuilt/manifest
node scripts/build-native.mts --dry-run  # build only
node scripts/build-native.mts --build-dir /tmp/t  # reuse a cargo target dir
node --test tests/capability.test.mts    # manifest shape, version agreement, no reused digest
```

The script finds the workspace root by walking up to `core/Cargo.toml`, takes the
version from the `[package]` section (dependency lines carry a `version` key too,
so a plain grep finds the wrong one), and runs `cargo build --release --locked`
with `CARGO_TARGET_DIR` pointed at the temp directory unless you name one. It
stages the `pacwiz` binary with `LICENSE` and `LICENSES/`, packs them into one
deterministic tarball (`--sort=name --mtime=@0 --owner=0 --group=0`), and records
two hashes.

`source` is the SHA-256 of `git archive` at the commit: the same on every machine
and every run, so it is the value to compare against upstream. The per-platform
line is the SHA-256 of the layer this run produced; a compiled layer can change
between builds because of linker build-ids, which is normal. Do not treat a moved
platform digest as a regression; a moved `source` is the one that means something.

A `prebuilt/.gitignore` keeps the layer and the tarball out of a careless
`git add`. Only `prebuilt/manifest` is meant to be committed.

Requirements: a stable Rust toolchain and cargo. The binary has no runtime
dependency outside the operating system.

## Licence and attribution

pacwiz is GPL-3.0-or-later. The Apache-2.0 licence of the capability repository
applies to the files in that repository. It does not alter the licence of pacwiz,
which remains GPL-3.0-or-later wherever it is distributed. The repository also
carries Apache-2.0 and CC-BY-SA-4.0 material (the benchmark data), whose texts
are in `LICENSES/` and travel with anything that redistributes it.

Author: **Vansh Singh Ruhela** (`rootcoder007`), ORCID
[0009-0004-1750-3592](https://orcid.org/0009-0004-1750-3592),
<https://github.com/rootcoder007/pacwiz>, <https://pacwiz.crimlab.dev>.

## If it does not build

Open an issue at <https://github.com/rootcoder007/pacwiz/issues> with the cargo
output rather than carrying a patch.
