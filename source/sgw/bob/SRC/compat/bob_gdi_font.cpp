// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <execinfo.h>

#pragma pack(push, 8)
#define STB_TRUETYPE_IMPLEMENTATION
#define STBTT_STATIC
#include "stb_truetype.h"
#pragma pack(pop)

extern "C" unsigned* bob_gdi_dc_bits(int*, int*);

enum { FACE_ART = 0, FACE_SANS = 1, FACE_SERIF = 2, FACE_MONO = 3, FACE_KINDS = 4, FACE_N = 8 };
struct Face { unsigned char* buf; stbtt_fontinfo info; int state; };
static Face g_faces[FACE_N];
static int  g_curFace = 0;

extern "C" void bob_gdi_set_face(int code) {
	static int noFace = -1;
	if (noFace < 0) noFace = getenv("BOB_NO_FONTFACE") ? 1 : 0;
	g_curFace = (noFace || code < 0 || code >= FACE_N) ? FACE_ART : code;
}

static int try_into(Face* fa, const char* p)
{
	if (!p) return 0;
	FILE* f = fopen(p, "rb"); if (!f) return 0;
	fseek(f, 0, SEEK_END); long n = ftell(f); fseek(f, 0, SEEK_SET);
	if (n <= 0) { fclose(f); return 0; }
	unsigned char* buf = (unsigned char*)malloc(n);
	size_t got = fread(buf, 1, n, f); fclose(f);
	if ((long)got != n || !stbtt_InitFont(&fa->info, buf, stbtt_GetFontOffsetForIndex(buf, 0))) {
		free(buf); return 0;
	}
	fa->buf = buf; fprintf(stderr, "[gdifont] face loaded %s\n", p); return 1;
}
static int load_face(int code)
{
	if (code < 0 || code >= FACE_N) code = FACE_ART;
	Face* fa = &g_faces[code];
	if (fa->state) return fa->state > 0;
	int kind = code % FACE_KINDS;
	int ital = code >= FACE_KINDS;
	char path[1200];
	const char* drive = getenv("BOB_DRIVE_C");
	if (kind == FACE_ART) {
		if (ital) { if (load_face(FACE_ART)) { *fa = g_faces[FACE_ART]; return 1; } fa->state = -1; return 0; }
		const char* gameFonts[] = { "Intel.ttf", "g101016_.ttf", "FUSION_B.TTF", NULL };
		if (try_into(fa, getenv("BOB_FONT"))) { fa->state = 1; return 1; }
		for (int i = 0; drive && gameFonts[i]; i++) {
			snprintf(path, sizeof(path), "%s/windows/Fonts/%s", drive, gameFonts[i]);
			if (try_into(fa, path)) { fa->state = 1; return 1; }
		}
		if (try_into(fa, "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf")) { fa->state = 1; return 1; }
#if defined(__APPLE__)
		if (try_into(fa, "/System/Library/Fonts/Supplemental/Times New Roman Bold.ttf")) { fa->state = 1; return 1; }
#endif
#if defined(_WIN32)
		{ static char wf[600]; snprintf(wf, sizeof wf, "%s/Fonts/timesbd.ttf", getenv("WINDIR") ? getenv("WINDIR") : "C:/Windows");
		  if (try_into(fa, wf)) { fa->state = 1; return 1; } }
#endif
	} else {
		const char* cand[3] = { NULL, NULL, NULL };
		if (kind == FACE_SANS) {
			cand[0] = ital ? "/usr/share/fonts/truetype/liberation/LiberationSans-Italic.ttf"
			               : "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf";
			cand[1] = ital ? "/usr/share/fonts/truetype/dejavu/DejaVuSans-Oblique.ttf"
			               : "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf";
		} else if (kind == FACE_SERIF) {
			cand[0] = ital ? "/usr/share/fonts/truetype/liberation/LiberationSerif-Italic.ttf"
			               : "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf";
			cand[1] = ital ? "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Italic.ttf"
			               : "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf";
		} else {
			cand[0] = ital ? "/usr/share/fonts/truetype/liberation/LiberationMono-Italic.ttf"
			               : "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf";
			cand[1] = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf";
		}
#if defined(__APPLE__)
		if (!cand[2]) cand[2] = kind == FACE_SANS ? (ital ? "/System/Library/Fonts/Supplemental/Arial Italic.ttf" : "/System/Library/Fonts/Supplemental/Arial.ttf")
		                     : kind == FACE_SERIF ? (ital ? "/System/Library/Fonts/Supplemental/Times New Roman Italic.ttf" : "/System/Library/Fonts/Supplemental/Times New Roman.ttf")
		                     : (ital ? "/System/Library/Fonts/Supplemental/Courier New Italic.ttf" : "/System/Library/Fonts/Supplemental/Courier New.ttf");
#endif
#if defined(_WIN32)
		static char wf[3][2][600];
		if (!cand[2]) {
			const char* w = getenv("WINDIR") ? getenv("WINDIR") : "C:/Windows";
			const char* f = kind == FACE_SANS ? (ital ? "ariali.ttf" : "arial.ttf") : kind == FACE_SERIF ? (ital ? "timesi.ttf" : "times.ttf")
			                                  : (ital ? "couri.ttf" : "cour.ttf");
			char* b = wf[kind == FACE_SANS ? 0 : kind == FACE_SERIF ? 1 : 2][ital ? 1 : 0];
			snprintf(b, 600, "%s/Fonts/%s", w, f);
			cand[2] = cand[1]; cand[1] = cand[0]; cand[0] = b;
		}
#endif
		for (int i = 0; i < 3; i++) if (try_into(fa, cand[i])) { fa->state = 1; return 1; }
		if (ital && load_face(kind)) { *fa = g_faces[kind]; return 1; }
		if (load_face(FACE_ART)) { *fa = g_faces[FACE_ART]; return 1; }
	}
	fprintf(stderr, "[gdifont] FAILED to load face code %d\n", code); fa->state = -1; return 0;
}
extern "C" int bob_gdi_em_to_cell(int faceCode, int emH)
{
	if (getenv("BOB_NO_FONT_EM")) return emH;
	if (emH <= 0) return emH;
	if (faceCode < 0 || faceCode >= FACE_N) faceCode = 0;
	if (!load_face(faceCode)) return emH;
	int asc = 0, desc = 0, gap = 0;
	stbtt_GetFontVMetrics(&g_faces[faceCode].info, &asc, &desc, &gap);
	int upem = g_faces[faceCode].info.numGlyphs ? 0 : 0; (void)upem;
	int cell = asc - desc;
	int em   = stbtt_ScaleForMappingEmToPixels(&g_faces[faceCode].info, 1.0f) > 0.0f
	           ? (int)(1.0f / stbtt_ScaleForMappingEmToPixels(&g_faces[faceCode].info, 1.0f) + 0.5f)
	           : 0;
	if (cell <= 0 || em <= 0) return emH;
	int out = (int)((double)emH * (double)cell / (double)em + 0.5);
	return out > 0 ? out : emH;
}

