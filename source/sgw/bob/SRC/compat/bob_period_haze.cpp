// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_haze.h"
#include "bob_weather.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int s_on = -1, s_trace = 0, s_nt = 0;
static float s_endLo = 0.6f, s_endHi = 0.95f, s_hLo = 300.f, s_hHi = 2000.f, s_mix = 0.8f, s_start = 0.f, s_startF = 0.4f;
static float s_pale[3] = { 202.f, 200.f, 194.f };
static unsigned long s_rawCol = 0; static float s_rawStart = 0.f, s_rawEnd = 1.f; static int s_rawHave = 0, s_clouds = -1;
static double s_camH = 0.0;
static int s_haveH = 0;

static void env_f(const char* n, float* v, float lo, float hi)
{
	const char* e = getenv(n);
	if (e && *e) { float x = (float)atof(e); if (x >= lo && x <= hi) *v = x; }
}

static int hz_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_HAZE");
		s_on = (e && *e == '0') ? 0 : 1;
		env_f("BOB_PERIOD_HAZE_END", &s_endLo, 0.2f, 1.f);
		if (getenv("BOB_PERIOD_HAZE_END")) s_endHi = s_endLo + 0.35f > 1.f ? 1.f : s_endLo + 0.35f;
		env_f("BOB_PERIOD_HAZE_END_HIGH", &s_endHi, 0.2f, 1.f);
		if (s_endHi < s_endLo) s_endHi = s_endLo;
		env_f("BOB_PERIOD_HAZE_MIX", &s_mix, 0.f, 1.f);
		env_f("BOB_PERIOD_HAZE_START", &s_startF, 0.f, 1.f);
		const char* hh = getenv("BOB_PERIOD_HAZE_HEIGHTS");
		if (hh && *hh) {
			float a, b;
			if (sscanf(hh, "%f,%f", &a, &b) == 2 && a >= 0.f && b > a && b <= 20000.f) { s_hLo = a; s_hHi = b; }
		}
		const char* c = getenv("BOB_PERIOD_HAZE_RGB");
		if (c && *c) {
			int r, g, b;
			if (sscanf(c, "%d,%d,%d", &r, &g, &b) == 3 && r >= 0 && r < 256 && g >= 0 && g < 256 && b >= 0 && b < 256) {
				s_pale[0] = (float)r; s_pale[1] = (float)g; s_pale[2] = (float)b; }
		}
		const char* t = getenv("BOB_TRACE_PERIOD");
		s_trace = (t && *t && *t != '0') ? 1 : 0;
		if (s_trace)
			fprintf(stderr, "[phaze] %s start x%.2f end x%.2f..%.2f (height %.0f..%.0f m) mix=%.2f toward (%.0f,%.0f,%.0f)\n",
			        s_on ? "on" : "off (BOB_PERIOD_HAZE=0)", s_startF, s_endLo, s_endHi, s_hLo, s_hHi, s_mix, s_pale[0], s_pale[1], s_pale[2]);
	}
	return s_on;
}

void bob_hz_view_height(double ycm)
{
	s_camH = ycm * 0.01; s_haveH = 1;
}

static float hz_end_factor(void)
{
	if (!s_haveH) return s_endLo;
	float t = (float)((s_camH - s_hLo) / (s_hHi - s_hLo));
	t = t < 0.f ? 0.f : t > 1.f ? 1.f : t;
	t = t * t * (3.f - 2.f * t);
	return s_endLo + (s_endHi - s_endLo) * t;
}

static const float k_wxStart[BOB_WX_KINDS] = { 0.40f, 0.30f, 0.25f, 0.05f, 0.15f, 0.08f, 0.0f };
static const float k_wxMix[BOB_WX_KINDS]   = { 0.25f, 0.50f, 0.55f, 0.85f, 0.70f, 1.0f, 1.0f };
static const float k_wxBright[BOB_WX_KINDS] = { 1.0f, 1.0f, 0.97f, 1.0f, 1.0f, 0.90f, 0.80f };
static const float k_wxGrey[BOB_WX_KINDS][3] = { { 202, 200, 194 }, { 202, 200, 194 }, { 198, 200, 202 }, { 204, 200, 190 },
                                                 { 206, 206, 204 }, { 178, 182, 186 }, { 150, 156, 162 } };
static int hz_wx_kind(float* vis)
{
	if (!bob_wx_on()) return -1;
	int k = bob_wx_frame_kind();
	if (k < 0) return -1;
	float v = bob_wx_frame_vis(), lb = 0.f, lt = 0.f;
	bob_wx_frame_low(&lb, &lt);
	if ((k == BOB_WX_OVERCAST || k == BOB_WX_RAIN) && lt > 0.f && s_haveH && s_camH > lt) { k = BOB_WX_FAIR; v = 30000.f; }
	else if (k != BOB_WX_OVERCAST && k != BOB_WX_RAIN && s_haveH) {
		float t = (float)((s_camH - 300.0) / 2200.0); t = t < 0.f ? 0.f : t > 1.f ? 1.f : t; t = t * t * (3.f - 2.f * t);
		v *= 1.f + 1.5f * t; if (v > 60000.f) v = 60000.f;
	}
	*vis = v;
	return k;
}
static float s_wxFar = 0.f;

