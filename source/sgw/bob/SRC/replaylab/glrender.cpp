// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "glrender.h"

#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <cstring>
#include <vector>

#ifdef __APPLE__
#include <OpenGL/gl.h>
#else
#define GL_GLEXT_PROTOTYPES 1
#include <GL/gl.h>
#endif

namespace replaylab {

namespace {

void mat(const M4& m, double out[16]) {
    for (int r = 0; r < 4; r++)
        for (int c = 0; c < 4; c++) out[c * 4 + r] = m.a[r][c];
}

void quad(double x, double y, double w, double h) {
    glVertex2d(x, y); glVertex2d(x + w, y); glVertex2d(x + w, y + h); glVertex2d(x, y + h);
}

void colour(const float* c) { glColor4f(c[0], c[1], c[2], c[3]); }

int g_viewport_h = 0, g_vp_x = 0, g_vp_y = 0, g_vp_w = 0;
float g_lod_bias = getenv("RL_LOD") ? (float)atof(getenv("RL_LOD")) : 0.0f;

struct Atlas {
    unsigned tex = 0;
    int w = 512, h = 0;
    struct Uv { float u0, v0, u1, v1; bool ok; };
    std::vector<Uv> uv;
};
Atlas g_atlas[NFACES];

#ifndef GL_GENERATE_MIPMAP
#define GL_GENERATE_MIPMAP 0x8191
#endif

void build_atlas(Face face, Atlas& a) {
    const FaceData& d = face_data(face);
    const int PAD = 4;
    int x = PAD, y = PAD, rowh = 0;
    std::vector<std::pair<int, int>> pos(d.glyphs.size());
    for (size_t i = 0; i < d.glyphs.size(); i++) {
        const GlyphInfo& g = d.glyphs[i];
        if (g.w == 0 || g.h == 0) continue;
        if (x + g.w + PAD > a.w) { x = PAD; y += rowh + PAD; rowh = 0; }
        pos[i] = {x, y};
        x += g.w + PAD;
        rowh = std::max(rowh, g.h);
    }
    int need = y + rowh + PAD;
    a.h = 64;
    while (a.h < need) a.h *= 2;
    std::vector<unsigned char> px((size_t)a.w * a.h, 0);
    a.uv.assign(d.glyphs.size(), Atlas::Uv{0, 0, 0, 0, false});
    for (size_t i = 0; i < d.glyphs.size(); i++) {
        const GlyphInfo& g = d.glyphs[i];
        if (g.w == 0 || g.h == 0) continue;
        for (int r = 0; r < g.h; r++)
            std::memcpy(&px[(size_t)(pos[i].second + r) * a.w + pos[i].first], &d.alpha[g.off + (size_t)r * g.w], g.w);
        a.uv[i] = {(float)pos[i].first / a.w, (float)pos[i].second / a.h, (float)(pos[i].first + g.w) / a.w,
                   (float)(pos[i].second + g.h) / a.h, true};
    }
    glGenTextures(1, &a.tex);
    glBindTexture(GL_TEXTURE_2D, a.tex);
    glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
    glTexParameteri(GL_TEXTURE_2D, GL_GENERATE_MIPMAP, GL_TRUE);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_ALPHA, a.w, a.h, 0, GL_ALPHA, GL_UNSIGNED_BYTE, px.data());
}

void draw_text(const Prim& p) {
    const Face face = p.face;
    Atlas& a = g_atlas[face];
    if (!a.tex) build_atlas(face, a);
    const FaceData& d = face_data(face);
    const double s = p.px / d.master;
    const double ca = std::cos(p.rot), sa = std::sin(p.rot);
    glEnable(GL_TEXTURE_2D);
    glBindTexture(GL_TEXTURE_2D, a.tex);
    glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE);
    glTexEnvf(0x8500, 0x8501, g_lod_bias);
    colour(p.stroke);
    glBegin(GL_QUADS);
    double pen = 0;
    for (size_t i = 0; i < p.text.size();) {
        int code = utf8_next(p.text, i);
        const GlyphInfo* g = glyph_for(face, code);
        if (!g) g = glyph_for(face, '?');
        if (!g) continue;
        if (g->w > 0) {
            const Atlas::Uv& u = a.uv[g - &d.glyphs[0]];
            double ox = std::floor(pen + 0.5);
            double lx0 = ox + g->bx * s, lx1 = ox + (g->bx + g->w) * s, ly0 = -g->by * s, ly1 = (-g->by + g->h) * s;
            double bx = p.x, by = p.y;
            if (p.rot == 0) { bx = std::floor(bx + 0.5); by = std::floor(by + 0.5); }
            auto V = [&](double lx, double ly, float tu, float tv) {
                glTexCoord2f(tu, tv);
                glVertex2d(bx + lx * ca - ly * sa, by + lx * sa + ly * ca);
            };
            V(lx0, ly0, u.u0, u.v0); V(lx1, ly0, u.u1, u.v0); V(lx1, ly1, u.u1, u.v1); V(lx0, ly1, u.u0, u.v1);
        }
        pen += g->adv * s;
    }
    glEnd();
    glDisable(GL_TEXTURE_2D);
}

