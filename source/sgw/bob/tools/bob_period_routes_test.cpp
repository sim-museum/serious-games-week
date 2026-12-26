// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_routes.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <vector>

static int fails = 0, checks = 0;
#define CHECK(c, ...) do { checks++; if (!(c)) { fails++; printf("FAIL %s:%d: ", __FILE__, __LINE__); printf(__VA_ARGS__); printf("\n"); } } while (0)

static void print_route(int grp, const std::vector<BobPrWp>& in, const std::vector<BobPrOut>& out)
{
	for (size_t i = 0; i < out.size(); i++) {
		printf("grp=%d i=%d (%d,%d) -> (%d,%d) moved=%d d=%d line=%d bridge=%d pathed=%d via", grp, int(i), in[i].x, in[i].z, out[i].x, out[i].z,
			out[i].moved, out[i].dist, out[i].line, out[i].bridge, out[i].pathed);
		for (size_t k = 0; k + 1 < out[i].via.size(); k += 2) printf(" %d,%d", out[i].via[k], out[i].via[k + 1]);
		printf("\n");
	}
}

static int test(const char* dir)
{
	char path[1024]; snprintf(path, sizeof path, "%s/pr_roads.json", dir);
	FILE* f = fopen(path, "w");
	if (!f) { printf("cannot write %s\n", path); return 1; }
	fprintf(f, "{\"format\":\"roads1\",\"units\":\"game metres\",\"km\":{\"x\":{\"main\":1}},\"lines\":["
		"{\"src\":\"t\",\"class\":\"main\",\"bridge\":false,\"pts\":[[1000.005,1000.004],[1500.0,1000.0],[1500.0,1500.0]]},"
		"{\"src\":\"t\",\"class\":\"secondary\",\"bridge\":false,\"pts\":[[1500.0,1500.0],[2000.0,1500.0]]},"
		"{\"src\":\"t\",\"class\":\"secondary\",\"bridge\":true,\"pts\":[[2000.0,1500.0],[2100.0,1500.0]]},"
		"{\"src\":\"t\",\"class\":\"secondary\",\"bridge\":false,\"pts\":[[2100.0,1500.0],[2600.0,1500.0]]},"
		"{\"src\":\"t\",\"class\":\"main\",\"bridge\":false,\"pts\":[[1000.0,1300.0],[2600.0,1300.0]]},"
		"{\"src\":\"t\",\"class\":\"main\",\"bridge\":false,\"pts\":[[3000.0,3000.0]]}"
		"]}");
	fclose(f);
	setenv("BOB_PERIOD_ROADS", path, 1);
	setenv("BOB_PERIOD_CONVOY_ROUTES", "0", 1);
	CHECK(!bob_pr_switch_local(), "switch off with BOB_PERIOD_CONVOY_ROUTES=0");
	CHECK(bob_pr_load(path) == 1, "load");
	CHECK(bob_pr_roads_hash() != 0, "hash");
	BobPrHit h;
	CHECK(bob_pr_nearest(100001, 99000, 50000, &h) == 1 && h.x == 100001 && h.z == 100000 && h.line == 0, "parse/nearest at the line start: %d,%d line %d", h.x, h.z, h.line);
	CHECK(bob_pr_nearest(120000, 101000, 50000, &h) == 1 && h.x == 120000 && h.z == 100000 && h.dist == 1000 && h.line == 0, "nearest 10 m: %d,%d d=%d", h.x, h.z, h.dist);
	CHECK(bob_pr_nearest(180000, 250000, 50000, &h) == 0, "nothing within 500 m");
	CHECK(bob_pr_nearest(205000, 150500, 50000, &h) == 1 && h.bridge == 1 && h.line == 2, "bridge line %d bridge %d", h.line, h.bridge);
	{
		BobPrHit a, b; bob_pr_nearest(110000, 99000, 50000, &a); bob_pr_nearest(230000, 148000, 50000, &b);
		std::vector<int32_t> xz; int64_t c = 0;
		CHECK(bob_pr_path(a, b, 1000000, &xz, &c) == 1, "path found");
		bool bend = false, b0 = false, b1 = false;
		for (size_t k = 0; k + 1 < xz.size(); k += 2) {
			bend |= xz[k] == 150000 && xz[k + 1] == 100000; b0 |= xz[k] == 200000 && xz[k + 1] == 150000; b1 |= xz[k] == 210000 && xz[k + 1] == 150000; }
		CHECK(bend && b0 && b1, "path points: bend %d bridge ends %d %d", bend, b0, b1);
		CHECK(c == 40000 + 50000 + 50000 + 10000 + 20000, "path length %lld", (long long)c);
	}
	{
		std::vector<BobPrWp> in(3);
		in[0].x = 110000; in[0].z = 101000; in[0].movable = 1;
		in[1].x = 230000; in[1].z = 139000; in[1].movable = 1;
		in[2].x = 180000; in[2].z = 250000; in[2].movable = 1;
		std::vector<BobPrOut> out;
		bob_pr_route(&in[0], 3, &out);
		print_route(0, in, out);
		CHECK(out[0].moved && out[0].x == 110000 && out[0].z == 100000 && out[0].line == 0, "start on line 0");
		CHECK(out[1].moved && out[1].line == 3 && out[1].x == 230000 && out[1].z == 150000 && out[1].dist == 11000, "end on the connected line 3 (line %d)", out[1].line);
		CHECK(!out[2].moved && out[2].x == 180000 && out[2].z == 250000 && out[2].line == -1, "field waypoint kept");
		CHECK(out[0].pathed && out[0].via.size() == 4 && out[0].via[0] == 150000 && out[0].via[1] == 100000 && out[0].via[2] == 150000 && out[0].via[3] == 150000,
			"bends inserted (%d points)", int(out[0].via.size() / 2));
		CHECK(!out[1].pathed && out[1].via.empty(), "no road path to a field waypoint");
		std::vector<BobPrOut> out2; bob_pr_route(&in[0], 3, &out2);
		bool same = out2.size() == out.size();
		for (size_t i = 0; same && i < out.size(); i++) same = out[i].x == out2[i].x && out[i].z == out2[i].z && out[i].via == out2[i].via;
		CHECK(same, "repeatable");
		in[0].movable = 0; bob_pr_route(&in[0], 3, &out2);
		CHECK(!out2[0].moved && out2[0].x == 110000, "unmovable waypoint kept");
	}
	{
		char t[128]; bob_pr_session_token(t, sizeof t);
		CHECK(strncmp(t, "routes1 on=0 ", 13) == 0, "token %s", t);
		CHECK(bob_pr_session_check("routes1 on=0 hash=0000000000000000 lim=50000", "peer") == 1 && !bob_pr_vetoed(), "both off agree");
		CHECK(bob_pr_session_check("routes1 on=0 hash=0000000000000000 lim=50000 veto=1", "peer") == 1 && !bob_pr_vetoed(), "both off agree (peer vetoed)");
		CHECK(bob_pr_session_check("routes1 on=1 hash=0123456789abcdef lim=50000 veto=1", "the host") == 0 && bob_pr_vetoed(), "on/off mismatch vetoes");
		bob_pr_session_token(t, sizeof t);
		CHECK(strstr(t, " veto=1") != NULL, "vetoed token %s", t);
	}
	CHECK(bob_pr_isqrt(99) == 9 && bob_pr_isqrt(100) == 10 && bob_pr_isqrt(4611686014132420609LL) == 2147483647LL, "isqrt");
	printf("%s: %d checks, %d failed\n", fails ? "FAIL" : "PASS", checks, fails);
	return fails ? 1 : 0;
}

