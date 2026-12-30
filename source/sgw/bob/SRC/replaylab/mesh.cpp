// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "mesh.h"

#include <algorithm>
#include <cmath>
#include <functional>
#include <map>
#include <fstream>
#include <sstream>
#include <mutex>
#include <cstdlib>
#include <cctype>

namespace replaylab {

namespace {

typedef std::array<int, 3> F3;

struct MeshB {
    Model m;
    void add(const std::vector<V3>& verts, std::vector<F3> faces, const std::vector<double>& shade) {
        V3 c;
        for (auto& p : verts) c = c + p;
        c = c * (1.0 / verts.size());
        for (auto& f : faces) {
            const V3 &A = verts[f[0]], &B = verts[f[1]], &D = verts[f[2]];
            V3 nrm = (B - A).cross(D - A);
            V3 mid = (A + B + D) * (1.0 / 3) - c;
            if (!(nrm.dot(mid) >= 0)) std::swap(f[1], f[2]);
        }
        int n = (int)m.v.size();
        m.v.insert(m.v.end(), verts.begin(), verts.end());
        for (auto& f : faces) m.f.push_back({f[0] + n, f[1] + n, f[2] + n});
        for (size_t i = 0; i < faces.size(); i++) m.sh.push_back(shade[i]);
    }
    void add(const std::vector<V3>& verts, const std::vector<F3>& faces, double shade) {
        add(verts, faces, std::vector<double>(faces.size(), shade));
    }
};

struct P2 { double a, b; };

double& comp(V3& q, int i) { return i == 0 ? q.x : i == 1 ? q.y : q.z; }

void poly_prism(const std::vector<P2>& poly, double lo, double hi, int axis, double shade, MeshB& mesh) {
    int n = (int)poly.size();
    int others[2], k = 0;
    for (int a = 0; a < 3; a++) if (a != axis) others[k++] = a;
    std::vector<V3> verts;
    for (double z : {lo, hi})
        for (auto& p : poly) {
            V3 q;
            comp(q, others[0]) = p.a;
            comp(q, others[1]) = p.b;
            comp(q, axis) = z;
            verts.push_back(q);
        }
    std::vector<F3> faces;
    for (int i = 1; i < n - 1; i++) {
        faces.push_back({0, i + 1, i});
        faces.push_back({n, n + i, n + i + 1});
    }
    for (int i = 0; i < n; i++) {
        int j = (i + 1) % n;
        faces.push_back({i, j, n + j});
        faces.push_back({i, n + j, n + i});
    }
    mesh.add(verts, faces, shade);
}

void fuselage(MeshB& mesh, const std::vector<P2>& profile, int sides, double zoff, std::function<double(int)> shade_fn) {
    std::vector<V3> verts;
    for (auto& pr : profile)
        for (int k = 0; k < sides; k++)
            verts.push_back(V3(pr.a, pr.b * std::cos(2 * M_PI * k / sides), zoff + pr.b * std::sin(2 * M_PI * k / sides)));
    std::vector<F3> faces;
    std::vector<double> shades;
    int nr = (int)profile.size();
    for (int i = 0; i < nr - 1; i++) {
        double shade = shade_fn ? shade_fn(i) : 1.0;
        for (int k = 0; k < sides; k++) {
            int k2 = (k + 1) % sides, a = i * sides + k, b = i * sides + k2;
            faces.push_back({a, b, b + sides});
            faces.push_back({a, b + sides, a + sides});
            double s = shade * (k == sides / 4 ? 1.12 : 1.0);
            shades.push_back(s);
            shades.push_back(s);
        }
    }
    for (int cap = 0; cap < 2; cap++) {
        int ring = cap == 0 ? 0 : nr - 1;
        bool flip = cap == 1;
        int c = (int)verts.size();
        verts.push_back(V3(profile[ring].a, 0.0, zoff));
        for (int k = 0; k < sides; k++) {
            int a = ring * sides + k, b = ring * sides + (k + 1) % sides;
            faces.push_back(flip ? F3{c, b, a} : F3{c, a, b});
            shades.push_back(cap == 0 ? 0.45 : 0.35);
        }
    }
    mesh.add(verts, faces, shades);
}

void wing(MeshB& m, double root_le, double root_te, double tip_le, double tip_te, double span, double z,
          double thick = 0.025, double root_s = 0.12) {
    std::vector<P2> poly = {{root_le, root_s}, {tip_le, span}, {tip_te, span}, {root_te, root_s}};
    for (int sgn : {1, -1}) {
        std::vector<P2> p;
        for (auto& q : poly) p.push_back({q.a, sgn * q.b});
        if (sgn == -1) std::reverse(p.begin(), p.end());
        poly_prism(p, z - thick, z + thick, 2, 1.0, m);
    }
}

void fin(MeshB& m, const std::vector<P2>& pts, double half = 0.02, double shade = 1.0) {
    poly_prism(pts, -half, half, 1, shade, m);
}

Model sabre() {
    MeshB m;
    std::vector<P2> prof = {{1.0, 0.0}, {0.97, 0.13}, {0.80, 0.16}, {0.35, 0.17}, {-0.2, 0.15}, {-0.7, 0.11}, {-1.0, 0.07}};
    fuselage(m, prof, 10, 0.0, [](int i) { return i == 0 ? 0.5 : 1.0; });
    fuselage(m, {{0.30, 0.0}, {0.18, 0.10}, {-0.12, 0.10}, {-0.32, 0.0}}, 8, 0.13, [](int) { return 1.5; });
    wing(m, 0.28, -0.32, -0.38, -0.62, 0.98, -0.07);
    fin(m, {{-0.62, 0.05}, {-0.98, 0.05}, {-1.08, 0.50}, {-0.92, 0.50}});
    wing(m, -0.74, -1.0, -0.98, -1.12, 0.40, 0.02, 0.02, 0.05);
    return m.m;
}

Model mig15() {
    MeshB m;
    std::vector<P2> prof = {{1.0, 0.0}, {0.96, 0.15}, {0.75, 0.19}, {0.2, 0.2}, {-0.35, 0.17}, {-0.8, 0.13}, {-1.05, 0.10}};
    fuselage(m, prof, 10, 0.0, [](int i) { return i == 0 ? 0.5 : 1.0; });
    fuselage(m, {{0.28, 0.0}, {0.16, 0.10}, {-0.10, 0.10}, {-0.30, 0.0}}, 8, 0.16, [](int) { return 1.5; });
    wing(m, 0.22, -0.40, -0.40, -0.66, 0.97, 0.0);
    for (double s : {0.42, 0.70}) {
        double le = 0.22 - 0.729 * (s - 0.12), te = -0.40 - 0.306 * (s - 0.12);
        for (int sgn : {1, -1})
            poly_prism({{te, -0.05}, {le, -0.05}, {le, 0.09}, {te + 0.12, 0.09}}, sgn * s - 0.012, sgn * s + 0.012, 1, 1.3, m);
    }
    fin(m, {{-0.55, 0.08}, {-1.02, 0.08}, {-1.18, 0.70}, {-1.00, 0.70}});
    wing(m, -0.92, -1.12, -1.10, -1.22, 0.42, 0.50, 0.02, 0.03);
    return m.m;
}

double interp1(double x, const std::vector<double>& xs, const std::vector<double>& ys) {
    if (x <= xs.front()) return ys.front();
    if (x >= xs.back()) return ys.back();
    size_t i = std::upper_bound(xs.begin(), xs.end(), x) - xs.begin();
    double t = (x - xs[i - 1]) / (xs[i] - xs[i - 1]);
    return ys[i - 1] + (ys[i] - ys[i - 1]) * t;
}

}

const Model* model_for(const std::string& kind) {
    static std::map<std::string, Model> cache;
    if (kind != "sabre" && kind != "mig") return nullptr;
    auto it = cache.find(kind);
    if (it == cache.end()) it = cache.emplace(kind, kind == "sabre" ? sabre() : mig15()).first;
    return &it->second;
}

struct ShapeBlob { const char* key; const char* text; };
extern const ShapeBlob RL_SHAPE_BLOBS[];
extern const int RL_SHAPE_COUNT;

std::string shape_key(const std::string& name) {
    std::string k;
    for (char c : name) k += std::isalnum((unsigned char)c) ? (char)std::tolower((unsigned char)c) : '_';
    return k;
}

static bool parse_shape(const std::string& text, Shape& s) {
    std::istringstream in(text);
    std::string line;
    while (std::getline(in, line)) {
        if (line.size() < 2 || line[0] == '#') continue;
        std::istringstream ls(line.substr(1));
        if (line[0] == 'v') {
            double x, y, z;
            if (ls >> x >> y >> z) s.v.push_back(V3(x, y, z));
        } else if (line[0] == 'f') {
            int a, b, c, r, g, bl;
            if (ls >> a >> b >> c >> r >> g >> bl && a >= 1 && b >= 1 && c >= 1 && a <= (int)s.v.size() && b <= (int)s.v.size() &&
                c <= (int)s.v.size()) {
                s.f.push_back({a - 1, b - 1, c - 1});
                s.col.push_back({r / 255.f, g / 255.f, bl / 255.f});
            }
        }
    }
    if (s.f.empty()) return false;
    double ymin = 1e30, ymax = -1e30;
    for (auto& p : s.v) { ymin = std::min(ymin, p.y); ymax = std::max(ymax, p.y); }
    s.span = ymax - ymin;
    s.halfspan = std::max(std::fabs(ymin), std::fabs(ymax));
    return true;
}

const Shape* shape_for(const std::string& acmi_name) {
    static std::map<std::string, std::unique_ptr<Shape>> cache;
    static std::mutex mu;
    std::lock_guard<std::mutex> lk(mu);
    std::string key = shape_key(acmi_name);
    auto it = cache.find(key);
    if (it != cache.end()) return it->second.get();
    std::unique_ptr<Shape> sh(new Shape);
    bool ok = false;
    if (const char* dir = std::getenv("REPLAYLAB_SHAPE_DIR")) {
        std::ifstream f(std::string(dir) + "/" + key + ".mesh");
        if (f) {
            std::stringstream ss;
            ss << f.rdbuf();
            ok = parse_shape(ss.str(), *sh);
        }
    }
    for (int i = 0; i < RL_SHAPE_COUNT && !ok; i++)
        if (key == RL_SHAPE_BLOBS[i].key) { *sh = Shape(); ok = parse_shape(RL_SHAPE_BLOBS[i].text, *sh); }
    if (!ok) sh.reset();
    return (cache[key] = std::move(sh)).get();
}

std::shared_ptr<Geom> terrain_mesh(const HeightGrid& g, const double box[4], double margin, int max_side, double vscale,
                                   const double origin[2], double floor_m) {
    double u0 = box[0] - margin, u1 = box[1] + margin, v0 = box[2] - margin, v1 = box[3] + margin;
    double step = std::max(g.cell, std::ceil(std::max(u1 - u0, v1 - v0) / max_side / g.cell) * g.cell);
    double ustart = std::floor(u0 / step) * step, vstart = std::floor(v0 / step) * step;
    int nx = (int)std::ceil((u1 + step - ustart) / step), ny = (int)std::ceil((v1 + step - vstart) / step);
    const double du = (ustart + step) - ustart, dv = (vstart + step) - vstart;
    std::vector<double> H((size_t)nx * ny), Z((size_t)nx * ny);
    for (int j = 0; j < ny; j++)
        for (int i = 0; i < nx; i++) {
            double h = g.height_at(ustart + i * du, vstart + j * dv);
            H[(size_t)j * nx + i] = h;
            Z[(size_t)j * nx + i] = (h - floor_m) * vscale;
        }
    auto grad = [&](int j, int i, bool along_x) {
        int n = along_x ? nx : ny, k = along_x ? i : j;
        auto at = [&](int kk) { return along_x ? Z[(size_t)j * nx + kk] : Z[(size_t)kk * nx + i]; };
        if (n < 2) return 0.0;
        if (k == 0) return (at(1) - at(0)) / step;
        if (k == n - 1) return (at(n - 1) - at(n - 2)) / step;
        return (at(k + 1) - at(k - 1)) / (2 * step);
    };
    auto geom = std::make_shared<Geom>();
    geom->pos.reserve((size_t)nx * ny * 3);
    geom->col.reserve((size_t)nx * ny * 4);
    for (int j = 0; j < ny; j++)
        for (int i = 0; i < nx; i++) {
            double gx = grad(j, i, true), gy = grad(j, i, false);
            V3 n = V3(-gx, -gy, 1.0).unit();
            double shade = std::min(std::max(0.55 + 0.6 * (n.x * 0.35 + n.y * 0.45 + n.z * 0.82), 0.5), 1.15);
            double rgb[3];
            g.colour(H[(size_t)j * nx + i], rgb);
            geom->pos.push_back((float)(ustart + i * du - origin[0]));
            geom->pos.push_back((float)(vstart + j * dv - origin[1]));
            geom->pos.push_back((float)Z[(size_t)j * nx + i]);
            for (int k = 0; k < 3; k++) geom->col.push_back((float)std::min(std::max(rgb[k] * shade, 0.0), 1.0));
            geom->col.push_back(1.0f);
        }
    for (int j = 0; j + 1 < ny; j++)
        for (int i = 0; i + 1 < nx; i++) {
            uint32_t a = j * nx + i, b = a + 1, c = a + nx + 1, d = a + nx;
            for (uint32_t q : {a, b, c, a, c, d}) geom->idx.push_back(q);
        }
    return geom;
}

std::shared_ptr<Geom> make_sky() {
    std::vector<double> sd = {-90, -4, 0, 4, 20, 50, 90};
    std::vector<std::array<double, 3>> sc = {{0.70, 0.80, 0.66}, {0.72, 0.81, 0.68}, {0.80, 0.88, 0.90}, {0.80, 0.90, 0.97},
                                             {0.64, 0.80, 0.96}, {0.50, 0.72, 0.94}, {0.38, 0.62, 0.90}};
    double lats[] = {-90, -40, -10, -4, 0, 2, 5, 10, 20, 35, 50, 70, 90};
    const int nl = 13, cols = 40;
    auto g = std::make_shared<Geom>();
    for (int i = 0; i < nl; i++) {
        double c[3];
        for (int k = 0; k < 3; k++) {
            std::vector<double> ys;
            for (auto& s : sc) ys.push_back(s[k]);
            c[k] = interp1(lats[i], sd, ys);
        }
        double la = lats[i] * M_PI / 180;
        for (int j = 0; j < cols; j++) {
            double lo = 2 * M_PI * j / cols;
            g->pos.push_back((float)(SKY_R * std::cos(la) * std::cos(lo)));
            g->pos.push_back((float)(SKY_R * std::cos(la) * std::sin(lo)));
            g->pos.push_back((float)(SKY_R * std::sin(la)));
            for (int k = 0; k < 3; k++) g->col.push_back((float)c[k]);
            g->col.push_back(1.0f);
        }
    }
    for (int i = 0; i + 1 < nl; i++)
        for (int j = 0; j < cols; j++) {
            uint32_t a = i * cols + j, b = i * cols + (j + 1) % cols, c = a + cols, d = b + cols;
            for (uint32_t q : {a, b, d, a, d, c}) g->idx.push_back(q);
        }
    return g;
}

std::shared_ptr<Geom> make_ground() {
    auto g = std::make_shared<Geom>();
    const double h = 500000.0;
    double v[4][2] = {{-h, -h}, {h, -h}, {h, h}, {-h, h}};
    for (auto& p : v) {
        g->pos.push_back((float)p[0]);
        g->pos.push_back((float)p[1]);
        g->pos.push_back(-3.0f);
        for (float c : {0.62f, 0.76f, 0.58f, 1.0f}) g->col.push_back(c);
    }
    g->idx = {0, 1, 2, 0, 2, 3};
    return g;
}

}
