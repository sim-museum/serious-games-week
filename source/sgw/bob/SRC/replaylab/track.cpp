// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "track.h"

#include <algorithm>
#include <cstdio>

namespace replaylab {

namespace {
const double PI = 3.14159265358979323846;
const double DEG2RAD = PI / 180.0;
const double RAD2DEG = 180.0 / PI;

Array ffill(const Array& a) {
    Array out(a.size());
    size_t last = 0;
    for (size_t i = 0; i < a.size(); i++) {
        if (std::isfinite(a[i])) last = i;
        out[i] = a[last];
    }
    return out;
}

Array pick(const Array& a, const std::vector<char>& keep) {
    Array o; o.reserve(a.size());
    for (size_t i = 0; i < a.size(); i++) if (keep[i]) o.push_back(a[i]);
    return o;
}

bool any_finite(const Array& a) { for (double v : a) if (std::isfinite(v)) return true; return false; }

double median_diff(const Array& t) {
    Array d(t.size() - 1);
    for (size_t i = 0; i + 1 < t.size(); i++) d[i] = t[i + 1] - t[i];
    std::sort(d.begin(), d.end());
    size_t n = d.size();
    return n % 2 ? d[n / 2] : (d[n / 2 - 1] + d[n / 2]) / 2.0;
}

Array arange(double start, double stop, double step) {
    double len_f = std::ceil((stop - start) / step);
    size_t len = len_f > 0 ? (size_t)len_f : 0;
    double delta = (start + step) - start;
    Array o(len);
    for (size_t i = 0; i < len; i++) o[i] = i == 0 ? start : start + (double)i * delta;
    return o;
}
}

double py_mod(double a, double b) {
    double m = std::fmod(a, b);
    if (m != 0.0) { if ((b < 0) != (m < 0)) m += b; }
    else m = std::copysign(0.0, b);
    return m;
}

double np_interp(double x, const Array& xp, const Array& fp, double left, double right) {
    size_t n = xp.size();
    if (n == 0 || std::isnan(x)) return NaN;
    if (x < xp[0]) return left;
    if (x > xp[n - 1]) return right;
    if (x == xp[n - 1]) return fp[n - 1];
    size_t j = (size_t)(std::upper_bound(xp.begin(), xp.end(), x) - xp.begin()) - 1;
    if (j >= n - 1) return fp[n - 1];
    double slope = (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]);
    double r = slope * (x - xp[j]) + fp[j];
    if (std::isnan(r)) {
        r = slope * (x - xp[j + 1]) + fp[j + 1];
        if (std::isnan(r) && fp[j] == fp[j + 1]) r = fp[j];
    }
    return r;
}

Array np_interp(const Array& x, const Array& xp, const Array& fp) {
    Array o(x.size());
    for (size_t i = 0; i < x.size(); i++) o[i] = np_interp(x[i], xp, fp, fp.front(), fp.back());
    return o;
}

Array smooth(const Array& a, const Array& t, double window_s) {
    if (a.size() < 3 || window_s <= 0) return a;
    double dt = t.size() > 1 ? median_diff(t) : 0;
    long n = dt > 0 ? (long)std::nearbyint(window_s / dt) : 1;
    if (n < 2) return a;
    n |= 1;
    long N = (long)a.size();
    long pad = std::min(n / 2, N - 1);
    n = 2 * pad + 1;
    double k = 1.0 / (double)n;
    Array ap; ap.reserve(a.size() + 2 * pad);
    for (long j = pad; j >= 1; j--) ap.push_back(2 * a[0] - a[j]);
    ap.insert(ap.end(), a.begin(), a.end());
    for (long j = 1; j <= pad; j++) ap.push_back(2 * a[N - 1] - a[N - 1 - j]);
    Array out(a.size());
    for (long i = 0; i < N; i++) {
        double s = 0;
        for (long j = 0; j < n; j++) s += ap[i + j] * k;
        out[i] = s;
    }
    return out;
}

