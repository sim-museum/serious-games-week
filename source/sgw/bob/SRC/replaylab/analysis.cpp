// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "analysis.h"

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <numeric>

namespace replaylab {

namespace {
const double PI = 3.14159265358979323846;
const double DEG2RAD = PI / 180.0, RAD2DEG = 180.0 / PI;

std::string lower(std::string s) { for (auto& c : s) c = (char)std::tolower((unsigned char)c); return s; }
bool is_hex(char c) { return std::isxdigit((unsigned char)c) != 0; }

double median(Array d) {
    std::sort(d.begin(), d.end());
    size_t n = d.size();
    return n % 2 ? d[n / 2] : (d[n / 2 - 1] + d[n / 2]) / 2.0;
}
Array diff(const Array& a) {
    Array d(a.size() > 0 ? a.size() - 1 : 0);
    for (size_t i = 0; i + 1 < a.size(); i++) d[i] = a[i + 1] - a[i];
    return d;
}
Array arange(double start, double stop, double step) {
    double len_f = std::ceil((stop - start) / step);
    size_t len = len_f > 0 ? (size_t)len_f : 0;
    double delta = (start + step) - start;
    Array o(len);
    for (size_t i = 0; i < len; i++) o[i] = i == 0 ? start : start + (double)i * delta;
    return o;
}
double interp_nan(double x, const Array& xp, const Array& fp) { return np_interp(x, xp, fp, NaN, NaN); }
Array interp_nan(const Array& x, const Array& xp, const Array& fp) {
    Array o(x.size());
    for (size_t i = 0; i < x.size(); i++) o[i] = interp_nan(x[i], xp, fp);
    return o;
}
Array mask_pick(const Array& a, const std::vector<char>& m) {
    Array o;
    for (size_t i = 0; i < a.size(); i++) if (m[i]) o.push_back(a[i]);
    return o;
}
double wrap180(double d) { return py_mod(d + 180.0, 360.0) - 180.0; }
bool is_angle(const std::string& k) { return k == "course" || k == "heading" || k == "yaw" || k == "roll"; }
}

const double GATES_NM[5] = {3.0, 2.0, 1.0, 0.5, 0.0};

void HitIndex::add(const Event& e) {
    const std::string& s = e.text;
    size_t i = 0;
    if (s.compare(0, 8, "Message|") != 0) return;
    i = 8;
    auto ws = [&]() { while (i < s.size() && std::isspace((unsigned char)s[i])) i++; };
    ws();
    size_t a0 = i;
    while (i < s.size() && is_hex(s[i])) i++;
    if (i == a0) return;
    std::string tg = s.substr(a0, i - a0);
    ws();
    if (i >= s.size() || s[i] != '|') return;
    i++;
    ws();
    if (s.compare(i, 6, "hit by") != 0) return;
    i += 6;
    size_t w0 = i;
    ws();
    if (i == w0) return;
    size_t b0 = i;
    while (i < s.size() && is_hex(s[i])) i++;
    if (i == b0) return;
    std::string sh = s.substr(b0, i - b0);
    auto key = std::make_pair(lower(sh), lower(tg));
    auto it = cur_.find(key);
    if (it != cur_.end() && e.t - out_[it->second].t1 <= 1.5) {
        out_[it->second].t1 = e.t;
        out_[it->second].n++;
        return;
    }
    Burst b;
    b.t0 = b.t1 = e.t;
    b.shooter = key.first;
    b.target = key.second;
    cur_[key] = out_.size();
    out_.push_back(b);
}

void HitIndex::feed(const std::vector<Event>& events) {
    bool ordered = true;
    for (size_t k = seen_; k < events.size(); k++) {
        if (events[k].t < last_t_) { ordered = false; break; }
        last_t_ = events[k].t;
    }
    if (ordered) {
        for (size_t k = seen_; k < events.size(); k++) add(events[k]);
    } else {
        std::vector<Event> ev = events;
        std::stable_sort(ev.begin(), ev.end(), [](const Event& a, const Event& b) { return a.t < b.t; });
        cur_.clear();
        out_.clear();
        for (auto& e : ev) add(e);
        last_t_ = ev.empty() ? -1e300 : ev.back().t;
    }
    seen_ = events.size();
}

void finalize_bursts(std::vector<Burst>& bursts, const std::map<std::string, std::pair<std::string, std::string>>& names,
                     const std::function<std::string(double)>& clock_text, const std::set<std::string>* players) {
    for (auto& b : bursts) {
        auto nm = [&](const std::string& k) {
            auto f = names.find(k);
            return f == names.end() ? std::make_pair(k, std::string("#888888")) : f->second;
        };
        auto sh = nm(b.shooter), tg = nm(b.target);
        b.col = sh.second;
        b.tcol = tg.second;
        b.to_player = players && players->count(b.target) > 0;
        char buf[64];
        std::snprintf(buf, sizeof buf, " x%d", b.n);
        b.text = clock_text(b.t0) + "  " + sh.first + " hit " + tg.first + (b.n > 1 ? buf : "");
    }
}

std::vector<Burst> hit_bursts(const std::vector<Event>& events, const std::map<std::string, std::pair<std::string, std::string>>& names,
                              const std::function<std::string(double)>& clock_text, double gap) {
    (void)gap;
    HitIndex ix;
    ix.feed(events);
    std::vector<Burst> out = ix.raw();
    finalize_bursts(out, names, clock_text);
    return out;
}

std::string clock_text(const Recording& rec, double t) {
    char b[32];
    auto it = rec.globals.find("ReferenceTime");
    int Y, Mo, D, h, mi;
    double s;
    if (it != rec.globals.end() && std::sscanf(it->second.c_str(), "%d-%d-%dT%d:%d:%lf", &Y, &Mo, &D, &h, &mi, &s) == 6) {
        long long e = (long long)h * 3600 + mi * 60 + (long long)s + (long long)std::floor(t);
        long long sec = ((e % 86400) + 86400) % 86400;
        std::snprintf(b, sizeof b, "%02lld:%02lld:%02lld", sec / 3600, sec / 60 % 60, sec % 60);
    } else {
        int c = (int)t;
        std::snprintf(b, sizeof b, "%02d:%02d:%02d", c / 3600, c / 60 % 60, c % 60);
    }
    return b;
}

std::string Runway::describe() const {
    char b[256];
    bool inf = source.compare(0, 8, "inferred") == 0;
    std::snprintf(b, sizeof b, "runway %03.1f deg, reference alt %.1f m, glide path %.1f deg (%s: %s)", py_mod(heading, 360.0), elev, glide,
                  source.c_str(), inf ? "threshold = the gold touchdown point" : "threshold as given");
    return b;
}

void runway_coords(const Runway& r, double x, double y, double* dist, double* xtrack) {
    double h = r.heading * DEG2RAD;
    double dx = x - r.x, dy = y - r.y;
    *dist = dx * std::sin(h) + dy * std::cos(h);
    *xtrack = dx * std::cos(h) - dy * std::sin(h);
}

void runway_channels(Track& tr, const Runway& r) {
    double h = r.heading * DEG2RAD;
    double ex = std::sin(h), ey = std::cos(h), rx = std::cos(h), ry = -std::sin(h);
    size_t n = tr.t.size();
    Array d(n), xt(n), hat(n), gp(n), gpd(n);
    const Array& alt = tr.ch["alt"];
    double tg = std::tan(r.glide * DEG2RAD);
    for (size_t i = 0; i < n; i++) {
        double dx = tr.ch["x"][i] - r.x, dy = tr.ch["y"][i] - r.y;
        d[i] = dx * ex + dy * ey;
        xt[i] = dx * rx + dy * ry;
        hat[i] = alt[i] - r.elev;
        gp[i] = hat[i] - (-d[i]) * tg;
        gpd[i] = d[i] < -1.0 ? std::atan2(hat[i], -d[i]) * RAD2DEG - r.glide : NaN;
    }
    tr.ch["rwy_dist"] = d;
    tr.ch["rwy_xtrack"] = xt;
    tr.ch["hat"] = hat;
    tr.ch["gp_dev"] = gp;
    tr.ch["gp_dev_deg"] = gpd;
}

bool ground_reference(const Track& tr, double* out, double settle_s) {
    const Array& t = tr.t;
    const Array& a = tr["alt"];
    const Array& vs = tr["vs"];
    if (t.empty()) return false;
    std::vector<char> tail(t.size());
    size_t cnt = 0;
    for (size_t i = 0; i < t.size(); i++) { tail[i] = t[i] >= t.back() - settle_s; cnt += tail[i]; }
    if (cnt < 3 || t.back() - t.front() < settle_s * 2) return false;
    double vmax = -INFINITY, lo = INFINITY, hi = -INFINITY;
    bool nanv = false;
    for (size_t i = 0; i < t.size(); i++) if (tail[i]) {
        if (std::isnan(vs[i])) continue;
        vmax = std::max(vmax, std::fabs(vs[i]));
        lo = std::min(lo, a[i]); hi = std::max(hi, a[i]);
    }
    (void)nanv;
    if (vmax > 1.0 || (hi - lo) > 1.0) return false;
    *out = median(mask_pick(a, tail));
    return true;
}

namespace {
double polyfit1(const Array& x, const Array& y) {
    double mx = 0, my = 0;
    size_t n = x.size();
    for (size_t i = 0; i < n; i++) { mx += x[i]; my += y[i]; }
    mx /= n; my /= n;
    double sxy = 0, sxx = 0;
    for (size_t i = 0; i < n; i++) { sxy += (x[i] - mx) * (y[i] - my); sxx += (x[i] - mx) * (x[i] - mx); }
    return sxx > 0 ? sxy / sxx : 0.0;
}
double nanmax_win(const Array& a, const std::vector<char>& w, bool* any) {
    double m = NaN;
    *any = false;
    for (size_t i = 0; i < a.size(); i++) if (w[i]) { *any = true; if (std::isfinite(a[i]) && !(m >= a[i])) m = a[i]; }
    return m;
}
}

static bool touchdown_agl(const Track& tr, double tol, double flare_from, Touchdown* out) {
    const Array& t = tr.t;
    const Array& agl = tr["AGL"];
    const Array& a = tr["alt"];
    size_t start = 0;
    for (size_t i = 0; i < agl.size(); i++) if (agl[i] > flare_from) start = i;
    for (size_t i = start; i < agl.size(); i++) if (agl[i] <= tol) {
        return touchdown(tr, out, true, a[i] - agl[i], tol, flare_from);
    }
    double end_agl = agl.back();
    std::vector<char> w(t.size());
    size_t first = t.size();
    for (size_t i = 0; i < t.size(); i++) { w[i] = t[i] >= t.back() - 0.5; if (w[i] && first == t.size()) first = i; }
    double sink = (a[first] - a.back()) / std::max(t.back() - t[first], 1e-6);
    if (!(0.0 < end_agl && end_agl < 3.0 && sink > 0.05)) return false;
    double dt = end_agl / sink;
    Array tw = mask_pick(t, w), xw = mask_pick(tr["x"], w), yw = mask_pick(tr["y"], w);
    double vx = tw.size() > 1 ? polyfit1(tw, xw) : 0.0, vy = tw.size() > 1 ? polyfit1(tw, yw) : 0.0;
    double pitch = tr.has("pitch") ? tr["pitch"].back() : tr["fpa"].back();
    Touchdown td;
    td.t = t.back() + dt;
    td.x = tr["x"].back() + vx * dt;
    td.y = tr["y"].back() + vy * dt;
    td.gs = std::hypot(vx, vy);
    td.sink = sink;
    td.pitch = pitch;
    td.peak_g = NaN;
    td.ground_alt = a.back() - end_agl;
    td.extrapolated = end_agl;
    *out = td;
    return true;
}

bool touchdown(const Track& tr, Touchdown* out, bool have_ground, double ground_alt, double tol, double flare_from) {
    double gref;
    bool has_ref = ground_reference(tr, &gref);
    if (!have_ground && !has_ref && tr.has("AGL")) {
        bool any = false;
        for (double v : tr["AGL"]) if (std::isfinite(v)) { any = true; break; }
        if (any) return touchdown_agl(tr, tol, flare_from, out);
    }
    double g;
    if (have_ground) g = ground_alt;
    else if (has_ref) g = gref;
    else return false;
    const Array& t = tr.t;
    const Array& a = tr["alt"];
    size_t start = 0;
    for (size_t i = 0; i < a.size(); i++) if (a[i] > g + flare_from) start = i;
    long hit = -1;
    for (size_t i = start; i < a.size(); i++) if (a[i] <= g + tol) { hit = (long)i; break; }
    if (hit < 0) return false;
    size_t i = (size_t)hit;
    double tt;
    if (i > 0 && a[i - 1] > g + tol) {
        double f = (a[i - 1] - (g + tol)) / (a[i - 1] - a[i]);
        tt = t[i - 1] + f * (t[i] - t[i - 1]);
    } else tt = t[i];
    double s0 = (tr.at("alt", tt - 0.5) - tr.at("alt", tt)) / 0.5;
    if (s0 > 0.05) tt = std::min(std::min(tt + tol / s0, tt + 1.0), t.back());
    double sink = (tr.at("alt", tt - 0.5) - tr.at("alt", tt)) / 0.5;
    std::vector<char> win(t.size());
    bool anyw = false;
    for (size_t k = 0; k < t.size(); k++) { win[k] = t[k] >= tt - 0.5 && t[k] <= tt + 1.5; anyw |= win[k]; }
    double pitch = tr.has("pitch") ? tr.at("pitch", tt) : tr.at("fpa", tt);
    Touchdown td;
    td.t = tt;
    td.x = tr.at("x", tt);
    td.y = tr.at("y", tt);
    td.gs = tr.at("gs", tt);
    td.sink = sink;
    td.pitch = pitch;
    bool dummy;
    td.peak_g = anyw ? nanmax_win(tr["g"], win, &dummy) : NaN;
    td.ground_alt = g;
    if (tr.has("rwy_dist")) {
        td.rwy_dist = tr.at("rwy_dist", tt);
        td.rwy_xtrack = tr.at("rwy_xtrack", tt);
    }
    *out = td;
    return true;
}

static bool runway_from_final(const Track& tr, const Touchdown& td, double glide, Runway* out, std::string* err) {
    const Array& t = tr.t;
    const Array& course = tr["course"];
    Array tailc;
    for (size_t i = 0; i < t.size(); i++) if (t[i] >= t.back() - 2.0) tailc.push_back(course[i]);
    double ref = median(tailc);
    std::vector<size_t> first;
    for (size_t i = 0; i < t.size(); i++)
        if (t[i] >= t.back() - 20.0 && std::fabs(py_mod(course[i] - ref + 180.0, 360.0) - 180.0) < 3.0) first.push_back(i);
    if (first.size() < 3) {
        if (err) *err = tr.label + " has no straight final approach to give a runway heading";
        return false;
    }
    double sc = 0, ss = 0;
    for (size_t i : first) { sc += std::cos(course[i] * DEG2RAD); ss += std::sin(course[i] * DEG2RAD); }
    double head = py_mod(std::atan2(ss / first.size(), sc / first.size()) * RAD2DEG, 360.0);
    out->x = td.x; out->y = td.y; out->heading = head; out->elev = td.ground_alt; out->glide = glide;
    out->source = "inferred from the final approach";
    return true;
}

bool infer_runway(const Track& tr, Runway* out, std::string* err, double glide, double min_roll_s) {
    Touchdown td;
    bool have = touchdown(tr, &td);
    const Array& t = tr.t;
    const Array& gs = tr["gs"];
    if (have) {
        bool rolled = false;
        for (size_t i = 0; i < t.size(); i++) if (t[i] > td.t + 1.0 && gs[i] > 5.0) { rolled = true; break; }
        if (td.extrapolated != 0.0 || !rolled) return runway_from_final(tr, td, glide, out, err);
    } else {
        if (err) *err = tr.label + " does not end on the ground, so no runway can be inferred from it -- give one (x, y, heading, elevation)";
        return false;
    }
    const Array& course = tr["course"];
    double ref_course = tr.at("course", std::min(td.t + 2.0, t.back()));
    std::vector<size_t> after;
    for (size_t i = 0; i < t.size(); i++) if (t[i] >= td.t) after.push_back(i);
    size_t end = after.back();
    for (size_t i : after)
        if (gs[i] < 15.0 || std::fabs(py_mod(course[i] - ref_course + 180.0, 360.0) - 180.0) > 3.0) { end = i - 1; break; }
    size_t r0 = after[0];
    size_t cnt = end >= r0 ? end - r0 + 1 : 0;
    if (cnt < 3 || t[end] - t[r0] < std::min(min_roll_s, t.back() - td.t)) {
        if (err) *err = tr.label + "'s landing roll is too short to give a runway heading";
        return false;
    }
    double mx = 0, my = 0;
    for (size_t i = r0; i <= end; i++) { mx += tr["x"][i]; my += tr["y"][i]; }
    mx /= cnt; my /= cnt;
    double sxx = 0, syy = 0, sxy = 0;
    for (size_t i = r0; i <= end; i++) {
        double a = tr["x"][i] - mx, b = tr["y"][i] - my;
        sxx += a * a; syy += b * b; sxy += a * b;
    }
    double ang = 0.5 * std::atan2(2 * sxy, sxx - syy);
    double ux = std::cos(ang), uy = std::sin(ang);
    if (ux * (tr["x"][end] - tr["x"][r0]) + uy * (tr["y"][end] - tr["y"][r0]) < 0) { ux = -ux; uy = -uy; }
    out->x = td.x; out->y = td.y; out->heading = py_mod(std::atan2(ux, uy) * RAD2DEG, 360.0);
    out->elev = td.ground_alt; out->glide = glide; out->source = "inferred";
    return true;
}

std::vector<char> final_approach(const Track& tr) {
    const Array& d = tr["rwy_dist"];
    size_t n = d.size();
    std::vector<char> inc(n, 0);
    for (size_t i = 1; i < n; i++) inc[i] = d[i] - d[i - 1] > 0;
    Touchdown td;
    bool have = touchdown(tr, &td);
    long k;
    if (have) {
        long ss = (long)(std::lower_bound(tr.t.begin(), tr.t.end(), td.t) - tr.t.begin()) - 1;
        k = std::min(std::max(ss, 1L), (long)n - 1);
    } else {
        k = (long)n - 1;
        while (k > 0 && !inc[k]) k--;
    }
    long lo = k, hi = k;
    while (lo > 0 && inc[lo]) lo--;
    while (hi + 1 < (long)n && inc[hi + 1]) hi++;
    std::vector<char> keep(n, 0);
    for (long i = lo; i <= hi; i++) keep[i] = 1;
    return keep;
}

std::vector<Gate> gate_values(const Track& tr) {
    static const char* const CH[5] = {"hat", "gp_dev", "rwy_xtrack", "gs", "sink"};
    const Array& d = tr["rwy_dist"];
    const Array& xt = tr["rwy_xtrack"];
    std::vector<char> fin = final_approach(tr);
    std::vector<Gate> out(5);
    for (int gi = 0; gi < 5; gi++) {
        double g = GATES_NM[gi], target = -g * NM;
        long last = -1;
        for (size_t i = 0; i + 1 < d.size(); i++) if (d[i] <= target && d[i + 1] > target && fin[i] && fin[i + 1]) last = (long)i;
        if (last < 0) continue;
        size_t i = (size_t)last;
        if (std::fabs(xt[i]) > 150.0 + 0.25 * g * NM) continue;
        double f = (target - d[i]) / (d[i + 1] - d[i]);
        out[gi].ok = true;
        for (const char* c : CH) if (tr.has(c)) out[gi].v[c] = tr[c][i] + f * (tr[c][i + 1] - tr[c][i]);
    }
    return out;
}

void Comparison::times_at(double a, double* rt, double* ct) const {
    *rt = interp_nan(a, axis, ref_t);
    *ct = interp_nan(a, axis, cmp_t);
}

double Comparison::axis_at_ref_time(double t) const {
    Array rt, ax;
    for (size_t i = 0; i < ref_t.size(); i++) if (std::isfinite(ref_t[i])) { rt.push_back(ref_t[i]); ax.push_back(axis[i]); }
    return interp_nan(t, rt, ax);
}

double Comparison::interp(const Array& vals, double a) const {
    if (axis.empty()) return NaN;
    return np_interp(a, axis, vals, vals.front(), vals.back());
}

Comparison::Stats Comparison::stats(const std::string& name) const {
    Stats s;
    auto it = diff.find(name);
    if (it == diff.end()) return s;
    double sum = 0, sq = 0, mx = 0;
    for (double v : it->second) if (std::isfinite(v)) { s.n++; sum += v; sq += v * v; mx = std::max(mx, std::fabs(v)); }
    if (s.n) { s.mean = sum / s.n; s.rms = std::sqrt(sq / s.n); s.max_abs = mx; }
    return s;
}

double closest_approach(const Track& tr, double x, double y, const double* alt, size_t* idx) {
    size_t best = 0;
    double bd = INFINITY;
    for (size_t i = 0; i < tr.t.size(); i++) {
        double d2 = (tr.ch.at("x")[i] - x) * (tr.ch.at("x")[i] - x) + (tr.ch.at("y")[i] - y) * (tr.ch.at("y")[i] - y);
        if (alt) d2 += (tr.ch.at("alt")[i] - *alt) * (tr.ch.at("alt")[i] - *alt);
        if (d2 < bd) { bd = d2; best = i; }
    }
    if (idx) *idx = best;
    return tr.t[best];
}

static void stations(const Track& ref, const Array& px, const Array& py, Array* out, Array* off) {
    const Array& X = ref.ch.at("x");
    const Array& Y = ref.ch.at("y");
    const Array& dist = ref.ch.at("dist");
    size_t m = X.size() - 1;
    Array sx(m), sy(m), L2(m), seglen(m);
    for (size_t j = 0; j < m; j++) {
        sx[j] = X[j + 1] - X[j]; sy[j] = Y[j + 1] - Y[j];
        L2[j] = sx[j] * sx[j] + sy[j] * sy[j];
        if (L2[j] == 0) L2[j] = 1e-12;
        seglen[j] = std::sqrt(L2[j]);
    }
    out->assign(px.size(), 0.0);
    off->assign(px.size(), 0.0);
    for (size_t k = 0; k < px.size(); k++) {
        double qx = px[k], qy = py[k], bd = INFINITY, bu = 0, bcx = 0, bcy = 0;
        size_t bj = 0;
        for (size_t j = 0; j < m; j++) {
            double u = ((qx - X[j]) * sx[j] + (qy - Y[j]) * sy[j]) / L2[j];
            u = std::min(std::max(u, 0.0), 1.0);
            double cx = X[j] + u * sx[j], cy = Y[j] + u * sy[j];
            double d2 = (qx - cx) * (qx - cx) + (qy - cy) * (qy - cy);
            if (d2 < bd) { bd = d2; bj = j; bu = u; bcx = cx; bcy = cy; }
        }
        (*out)[k] = dist[bj] + bu * seglen[bj];
        double cr = sx[bj] * (qy - bcy) - sy[bj] * (qx - bcx);
        double sg = cr > 0 ? 1.0 : (cr < 0 ? -1.0 : 0.0);
        (*off)[k] = sg * -std::sqrt(bd);
    }
}

bool compare(const Track& ref, const Track& cmp, const std::vector<std::string>& channels_in, const CompareArgs& a, Comparison* c, std::string* err) {
    std::vector<std::string> channels;
    for (auto& k : channels_in) if (ref.has(k) && cmp.has(k)) channels.push_back(k);
    double ref_event = a.ref_event, cmp_event = a.cmp_event;
    bool have_ev = a.have_events;
    if (a.have_point) {
        ref_event = closest_approach(ref, a.point[0], a.point[1], a.point_alt ? &a.point[2] : nullptr);
        cmp_event = closest_approach(cmp, a.point[0], a.point[1], a.point_alt ? &a.point[2] : nullptr);
        have_ev = true;
    }
    if (!have_ev) { ref_event = ref.t[0]; cmp_event = cmp.t[0]; }
    *c = Comparison();
    c->ref = &ref; c->cmp = &cmp; c->mode = a.mode;
    c->ref_event = ref_event; c->cmp_event = cmp_event;
    double step = a.step;
    auto finish = [&]() {
        for (auto& k : channels) {
            const Array& r = c->ref_vals[k];
            const Array& m = c->cmp_vals[k];
            Array d(r.size());
            for (size_t i = 0; i < r.size(); i++) d[i] = is_angle(k) ? wrap180(m[i] - r[i]) : m[i] - r[i];
            c->diff[k] = d;
        }
    };
    if (a.mode == "time") {
        double lo = std::max(ref.t[0] - ref_event, cmp.t[0] - cmp_event);
        double hi = std::min(ref.t.back() - ref_event, cmp.t.back() - cmp_event);
        if (step <= 0) step = median(diff(ref.t));
        c->axis = arange(lo, hi + step / 2, step);
        Array rg(c->axis.size()), cg(c->axis.size());
        for (size_t i = 0; i < c->axis.size(); i++) { rg[i] = c->axis[i] + ref_event; cg[i] = c->axis[i] + cmp_event; }
        for (auto& k : channels) { c->ref_vals[k] = ref.at(k, rg); c->cmp_vals[k] = cmp.at(k, cg); }
        c->ref_t = rg; c->cmp_t = cg;
        c->axis_label = "seconds from event";
    } else if (a.mode == "dist") {
        Array rd = ref["dist"], cd = cmp["dist"];
        double r0 = np_interp(ref_event, ref.t, ref["dist"], ref["dist"].front(), ref["dist"].back());
        double c0 = np_interp(cmp_event, cmp.t, cmp["dist"], cmp["dist"].front(), cmp["dist"].back());
        for (auto& v : rd) v -= r0;
        for (auto& v : cd) v -= c0;
        double lo = std::max(rd[0], cd[0]), hi = std::min(rd.back(), cd.back());
        if (step <= 0) step = 10.0;
        c->axis = arange(lo, hi + step / 2, step);
        for (auto& k : channels) { c->ref_vals[k] = interp_nan(c->axis, rd, ref[k]); c->cmp_vals[k] = interp_nan(c->axis, cd, cmp[k]); }
        Array rt(c->axis.size()), ct(c->axis.size());
        for (size_t i = 0; i < c->axis.size(); i++) {
            rt[i] = np_interp(c->axis[i], rd, ref.t, ref.t.front(), ref.t.back());
            ct[i] = np_interp(c->axis[i], cd, cmp.t, cmp.t.front(), cmp.t.back());
        }
        c->ref_t = rt; c->cmp_t = ct;
        c->axis_label = "metres flown from event";
    } else if (a.mode == "place") {
        Array st, off;
        stations(ref, cmp.ch.at("x"), cmp.ch.at("y"), &st, &off);
        std::vector<size_t> order(st.size());
        std::iota(order.begin(), order.end(), 0);
        std::stable_sort(order.begin(), order.end(), [&](size_t p, size_t q) { return st[p] < st[q]; });
        std::vector<size_t> keep;
        for (size_t i = 0; i < order.size(); i++)
            if (i == 0 || st[order[i]] - st[order[i - 1]] > 1e-6) keep.push_back(order[i]);
        Array st_u, offu, ctu;
        for (size_t i : keep) { st_u.push_back(st[i]); offu.push_back(off[i]); ctu.push_back(cmp.t[i]); }
        c->axis = ref["dist"];
        for (auto& k : channels) {
            c->ref_vals[k] = ref[k];
            Array v;
            for (size_t i : keep) v.push_back(cmp[k][i]);
            c->cmp_vals[k] = interp_nan(c->axis, st_u, v);
        }
        c->cross_track = interp_nan(c->axis, st_u, offu);
        Array cmp_t = interp_nan(c->axis, st_u, ctu);
        c->time_delta.resize(cmp_t.size());
        for (size_t i = 0; i < cmp_t.size(); i++) c->time_delta[i] = (cmp_t[i] - cmp.t[0]) - (ref.t[i] - ref.t[0]);
        c->ref_t = ref.t;
        c->cmp_t = cmp_t;
        c->axis_label = "metres along the reference path";
    } else if (a.mode == "runway") {
        if (!ref.has("rwy_dist") || !cmp.has("rwy_dist")) { if (err) *err = "runway mode needs the runway channels"; return false; }
        auto approach = [&](const Track& tr, Array* d, std::vector<char>* keep) {
            *keep = final_approach(tr);
            *d = mask_pick(tr["rwy_dist"], *keep);
        };
        Array rd, cd;
        std::vector<char> rk, ck;
        approach(ref, &rd, &rk);
        approach(cmp, &cd, &ck);
        double lo = std::min(rd[0], cd[0]), hi = std::max(rd.back(), cd.back());
        if (step <= 0) step = 10.0;
        c->axis = arange(lo, hi + step / 2, step);
        for (auto& k : channels) {
            c->ref_vals[k] = interp_nan(c->axis, rd, mask_pick(ref[k], rk));
            c->cmp_vals[k] = interp_nan(c->axis, cd, mask_pick(cmp[k], ck));
        }
        c->ref_t = interp_nan(c->axis, rd, mask_pick(ref.t, rk));
        c->cmp_t = interp_nan(c->axis, cd, mask_pick(cmp.t, ck));
        c->axis_label = "metres from the threshold (negative = before it)";
    } else {
        if (err) *err = "mode must be time, dist, place or runway";
        return false;
    }
    finish();
    return true;
}

}