void line_seg(double x0, double y0, double x1, double y1) {
    glVertex2d(x0, y0);
    glVertex2d(x1, y1);
}

void draw_prim(const Prim& p) {
    switch (p.kind) {
        case Prim::Rect:
            if (p.fill[3] > 0) { colour(p.fill); glBegin(GL_QUADS); quad(p.x, p.y, p.w, p.h); glEnd(); }
            if (p.sw > 0) {
                colour(p.stroke);
                double s = p.sw;
                glBegin(GL_QUADS);
                quad(p.x - s / 2, p.y - s / 2, p.w + s, s);
                quad(p.x - s / 2, p.y + p.h - s / 2, p.w + s, s);
                quad(p.x - s / 2, p.y + s / 2, s, p.h - s);
                quad(p.x + p.w - s / 2, p.y + s / 2, s, p.h - s);
                glEnd();
            }
            break;
        case Prim::Line:
            colour(p.stroke);
            glLineWidth(p.sw > 0 ? p.sw : 1.0f);
            glEnable(GL_LINE_SMOOTH);
            glBegin(GL_LINES);
            {
                double sw = p.sw > 0 ? p.sw : 1.0, dx = p.w - p.x, dy = p.h - p.y, len = std::hypot(dx, dy);
                if (len <= 0) len = 1e-9;
                double ux = dx / len, uy = dy / len, h = sw / 2;
                if (p.dash) {
                    for (double t = 0; t < len; t += 6 * sw) {
                        double t1 = std::min(len, t + 4 * sw);
                        line_seg(p.x + ux * (t - h), p.y + uy * (t - h), p.x + ux * (t1 + h), p.y + uy * (t1 + h));
                    }
                } else {
                    line_seg(p.x - ux * h, p.y - uy * h, p.w + ux * h, p.h + uy * h);
                }
            }
            glEnd();
            glDisable(GL_LINE_SMOOTH);
            break;
        case Prim::Ellipse:
            if (p.fill[3] > 0) {
                colour(p.fill);
                glBegin(GL_TRIANGLE_FAN);
                glVertex2d(p.x, p.y);
                for (int i = 0; i <= 32; i++) glVertex2d(p.x + p.w * std::cos(i * M_PI / 16), p.y + p.h * std::sin(i * M_PI / 16));
                glEnd();
            }
            if (p.sw > 0) {
                colour(p.stroke);
                glLineWidth(p.sw);
                glEnable(GL_LINE_SMOOTH);
                glBegin(GL_LINE_LOOP);
                for (int i = 0; i < 48; i++) glVertex2d(p.x + p.w * std::cos(i * M_PI / 24), p.y + p.h * std::sin(i * M_PI / 24));
                glEnd();
                glDisable(GL_LINE_SMOOTH);
            }
            break;
        case Prim::Clip:
            if (p.on) {
                int x0 = (int)std::lround(p.x), y0 = (int)std::lround(p.y), x1 = (int)std::lround(p.x + p.w), y1 = (int)std::lround(p.y + p.h);
                glEnable(GL_SCISSOR_TEST);
                glScissor(g_vp_x + x0, g_vp_y + g_viewport_h - y1, std::max(0, x1 - x0), std::max(0, y1 - y0));
            } else {
                glScissor(g_vp_x, g_vp_y, g_vp_w, g_viewport_h);
            }
            break;
        case Prim::Poly: {
            size_t n = p.pts.size() / 2;
            colour(p.fill);
            glBegin(GL_TRIANGLE_FAN);
            for (size_t i = 0; i < n; i++) glVertex2d(p.pts[2 * i], p.pts[2 * i + 1]);
            glEnd();
            if (p.sw > 0) {
                colour(p.stroke);
                glLineWidth(p.sw);
                glEnable(GL_LINE_SMOOTH);
                glBegin(GL_LINE_LOOP);
                for (size_t i = 0; i < n; i++) glVertex2d(p.pts[2 * i], p.pts[2 * i + 1]);
                glEnd();
                glDisable(GL_LINE_SMOOTH);
            }
            break;
        }
        case Prim::Text:
            draw_text(p);
            break;
        case Prim::Strip: {
            colour(p.stroke);
            glLineWidth(p.sw > 0 ? p.sw : 1.0f);
            glEnable(GL_LINE_SMOOTH);
            bool open = false;
            for (size_t i = 0; i + 1 < p.pts.size(); i += 2) {
                if (std::isnan(p.pts[i]) || std::isnan(p.pts[i + 1])) { if (open) glEnd(); open = false; continue; }
                if (!open) { glBegin(GL_LINE_STRIP); open = true; }
                glVertex2d(p.pts[i], p.pts[i + 1]);
            }
            if (open) glEnd();
            glDisable(GL_LINE_SMOOTH);
            break;
        }
    }
}

}