Array unwrap_deg(const Array& a) {
    size_t n = a.size();
    Array r(n);
    for (size_t i = 0; i < n; i++) r[i] = a[i] * DEG2RAD;
    Array out(n);
    if (n) out[0] = r[0];
    double acc = 0;
    for (size_t i = 1; i < n; i++) {
        double dd = r[i] - r[i - 1];
        double ddmod = py_mod(dd + PI, 2 * PI) - PI;
        if (ddmod == -PI && dd > 0) ddmod = PI;
        double corr = ddmod - dd;
        if (std::fabs(dd) < PI) corr = 0;
        acc += corr;
        out[i] = r[i] + acc;
    }
    for (auto& v : out) v *= RAD2DEG;
    return out;
}

Array np_gradient(const Array& f, const Array& x) {
    size_t n = f.size();
    if (n < 2 || x.size() < n) return Array(n, 0.0);
    Array out(n);
    Array dx(n - 1);
    for (size_t i = 0; i + 1 < n; i++) dx[i] = x[i + 1] - x[i];
    bool uniform = true;
    for (double d : dx) if (d != dx[0]) { uniform = false; break; }
    out[0] = (f[1] - f[0]) / dx[0];
    out[n - 1] = (f[n - 1] - f[n - 2]) / dx[n - 2];
    for (size_t i = 1; i + 1 < n; i++) {
        if (uniform) out[i] = (f[i + 1] - f[i - 1]) / (2.0 * dx[0]);
        else {
            double d1 = dx[i - 1], d2 = dx[i];
            double a = -(d2) / (d1 * (d1 + d2)), b = (d2 - d1) / (d1 * d2), c = d1 / (d2 * (d1 + d2));
            out[i] = a * f[i - 1] + b * f[i] + c * f[i + 1];
        }
    }
    return out;
}

Track::Track(const RawObject& r, const std::pair<double, double>* origin, double smooth_s, const std::string& lbl,
             const std::string& src)
    : raw(&r), label(lbl.empty() ? r.label() : lbl), source(src) {
    size_t n0 = r.t.size();
    std::vector<char> keep(n0, 1);
    for (size_t i = 1; i < n0; i++) keep[i] = (r.t[i] - r.t[i - 1]) > 0;
    t = pick(r.t, keep);
    Array P[NPOSE];
    for (int k = 0; k < NPOSE; k++) P[k] = pick(ffill(r.pose[k]), keep);
    Array x, y;
    if (any_finite(P[U]) && any_finite(P[V])) {
        x = P[U]; y = P[V]; frame = "uv";
    } else if (!t.empty()) {
        double lon0 = origin ? origin->first : P[LON][0], lat0 = origin ? origin->second : P[LAT][0];
        x.resize(t.size()); y.resize(t.size());
        double c = std::cos(lat0 * DEG2RAD);
        for (size_t i = 0; i < t.size(); i++) {
            x[i] = ((P[LON][i] - lon0) * DEG2RAD) * EARTH_R * c;
            y[i] = ((P[LAT][i] - lat0) * DEG2RAD) * EARTH_R;
        }
        char buf[96]; std::snprintf(buf, sizeof buf, "lonlat@%.5f,%.5f", lon0, lat0); frame = buf;
    }
    ch["x"] = x; ch["y"] = y; ch["alt"] = P[ALT]; ch["lon"] = P[LON]; ch["lat"] = P[LAT];
    for (int k : {ROLL, PITCH, YAW, HEADING}) if (any_finite(P[k])) ch[POSE_NAMES[k]] = P[k];
    for (auto& kv : r.channels) ch[kv.first] = pick(ffill(kv.second), keep);
    segments = find_segments();

    size_t n = t.size();
    static const char* const NAMES[] = {"gs", "tas", "vs", "sink", "dist", "course", "turn", "fpa", "g"};
    std::map<std::string, Array> der;
    for (auto nm : NAMES) der[nm] = Array(n, NaN);
    for (auto& s : segments) {
        auto d = derive(s.first, s.second, smooth_s);
        for (auto& kv : d) std::copy(kv.second.begin(), kv.second.end(), der[kv.first].begin() + s.first);
    }
    for (auto& kv : der) {
        if (kv.first == "dist" || !any_finite(kv.second)) continue;
        Array& v = kv.second;
        size_t first = 0;
        while (!std::isfinite(v[first])) first++;
        Array o(n);
        long last = -1;
        for (size_t i = 0; i < n; i++) { if (std::isfinite(v[i])) last = (long)i; o[i] = last < 0 ? v[first] : v[last]; }
        v = o;
    }
    Array dist(n, 0.0);
    double off = 0.0;
    for (auto& s : segments) {
        if (s.second == s.first) continue;
        for (size_t i = s.first; i < s.second; i++) dist[i] = der["dist"][i] + off;
        off = dist[s.second - 1];
    }
    der["dist"] = dist;
    for (auto& kv : der) ch[kv.first] = kv.second;
}