static int dump(const char* roads, const char* wpfile)
{
	setenv("BOB_PERIOD_ROADS", roads, 1);
	if (!bob_pr_load(roads)) return 1;
	printf("hash %016llx limit %d\n", (unsigned long long)bob_pr_roads_hash(), bob_pr_limit_cm());
	FILE* f = fopen(wpfile, "r");
	if (!f) return 1;
	int grp, n;
	while (fscanf(f, "%d %d", &grp, &n) == 2 && n > 0 && n < 100000) {
		std::vector<BobPrWp> in(n);
		for (int i = 0; i < n; i++) if (fscanf(f, "%d %d %d", &in[i].x, &in[i].z, &in[i].movable) != 3) return 1;
		std::vector<BobPrOut> out;
		bob_pr_route(&in[0], n, &out);
		print_route(grp, in, out);
	}
	fclose(f);
	return 0;
}

static int near(const char* roads, const char* xzfile)
{
	setenv("BOB_PERIOD_ROADS", roads, 1);
	if (!bob_pr_load(roads)) return 1;
	FILE* f = fopen(xzfile, "r");
	if (!f) return 1;
	int x, z;
	while (fscanf(f, "%d %d", &x, &z) == 2) { BobPrHit h; printf("%d\n", bob_pr_nearest(x, z, 130000, &h) ? h.dist : -1); }
	fclose(f);
	return 0;
}

int main(int argc, char** argv)
{
	if (argc >= 4 && !strcmp(argv[1], "near")) return near(argv[2], argv[3]);
	if (argc >= 3 && !strcmp(argv[1], "test")) return test(argv[2]);
	if (argc >= 4 && !strcmp(argv[1], "dump")) return dump(argv[2], argv[3]);
	printf("usage: pr_test test <dir> | dump <roads.json> <wpfile>\n");
	return 2;
}
