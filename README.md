# DeluxeKartMP

The online server for [MK8-online](https://github.com/InfinityMP/MK8-online): races with players around the world,
friend rooms and 5-digit Room IDs, with Infinity accounts. Players connect to each other directly, and through the
server's relay when their routers allow nothing direct.
Part of [InfinityMP](https://github.com/InfinityMP) · Discord: https://discord.gg/ZQqmRuD4MJ

> **In development.** A first server is running for tests. Races between two homes have started, but the first ones were
> cut off before the end; more than two players are not tested yet.

## Play

There is nothing to install from here: online play is part of InfinityMP's build of MK8-online.

1. Have MK8-online set up and working.
2. In its launcher, open **Online** and join with Discord. Your gamertag becomes your player name.
3. Pick a server, go back to **Play** and press **Start game**.
4. In the game, open the online menu: race worldwide, open a room for friends, or join one with its Room ID.

On a Nintendo Switch, with your own copy of the game: the Infinity app on the console installs `nx-patch.zip`, which is in
every release after 0.4.5. [`nx/`](nx/README.md) has its source and says how it works.

## Host a server

On Linux, with Docker:

    git clone --recurse-submodules https://github.com/anarqz/DeluxeKartMP.git
    cd DeluxeKartMP
    cp .env.example .env      # set DELUXEKARTMP_PUBLIC_IP
    docker compose up -d --build

Anywhere else, take `server` (Linux x86-64) or `server.exe` (Windows) from the
[latest release](https://github.com/anarqz/DeluxeKartMP/releases/latest) and run `server host --public-ip <your IP>`. The first start creates the keys, the
certificate and the settings in the data folder; `server host --help` lists every option.

Open these ports, and forward them on a home router:

| Port | For |
|---|---|
| TCP 7000 | seats: the launcher (change it with `--seat-bind`) |
| TCP 44300 | the game server |
| UDP 44300-44303 | NAT check: how players can reach each other |
| UDP 12525 | relay, for players who cannot reach each other directly |

The launcher shows the servers of Infinity's directory. To be listed there, a server uses Infinity's accounts and a
public address: `--identity https://id.anarqz.dev --beholder https://beholder.infinitymp.dev`. That address
(`--endpoint`) must be `https://`: the launcher refuses a plain `http://` server. `docker compose --profile https up -d`
sets HTTPS up, with a domain pointing at the machine.

A status page on the same machine can read the live rooms and who is online from `GET /seat/v1/lobbies`, with the token
in the file that `[seats] stats_token_file` names.

To run the two parts as services instead, see `deploy/server.toml.example` and `deploy/systemd/`.

## Players' VR

The server keeps each player's VR in `vr.db`, a SQLite file beside its `server.toml` (or where `DELUXEKARTMP_VR_DB`
says). The game works the VR out itself and keeps it in the player's save; it tells the server whenever it looks for a
worldwide race. A save can say anything, so the `vr` column is the server's own number:

- everyone starts at 1000 here, whatever their game says;
- the server counts the time each player spends in a worldwide room with somebody else;
- at the next search, the VR here moves as much as the game's moved since its last search, but by no more than 60 a
  race (100 seconds of racing), up or down. `DELUXEKARTMP_VR_PER_RACE` changes the 60.

So a race's result shows here at the player's *next* search, and a game that says 99,999 gets one race's worth at a
time. `claimed` keeps what the game said, `raced_total` the seconds raced, and `cut` how often a change was cut short.
It is a ceiling, not a referee: a game can still lie by less than that. Deleting a row changes nothing in the game.

A server newer than 0.3.0 starts everyone again at 1000 the first time it opens an older `vr.db`; what their games said
stays in `claimed`.

    sqlite3 vr.db "SELECT name, vr, claimed, cut, round(raced_total / 60) AS minutes, datetime(updated, 'unixepoch') FROM vr ORDER BY vr DESC LIMIT 10"

It is personal data, like the registry: keep backups private.

## Players' names

Others see each player by the gamertag of their account, on friend cards and in rooms, whatever name their game says. A game that
says another one plays on: MK8-online names the player after the Mii. The server's log has both names. With
`spoof_kick = true` under `[nex]` in its settings the server ends that game's connection instead.

## Build

    git submodule update --init
    cargo test --manifest-path rust/Cargo.toml          # Rust 1.89 or newer
    cargo build --release --manifest-path rust/Cargo.toml

The program is `rust/target/release/server`. `rust/rules` holds what is this game's own (names, sign-in, VR); all the
rest is [NobodyPlaysLonelyNow](https://github.com/InfinityMP/NobodyPlaysLonelyNow), in `npln/`, on
[nex-protocol](https://github.com/anarqz/nex-protocol).

`infinity.json` and `infinity-texts.json` go into every release: they tell the Infinity Launcher where MK8-online is and which
settings it has.

## Rules

- No game data in this repository: code only.
- Nothing here contacts the official servers of a platform or a game studio.
- Not affiliated with, endorsed by or connected to the game's platform holder, publisher or developer.

## License

The Switch patch in `nx/`: GNU GPL-3.0-or-later (`nx/LICENSE`). Everything else: GNU AGPL-3.0-or-later (`LICENSE`), with NobodyPlaysLonelyNow's additional terms (`npln/ADDITIONAL-TERMS.md`) for the
engine it is built on. Built on NobodyPlaysLonelyNow by anarqz, https://github.com/InfinityMP/NobodyPlaysLonelyNow

Whoever runs a modified version of this server for players must offer them its source (AGPL section 13). Earlier versions, up to commit
515b0e9 and release 0.4.3, were released under the GPL-3.0-or-later and keep it. `NOTICE.md` says where the code comes from.
