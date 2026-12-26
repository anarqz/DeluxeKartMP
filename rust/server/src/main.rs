// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 anarqz and contributors. Part of DeluxeKartMP: https://github.com/InfinityMP/DeluxeKartMP
// Free software under the GNU AGPL v3 or later (LICENSE). Built on NobodyPlaysLonelyNow by anarqz,
// https://github.com/InfinityMP/NobodyPlaysLonelyNow (its additional terms: npln/ADDITIONAL-TERMS.md).
//! The DeluxeKartMP server, `server` (`server.exe` on Windows): NobodyPlaysLonelyNow's server program (`npln/rust/server`,
//! which says what its commands are) as DeluxeKartMP, with every player's VR in `vr.db` beside its `server.toml`
//! (or `DELUXEKARTMP_VR_DB`).

use npln_server::Game;
use seat::roster::Words;

/// What the seat server calls a race: the words this server has used since 0.3.0, which released launchers and the status
/// pages read (tests/words.rs).
const WORDS: Words =
    Words { playing: "racing", started_at: "raceStartedAt", ended_at: "raceEndedAt", map: "course" };

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let game = Game::Nex(deluxekartmp_rules::game(&args), None);
    let seats = seat::Options { words: WORDS, ..Default::default() };
    npln_server::run_game(deluxekartmp_rules::PRODUCT, game, seats).await
}