void gl_render(const Frame& f, int vx, int vy) {
    g_vp_x = vx; g_vp_y = vy;
    glViewport(vx, vy, f.w, f.h);
    glEnable(GL_SCISSOR_TEST);
    glScissor(vx, vy, f.w, f.h);
    g_vp_w = f.w; g_viewport_h = f.h;
    glClearColor(f.bg[0], f.bg[1], f.bg[2], 1.0f);
    glClearDepth(1.0);
    glDepthMask(GL_TRUE);
    glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
    glDisable(GL_LIGHTING);
    glDisable(GL_CULL_FACE);
    glDisable(GL_FOG);
    glDisable(GL_TEXTURE_2D);
    glShadeModel(GL_SMOOTH);
    glDepthFunc(GL_LESS);
    double m[16];
    glMatrixMode(GL_PROJECTION);
    mat(f.proj, m);
    glLoadMatrixd(m);
    glMatrixMode(GL_MODELVIEW);
    glEnableClientState(GL_VERTEX_ARRAY);
    glEnableClientState(GL_COLOR_ARRAY);
    for (const Item& it : f.items) {
        if (!it.g || it.g->idx.empty()) continue;
        mat(f.view * it.model, m);
        glLoadMatrixd(m);
        glEnable(GL_DEPTH_TEST);
        if (it.bias) { glEnable(GL_POLYGON_OFFSET_FILL); glPolygonOffset(4.0f, 4.0f); }
        else glDisable(GL_POLYGON_OFFSET_FILL);
        if (it.blend) {
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        } else {
            glDisable(GL_BLEND);
        }
        if (it.lines) {
            glLineWidth(it.width);
            if (it.smooth) { glEnable(GL_LINE_SMOOTH); glHint(GL_LINE_SMOOTH_HINT, GL_NICEST); }
            else glDisable(GL_LINE_SMOOTH);
        }
        glVertexPointer(3, GL_FLOAT, 0, it.g->pos.data());
        glColorPointer(4, GL_FLOAT, 0, it.g->col.data());
        glDrawElements(it.lines ? GL_LINES : GL_TRIANGLES, (GLsizei)it.g->idx.size(), GL_UNSIGNED_INT, it.g->idx.data());
    }
    glDisableClientState(GL_VERTEX_ARRAY);
    glDisableClientState(GL_COLOR_ARRAY);
    glDisable(GL_POLYGON_OFFSET_FILL);
    glDisable(GL_LINE_SMOOTH);
    if (!f.overlay.empty()) {
        glDisable(GL_DEPTH_TEST);
        glEnable(GL_BLEND);
        glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        glMatrixMode(GL_PROJECTION);
        glLoadIdentity();
        glOrtho(0, f.w, f.h, 0, -1, 1);
        glMatrixMode(GL_MODELVIEW);
        glLoadIdentity();
        g_viewport_h = f.h;
        for (const Prim& p : f.overlay) draw_prim(p);
        glDisable(GL_SCISSOR_TEST);
        glDisable(GL_BLEND);
    }
    glFinish();
}

}

namespace replaylab {
void gl_font_reset() {
    for (int i = 0; i < NFACES; i++) g_atlas[i].tex = 0;
}
}
