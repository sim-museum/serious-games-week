// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <string>
#include <vector>

namespace replaylab {

enum Face { SANS = 0, SANS_BOLD = 1, MONO = 2, MONO_BOLD = 3, NFACES = 4 };

struct GlyphInfo {
    int code, bx, by, w, h;
    float adv;
    int off;
};

struct FaceData {
    std::vector<GlyphInfo> glyphs;
    std::vector<unsigned char> alpha;
    double asc = 1, desc = 0.25;
    int master = 48;
};

const FaceData& face_data(Face f);
const GlyphInfo* glyph_for(Face f, int code);
int utf8_next(const std::string& s, size_t& i);

double text_width(const std::string& s, Face f, double px);
double font_ascent(Face f, double px);
double font_height(Face f, double px);

}