unsigned long bob_hz_render_state(int st, unsigned long v)
{
	if ((st != 34 && st != 36 && st != 37) || !hz_on()) return v;
	unsigned long out = v;
	{
		unsigned int u = (unsigned int)v;
		if (st == 34) { s_rawCol = v; s_rawHave |= 1; }
		else if (st == 36) { memcpy(&s_rawStart, &u, 4); s_rawHave |= 2; }
		else { memcpy(&s_rawEnd, &u, 4); s_rawHave |= 4; }
	}
	float wxv = 0.f; const int wxk = hz_wx_kind(&wxv);
	if (wxk >= 0) {
		float f; unsigned int u = (unsigned int)v; memcpy(&f, &u, 4);
		if (st == 37 && f > 1000.f) s_wxFar = f;
		if ((st == 36 || st == 37) && (st == 37 ? f > 1000.f : (s_wxFar > 0.f && f > 0.f))) {
			const float far = s_wxFar;
			float end = 115.f * wxv;
			if (end > far) end = far;
			if (end < 80000.f) end = 80000.f;
			const float start = k_wxStart[wxk] * end;
			const float o = st == 36 ? start : end;
			if (st == 36) s_start = start;
			memcpy(&u, &o, 4); out = u;
			if (s_trace && st == 37) { static int lk = -9; static float lv = -1.f;
				if (lk != wxk || fabsf(lv - wxv) > 0.05f * lv) { lk = wxk; lv = wxv;
					fprintf(stderr, "[phaze] weather %s: visibility %.0f m (viewer %.0f m), fog %.0f..%.0f m (scene ends %.0f m)\n",
					        bob_wx_name(wxk), wxv, s_camH, start * 0.01f, end * 0.01f, far * 0.01f); } }
			return out;
		}
		if (st == 34) {
			const float r = float((v >> 16) & 0xFF), g = float((v >> 8) & 0xFF), b = float(v & 0xFF);
			const float* pale = k_wxGrey[wxk];
			const float lum = 0.30f * r + 0.59f * g + 0.11f * b, pl = 0.30f * pale[0] + 0.59f * pale[1] + 0.11f * pale[2];
			const float kk = pl > 0.f ? k_wxBright[wxk] * lum / pl : 0.f;
			float w;
			if (wxk == BOB_WX_OVERCAST || wxk == BOB_WX_RAIN) w = k_wxMix[wxk];
			else { w = (b - r) / 60.f; w = k_wxMix[wxk] * (w < 0.f ? 0.f : w > 1.f ? 1.f : w); }
			float c[3] = { r, g, b };
			for (int i = 0; i < 3; i++) { float x = c[i] + w * (pale[i] * kk - c[i]); c[i] = x < 0.f ? 0.f : x > 255.f ? 255.f : x; }
			out = (v & 0xFF000000ul) | ((unsigned long)(c[0] + 0.5f) << 16) | ((unsigned long)(c[1] + 0.5f) << 8) | (unsigned long)(c[2] + 0.5f);
			return out;
		}
	}
	if (st == 34) {
		const float r = float((v >> 16) & 0xFF), g = float((v >> 8) & 0xFF), b = float(v & 0xFF);
		const float lum = 0.30f * r + 0.59f * g + 0.11f * b;
		const float pl = 0.30f * s_pale[0] + 0.59f * s_pale[1] + 0.11f * s_pale[2];
		const float k = pl > 0.f ? lum / pl : 0.f;
		float w = (b - r) / 60.f;
		w = s_mix * (w < 0.f ? 0.f : w > 1.f ? 1.f : w);
		float c[3] = { r, g, b };
		for (int i = 0; i < 3; i++) {
			float t = s_pale[i] * k;
			float x = c[i] + w * (t - c[i]);
			c[i] = x < 0.f ? 0.f : x > 255.f ? 255.f : x;
		}
		out = (v & 0xFF000000ul) | ((unsigned long)(c[0] + 0.5f) << 16) | ((unsigned long)(c[1] + 0.5f) << 8) |
		      (unsigned long)(c[2] + 0.5f);
	} else if (st == 36) {
		float f; unsigned int u = (unsigned int)v; memcpy(&f, &u, 4);
		s_start = f * s_startF;
		memcpy(&u, &s_start, 4); out = u;
	} else {
		float f; unsigned int u = (unsigned int)v; memcpy(&f, &u, 4);
		const float e = f * hz_end_factor();
		if (e > s_start) { memcpy(&u, &e, 4); out = u; }
	}
	if (s_trace && out != v) {
		static unsigned long n = 0;
		if (s_nt < 8 || (++n % 20000) == 0) {
			s_nt++;
			float a = 0.f, b = 0.f; unsigned int ua = (unsigned int)v, ub = (unsigned int)out; memcpy(&a, &ua, 4); memcpy(&b, &ub, 4);
			if (st == 34) fprintf(stderr, "[phaze] colour 0x%06lx -> 0x%06lx\n", v & 0xFFFFFFul, out & 0xFFFFFFul);
			else if (st == 36) fprintf(stderr, "[phaze] start %.6g -> %.6g\n", a, b);
			else fprintf(stderr, "[phaze] end %.6g -> %.6g (start %.6g, viewer %.0f m)\n", a, b, s_start, s_camH);
		}
	}
	return out;
}

int bob_hz_raw_fog(float rgb[3], float* start, float* end)
{
	if (!hz_on() || s_rawHave != 7) return 0;
	if (s_clouds < 0) { const char* e = getenv("BOB_PERIOD_HAZE_CLOUDS"); s_clouds = (e && *e == '0') ? 0 : 1; }
	if (!s_clouds) return 0;
	rgb[0] = ((s_rawCol >> 16) & 0xFF) / 255.f; rgb[1] = ((s_rawCol >> 8) & 0xFF) / 255.f; rgb[2] = (s_rawCol & 0xFF) / 255.f;
	*start = s_rawStart; *end = s_rawEnd;
	return 1;
}
