# Notice

DeluxeKartMP, Copyright (C) 2026 anarqz and contributors. GNU AGPL-3.0-or-later (`LICENSE`). Earlier versions, up to
commit 515b0e9 and release 0.4.3, were released under the GPL-3.0-or-later and keep that license.

Built on NobodyPlaysLonelyNow by anarqz, https://github.com/InfinityMP/NobodyPlaysLonelyNow

- `npln/` is NobodyPlaysLonelyNow, a git submodule: GNU AGPL-3.0-or-later with the additional terms in
  `npln/ADDITIONAL-TERMS.md`, which also bind this server as a work based on it (keep the line above in its
  documentation and in what it prints about itself). Its `nex` crate says there which work it learned from.
- `rust/rules/src/vr.rs` follows the VR store of MKWRecompMP (https://github.com/InfinityMP/MKWRecompMP, GPL-3.0).
- `nx/`: the patch for the Switch, GNU GPL-3.0-or-later (`nx/LICENSE`); its scripts are under what each says at its top.
  `nx/module/start.s`, `nx/module/module.ld` and `nx/tools/elf2nso.py` come from
  https://github.com/daurosk/oot-remake-multiplayer (GPL-3.0-or-later). `nx/module/bearssl/` is BearSSL 0.6, Copyright
  (c) 2016 Thomas Pornin, https://www.bearssl.org (MIT, `nx/module/bearssl/LICENSE.txt`).
- `deploy/docker/`, `compose.yaml` and `.env.example` come from the NobodyPlaysLonelyNow `recomp-online-mod` skill's
  template.
- Third-party Rust crates are under their own licenses; see `rust/Cargo.lock`. SQLite is in the public domain.