std::vector<std::pair<size_t, size_t>> Track::find_segments() const {
    size_t n = t.size();
    std::vector<std::pair<size_t, size_t>> out;
    if (n < 2) { out.push_back({0, n}); return out; }
    const Array &x = ch.at("x"), &y = ch.at("y"), &z = ch.at("alt");
    size_t start = 0;
    for (size_t i = 1; i < n; i++) {
        double dx = x[i] - x[i - 1], dy = y[i] - y[i - 1], dz = z[i] - z[i - 1];
        double step = std::sqrt(dx * dx + dy * dy + dz * dz);
        if (step / (t[i] - t[i - 1]) > JUMP_MS) { out.push_back({start, i}); start = i; }
    }
    out.push_back({start, n});
    return out;
}

Array Track::path_breaks(const Array& a) const {
    Array o = a;
    for (size_t i = 1; i < segments.size(); i++) o[segments[i].first] = NaN;
    return o;
}

std::map<std::string, Array> Track::derive(size_t a, size_t b, double smooth_s) const {
    size_t m = b - a;
    std::map<std::string, Array> out;
    if (m < 3) {
        for (auto nm : {"gs", "tas", "vs", "sink", "dist", "course", "turn", "fpa", "g"}) out[nm] = Array(m, NaN);
        return out;
    }
    Array tt(t.begin() + a, t.begin() + b);
    auto sl = [&](const char* k) { const Array& c = ch.at(k); return Array(c.begin() + a, c.begin() + b); };
    double dt = median_diff(tt);
    dt = dt > 0 ? std::min(dt, 0.05) : 0.05;
    Array tg = arange(tt.front(), tt.back() + dt / 2, dt);
    if (tg.size() < 3) {
        for (auto nm : {"gs", "tas", "vs", "sink", "dist", "course", "turn", "fpa", "g"}) out[nm] = Array(m, NaN);
        return out;
    }
    Array xs = smooth(np_interp(tg, tt, sl("x")), tg, smooth_s);
    Array ys = smooth(np_interp(tg, tt, sl("y")), tg, smooth_s);
    Array zs = smooth(np_interp(tg, tt, sl("alt")), tg, smooth_s);
    Array vx = np_gradient(xs, tg), vy = np_gradient(ys, tg), vz = np_gradient(zs, tg);
    Array ax = np_gradient(smooth(vx, tg, smooth_s), tg), ay = np_gradient(smooth(vy, tg, smooth_s), tg),
          az = np_gradient(smooth(vz, tg, smooth_s), tg);
    size_t G = tg.size();
    Array course_g(G);
    for (size_t i = 0; i < G; i++) course_g[i] = py_mod(std::atan2(vx[i], vy[i]) * RAD2DEG, 360.0);
    Array cu = unwrap_deg(course_g);
    Array turn_g = np_gradient(smooth(cu, tg, smooth_s), tg);
    auto back = [&](const Array& v) { return np_interp(tt, tg, v); };
    Array hy(G), sp(G), gg(G);
    for (size_t i = 0; i < G; i++) {
        hy[i] = std::hypot(vx[i], vy[i]);
        sp[i] = std::sqrt(vx[i] * vx[i] + vy[i] * vy[i] + vz[i] * vz[i]);
        gg[i] = std::sqrt(ax[i] * ax[i] + ay[i] * ay[i] + (az[i] + G0) * (az[i] + G0)) / G0;
    }
    Array gs = back(hy);
    out["gs"] = gs;
    out["tas"] = back(sp);
    Array vs = back(vz);
    out["vs"] = vs;
    Array sink(m); for (size_t i = 0; i < m; i++) sink[i] = -vs[i];
    out["sink"] = sink;
    Array X = sl("x"), Y = sl("y"), dist(m, 0.0);
    double cum = 0;
    for (size_t i = 1; i < m; i++) { cum += std::hypot(X[i] - X[i - 1], Y[i] - Y[i - 1]); dist[i] = cum; }
    out["dist"] = dist;
    Array crs = unwrap_deg(back(cu));
    for (auto& v : crs) v = py_mod(v, 360.0);
    out["course"] = crs;
    out["turn"] = back(turn_g);
    Array fpa(m);
    for (size_t i = 0; i < m; i++) fpa[i] = std::atan2(vs[i], gs[i]) * RAD2DEG;
    out["fpa"] = fpa;
    out["g"] = back(gg);
    return out;
}

