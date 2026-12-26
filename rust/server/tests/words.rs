// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 anarqz and contributors. Part of DeluxeKartMP: https://github.com/InfinityMP/DeluxeKartMP
// Free software under the GNU AGPL v3 or later (LICENSE). Built on NobodyPlaysLonelyNow by anarqz,
// https://github.com/InfinityMP/NobodyPlaysLonelyNow (its additional terms: npln/ADDITIONAL-TERMS.md).
//! What released launchers and status pages read of a race: `racing`, `raceStartedAt`, `raceEndedAt` and `course`. The
//! server program itself is asked, so that a seat server which calls them something else shows here.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

struct Server {
    program: Child,
    port: u16,
    folder: PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl Server {
    /// `server seat` with accounts of its own, on a port that is free.
    fn start() -> Self {
        let folder = std::env::temp_dir().join(format!("deluxekartmp-words-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        for (file, text) in [("seat.key", "A".repeat(43)), ("lobby.txt", "lobby".into()), ("stats.txt", "stats".into())] {
            std::fs::write(folder.join(file), text).unwrap();
        }
        let config = format!(
            r#"
[server]
name = "Test"
bind = "127.0.0.1:0"
[seats]
capacity = 4
bind = "127.0.0.1:{port}"
lobby_endpoint = "127.0.0.1:44300"
lobby_tokens_file = "lobby.txt"
stats_token_file = "stats.txt"
[ticket]
kid = "k1"
private_key_file = "seat.key"
[lobby]
[tls]
cert = "none.pem"
key = "none.pem"
"#
        );
        let file = folder.join("server.toml");
        std::fs::write(&file, config).unwrap();
        let program = Command::new(env!("CARGO_BIN_EXE_server"))
            .args(["seat".as_ref(), file.as_os_str()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let server = Self { program, port, folder };
        let until = Instant::now() + Duration::from_secs(20);
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(Instant::now() < until, "the seat server does not answer");
            std::thread::sleep(Duration::from_millis(50));
        }
        server
    }

    /// The status and the JSON of an answer.
    fn ask(&self, method: &str, path: &str, bearer: &str, body: Value) -> (u16, Value) {
        let body = if body.is_null() { String::new() } else { body.to_string() };
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        write!(
            stream,
            "{method} /seat/v1/{path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\nAuthorization: Bearer {bearer}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        (head.split(' ').nth(1).unwrap().parse().unwrap(), serde_json::from_str(body).unwrap_or(Value::Null))
    }
}

#[test]
fn a_race_is_told_in_the_words_of_released_clients() {
    let server = Server::start();
    let (status, ana) = server.ask("POST", "profiles", "", json!({"name": "Ana"}));
    assert_eq!(status, 201, "{ana}");
    let (status, seat) = server.ask("POST", "sessions", "", json!({"name": "Ana", "pin": ana["pin"]}));
    assert_eq!(status, 201, "{seat}");
    let game = format!("sessions/{}/game", seat["sessionId"].as_str().unwrap());
    let key = seat["sessionKey"].as_str().unwrap();
    // What `server nex` says of its rooms.
    let room = |state: &str, started: Value| {
        let rooms = json!([{"code": "54321", "kind": "race", "state": state, "capacity": 12,
                            "members": [[seat["sessionId"], 1]], "names": ["Ana"], "startedAt": started, "endedAt": 10}]);
        let (status, answer) = server.ask("POST", "lobby/roster", "lobby", json!({"sessionIds": [], "lobbyList": {"lobbies": rooms}}));
        assert_eq!(status, 200, "{answer}");
    };
    let sorted = |v: &Value| {
        let mut keys: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    };

    // The launcher in MK8-online 0.9.2 says the course, and reads the rooms.
    room("in_event", json!(20));
    let (status, listed) = server.ask("PUT", &game, key, json!({"course": 27}));
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        listed,
        json!({"known": true, "online": 1, "rooms": [
            {"code": "54321", "yours": true, "kind": "race", "state": "racing", "players": 1, "capacity": 12, "course": 27}]})
    );
    // A status page.
    let (status, page) = server.ask("GET", "lobbies", "stats", Value::Null);
    assert_eq!(status, 200, "{page}");
    let race = &page["lobbies"][0];
    assert_eq!(sorted(race), ["capacity", "course", "kind", "players", "raceEndedAt", "raceStartedAt", "state"]);
    assert_eq!((&race["state"], &race["course"]), (&json!("racing"), &json!(27)));
    assert_eq!((&race["raceStartedAt"], &race["raceEndedAt"]), (&json!(20), &json!(10)));

    // Between two races.
    room("intermission", Value::Null);
    let (status, listed) = server.ask("PUT", &game, key, json!({"course": null}));
    assert_eq!((status, &listed["rooms"][0]["state"], &listed["rooms"][0]["course"]), (200, &json!("choosing"), &Value::Null));
    let (_, page) = server.ask("GET", "lobbies", "stats", Value::Null);
    let race = &page["lobbies"][0];
    assert_eq!(sorted(race), ["capacity", "course", "kind", "players", "raceEndedAt", "raceStartedAt", "state"]);
    assert_eq!((&race["raceStartedAt"], &race["raceEndedAt"]), (&Value::Null, &json!(10)));
}
