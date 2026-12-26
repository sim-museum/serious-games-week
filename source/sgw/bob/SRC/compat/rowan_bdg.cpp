// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <ctype.h>

namespace {
struct BdgEntry { char key[48]; char val[80]; };
BdgEntry g_bdg[256];
int g_nBdg = -1;

void bdg_load()
{
    g_nBdg = 0;
    FILE* f = fopen("bdg.txt", "r");
    if (!f) f = fopen("BDG.TXT", "r");
    if (!f) f = fopen("Bdg.txt", "r");
    if (!f) return;
    char line[256];
    while (g_nBdg < 256 && fgets(line, sizeof line, f)) {
        char* p = line;
        while (isspace((unsigned char)*p)) p++;
        if (*p == '#' || *p == ';' || *p == 0) continue;
        char* eq = strchr(p, '=');
        if (!eq) continue;
        char* ke = eq;
        while (ke > p && isspace((unsigned char)ke[-1])) ke--;
        char* v = eq + 1;
        while (isspace((unsigned char)*v)) v++;
        char* ve = v + strlen(v);
        while (ve > v && isspace((unsigned char)ve[-1])) ve--;
        BdgEntry& e = g_bdg[g_nBdg++];
        snprintf(e.key, sizeof e.key, "%.*s", (int)(ke - p), p);
        snprintf(e.val, sizeof e.val, "%.*s", (int)(ve - v), v);
    }
    fclose(f);
    fprintf(stderr, "[bdg] bdg.txt: %d settings\n", g_nBdg);
}
}

const char* rowan_bdg_text(const char* key)
{
    char envname[64];
    snprintf(envname, sizeof envname, "BDG_%s", key);
    if (const char* e = getenv(envname)) return e;
    if (g_nBdg < 0) bdg_load();
    for (int i = 0; i < g_nBdg; i++)
        if (!strcasecmp(g_bdg[i].key, key)) return g_bdg[i].val;
    return NULL;
}

int rowan_bdg_int(const char* key, int dflt)
{
    const char* v = rowan_bdg_text(key);
    if (!v || !*v) return dflt;
    if (!strcasecmp(v, "ON")) return 1;
    if (!strcasecmp(v, "OFF")) return 0;
    return atoi(v);
}

double rowan_bdg_float(const char* key, double dflt)
{
    const char* v = rowan_bdg_text(key);
    return (v && *v) ? atof(v) : dflt;
}