static stbtt_fontinfo* cur_font(void)
{
	int k = g_curFace;
	if (!load_face(k)) { if (!load_face(FACE_ART)) return NULL; k = FACE_ART; }
	return &g_faces[k].info;
}

static void bob_text_trace(const char* str, int x, int y, int pixelH, unsigned color)
{
	const char* want = getenv("BOB_TRACE_TEXT");
	if (want) {
		int hit = 0;
		if (want[0] == '1' && !want[1]) {
			static int n = 0;
			if (n++ < 24) { hit = 1; fprintf(stderr, "[text] \"%s\" at (%d,%d) h=%d col=%06x\n", str, x, y, pixelH, color & 0xffffff); }
		} else if (strstr(str, want)) {
			hit = 1;
			fprintf(stderr, "[text] \"%s\" at (%d,%d) h=%d col=%06x\n", str, x, y, pixelH, color & 0xffffff);
		}
		if (hit && getenv("BOB_TRACE_TEXT_BT")) {
			void* fr[24];
			int nf = backtrace(fr, 24);
			backtrace_symbols_fd(fr, nf, 2);
			fflush(stderr);
		}
	}
	if (getenv("BOB_TRACE_GARBAGE")) {
		for (const unsigned char* p = (const unsigned char*)str; *p; ++p) {
			if (*p < 0x20 || *p >= 0x7f) {
				fprintf(stderr, "[garbage] drawn text has non-printable bytes:");
				for (const unsigned char* q = (const unsigned char*)str; *q && q < (const unsigned char*)str + 32; ++q)
					fprintf(stderr, " %02x", *q);
				fprintf(stderr, "  as-text \"%s\"\n", str);
				fflush(stderr);
				break;
			}
		}
	}
}

static int g_txClipX0 = 0, g_txClipY0 = 0, g_txClipX1 = 0, g_txClipY1 = 0;
extern "C" void bob_gdi_text_clip(int x0, int y0, int x1, int y1) {
	g_txClipX0 = x0; g_txClipY0 = y0; g_txClipX1 = x1; g_txClipY1 = y1;
}
extern "C" void bob_gdi_get_text_clip(int* x0, int* y0, int* x1, int* y1) {
	if (x0) *x0 = g_txClipX0; if (y0) *y0 = g_txClipY0;
	if (x1) *x1 = g_txClipX1; if (y1) *y1 = g_txClipY1;
}
static inline int tx_clipped(int px, int py) {
	if (g_txClipX1 <= g_txClipX0 || g_txClipY1 <= g_txClipY0) return 0;
	return px < g_txClipX0 || px >= g_txClipX1 || py < g_txClipY0 || py >= g_txClipY1;
}

