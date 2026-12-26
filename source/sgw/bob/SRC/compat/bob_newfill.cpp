// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#if !defined(__SANITIZE_ADDRESS__)
#include <cstdlib>
#include <cstring>
#include <new>
static int g_init = 0, g_on = 0, g_fill = 0; static size_t g_min = 0, g_max = (size_t)-1;
static void* bob_zero_new(size_t s)
{
	if (!g_init) { g_init = 1; const char* e = getenv("BOB_NEWFILL"); if (e) { g_on = 1; g_fill = (int)strtol(e, 0, 16); }
		if (getenv("BOB_NEWMIN")) g_min = (size_t)atol(getenv("BOB_NEWMIN")); if (getenv("BOB_NEWMAX")) g_max = (size_t)atol(getenv("BOB_NEWMAX")); }
	void* p = calloc(1, s ? s : 1); if (!p) throw std::bad_alloc();
	if (g_on && g_fill && s >= g_min && s <= g_max) memset(p, g_fill, s);
	return p;
}
void* operator new(size_t s) { return bob_zero_new(s); }
void* operator new[](size_t s) { return bob_zero_new(s); }
#endif
