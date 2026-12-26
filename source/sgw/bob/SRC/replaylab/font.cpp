// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "font.h"

#include <cmath>

namespace replaylab {

namespace {
struct RlGlyph { int code, bx, by, w, h; float adv; int off; };
#include "font_data.inc"

std::vector<unsigned char> b64(const char* s) {
    const char* a = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    int T[256];
    for (int i = 0; i < 256; i++) T[i] = -1;
    for (int i = 0; i < 64; i++) T[(unsigned char)a[i]] = i;
    std::vector<unsigned char> out;
    unsigned acc = 0;
    int bits = 0;
    for (; *s; s++) {
        int v = T[(unsigned char)*s];
        if (v < 0) continue;
        acc = (acc << 6) | (unsigned)v;
        bits += 6;
        if (bits >= 8) { bits -= 8; out.push_back((unsigned char)(acc >> bits)); acc &= (1u << bits) - 1; }
    }
    return out;
}

template <size_t N>
void fill(FaceData& d, const RlGlyph (&g)[N], const char* data, double asc, double desc) {
    for (auto& x : g) d.glyphs.push_back({x.code, x.bx, x.by, x.w, x.h, x.adv, x.off});
    d.alpha = b64(data);
    d.asc = asc;
    d.desc = desc;
    d.master = RL_FONT_MASTER;
}

struct All {
    FaceData f[NFACES];
    All() {
        fill(f[SANS], RL_SANS_GLYPHS, RL_SANS_DATA, RL_SANS_ASC, RL_SANS_DESC);
        fill(f[SANS_BOLD], RL_SANSB_GLYPHS, RL_SANSB_DATA, RL_SANSB_ASC, RL_SANSB_DESC);
        fill(f[MONO], RL_MONO_GLYPHS, RL_MONO_DATA, RL_MONO_ASC, RL_MONO_DESC);
        fill(f[MONO_BOLD], RL_MONOB_GLYPHS, RL_MONOB_DATA, RL_MONOB_ASC, RL_MONOB_DESC);
    }
};
const All& all() { static All a; return a; }
}

const FaceData& face_data(Face f) { return all().f[f]; }

const GlyphInfo* glyph_for(Face f, int code) {
    for (auto& g : face_data(f).glyphs) if (g.code == code) return &g;
    return nullptr;
}

int utf8_next(const std::string& s, size_t& i) {
    unsigned char c = (unsigned char)s[i++];
    if (c < 0x80) return c;
    int n = c >= 0xF0 ? 3 : c >= 0xE0 ? 2 : c >= 0xC0 ? 1 : -1;
    if (n < 0) return 0xFFFD;
    int cp = c & (0x3F >> n);
    for (int k = 0; k < n; k++) {
        if (i >= s.size() || ((unsigned char)s[i] & 0xC0) != 0x80) return 0xFFFD;
        cp = (cp << 6) | ((unsigned char)s[i++] & 0x3F);
    }
    return cp;
}

double text_width(const std::string& s, Face f, double px) {
    const FaceData& d = face_data(f);
    double w = 0;
    for (size_t i = 0; i < s.size();) {
        const GlyphInfo* g = glyph_for(f, utf8_next(s, i));
        if (!g) g = glyph_for(f, '?');
        if (g) w += g->adv;
    }
    return w * px / d.master;
}

double font_ascent(Face f, double px) { return std::floor(face_data(f).asc * px + 0.5); }
double font_height(Face f, double px) { return font_ascent(f, px) + std::floor(face_data(f).desc * px + 0.5); }

}
