// SPDX-License-Identifier: GPL-3.0-or-later
// DeluxeKartMP's part of signin_test.c.
#define A_NAME "g2b309e01-lp1.s.n.srv.nintendo.net"
#define SERVER_SEEN INF_SERVER_IP

static void names(void) {
    static const char *const to_server[] = {"g2b309e01-lp1.s.n.srv.nintendo.net", "g2b309e01-%.s.n.srv.nintendo.net"};
    static const char *const refused[] = {
        "", "api-lp1.znc.srv.nintendo.net", "g2b309e01-lp1.p.srv.nintendo.net", "n.app.nintendo.net", "nintendo.net",
        "dauth-lp1.ndas.srv.nintendo.net", "g2b309e01-lp1.s.n.srv.nintendo.net.example.com", "g2b309e0-lp1.s.n.srv.nintendo.net",
        "g2b309e01-dd1.s.n.srv.nintendo.net", "nncs3-lp1.n.n.srv.nintendo.net", "example.com", "g", "nncs1-", "g2b309e01-"};
    void *out;
    for (u32 i = 0; i < sizeof to_server / sizeof *to_server; i++) {
        CHECK(!inf_address_info(to_server[i], "443", 0, &out) && same(asked_name, "203.0.113.20"));
        copy_name("");
        CHECK(inf_host_by_name_with(to_server[i], 0, 0) && same(asked_name, "203.0.113.20"));
    }
    CHECK(!inf_address_info("nncs1-%.n.n.srv.nintendo.net", 0, 0, &out) && same(asked_name, "198.51.100.1"));
    CHECK(!inf_address_info("nncs2-lp1.n.n.srv.nintendo.net", 0, 0, &out) && same(asked_name, "198.51.100.2"));
    CHECK(!inf_address_info("10.0.0.7", 0, 0, &out) && same(asked_name, "10.0.0.7"));
    copy_name("untouched");
    for (u32 i = 0; i < sizeof refused / sizeof *refused; i++) {
        out = &out;
        CHECK(inf_address_info(refused[i], 0, 0, &out) == 4 && !out);
        CHECK(!inf_host_by_name_with(refused[i], 0, 0));
    }
    CHECK(same(asked_name, "untouched"));  // no refused name reached the system
    CHECK(!inf_address_info(0, "80", 0, &out) && !inf_host_by_name_with(0, 0, 0));
}

static void sockets(void) {
    CHECK(!try_connect(1, INF_SERVER_IP, 443) && reached.ip == INF_SERVER_IP && reached.port == 44300);
    CHECK(!try_connect(1, INF_SERVER_IP, 44300) && reached.port == 44300);
    int before = connect_calls;
    last_error = 0;
    CHECK(try_connect(1, 0x08080808, 443) == -1 && last_error == 111);
    CHECK(try_connect(1, NAT_SECOND, 443) == -1 && inf_connect(5, 0, 0) == -1 && connect_calls == before);
    CHECK(!try_connect(2, 0x08080808, 9000) && reached.ip == 0x08080808 && reached.port == 9000);

    static const struct { Endpoint to, real; } out[] = {
        {{NAT_FIRST, 10025}, {INF_SERVER_IP, 44300}}, {{NAT_FIRST, 10125}, {INF_SERVER_IP, 44301}},
        {{NAT_SECOND, 10025}, {INF_SERVER_IP, 44302}}, {{NAT_SECOND, 10125}, {INF_SERVER_IP, 44303}},
        // A player or the relay at the server's own address: must not look like a NAT check server.
        {{INF_SERVER_IP, 50000}, {INF_SERVER_IP, 50000}}, {{INF_SERVER_IP, 10025}, {INF_SERVER_IP, 10025}}, {{0x0A000007, 10025}, {0x0A000007, 10025}}};
    u8 a[16], data[16];
    for (u32 i = 0; i < sizeof out / sizeof *out; i++) {
        make_address(a, out[i].to);
        CHECK(inf_send_to(5, "hello", 5, 0, a, 16) == 5 && reached.ip == out[i].real.ip && reached.port == out[i].real.port);
        // An answer from there must look as if it came from where the game sent the question.
        for (u32 j = 0; j < 16; j++) incoming[j] = (u8)j;
        incoming_from = out[i].real;
        u32 size = 16;
        Endpoint seen;
        CHECK(inf_receive_from(5, data, 16, 0, a, &size) == 16 && read_address(a, size, &seen));
        CHECK(seen.ip == out[i].to.ip && seen.port == out[i].to.port);
        CHECK(out[i].to.ip >> 8 == NAT_FIRST >> 8 ? data[12] == 198 && data[13] == 51 && data[14] == 100 && data[15] == (out[i].to.ip & 255)
                                                  : data[12] == 12 && data[15] == 15);
    }
    CHECK(inf_send_to(5, "hello", 5, 0, 0, 0) == 5 && inf_receive_from(5, data, 16, 0, 0, 0) == 16);
}

static void relays(void) {}  // the game has one of its own

static void game_logs(void) {
    CHECK(contains(sent_log, "name: n.app.nintendo.net -> refused\n"));
    CHECK(contains(sent_log, "connect: 203.0.113.20:443 -> 203.0.113.20:44300\n"));
    CHECK(times(sent_log, " udp: to 203.0.113.20:44303, 5 bytes\n") == 1 && times(sent_log, " udp: from 203.0.113.20:44303, 16 bytes\n") == 1);
}