static int text_into(unsigned* fb, int fbw, int fbh, int clip, int x, int y, const char* str, int pixelH, unsigned color);
extern "C" int bob_gdi_text_width(const char* str, int pixelH);
extern "C" int bob_gdi_text(int x, int y, const char* str, int pixelH, unsigned color)
{
	stbtt_fontinfo* fnt = cur_font();
	if (!fnt || !str || pixelH <= 0) return 0;
	bob_text_trace(str, x, y, pixelH, color);
	int fbw, fbh; unsigned* fb = bob_gdi_dc_bits(&fbw, &fbh);
	if (!fb) return 0;
	return text_into(fb, fbw, fbh, 1, x, y, str, pixelH, color);
}
extern "C" int bob_font_text_into(unsigned* buf, int w, int h, int x, int y, const char* str, int pixelH, unsigned color, int face)
{
	const int keep = g_curFace; bob_gdi_set_face(face);
	int r = (buf && str && pixelH > 0 && cur_font()) ? text_into(buf, w, h, 0, x, y, str, pixelH, color) : 0;
	g_curFace = keep; return r;
}
extern "C" int bob_font_text_width(const char* str, int pixelH, int face)
{
	const int keep = g_curFace; bob_gdi_set_face(face);
	int r = bob_gdi_text_width(str, pixelH);
	g_curFace = keep; return r;
}
static int text_into(unsigned* fb, int fbw, int fbh, int clip, int x, int y, const char* str, int pixelH, unsigned color)
{
	stbtt_fontinfo* fnt = cur_font();
	float scale = stbtt_ScaleForPixelHeight(fnt, (float)pixelH);
	int ascent; stbtt_GetFontVMetrics(fnt, &ascent, NULL, NULL);
	int baseline = y + (int)(ascent * scale + 0.5f);
	unsigned cr = (color >> 16) & 0xff, cg = (color >> 8) & 0xff, cb = color & 0xff;
	float penx = (float)x;
	for (const unsigned char* p = (const unsigned char*)str; *p; p++) {
		int x0, y0, x1, y1;
		stbtt_GetCodepointBitmapBox(fnt, *p, scale, scale, &x0, &y0, &x1, &y1);
		int gw = x1 - x0, gh = y1 - y0;
		if (gw > 0 && gh > 0) {
			unsigned char* glyph = (unsigned char*)calloc((size_t)gw * gh, 1);
			stbtt_MakeCodepointBitmap(fnt, glyph, gw, gh, gw, scale, scale, *p);
			int ox = (int)penx + x0, oy = baseline + y0;
			for (int gy = 0; gy < gh; gy++) for (int gx = 0; gx < gw; gx++) {
				int a = glyph[gy * gw + gx]; if (!a) continue;
				int px = ox + gx, py = oy + gy;
				if (px < 0 || px >= fbw || py < 0 || py >= fbh) continue;
				if (clip && tx_clipped(px, py)) continue;
				unsigned* d = &fb[(size_t)py * fbw + px];
				unsigned db = (*d) & 0xff, dg = ((*d) >> 8) & 0xff, dr = ((*d) >> 16) & 0xff;
				int r = (cr * a + dr * (255 - a)) / 255;
				int g = (cg * a + dg * (255 - a)) / 255;
				int b = (cb * a + db * (255 - a)) / 255;
				*d = 0xFF000000u | ((unsigned)r << 16) | ((unsigned)g << 8) | (unsigned)b;
			}
			free(glyph);
		}
		int aw; stbtt_GetCodepointHMetrics(fnt, *p, &aw, NULL);
		penx += aw * scale;
		if (p[1]) penx += stbtt_GetCodepointKernAdvance(fnt, p[0], p[1]) * scale;
	}
	return (int)penx - x;
}

extern "C" void bob_gdi_line(int x0, int y0, int x1, int y1, unsigned color)
{
	int fbw, fbh; unsigned* fb = bob_gdi_dc_bits(&fbw, &fbh);
	if (!fb) return;
	unsigned px = 0xFF000000u | (color & 0xFFFFFF);
	int dx = x1 - x0, dy = y1 - y0;
	int adx = dx < 0 ? -dx : dx, ady = dy < 0 ? -dy : dy;
	int sx = dx < 0 ? -1 : 1, sy = dy < 0 ? -1 : 1;
	int err = (adx > ady ? adx : -ady) / 2, e2;
	for (;;) {
		if (x0 >= 0 && x0 < fbw && y0 >= 0 && y0 < fbh) fb[(size_t)y0 * fbw + x0] = px;
		if (x0 == x1 && y0 == y1) break;
		e2 = err;
		if (e2 > -adx) { err -= ady; x0 += sx; }
		if (e2 <  ady) { err += adx; y0 += sy; }
	}
}

extern "C" int bob_gdi_text_width(const char* str, int pixelH)
{
	stbtt_fontinfo* fnt = cur_font();
	if (!fnt || !str || pixelH <= 0) return 0;
	float scale = stbtt_ScaleForPixelHeight(fnt, (float)pixelH);
	float penx = 0;
	for (const unsigned char* p = (const unsigned char*)str; *p; p++) {
		int aw; stbtt_GetCodepointHMetrics(fnt, *p, &aw, NULL);
		penx += aw * scale;
		if (p[1]) penx += stbtt_GetCodepointKernAdvance(fnt, p[0], p[1]) * scale;
	}
	return (int)penx;
}
