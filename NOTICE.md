# Notice

DeluxeKartMP, Copyright (C) 2026 anarqz and contributors. GNU AGPL-3.0-or-later (`LICENSE`). Earlier versions, up to
commit 515b0e9 and release 0.4.3, were released under the GPL-3.0-or-later and keep that license.

Built on NobodyPlaysLonelyNow by anarqz, https://github.com/InfinityMP/NobodyPlaysLonelyNow

- `npln/` is NobodyPlaysLonelyNow, a git submodule: GNU AGPL-3.0-or-later with the additional terms in
  `npln/ADDITIONAL-TERMS.md`, which also bind this server as a work based on it (keep the line above in its
  documentation and in what it prints about itself). `rust/Cargo.lock` names the commits of what it is built from:
  nex-protocol (https://github.com/anarqz/nex-protocol, whose `NOTICE.md` says which work it learned from), npln-protocol
  (https://github.com/anarqz/npln-protocol) and Identity (https://github.com/InfinityMP/identity), all three under the same
  license, and the Infinity SDK (https://github.com/InfinityMP/infinity-sdk) with Beholder's client
  (https://github.com/InfinityMP/beholder, `crates/client` and `crates/proto`), both MIT.
- `rust/rules/src/vr.rs` follows the VR store of MKWRecompMP (https://github.com/InfinityMP/MKWRecompMP, GPL-3.0).
- `nx/`: the patch for the Switch, GNU GPL-3.0-or-later (`nx/LICENSE`). It is built with `infinity-sdk/`, the Infinity SDK
  (MIT, `infinity-sdk/LICENSE`), whose Switch kit contains BearSSL 0.6, Copyright (c) 2016 Thomas Pornin,
  https://www.bearssl.org (MIT, `infinity-sdk/switch/src/bearssl/LICENSE.txt`).
- `deploy/docker/`, `compose.yaml` and `.env.example` come from the NobodyPlaysLonelyNow `recomp-online-mod` skill's
  template.
- Third-party Rust crates are under their own licenses; see `rust/Cargo.lock`. SQLite is in the public domain.
