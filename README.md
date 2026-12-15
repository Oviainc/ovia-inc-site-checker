# ovia-inc-site-checker

One Rust binary that runs site preflight before a page ships: favicon tags
and the files they point at, the five-file favicon set, icons that exist
but no tag references, broken local links, em dashes, and placeholder
text. The `--ovia` flag adds the OVIA master block strings. The `--json`
flag prints findings for scripts and registers.

No dependencies, no network, no account. Build with `cargo build --release`,
then run `ovia-inc-site-check [--ovia] [--json] <site-dir-or-html-file>`.
Exit code 0 means clean, 1 means findings, 2 means the check could not run.

Why Rust: a high-throughput checker shipping as a single self-contained
binary, with checker speed at build time. Build reuse: the checker pattern
from the OVIA CVE checker fleet, moved to site surfaces.

Français : [README.fr.md](README.fr.md). Español : [README.es.md](README.es.md).

Created by Ovia Inc.
