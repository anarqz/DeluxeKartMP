# Changelog

## 0.5.1

For who plays on a Nintendo Switch, and for who runs a server with players of a CTGP Deluxe pack. MK8-online 0.8.0 and 0.9.2 play on
it as on 0.5.0. Settings, keys, `vr.db` and `registry.db` stay as they are, and 0.5.0 still opens them afterwards.

- The patch for the Nintendo Switch (`nx-patch.zip`) has no server's address in it any more, and is called MK8-Online now. The game
  asks Infinity's list where the servers are, each time it goes online, and plays on the one that the Infinity app left for it
  while that is listed, or else on an official one. The server's address in the patch of 0.5.0 is off: update the patch, or open
  the Infinity app once with the game closed before you play.
- `deploy/server.toml.example` names no server of ours.
- Players whose CTGP Deluxe pack differs never meet: not in searches, rooms found by id or code, or joins. A launcher says its pack
  with the seat (`content`, the pack's identity: up to 64 hex digits; another value is refused with `CONTENT_INVALID`), and
  the server signs it into the ticket. Players who say none, on a PC or a Switch, meet each other as before. The room list
  (`/seat/v1/lobbies`) still shows rooms of every pack.
- The room list says what each player plays on (PC, Switch, PS5).
- Built on NobodyPlaysLonelyNow e76d36a, with the Infinity SDK 6205cf7.

## 0.5.0

For who runs a server. Players update nothing: MK8-online 0.8.0 and 0.9.2 play on it, together. Settings, keys, `vr.db` and
`registry.db` stay as they are, and 0.4.5 still opens them afterwards.

- Others see each player by the gamertag of their account, on friend cards and in rooms, whatever name their game says. The
  server's log has both. `[nex] spoof_kick = true` also ends the connection of a game that says another name; leave it out, since
  MK8-online names the player after the Mii.
- The seat server checks passes and announces itself with the [Infinity SDK](https://github.com/InfinityMP/infinity-sdk). A pass
  that names another game is refused, and the file of the announce key can hold an app's secret instead. The server writes files of
  its own beside that key (`.sdk`, `.sdk.network`), so the key's folder has to be writable.
- A search finds its race whatever the game writes after the codeword, and tournament calls are no longer taken for room codes.
- Every release has `nx-patch.zip`, the patch for the game on a Nintendo Switch (`nx/`), and `infinity.json` with its texts, which
  the Infinity Launcher reads.
- A player whose game calls the server without end is named in the log. Nobody is put out for it.
- Built on NobodyPlaysLonelyNow f5cb212, with the NEX protocol from [nex-protocol](https://github.com/anarqz/nex-protocol).
  Building needs Rust 1.89.

## 0.4.5

- Built on NobodyPlaysLonelyNow 13b7890: `[identity] also_issuer` accepts tokens signed under the Identity Provider's
  other names, for its move to `https://id.infinitymp.dev`.

## 0.4.4

- License changed to AGPL-3.0-or-later.
- Built on NobodyPlaysLonelyNow main (c58c153). `server --version` names DeluxeKartMP and its version first.
- Infinity's directory is `https://beholder.infinitymp.dev` in the README and `deploy/server.toml.example`.

## 0.4.3

- `[identity] also_accept`: the seat also takes tokens addressed to this server's other addresses, besides
  `[announce] endpoint`. Lets the official server answer at `https://deluxekartmp.infinitymp.dev` as well as
  `https://deluxekartmp.anarqz.dev`. Nothing changes without the setting. (NobodyPlaysLonelyNow f743dc2, on the
  `nex-server` branch the server builds on.)

## 0.4.2

- Fixes 0.4.1: a regional search (mode 3, now seen) carries 0 where a worldwide search carries the VR, and 0.4.1 took
  that 0 as the player's VR. Only worldwide searches say the VR again. Regional race time still counts; the next
  worldwide search says what those races did to the VR.

## 0.4.1

- Regional races count toward VR, like worldwide ones. The game (4.0.1) picks a course for session modes 1 and 3 and a battle
  arena for 2 and 4, so 3 is taken to be a regional race; not yet seen in a real search. Battles stay uncounted (they
  have a VR of their own).
- The server log shows every search's mode and attributes (`search: <name> game_mode <n> attribs [...]`), to confirm
  the modes' numbers.

## 0.4.0

- The VR in `vr.db` (and on the leaderboard) is the server's own: it moves by what the player's game says, but by no
  more than 60 a race the server saw them play in a worldwide room with somebody (`DELUXEKARTMP_VR_PER_RACE`). A game
  that says 99,999 no longer gets it.
- On its first start, an older `vr.db` puts everyone back at 1000; what their games said stays in a new `claimed`
  column. Also new: `raced_total` (seconds raced) and `cut` (changes cut short).
- Not tested in a real race yet. The 60 is a ceiling chosen above what races are seen to give, not the game's rule.

## 0.3.0

- Players can see the open rooms in the in-game menu: their state, players and course. A room for friends is listed
  only for who is in it, and a Room ID is shown only to the players of that room. This needs a build of MK8-online with
  the Infinity menu; older builds play as before.
- The player's game reports the course it is on, so the rooms of `GET /seat/v1/lobbies` now carry the course's number,
  and a room counts as racing when a player in it reports a course.
- Not tested yet: courses and the room list in a real race. They were tested with stand-in players.

## 0.2.0

- A status page on the same machine can read the live rooms: worldwide or friends only, their players, and who is
  online in no room (`GET /seat/v1/lobbies`, with the token of `[seats] stats_token_file`).
- A room also says whether a race is on. This is not confirmed in a real race between two homes yet, and the course is
  not known to the server.
- The log has a `match progress` line with what the host's game reports about a race.
- Known problem: the first races between two homes were cut off when one player's game stopped for about 25 seconds.
  This version does not change that.

## 0.1.0

- The first DeluxeKartMP server for MK8-online: sign-in with a seat, worldwide matchmaking, friend rooms, joining a
  friend, 5-digit Room IDs, the NAT check and a relay.
- `server host` sets up and runs everything in one process.
- Each player's VR is kept in `vr.db` (SQLite).
- This is the server program. Players need nothing from here: online play is part of InfinityMP's build of
  [MK8-online](https://github.com/InfinityMP/MK8-online/releases).
- Not tested yet: play between two homes, and more than two players.
