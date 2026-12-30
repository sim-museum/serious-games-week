// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <string>

int bob_aids_off()
{
	static int v = -1;
	if (v < 0) { const char* e = getenv("BOB_AIDS_OFF"); v = (e && *e && strcmp(e, "0") != 0) ? 1 : 0; }
	return v;
}

static int g_aids_bits = 0;
static int g_aids_lab = 0;
static int g_aids_extra = 0;
static void bob_aids_write()
{
	static const char* path = getenv("BOB_AIDS_FILE");
	if (!path || !*path) return;
	static int last = -1;
	const int now = g_aids_bits | (g_aids_lab ? 8 : 0) | g_aids_extra;
	if (now == last) return;
	last = now;
	std::string ids;
	auto add = [&](const char* s) { if (!ids.empty()) ids += ","; ids += s; };
	if (now & 2) add("autopadlock");
	if (now & 1) add("padlock");
	if (now & 4) add("padlock_cloud");
	if (now & 16) add("padlock_diamond");
	if (now & 32) add("padlock_grid");
	if (now & 64) add("padlock_view");
	if (now & 8) add("replaylab_live");
	if (getenv("BOB_TRACE_AIDS")) fprintf(stderr, "[aids] this pilot's aids now: %s\n", ids.empty() ? "none" : ids.c_str());
	const std::string tmp = std::string(path) + ".tmp";
	FILE* f = fopen(tmp.c_str(), "w");
	if (!f) return;
	fprintf(f, "%s\n", ids.c_str());
	fclose(f);
	rename(tmp.c_str(), path);
}

void bob_aids_frame(int padlock, int autopadlock, int padlockcloud_off)
{
	g_aids_bits = (padlock ? 1 : 0) | (autopadlock ? 2 : 0) | (padlockcloud_off ? 4 : 0);
	bob_aids_write();
}

void bob_aids_padlock_extra(int diamond, int grid, int bogieview)
{
	g_aids_extra = (diamond ? 16 : 0) | (grid ? 32 : 0) | (bogieview ? 64 : 0);
}

void bob_aids_live_lab()
{
	if (bob_aids_off() || g_aids_lab) return;
	g_aids_lab = 1;
	fprintf(stderr, "[aids] replaylab_live: the live Replay Lab window is open (this pilot's aid)\n");
	bob_aids_write();
}
