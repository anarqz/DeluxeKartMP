// SPDX-License-Identifier: GPL-3.0-or-later
// DeluxeKartMP: the game's version 4.0.1, NEX servers. See common.h.
// Same translation as the PC build (runtime/mk8/net/infinity.h), with one difference: names that aren't on the list are
// refused, so that the game never reaches anybody else.
#pragma once
#include "login.h"

#define GAME_VERSION "4.0.1"
#define GAME_TOKEN_ROOM 3073
#define GAME_WAITS_BY_EVENT 1
#define GAME_OLD_LOOKUP 0
#define GAME_MEMBERSHIP 0
#define GAME_FILES "content:/"  // (mounted at 0x5fde2c)
#define GAME_SEAT 1
#define GAME_RELAY 0  // (the game has one of its own)

// Where three of the game's own symbols lie in its image. tools/build_module.py checks them against the owner's own copy.
#define GAME_MAIN 0x3d9fb8     // nnMain
#define GAME_MALLOC 0x58294c   // malloc
#define GAME_THIRD 0xa5a0f0
#define GAME_THIRD_NAME "nnnifmGetCurrentProxySetting"
// The build id note: its header, then the id.
#define GAME_NOTE 0x11ac204
static const unsigned char game_note[] = {
    0x04, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x47, 0x4e, 0x55, 0x00,
    0x15, 0x8c, 0x0c, 0x73, 0x99, 0xaa, 0xbd, 0x7b, 0xf8, 0x37, 0x95, 0xc2, 0xef, 0x34, 0x84, 0xc7};

// The game asks two NAT check servers, on two fixed ports. Infinity has one address and answers on port..port+3.
// Both servers get an address that exists only inside the game (TEST-NET-2, never a real host): two different ones,
// and not the real one, because the game drops every player's packet that comes from a NAT check server's address
// (0x92c778). With the real one, nobody could play directly with somebody who hosts a server at home.
#define NAT_FIRST 0xC6336401u
#define NAT_SECOND 0xC6336402u
#define NAT_PORT 10025
#define NAT_OTHER_PORT 10125

enum { NAME_REFUSED, NAME_NUMERIC, NAME_SERVER, NAME_FIRST, NAME_SECOND };

// "%" (filled in later by the system) or "lp1", then exactly `rest`.
static int environment_then(const char *s, const char *rest) {
    const char *t = skip(s, "%");
    if (!t) t = skip(s, "lp1");
    if (t) t = skip(t, rest);
    return t && !*t;
}

static int name_rule(const char *name) {
    const char *s = name;
    if (!*s) return NAME_REFUSED;
    while ((*s >= '0' && *s <= '9') || *s == '.') s++;
    if (!*s) return NAME_NUMERIC;
    if ((s = skip(name, "nncs1-"))) return environment_then(s, ".n.n.srv.nintendo.net") ? NAME_FIRST : NAME_REFUSED;
    if ((s = skip(name, "nncs2-"))) return environment_then(s, ".n.n.srv.nintendo.net") ? NAME_SECOND : NAME_REFUSED;
    if ((s = skip(name, "g"))) {  // the game server: g, its number in hex, the environment
        int digits = 0;
        while ((*s >= '0' && *s <= '9') || (*s >= 'a' && *s <= 'f')) s++, digits++;
        if (digits == 8 && *s == '-' && environment_then(s + 1, ".s.n.srv.nintendo.net")) return NAME_SERVER;
    }
    return NAME_REFUSED;
}

// (a macro: with it the module is byte for byte the one that was tested on the console)
#define name_address(server, rule) ((rule) == NAME_FIRST ? NAT_FIRST : (rule) == NAME_SECOND ? NAT_SECOND : (server).ip)

// TCP goes to the server only. Returns 0 when the connection must be refused.
static int tcp_out(Endpoint server, Endpoint *to) {
    if (to->ip != server.ip) return 0;
    if (to->port == 443) to->port = server.port;
    return 1;
}

// UDP: the NAT check goes to the server's own ports. Everything else (other players, the relay) is left alone.
static int nat_out(Endpoint server, Endpoint *to) {
    int second = to->ip == NAT_SECOND;
    if (!second && to->ip != NAT_FIRST) return 0;
    if (to->port == NAT_PORT) to->port = (u16)(server.port + (second ? 2 : 0));
    else if (to->port == NAT_OTHER_PORT) to->port = (u16)(server.port + (second ? 3 : 1));
    to->ip = server.ip;
    return 1;
}

static int nat_in(Endpoint server, Endpoint *from, u8 *data, i64 size) {
    if (from->ip != server.ip || from->port < server.port || from->port > server.port + 3) return 0;
    int n = from->port - server.port;
    from->port = n & 1 ? NAT_OTHER_PORT : NAT_PORT;
    from->ip = n & 2 ? NAT_SECOND : NAT_FIRST;
    if (data && size >= 16)  // the answer's last word: the address the question was sent to
        for (int i = 0; i < 4; i++) data[12 + i] = (u8)(from->ip >> (24 - 8 * i));
    return 1;
}
