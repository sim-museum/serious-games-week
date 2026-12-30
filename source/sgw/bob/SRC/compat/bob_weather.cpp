// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_weather.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int s_on = -1, s_trace = 0;

int bob_wx_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_WEATHER_LOOK");
		s_on = (e && *e == '0') ? 0 : 1;
		const char* t = getenv("BOB_TRACE_WEATHER");
		s_trace = (t && *t && *t != '0') ? 1 : 0;
	}
	return s_on;
}

const char* bob_wx_name(int kind)
{
	static const char* n[BOB_WX_KINDS] = { "clear", "fair", "broken", "hazy", "high cloud", "overcast", "rain" };
	return (kind >= 0 && kind < BOB_WX_KINDS) ? n[kind] : "?";
}

static const float k_keep[BOB_WX_KINDS] = { 0.20f, 0.55f, 0.90f, 0.35f, 0.30f, 0.20f, 0.0f };

int bob_wx_classify(double vis_cm, const long base_cm[3], const long top_cm[3], const int cover[3], float* keep, float* vis_m)
{
	double v = vis_cm * 0.01;
	if (!(v > 0.0) || v > 100000.0) v = 30000.0;
	const double ft10k = 304800.0, ft20k = 609600.0;
	int lowOver = 0, lowBroken = 0, high = 0;
	for (int i = 0; i < 3; i++) {
		if (cover[i] <= 0 || top_cm[i] <= base_cm[i]) continue;
		if (base_cm[i] < ft10k) { if (cover[i] >= 200) lowOver = 1; else if (cover[i] >= 128) lowBroken = 1; }
		else if (base_cm[i] >= ft20k && cover[i] >= 128) high = 1;
	}
	int kind;
	if (v < 6000.0)            kind = BOB_WX_RAIN;
	else if (lowOver)          kind = BOB_WX_OVERCAST;
	else if (v < 12000.0)      kind = BOB_WX_HAZY;
	else if (lowBroken)        kind = BOB_WX_BROKEN;
	else if (high)             kind = BOB_WX_HIGH;
	else if (v >= 35000.0)     kind = BOB_WX_CLEAR;
	else                       kind = BOB_WX_FAIR;
	if (keep) *keep = k_keep[kind];
	if (vis_m) *vis_m = (float)v;
	return kind;
}

int bob_wx_cumulus_keep(long x, long z, float keep)
{
	if (keep >= 1.0f) return 1;
	if (keep <= 0.0f) return 0;
	unsigned long long h = ((unsigned long long)(unsigned int)x << 32) ^ (unsigned long long)(unsigned int)z;
	h += 0x9E3779B97F4A7C15ull;
	h = (h ^ (h >> 30)) * 0xBF58476D1CE4E5B9ull;
	h = (h ^ (h >> 27)) * 0x94D049BB133111EBull;
	h ^= h >> 31;
	const unsigned int u = (unsigned int)(h >> 40);
	return u < (unsigned int)(keep * 16777216.0f) ? 1 : 0;
}

float bob_wx_cumulus_base_m(const long base_cm[3], const long top_cm[3], const int cover[3])
{
	const long ft10k = 304800L;
	long lo = -1;
	for (int i = 0; i < 3; i++)
		if (cover[i] >= 128 && top_cm[i] > base_cm[i] && base_cm[i] > 0 && base_cm[i] < ft10k && (lo < 0 || base_cm[i] < lo))
			lo = base_cm[i];
	return lo > 0 ? (float)lo * 0.01f : 0.f;
}

static int s_kind = -1;
static float s_vis = 30000.f, s_lowB = 0.f, s_lowT = 0.f;

void bob_wx_frame(int kind, float vis_m, float low_base_m, float low_top_m)
{
	bob_wx_on();
	{	static int forced = -2;
		if (forced == -2) { const char* e = getenv("BOB_WEATHER_KIND"); forced = (e && *e) ? atoi(e) : -1; if (forced >= BOB_WX_KINDS) forced = -1; }
		if (forced >= 0 && forced != kind) {
			static const float fv[BOB_WX_KINDS] = { 40000.f, 28000.f, 22000.f, 9000.f, 18000.f, 14000.f, 4000.f };
			kind = forced; vis_m = fv[forced];
			if (forced != BOB_WX_OVERCAST && forced != BOB_WX_RAIN) low_base_m = low_top_m = 0.f;
		}
	}
	if (s_trace && (kind != s_kind || vis_m != s_vis || low_base_m != s_lowB))
		fprintf(stderr, "[weather] picture: %s, visibility %.0f m, low sheet %.0f..%.0f m\n", bob_wx_name(kind), vis_m, low_base_m, low_top_m);
	s_kind = kind; s_vis = vis_m; s_lowB = low_base_m; s_lowT = low_top_m;
}

int   bob_wx_frame_kind(void) { return s_kind; }
float bob_wx_frame_vis(void)  { return s_vis; }
void  bob_wx_frame_low(float* b, float* t) { if (b) *b = s_lowB; if (t) *t = s_lowT; }
