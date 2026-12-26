// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 anarqz and contributors. Part of DeluxeKartMP: https://github.com/InfinityMP/DeluxeKartMP
// Free software under the GNU AGPL v3 or later (LICENSE). Built on NobodyPlaysLonelyNow by anarqz,
// https://github.com/InfinityMP/NobodyPlaysLonelyNow (its additional terms: npln/ADDITIONAL-TERMS.md).
//! DeluxeKartMP on NobodyPlaysLonelyNow's server: its names ([`PRODUCT`]), how the game signs in, its players' VR ([`vr`]),
//! and the gamertag as the only name others see ([`names`]).

pub mod names;
pub mod vr;

use std::sync::{Arc, Mutex};
use std::time::Instant;

use npln_server::{MatchmakeSession, NexGame, RoomNow};

/// Seat tickets start with `dkm1.`, the server reads `DELUXEKARTMP_*` and keeps its files in `deluxekartmp-data`.
/// Beholder and the Identity Provider know the game as `deluxekartmp`.
pub const PRODUCT: product::Product = product::Product {
    name: "DeluxeKartMP",
    id: "deluxekartmp",
    game: "deluxekartmp",
    ticket_prefix: "dkm1",
    env_prefix: "DELUXEKARTMP",
    version: env!("CARGO_PKG_VERSION"),
};

/// What the game (4.0.1) signs in and relays with. These identify the game; they are no secret.
pub const ACCESS_KEY: &str = "09c1c475";
pub const GAME_SERVER: u32 = 0x2B30_9E01;

/// A worldwide race, as the game names it when it looks for one (seen in its searches).
const WORLDWIDE_RACE: u32 = 1;
/// A regional race (seen in its searches since 0.4.1). The game (4.0.1) picks a course for modes 1 and 3 and a battle
/// arena for 2 and 4. Regional races move the same VR as worldwide ones, but a regional search carries 0 where a
/// worldwide one carries the VR: its race time counts, and the next worldwide search says what it did to the VR.
/// Battles have a VR of their own, left alone here.
const REGIONAL_RACE: u32 = 3;
/// Where it puts the player's VR.
const VR_ATTRIBUTE: usize = 1;

/// A race the VR counts: worldwide or regional.
fn is_race(game_mode: u32) -> bool {
    matches!(game_mode, WORLDWIDE_RACE | REGIONAL_RACE)
}

/// The VR in a search for a worldwide race, the only search known to carry it.
fn vr_of(want: &MatchmakeSession) -> Option<u32> {
    let vr = *want.attribs.get(VR_ATTRIBUTE)?;
    (want.game_mode == WORLDWIDE_RACE && vr <= vr::MAX).then_some(vr)
}

/// What a status page calls a room a search opened. The numbers of the game's other modes are not confirmed yet.
fn kind(room: &MatchmakeSession) -> &'static str {
    if is_race(room.game_mode) {
        "race"
    } else {
        "match"
    }
}

/// The players racing in these rooms: those of every room a search opened for a race, with at least two players.
fn racing(rooms: &[RoomNow<'_>]) -> Vec<String> {
    rooms
        .iter()
        .filter(|r| !r.made && is_race(r.session.game_mode) && r.players.len() >= 2)
        .flat_map(|r| r.players.iter().cloned())
        .collect()
}

/// The game, for `server <args>`.
pub fn game(args: &[String]) -> NexGame {
    let store = vr::for_command(args).map(Arc::new);
    let watch = store.clone().map(|store| -> npln_server::Watch {
        Box::new(move |name, id, want| {
            // Each search's mode and attributes, until the numbers of the game's modes are confirmed.
            eprintln!("search: {name} game_mode {} attribs {:?}", want.game_mode, want.attribs);
            if let Some(vr) = vr_of(want) {
                store.saw(name, id, vr);
            }
        })
    });
    // Each look at the rooms counts the time since the last one for whoever races now.
    let rooms = store.map(|store| -> npln_server::Look {
        let last = Mutex::new(None::<Instant>);
        Box::new(move |rooms| {
            let now = Instant::now();
            let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(then) = last.replace(now) {
                let secs = now
                    .duration_since(then)
                    .as_secs_f64()
                    .min(vr::MAX_STEP_SECS);
                store.raced(racing(rooms), secs);
            }
        })
    });
    NexGame {
        access_key: ACCESS_KEY,
        game_server: GAME_SERVER,
        watch,
        kind,
        rooms,
        // Others are shown each player by its gamertag, never by a name typed into its game ([`names`]).
        common_data: Some(Arc::new(names::check)),
        // Kicked for another name only where `[nex] spoof_kick = true` says so. MK8-online 0.8.0 and 0.9.2 name the
        // player after the Mii, so everybody whose Mii has another name would be put out.
        spoof_kick_default: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A server whose settings say nothing of names puts nobody out for one, and still shows others the gamertag.
    #[test]
    fn nobody_is_kicked_for_a_name_by_default() {
        let game = game(&["--version".into()]);
        assert!(!game.spoof_kick_default);
        assert!(game.common_data.is_some());
    }

    #[test]
    fn a_search_for_a_race_carries_the_vr() {
        // As the game sends it, for a new player.
        let mut want = MatchmakeSession {
            game_mode: 1,
            attribs: vec![0, 1000, 269_553_958, 0, 6400, 0],
            ..Default::default()
        };
        assert_eq!(vr_of(&want), Some(1000));
        // As the game sends them (0.4.1 log): a regional race and a battle carry 0 there, not the VR.
        let regional = MatchmakeSession {
            game_mode: REGIONAL_RACE,
            attribs: vec![0, 0, 269_553_958, 0, 6400, 0],
            ..Default::default()
        };
        assert_eq!(vr_of(&regional), None, "a regional race carries no VR");
        let battle = MatchmakeSession {
            game_mode: 4,
            attribs: vec![0, 0, 269_553_964, 0, 6400, 0],
            ..Default::default()
        };
        assert_eq!(vr_of(&battle), None, "a battle");
        want.game_mode = 1;
        want.attribs[1] = u32::MAX;
        assert_eq!(vr_of(&want), None, "no VR the game can have");
        want.attribs = vec![0, 1000];
        want.game_mode = 2;
        assert_eq!(vr_of(&want), None, "not a worldwide race");
        want.attribs.clear();
        assert_eq!(vr_of(&want), None);
    }

    #[test]
    fn only_races_with_somebody_count() {
        let race = MatchmakeSession {
            game_mode: WORLDWIDE_RACE,
            ..Default::default()
        };
        let regional = MatchmakeSession {
            game_mode: REGIONAL_RACE,
            ..Default::default()
        };
        let other = MatchmakeSession {
            game_mode: 2,
            ..Default::default()
        };
        let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let rooms = [
            RoomNow {
                session: &race,
                made: false,
                players: names(&["Ana", "Bia"]),
            },
            RoomNow {
                session: &race,
                made: false,
                players: names(&["Cid"]),
            },
            RoomNow {
                session: &race,
                made: true,
                players: names(&["Dora", "Eli"]),
            },
            RoomNow {
                session: &other,
                made: false,
                players: names(&["Fay", "Gil"]),
            },
            RoomNow {
                session: &regional,
                made: false,
                players: names(&["Hal", "Ivo"]),
            },
        ];
        assert_eq!(racing(&rooms), names(&["Ana", "Bia", "Hal", "Ivo"]));
    }
}