std::vector<std::string> Track::channels() const {
    std::vector<std::string> v;
    for (auto& kv : ch) v.push_back(kv.first);
    return v;
}

double Track::at(const std::string& name, double tq) const {
    return np_interp(tq, t, ch.at(name), NaN, NaN);
}

Array Track::at(const std::string& name, const Array& tq) const {
    Array o(tq.size());
    for (size_t i = 0; i < tq.size(); i++) o[i] = at(name, tq[i]);
    return o;
}

bool at_clock(const Track& tr, double t) {
    return std::isfinite(t) && !tr.t.empty() && tr.t.front() <= t && t <= tr.t.back();
}

static Attitude attitude_with(const Track& tr, double (*get)(const Track&, const char*, double), double q) {
    const char* c = tr.has("heading") ? "heading" : (tr.has("yaw") ? "yaw" : "course");
    Attitude a;
    a.yaw = get(tr, c, q) * DEG2RAD;
    a.pitch = get(tr, tr.has("pitch") ? "pitch" : "fpa", q) * DEG2RAD;
    a.roll = tr.has("roll") ? get(tr, "roll", q) * DEG2RAD : 0.0;
    return a;
}

Attitude attitude_at(const Track& tr, double t) {
    return attitude_with(tr, [](const Track& k, const char* c, double q) { return k.at(c, q); }, t);
}

Attitude attitude_idx(const Track& tr, size_t idx) {
    return attitude_with(tr, [](const Track& k, const char* c, double q) { return k[c][(size_t)q]; }, (double)idx);
}

void body_axes(double yaw, double pitch, double roll, Vec3* fwd, Vec3* right, Vec3* up) {
    double cy = std::cos(yaw), sy = std::sin(yaw), cp = std::cos(pitch), sp = std::sin(pitch), cr = std::cos(roll), sr = std::sin(roll);
    Vec3 f{sy * cp, cy * cp, sp}, r0{cy, -sy, 0.0};
    auto cross = [](Vec3 a, Vec3 b) { return Vec3{a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x}; };
    Vec3 u0 = cross(r0, f);
    Vec3 r{r0.x * cr - u0.x * sr, r0.y * cr - u0.y * sr, r0.z * cr - u0.z * sr};
    *fwd = f; *right = r; *up = cross(r, f);
}

}
