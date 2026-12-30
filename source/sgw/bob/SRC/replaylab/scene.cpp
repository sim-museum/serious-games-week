// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "scene.h"

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <set>
#include <stdexcept>

namespace replaylab {

static const double HALF_LEN = 5.5, TIP = 0.95;
static const size_t TRAIL_POINTS = 12000;
static const double TRAIL_EXACT_S = 60.0, TRAIL_TOL_P = 0.25, TRAIL_TOL_R = 0.004;
static const size_t TRAIL_CHAIN_SPAN = 64;
static const double NM = 1852.0, FT = 1.0 / 0.3048, KT = 1.0 / 0.514444;

void hex_rgb(const std::string& hex, double rgb[3]) {
    unsigned r = 128, g = 128, b = 128;
    if (hex.size() == 7 && hex[0] == '#') std::sscanf(hex.c_str() + 1, "%2x%2x%2x", &r, &g, &b);
    else if (hex == "red") { r = 255; g = 0; b = 0; }
    else if (hex == "blue") { r = 0; g = 0; b = 255; }
    rgb[0] = r / 255.0; rgb[1] = g / 255.0; rgb[2] = b / 255.0;
}

std::string hex_lighter(const std::string& hex, int factor) {
    double c[3];
    hex_rgb(hex, c);
    int R = (int)std::lround(c[0] * 255), G = (int)std::lround(c[1] * 255), B = (int)std::lround(c[2] * 255);
    int mx = std::max(R, std::max(G, B)), mn = std::min(R, std::min(G, B));
    int v = mx, s = mx ? (int)std::lround(255.0 * (mx - mn) / mx) : 0;
    double h = 0;
    if (mx != mn) {
        double d = mx - mn;
        if (mx == R) h = std::fmod((G - B) / d, 6.0);
        else if (mx == G) h = (B - R) / d + 2;
        else h = (R - G) / d + 4;
        if (h < 0) h += 6;
    }
    v = v * factor / 100;
    if (v > 255) { s -= v - 255; if (s < 0) s = 0; v = 255; }
    double S = s / 255.0, Vv = v / 255.0, C = Vv * S, X = C * (1 - std::fabs(std::fmod(h, 2.0) - 1)), m = Vv - C;
    double r1 = 0, g1 = 0, b1 = 0;
    int hi = (int)h;
    switch (hi % 6) {
        case 0: r1 = C; g1 = X; break;
        case 1: r1 = X; g1 = C; break;
        case 2: g1 = C; b1 = X; break;
        case 3: g1 = X; b1 = C; break;
        case 4: r1 = X; b1 = C; break;
        default: r1 = C; b1 = X; break;
    }
    char buf[16];
    std::snprintf(buf, sizeof buf, "#%02x%02x%02x", (int)std::lround((r1 + m) * 255), (int)std::lround((g1 + m) * 255),
                  (int)std::lround((b1 + m) * 255));
    return buf;
}


static double nan_percentile(const std::vector<double>& v, double q) {
    std::vector<double> a;
    for (double x : v) if (std::isfinite(x)) a.push_back(x);
    if (a.empty()) return NaN;
    std::sort(a.begin(), a.end());
    double pos = q / 100.0 * (a.size() - 1);
    size_t lo = (size_t)std::floor(pos), hi = std::min(lo + 1, a.size() - 1);
    return a[lo] + (a[hi] - a[lo]) * (pos - lo);
}

static double speed_of_sound(double alt) {
    double h = std::min(std::max(alt, 0.0), 20000.0);
    double temp = h < 11000.0 ? 288.15 - 0.0065 * h : 216.65;
    return std::sqrt(1.4 * 287.053 * temp);
}

struct Round {
    Array t, x, y, z;
    double t0, t1;
    bool shell;
    std::string parent, colour;
};
struct Rounds {
    std::vector<Round> items;
    Rounds(const std::vector<RawObject*>& raws, double olon, double olat) {
        for (auto* o : raws) {
            if (o->t.empty()) continue;
            size_t n = o->t.size();
            bool anyu = false;
            for (double u : o->pose[U]) if (std::isfinite(u)) { anyu = true; break; }
            Round r;
            for (size_t i = 0; i < n; i++) {
                double x, y, z = o->pose[ALT][i];
                if (anyu) { x = o->pose[U][i]; y = o->pose[V][i]; }
                else {
                    x = (o->pose[LON][i] - olon) * M_PI / 180 * EARTH_R * std::cos(olat * M_PI / 180);
                    y = (o->pose[LAT][i] - olat) * M_PI / 180 * EARTH_R;
                }
                if (!(std::isfinite(x) && std::isfinite(y) && std::isfinite(z))) continue;
                r.t.push_back(o->t[i]); r.x.push_back(x); r.y.push_back(y); r.z.push_back(z);
            }
            if (r.t.empty()) continue;
            r.t0 = r.t[0];
            r.t1 = o->has_removed && std::isfinite(o->removed_at) ? o->removed_at : r.t.back();
            std::string ty = o->prop("Type");
            r.shell = ty.find("Shell") != std::string::npos;
            std::string p = o->prop("Parent");
            for (auto& ch : p) ch = (char)std::tolower((unsigned char)ch);
            r.parent = p;
            r.colour = o->prop("Color");
            for (auto& ch : r.colour) ch = (char)std::tolower((unsigned char)ch);
            items.push_back(std::move(r));
        }
    }
};

Scene::Scene() {}
Scene::~Scene() {}

void Scene::build_tracks() {
    auto air_all = rec_->aircraft();
    std::vector<RawObject*> air;
    for (auto* o : air_all) if (o->t.size() > 2) air.push_back(o);
    auto ids = assign(air);
    std::pair<double, double> origin(rec_->ref_lon, rec_->ref_lat);
    for (auto* o : air) {
        TrackInfo ti;
        ti.id = ids[o->id];
        try { ti.tr.reset(new Track(*o, &origin)); }
        catch (const std::exception&) { continue; }
        ti.kind = kind_of(o->name());
        ti.shape = shape_for(o->name());
        ti.colour = ti.id.colour;
        std::string lid = o->id;
        for (auto& c : lid) c = (char)std::tolower((unsigned char)c);
        names_[lid] = std::make_pair(ti.id.name, ti.id.colour);
        if (ti.id.player) players_.insert(lid);
        tracks_.push_back(std::move(ti));
    }
    sim_events_ = rec_->events;
    auto proj = rec_->projectiles();
    if (!proj.empty()) rounds_.emplace_back(new Rounds(proj, origin.first, origin.second));
}

bool Scene::load(const std::string& path, const std::string& hmap, std::string* err) {
    try {
        rec_ = read(path);
    } catch (std::exception& e) {
        if (err) *err = e.what();
        return false;
    }
    build_tracks();
    terrain_ = provider_for(rec_->globals, hmap);
    auto it = rec_->globals.find("ReferenceTime");
    if (it != rec_->globals.end()) {
        int Y, Mo, D, h, mi;
        double s;
        if (std::sscanf(it->second.c_str(), "%d-%d-%dT%d:%d:%lf", &Y, &Mo, &D, &h, &mi, &s) == 6) {
            int y = Y - (Mo <= 2);
            int era = (y >= 0 ? y : y - 399) / 400, yoe = y - era * 400, mp = (Mo + 9) % 12;
            int doy = (153 * mp + 2) / 5 + D - 1, doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
            long long days = (long long)era * 146097 + doe - 719468;
            ref_epoch_ = days * 86400 + h * 3600 + mi * 60 + (long long)s;
            has_ref_dt_ = true;
        }
    }
    if (tracks_.empty()) { if (err) *err = "no aircraft"; return false; }
    clock_ = 0;
    double lo, hi;
    t_range(&lo, &hi);
    clock_ = lo;
    refresh();
    return true;
}

struct Scene::LiveBuild {
    std::unique_ptr<Recording> snap;
    std::vector<TrackInfo> tracks;
    std::vector<std::unique_ptr<Rounds>> rounds;
    std::map<std::string, std::pair<std::string, std::string>> names;
    std::set<std::string> players;
    double t0 = 0;
    ViewParams vp;
};

void Scene::live_free(LiveBuild* p) { delete p; }
bool Scene::live_has_aircraft(const LiveBuild* p) { return p && !p->tracks.empty(); }

static std::unique_ptr<RawObject> slice_from(const RawObject& o, size_t i0) {
    std::unique_ptr<RawObject> r(new RawObject(o.id));
    r->props = o.props; r->has_removed = o.has_removed; r->removed_at = o.removed_at; r->num = o.num;
    for (int k = 0; k < NPOSE; k++) { r->state[k] = o.state[k]; r->pose[k].assign(o.pose[k].begin() + i0, o.pose[k].end()); }
    r->t.assign(o.t.begin() + i0, o.t.end());
    for (auto& kv : o.channels) r->channels[kv.first].assign(kv.second.begin() + i0, kv.second.end());
    return r;
}

Scene::LiveBuildPtr Scene::live_prepare(const Recording& full, double window, const ViewParams& vp) {
    LiveBuildPtr bp(new LiveBuild, &Scene::live_free);
    LiveBuild& b = *bp;
    b.vp = vp;
    b.snap.reset(new Recording);
    Recording& R = *b.snap;
    R.globals = full.globals; R.ref_lon = full.ref_lon; R.ref_lat = full.ref_lat; R.source = full.source; R.events = full.events;
    auto air_all = full.aircraft();
    std::vector<RawObject*> air;
    double tend = -1e300, t0 = 1e300;
    for (auto* o : air_all) {
        if (!o->t.empty()) t0 = std::min(t0, o->t.front());
        if (o->t.size() > 2) { air.push_back(o); tend = std::max(tend, o->t.back()); }
    }
    b.t0 = t0 < 1e299 ? t0 : 0.0;
    auto ids = assign(air);
    std::pair<double, double> origin(full.ref_lon, full.ref_lat);
    for (auto* o : air) {
        size_t i0 = 0;
        if (window > 0) {
            if (o->t.back() < tend - window) continue;
            i0 = (size_t)(std::lower_bound(o->t.begin(), o->t.end(), tend - window) - o->t.begin());
            if (o->t.size() - i0 < 3) i0 = o->t.size() - 3;
        }
        R.objects.push_back(slice_from(*o, i0));
        RawObject* sl = R.objects.back().get();
        R.by_id[sl->id] = sl;
        TrackInfo ti;
        ti.id = ids[o->id];
        ti.tr.reset(new Track(*sl, &origin));
        ti.kind = kind_of(o->name());
        ti.shape = shape_for(o->name());
        ti.colour = ti.id.colour;
        std::string lid = o->id;
        for (auto& c : lid) c = (char)std::tolower((unsigned char)c);
        b.names[lid] = std::make_pair(ti.id.name, ti.id.colour);
        if (ti.id.player) b.players.insert(lid);
        trails_for(ti, vp);
        b.tracks.push_back(std::move(ti));
    }
    for (auto* o : full.projectiles())
        if (window <= 0 || o->t.back() >= tend - window) {
            R.objects.push_back(slice_from(*o, 0));
            R.by_id[o->id] = R.objects.back().get();
        }
    auto proj = R.projectiles();
    if (!proj.empty()) b.rounds.emplace_back(new Rounds(proj, origin.first, origin.second));
    return bp;
}

Scene::ViewParams Scene::view_params() const {
    ViewParams v;
    v.cx = cx_; v.cy = cy_; v.floor = floor_; v.zx = zx_;
    return v;
}

void Scene::install(LiveBuild& b) {
    tracks_ = std::move(b.tracks);
    rec_ = std::move(b.snap);
    rounds_ = std::move(b.rounds);
    names_ = std::move(b.names);
    players_ = std::move(b.players);
    sim_events_ = rec_->events;
    t0_ = b.t0;
    placed_.clear();
}

bool Scene::live_start(LiveBuildPtr b, const std::string& hmap, std::string* err) {
    if (!b || b->tracks.empty()) { if (err) *err = "no aircraft"; return false; }
    terrain_ = provider_for(b->snap->globals, hmap);
    auto it = b->snap->globals.find("ReferenceTime");
    if (it != b->snap->globals.end()) {
        int Y, Mo, D, h, mi;
        double sv;
        if (std::sscanf(it->second.c_str(), "%d-%d-%dT%d:%d:%lf", &Y, &Mo, &D, &h, &mi, &sv) == 6) {
            int y = Y - (Mo <= 2);
            int era = (y >= 0 ? y : y - 399) / 400, yoe = y - era * 400, mp = (Mo + 9) % 12;
            int doy = (153 * mp + 2) / 5 + D - 1, doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
            long long days = (long long)era * 146097 + doe - 719468;
            ref_epoch_ = days * 86400 + h * 3600 + mi * 60 + (long long)sv;
            has_ref_dt_ = true;
        }
    }
    install(*b);
    double lo, hi;
    t_range(&lo, &hi);
    clock_ = hi;
    refresh();
    return true;
}

bool Scene::live_adopt(LiveBuildPtr b, bool full_refresh, std::string* err) {
    if (!b || b->tracks.empty()) { if (err) *err = "no aircraft"; return false; }
    std::string pid, sid;
    int pi = opt.primary, si = opt.secondary;
    if (pi >= 0 && pi < (int)tracks_.size()) pid = tracks_[pi].tr->raw->id;
    if (si >= 0 && si < (int)tracks_.size()) sid = tracks_[si].tr->raw->id;
    ViewParams vp = b->vp;
    install(*b);
    opt.primary = opt.secondary = -1;
    for (size_t k = 0; k < tracks_.size(); k++) {
        if (!pid.empty() && tracks_[k].tr->raw->id == pid) opt.primary = (int)k;
        if (!sid.empty() && tracks_[k].tr->raw->id == sid) opt.secondary = (int)k;
    }
    bool stale = vp.cx != cx_ || vp.cy != cy_ || vp.floor != floor_ || vp.zx != zx_;
    bool redo = full_refresh;
    for (auto& t : tracks_) {
        double x = t.tr->at("x", t.tr->t.back()), y = t.tr->at("y", t.tr->t.back());
        if (std::isfinite(x) && std::isfinite(y) &&
            (x < box_[0] - 40000 || x > box_[1] + 40000 || y < box_[2] - 40000 || y > box_[3] + 40000)) redo = true;
    }
    if (redo) {
        double d = dist_, e = el_, a = az_;
        bool fp = fit_pending_;
        double c = clock_;
        refresh();
        dist_ = d; el_ = e; az_ = a; fit_pending_ = fp;
        set_clock(c);
    } else {
        if (stale) build_trails();
        set_clock(clock_);
    }
    return true;
}

void Scene::t_range(double* lo, double* hi) const {
    if (tracks_.empty()) { *lo = 0; *hi = 1; return; }
    double a = 1e300, b = -1e300;
    for (auto& t : tracks_) { a = std::min(a, t.tr->t.front()); b = std::max(b, t.tr->t.back()); }
    *lo = a; *hi = b;
}

int Scene::primary_idx() const {
    if (opt.primary >= 0 && opt.primary < (int)tracks_.size()) return opt.primary;
    for (size_t i = 0; i < tracks_.size(); i++) if (tracks_[i].id.player) return (int)i;
    return 0;
}
int Scene::secondary_idx() const {
    return opt.secondary >= 0 && opt.secondary < (int)tracks_.size() ? opt.secondary : -1;
}
int Scene::find_track(const std::string& key) const {
    std::string k = key;
    for (auto& ch : k) ch = (char)std::tolower((unsigned char)ch);
    auto low = [](std::string v) { for (auto& ch : v) ch = (char)std::tolower((unsigned char)ch); return v; };
    int found = -1;
    for (size_t i = 0; i < tracks_.size(); i++)
        if (k == tracks_[i].tr->raw->id || k == low(tracks_[i].id.name) || k == low(tracks_[i].id.display)) found = (int)i;
    return found;
}

std::string Scene::colour_of(int k) const { return tracks_[k].colour; }

V3 Scene::scene_pos(const Track& t, double c) const {
    return V3(t.at("x", c) - cx_, t.at("y", c) - cy_, (t.at("alt", c) - floor_) * zx_);
}

void Scene::set_mode(CamMode m) {
    opt.mode = m;
    refresh();
}

void Scene::refresh() {
    gold_ = opt.mode != CamMode::Free;
    bool fight = gold_ || opt.frame_fight;
    std::vector<double> xs, ys, zs;
    for (auto& t : tracks_) {
        xs.insert(xs.end(), t.tr->ch["x"].begin(), t.tr->ch["x"].end());
        ys.insert(ys.end(), t.tr->ch["y"].begin(), t.tr->ch["y"].end());
        zs.insert(zs.end(), t.tr->ch["alt"].begin(), t.tr->ch["alt"].end());
    }
    double x0 = nan_percentile(xs, 0.5), x1 = nan_percentile(xs, 99.5), y0 = nan_percentile(ys, 0.5),
           y1 = nan_percentile(ys, 99.5);
    cx_ = (x0 + x1) / 2; cy_ = (y0 + y1) / 2;
    double zmin = 1e300, zmax = -1e300;
    for (double z : zs) if (std::isfinite(z)) { zmin = std::min(zmin, z); zmax = std::max(zmax, z); }
    floor_ = (zmin > 50 && !gold_) ? std::floor(zmin / 100.0) * 100.0 : 0.0;
    double width = std::max(std::max(x1 - x0, y1 - y0), 200.0);
    height_ = std::max(zmax - floor_, 1.0);
    zx_ = opt.vex > 0 ? opt.vex : (fight ? 1.0 : std::min(10.0, std::max(1.0, width / (4.0 * height_))));
    ext_ = std::max(width, height_ * zx_);
    glyph_ = ext_ * 0.02;
    box_[0] = x0; box_[1] = x1; box_[2] = y0; box_[3] = y1;
    have_origin_ = true;
    sky_.reset(); ground_.reset(); grid_.reset(); tmesh_.reset();
    if (gold_) {
        sky_ = make_sky();
        ground_ = make_ground();
        if (!terrain_) {
            grid_ = std::make_shared<Geom>();
            for (int axis = 0; axis < 2; axis++)
                for (double v = -30000.0; v <= 30000.0 + 1.0; v += 1000.0) {
                    double a[2][3] = {{axis ? -30000.0 : v, axis ? v : -30000.0, 0}, {axis ? 30000.0 : v, axis ? v : 30000.0, 0}};
                    for (auto& p : a) {
                        for (double c : p) grid_->pos.push_back((float)c);
                        for (float c : {1.0f, 1.0f, 1.0f, 38.0f / 255}) grid_->col.push_back(c);
                    }
                }
        }
    } else {
        grid_ = std::make_shared<Geom>();
        double step = std::pow(10.0, std::floor(std::log10(ext_ / 4)));
        double size = ext_ * 1.6;
        std::vector<double> vals;
        for (double v = -size / 2; v < size / 2 + step * 0.001; v += step) vals.push_back(v);
        for (int axis = 0; axis < 2; axis++)
            for (double v : vals) {
                double a[2][3] = {{axis ? vals.front() : v, axis ? v : vals.front(), 0},
                                  {axis ? vals.back() : v, axis ? v : vals.back(), 0}};
                for (auto& p : a) {
                    for (double c : p) grid_->pos.push_back((float)c);
                    for (float c : {90.0f / 255, 100.0f / 255, 120.0f / 255, 120.0f / 255}) grid_->col.push_back(c);
                }
            }
    }
    if (grid_) for (uint32_t i = 0; i < grid_->nverts(); i++) grid_->idx.push_back(i);
    if (terrain_) {
        double origin[2] = {cx_, cy_};
        tmesh_ = terrain_mesh(*terrain_, box_, 80000.0, 320, zx_, origin, floor_);
    }
    build_trails();
    centre_ = V3(0, 0, height_ * zx_ / 3);
    dist_ = ext_ * 1.5; el_ = 25; az_ = -60;
    init_camera();
    fit_pending_ = fight;
    update();
}

void Scene::trails_for(TrackInfo& ti, const ViewParams& vp) {
    {
        const Track& tr = *ti.tr;
        size_t n = tr.t.size();
        size_t stepn = std::max<size_t>(1, n / TRAIL_POINTS);
        std::vector<size_t> idx;
        for (size_t i = 0; i < n; i += stepn) idx.push_back(i);
        if (n && idx.back() != n - 1) idx.push_back(n - 1);
        ti.seg.assign(n, 0);
        for (size_t k = 0; k < tr.segments.size(); k++)
            for (size_t i = tr.segments[k].first; i < tr.segments[k].second && i < n; i++) ti.seg[i] = (int)k;
        ti.T.clear(); ti.P.clear(); ti.R.clear();
        std::vector<char> ok;
        const Array &X = tr["x"], &Y = tr["y"], &Z = tr["alt"];
        for (size_t i : idx) {
            ti.T.push_back(tr.t[i]);
            V3 P(X[i] - vp.cx, Y[i] - vp.cy, (Z[i] - vp.floor) * vp.zx);
            Attitude a = attitude_idx(tr, i);
            Vec3 f, r, u;
            body_axes(a.yaw, a.pitch, a.roll, &f, &r, &u);
            V3 R(r.x, r.y, r.z);
            ti.P.push_back(P); ti.R.push_back(R);
            ok.push_back(P.finite() && R.finite());
        }
        ti.join.assign(idx.size() > 0 ? idx.size() - 1 : 0, 0);
        for (size_t i = 0; i + 1 < idx.size(); i++)
            ti.join[i] = ok[i] && ok[i + 1] && ti.seg[idx[i]] == ti.seg[idx[i + 1]];
        ti.chain.clear();
        const size_t m = ti.P.size();
        auto chord_ok = [&](size_t a, size_t c) {
            const V3 d = ti.P[c] - ti.P[a];
            const double dd = d.dot(d), dt = ti.T[c] - ti.T[a];
            for (size_t k = a + 1; k < c; k++) {
                const V3 v = ti.P[k] - ti.P[a];
                double u = dd > 0 ? std::min(1.0, std::max(0.0, v.dot(d) / dd)) : 0.0;
                if ((v - d * u).norm() > TRAIL_TOL_P) return false;
                double f = dt > 0 ? (ti.T[k] - ti.T[a]) / dt : (double)(k - a) / (double)(c - a);
                if ((ti.R[k] - (ti.R[a] + (ti.R[c] - ti.R[a]) * f)).norm() > TRAIL_TOL_R) return false;
            }
            return true;
        };
        static const bool exact_all = std::getenv("REPLAYLAB_TRAIL_EXACT") && std::getenv("REPLAYLAB_TRAIL_EXACT")[0] == '1';
        if (m) ti.chain.push_back(0);
        for (size_t a = 0; a + 1 < m;) {
            size_t b = a + 1;
            if (ti.join[a] && !exact_all)
                while (b + 1 < m && b + 1 - a <= TRAIL_CHAIN_SPAN && ti.join[b] && chord_ok(a, b + 1)) b++;
            ti.chain.push_back((uint32_t)b);
            a = b;
        }
    }
}

void Scene::build_trails() {
    ViewParams vp = view_params();
    for (auto& ti : tracks_) trails_for(ti, vp);
}

void Scene::init_camera() {
    if ((opt.mode == CamMode::External || opt.mode == CamMode::Satellite) && have_origin_) {
        int pi = primary_idx();
        const Track& pr = *tracks_[pi].tr;
        if (at_clk(pr, clock_)) {
            centre_ = scene_pos(pr, clock_);
            double yaw = attitude_at(pr, clock_).yaw;
            if (opt.mode == CamMode::External) {
                dist_ = opt.chase ? 700.0 : 2200.0; el_ = opt.chase ? 9.0 : 14.0;
                az_ = std::atan2(-std::cos(yaw), -std::sin(yaw)) * 180 / M_PI;
                chase_init_ = false; chase_daz_ = chase_del_ = 0;
            } else {
                dist_ = 3000.0; el_ = 90.0; az_ = -90.0;
            }
        }
    }
    if (opt.distance > 0) dist_ = opt.distance;
}

void Scene::set_clock(double t) {
    double lo, hi;
    t_range(&lo, &hi);
    clock_ = std::min(std::max(t, lo), hi);
    update();
}

V3 Scene::eye_pos() const {
    if (opt.mode == CamMode::Cockpit) return eye_;
    double e = el_ * M_PI / 180, a = az_ * M_PI / 180;
    return V3(centre_.x + dist_ * std::cos(e) * std::cos(a), centre_.y + dist_ * std::cos(e) * std::sin(a),
              centre_.z + dist_ * std::sin(e));
}

M4 Scene::view_matrix() const {
    if (opt.mode == CamMode::Cockpit) return M4::look_at(eye_, eye_ + cfwd_, cup_);
    M4 m;
    m.translate(0, 0, -dist_);
    m.rotate(el_ - 90, 1, 0, 0);
    m.rotate(az_ + 90, 0, 0, -1);
    m.translate(-centre_.x, -centre_.y, -centre_.z);
    return m;
}

M4 Scene::proj_matrix(int w, int h) const {
    bool cock = opt.mode == CamMode::Cockpit;
    double fov = cock ? cockpit_fov_ : fov_;
    double nr = cock ? 2.0 : std::max(1.0, dist_ * 0.01), fr = 1.6e6;
    double r = nr * std::tan(0.5 * fov * M_PI / 180), t = r * h / w;
    return M4::frustum(-r, r, -t, t, nr, fr);
}

bool Scene::project(const V3& P, int w, int h, double out[3]) const {
    M4 m = proj_matrix(w, h) * view_matrix();
    double ww;
    V3 v = m.map(P, &ww);
    if (ww <= 1e-6) return false;
    out[0] = (v.x / ww + 1) * 0.5 * w;
    out[1] = (1 - v.y / ww) * 0.5 * h;
    out[2] = ww;
    return true;
}

void Scene::orbit(double daz, double del) {
    if (opt.chase && opt.mode == CamMode::External) {
        chase_daz_ -= daz;
        chase_del_ = std::min(std::max(chase_del_ + del, -19.0), 80.0);
        return;
    }
    az_ -= daz;
    el_ += del;
    if (opt.mode == CamMode::External) el_ = std::min(std::max(el_, -10.0), 89.0);
    else el_ = std::min(std::max(el_, -89.9), 89.9);
}
void Scene::zoom(double factor) {
    dist_ *= factor;
    double lo = 1.0, hi = 1e7;
    if (opt.mode == CamMode::External) { lo = 30; hi = 20000; }
    else if (opt.mode == CamMode::Satellite) { lo = 300; hi = 200000; }
    dist_ = std::min(std::max(dist_, lo), hi);
}
void Scene::dog_mouse(double dyaw, double dpitch, double dfac) {
    dog_off_[0] += dyaw;
    dog_off_[1] = std::min(std::max(dog_off_[1] + dpitch, -60.0), 80.0);
    dog_off_[2] = std::min(std::max(dog_off_[2] * dfac, 0.1), 10.0);
}

void Scene::orbit_to(const V3& cam, const V3& target) {
    V3 d = cam - target;
    double yaw = dog_off_[0], pitch = dog_off_[1], k = dog_off_[2];
    if (yaw || pitch || k != 1.0) {
        double r = d.norm();
        if (r == 0) r = 1.0;
        double az = std::atan2(d.y, d.x) + yaw * M_PI / 180;
        double el = std::asin(std::max(-1.0, std::min(1.0, d.z / r))) + pitch * M_PI / 180;
        el = std::min(std::max(el, -10.0 * M_PI / 180), 89.0 * M_PI / 180);
        r *= k;
        d = V3(r * std::cos(el) * std::cos(az), r * std::cos(el) * std::sin(az), r * std::sin(el));
    }
    double dist = d.norm();
    if (dist == 0) dist = 1.0;
    centre_ = target;
    dist_ = dist;
    el_ = std::asin(std::max(-1.0, std::min(1.0, d.z / dist))) * 180 / M_PI;
    az_ = std::atan2(d.y, d.x) * 180 / M_PI;
}

void Scene::dogfight(int mode, const V3& p, const V3& fwd, const V3& s) {
    V3 r = s - p;
    double rng = r.norm();
    if (mode == 1) {
        V3 mid = (p + s) * 0.5;
        centre_ = mid;
        dist_ = std::min(std::max(1.8 * rng + 400.0, 600.0), 20000.0);
        return;
    }
    double back = std::min(std::max(rng * 0.5, 700.0), 2000.0);
    if (mode == 2) {
        V3 h(r.x, r.y, 0.0);
        double n = h.norm();
        h = h * (1.0 / (n ? n : 1.0));
        V3 cam = p - h * back + V3(0, 0, back * 0.25);
        orbit_to(cam, s);
        return;
    }
    V3 h(fwd.x, fwd.y, 0.0);
    double n = h.norm();
    h = h * (1.0 / (n ? n : 1.0));
    V3 cam = p - h * back + V3(0, 0, back * 0.25);
    V3 dd = s - cam;
    double dn = dd.norm();
    V3 d = dd * (1.0 / (dn ? dn : 1.0));
    double ang = std::acos(std::max(-1.0, std::min(1.0, d.dot(fwd)))) * 180 / M_PI;
    V3 look = fwd;
    if (ang > 22.0) {
        double k = 22.0 / ang;
        look = (d * (1 - k) + fwd * k).unit();
    }
    orbit_to(cam, cam + look * std::max(rng, 600.0));
}

void Scene::follow() {
    std::vector<V3> pts;
    int pi = primary_idx();
    for (int pass = 0; pass < 2 && pts.empty(); pass++)
        for (size_t k = 0; k < tracks_.size(); k++)
            if (at_clk(*tracks_[k].tr, clock_) && (pass == 1 || (int)k == pi)) pts.push_back(scene_pos(*tracks_[k].tr, clock_));
    if (pts.empty()) return;
    V3 c;
    if (pts.size() <= 1) c = pts[0];
    else {
        auto med = [&](double V3::*m) {
            std::vector<double> a;
            for (auto& p : pts) a.push_back(p.*m);
            std::sort(a.begin(), a.end());
            size_t n = a.size();
            return n % 2 ? a[n / 2] : 0.5 * (a[n / 2 - 1] + a[n / 2]);
        };
        c = V3(med(&V3::x), med(&V3::y), med(&V3::z));
    }
    if (fit_pending_) {
        std::vector<double> d;
        for (auto& p : pts) d.push_back((p - c).norm());
        std::sort(d.begin(), d.end());
        double pos = 0.9 * (d.size() - 1);
        size_t lo = (size_t)pos, hi = std::min(lo + 1, d.size() - 1);
        double spread = std::max(d[lo] + (d[hi] - d[lo]) * (pos - lo), 400.0);
        dist_ = spread * 3.0;
        fit_pending_ = false;
    }
    centre_ = c;
    glyph_ = dist_ * opt.glyph_frac;
}

void Scene::camera_update() {
    int pi = primary_idx();
    const Track& pr = *tracks_[pi].tr;
    if (!at_clk(pr, clock_)) return;
    V3 p = scene_pos(pr, clock_);
    Attitude a = attitude_at(pr, clock_);
    Vec3 f, r, u;
    body_axes(a.yaw, a.pitch, a.roll, &f, &r, &u);
    V3 fwd(f.x, f.y, f.z), up(u.x, u.y, u.z);
    if (opt.mode == CamMode::Cockpit) { eye_ = p + up * 1.2 + fwd * 2.0; cfwd_ = fwd; cup_ = up; hud_state(pi, clock_); }
    centre_ = p;
    if (opt.chase && opt.mode == CamMode::External) {
        double dx = pr.at("x", clock_ + 0.25) - pr.at("x", clock_ - 0.25), dy = pr.at("y", clock_ + 0.25) - pr.at("y", clock_ - 0.25);
        double tgt;
        if (std::isfinite(dx) && std::isfinite(dy) && std::hypot(dx, dy) > 15.0 * 0.5) tgt = std::atan2(-dy, -dx) * 180 / M_PI;
        else tgt = std::atan2(-std::cos(a.yaw), -std::sin(a.yaw)) * 180 / M_PI;
        double dt = clock_ - chase_t_;
        if (!chase_init_ || dt < 0 || dt > 1.0) chase_az_ = tgt;
        else if (dt > 0) {
            double d = std::fmod(tgt - chase_az_ + 540.0, 360.0) - 180.0;
            chase_az_ += d * (1.0 - std::exp(-dt / 0.3));
        }
        chase_t_ = clock_; chase_init_ = true;
        az_ = chase_az_ + chase_daz_;
        el_ = 9.0 + chase_del_;
    }
    int si = secondary_idx();
    dog_active_ = false;
    if (opt.mode == CamMode::External && opt.dogfight && si >= 0 && si != pi && at_clk(*tracks_[si].tr, clock_)) {
        dog_active_ = opt.dogfight >= 2;
        dogfight(opt.dogfight, p, fwd, scene_pos(*tracks_[si].tr, clock_));
    }
    backdrop_c_ = p;
    glyph_ = dist_ * opt.glyph_frac;
}

void Scene::update() {
    if (!have_origin_) return;
    dyn_.clear();
    hud_ = Hud();
    actors_.clear();
    placed_.clear();
    lift_lines_.clear();
    tags_.clear();
    trail_segs_ = 0;
    update_ctl();
    if (opt.mode != CamMode::Free) camera_update();
    else if (opt.frame_fight) follow();
    for (size_t k = 0; k < tracks_.size(); k++) place_marker((int)k, clock_, dyn_);
    update_shots(dyn_);
    update_lift(dyn_);
    update_locks(dyn_);
    overlay_state();
}

static void push_line(Geom& g, const V3& a, const V3& b, const float ca[4], const float cb[4]);
static Item line_item(std::shared_ptr<Geom> g, float width, bool smooth);

void Scene::update_ctl() {
    if (ctl_seen_ != sim_events_.size()) {
        ctl_.clear();
        for (auto& ev : sim_events_) {
            int kind = ev.text.compare(0, 8, "Padlock|") == 0 ? 0 : ev.text.compare(0, 7, "LockOn|") == 0 ? 1 : ev.text.compare(0, 8, "LockOff|") == 0 ? 2 : -1;
            if (kind < 0) continue;
            std::vector<std::string> f;
            size_t s = 0;
            for (;;) {
                size_t q = ev.text.find('|', s);
                f.push_back(ev.text.substr(s, q == std::string::npos ? q : q - s));
                if (q == std::string::npos) break;
                s = q + 1;
            }
            if (f.size() < 3) continue;
            ctl_.push_back({ev.t, kind, f[1], f[2]});
        }
        std::stable_sort(ctl_.begin(), ctl_.end(), [](const Ctl& x, const Ctl& y) { return x.t < y.t; });
        ctl_seen_ = sim_events_.size();
    }
    locks_.clear();
    std::map<std::pair<std::string, std::string>, bool> on;
    const std::string* pad = nullptr;
    const double tpad = opt.events_newest ? 1e300 : clock_;
    for (auto& c : ctl_) {
        if (c.kind == 0) { if (c.t <= tpad && c.b != "0") pad = &c.b; }
        else if (c.t <= clock_) on[{c.a, c.b}] = c.kind == 1;
    }
    for (auto& kv : on)
        if (kv.second) {
            int a = find_track(kv.first.first), b = find_track(kv.first.second);
            if (a >= 0 && b >= 0) locks_.push_back({a, b});
        }
    pad_idx_ = pad ? find_track(*pad) : -1;
    if (opt.auto_target && pad_idx_ >= 0) opt.secondary = pad_idx_;
}

void Scene::update_locks(std::vector<Item>& out) {
    if (locks_.empty()) return;
    auto g = std::make_shared<Geom>();
    static const float C[4] = {1.0f, 0.0f, 0.8f, 1.0f};
    for (auto& l : locks_) {
        if (!placed_.count(l.first) || !placed_.count(l.second)) continue;
        push_line(*g, placed_[l.first].p, placed_[l.second].p, C, C);
    }
    if (g->nverts()) out.push_back(line_item(g, 3.5f, true));
}

static void push_line(Geom& g, const V3& a, const V3& b, const float ca[4], const float cb[4]) {
    uint32_t n = (uint32_t)g.nverts();
    for (const V3* p : {&a, &b}) {
        g.pos.push_back((float)p->x); g.pos.push_back((float)p->y); g.pos.push_back((float)p->z);
    }
    for (int i = 0; i < 4; i++) g.col.push_back(ca[i]);
    for (int i = 0; i < 4; i++) g.col.push_back(cb[i]);
    g.idx.push_back(n); g.idx.push_back(n + 1);
}

static Item line_item(std::shared_ptr<Geom> g, float width, bool smooth) {
    Item it;
    it.g = g; it.lines = true; it.width = width; it.smooth = smooth; it.blend = true; it.depth = 0;
    return it;
}

void Scene::place_marker(int k, double t, std::vector<Item>& out) {
    TrackInfo& ti = tracks_[k];
    const Track& tr = *ti.tr;
    double mult = opt.size_mult;
    double L = mult <= 0 ? glyph_ : HALF_LEN * mult;
    bool here = at_clk(tr, t);
    double rgb[3];
    hex_rgb(ti.colour, rgb);
    V3 p, right, up, fwd;
    Placed pl;
    if (here) {
        p = scene_pos(tr, t);
        if (gold_ && mult > 0 && mult >= 10.0) L = std::max(L, (p - eye_pos()).norm() * 0.02);
        Attitude a = attitude_at(tr, t);
        Vec3 f, r, u;
        body_axes(a.yaw, a.pitch, a.roll, &f, &r, &u);
        fwd = V3(f.x, f.y, f.z); right = V3(r.x, r.y, r.z); up = V3(u.x, u.y, u.z);
        double fp = tr.has("fpa") ? tr.at("fpa", t) : NaN, cs = tr.has("course") ? tr.at("course", t) : NaN;
        V3 vel = fwd;
        if (std::isfinite(fp) && std::isfinite(cs)) {
            double c = cs * M_PI / 180, f2 = fp * M_PI / 180;
            vel = V3(std::sin(c) * std::cos(f2), std::cos(c) * std::cos(f2), std::sin(f2));
        }
        pl.p = p; pl.up = up; pl.fwd = fwd; pl.vel = vel; pl.len2 = 2.0 * L; pl.here = true;
        placed_[k] = pl;
    }
    Geom *gl = new Geom, *gr = new Geom, *gs = new Geom;
    std::shared_ptr<Geom> sl(gl), sr(gr), ss(gs);
    float cl[4] = {(float)rgb[0], (float)rgb[1], (float)rgb[2], 0.9f}, cs4[4] = {(float)rgb[0], (float)rgb[1], (float)rgb[2], 0.22f};
    const Array& T = ti.T;
    double span = opt.trail;
    size_t lo, hi;
    bool all = span == -2;
    const double tt = std::isfinite(t) ? t : -1e300;
    if (all) { lo = 0; hi = T.size(); }
    else {
        hi = std::upper_bound(T.begin(), T.end(), tt) - T.begin();
        lo = span == -1 ? 0 : std::lower_bound(T.begin(), T.end(), tt - span) - T.begin();
    }
    if (span != 0 && !(hi < lo + 2 && !(here && hi >= 1))) {
        size_t cnt = hi > lo + 1 ? hi - 1 - lo : 0;
        double w = ti.shape ? ti.shape->halfspan * (L / HALF_LEN) : TIP * L;
        auto add = [&](const V3& A, const V3& B, const V3& RA, const V3& RB) {
            push_line(*gl, A - RA * w, B - RB * w, cl, cl);
            push_line(*gr, A + RA * w, B + RB * w, cl, cl);
            push_line(*gs, V3(A.x, A.y, 0), V3(B.x, B.y, 0), cs4, cs4);
            trail_segs_++;
        };
        auto exact = [&](size_t a, size_t b) {
            for (size_t i = a; i < b; i++)
                if (ti.join[i]) add(ti.P[i], ti.P[i + 1], ti.R[i], ti.R[i + 1]);
        };
        auto coarse = [&](size_t a, size_t b) {
            const std::vector<uint32_t>& ch = ti.chain;
            auto c = std::lower_bound(ch.begin(), ch.end(), (uint32_t)a);
            if (c == ch.end() || *c >= b) { exact(a, b); return; }
            exact(a, *c);
            for (; c + 1 != ch.end() && *(c + 1) <= b; ++c) {
                size_t u = *c, v = *(c + 1);
                if (v > u + 1 || ti.join[u]) add(ti.P[u], ti.P[v], ti.R[u], ti.R[v]);
            }
            exact(*c, b);
        };
        if (cnt) {
            const size_t a = lo, b = lo + cnt;
            size_t e0 = std::lower_bound(T.begin(), T.end(), tt - TRAIL_EXACT_S) - T.begin();
            size_t e1 = std::upper_bound(T.begin(), T.end(), tt + TRAIL_EXACT_S) - T.begin();
            size_t x0 = std::min(b, std::max(a, e0)), x1 = std::max(x0, std::min(b, e1 > 0 ? e1 - 1 : 0));
            coarse(a, x0);
            exact(x0, x1);
            coarse(x1, b);
        }
        if (here && !all && hi >= 1) {
            size_t i1 = std::lower_bound(tr.t.begin(), tr.t.end(), T[hi - 1]) - tr.t.begin();
            size_t i2 = std::min<size_t>(std::lower_bound(tr.t.begin(), tr.t.end(), t) - tr.t.begin(), tr.t.size() - 1);
            if (ti.seg[std::min(i1, tr.t.size() - 1)] == ti.seg[i2]) add(ti.P[hi - 1], p, ti.R[hi - 1], right);
        }
    }
    out.push_back(line_item(sl, 1.5f, true));
    out.push_back(line_item(sr, 1.5f, true));
    out.push_back(line_item(ss, 1.0f, true));
    if (here && !(opt.mode == CamMode::Cockpit && k == primary_idx())) {
        Item it;
        it.actor = (int)actors_.size();
        it.depth = 0;
        actors_.push_back({ti.kind, ti.colour, p, fwd, right, up, L, ti.shape});
        out.push_back(it);
    }
    if (here) {
        double gz = 0.0;
        if (terrain_) gz = (terrain_->height_at(p.x + cx_, p.y + cy_) - floor_) * zx_;
        if (!gold_ && opt.labels) tags_.push_back({p + up * (L * 1.5), ti.id.display, hex_lighter(ti.colour, 125)});
        auto gd = std::make_shared<Geom>();
        float wc[4] = {1, 1, 1, 0.85f}, tc[4] = {(float)rgb[0], (float)rgb[1], (float)rgb[2], 0.5f};
        const float* c = gold_ ? wc : tc;
        push_line(*gd, p, V3(p.x, p.y, gz), c, c);
        out.push_back(line_item(gd, 1.0f, false));
    }
}

void Scene::update_shots(std::vector<Item>& out) {
    if (!opt.shots || rounds_.empty()) return;
    for (int shell = 0; shell < 2; shell++) {
        auto g = std::make_shared<Geom>();
        for (auto& rs : rounds_)
            for (auto& r : rs->items) {
                if (!(r.shell == (shell == 1)) || !std::isfinite(clock_) || clock_ < r.t0 || clock_ > r.t1) continue;
                double tail = std::max(clock_ - 0.16, r.t0);
                V3 pa, pb;
                if (r.t.size() == 1) pa = pb = V3(r.x[0], r.y[0], r.z[0]);
                else {
                    pa = V3(np_interp(tail, r.t, r.x, r.x.front(), r.x.back()), np_interp(tail, r.t, r.y, r.y.front(), r.y.back()),
                            np_interp(tail, r.t, r.z, r.z.front(), r.z.back()));
                    pb = V3(np_interp(clock_, r.t, r.x, r.x.front(), r.x.back()), np_interp(clock_, r.t, r.y, r.y.front(), r.y.back()),
                            np_interp(clock_, r.t, r.z, r.z.front(), r.z.back()));
                }
                for (V3* p : {&pa, &pb}) { p->x -= cx_; p->y -= cy_; p->z = (p->z - floor_) * zx_; }
                double warm[3] = {1.0, 0.7, 0.1}, base[3];
                bool have = false;
                for (auto& ti : tracks_)
                    if (ti.tr->raw->id == r.parent) { hex_rgb(ti.colour, base); have = true; break; }
                if (!have && !r.colour.empty() && (r.colour == "red" || r.colour == "blue" || r.colour[0] == '#')) {
                    hex_rgb(r.colour, base);
                    have = true;
                }
                double tint[3];
                for (int i = 0; i < 3; i++) tint[i] = have ? std::min(std::max(0.6 * warm[i] + 0.4 * base[i], 0.0), 1.0) : warm[i];
                float ca[4], cb[4];
                for (int i = 0; i < 3; i++) {
                    ca[i] = (float)std::min(std::max(tint[i] * 1.1 + 0.1, 0.0), 1.0);
                    cb[i] = (float)std::min(std::max(tint[i] * 0.15 + 0.85, 0.0), 1.0);
                }
                ca[3] = 0.8f; cb[3] = 1.0f;
                push_line(*g, pa, pb, ca, cb);
            }
        if (g->nverts()) out.push_back(line_item(g, shell ? 5.0f : 3.0f, true));
    }
}

void Scene::update_lift(std::vector<Item>& out) {
    int pi = primary_idx(), si = secondary_idx();
    bool cockpit = opt.mode == CamMode::Cockpit;
    auto g = std::make_shared<Geom>();
    auto lineto = [&](const V3& a, const V3& b, const double c[3], float a0, float a1) {
        float ca[4] = {(float)c[0], (float)c[1], (float)c[2], a0}, cb[4] = {(float)c[0], (float)c[1], (float)c[2], a1};
        push_line(*g, a, b, ca, cb);
    };
    std::vector<int> cands;
    if (opt.lift) {
        if (opt.lift_all) for (auto& kv : placed_) cands.push_back(kv.first);
        else { cands.push_back(pi); if (si >= 0) cands.push_back(si); }
        for (int k : cands) {
            if (!placed_.count(k) || (cockpit && k == pi)) continue;
            const Placed& pl = placed_[k];
            double c[3];
            hex_rgb(hex_lighter(tracks_[k].colour, 130), c);
            lineto(pl.p, pl.p + pl.up * (4.0 * pl.len2), c, 0.35f, 1.0f);
        }
    }
    std::vector<int> two = {pi};
    if (si >= 0 && si != pi) two.push_back(si);
    static const double HEAD[3] = {0.65, 1.0, 0.6}, COURSE[3] = {0.55, 0.9, 1.0}, LOS[3] = {1.0, 0.7, 0.95};
    for (int which = 0; which < 2; which++) {
        if (!(which == 0 ? opt.head : opt.course)) continue;
        for (int k : two) {
            if (!placed_.count(k) || (cockpit && k == pi)) continue;
            const Placed& pl = placed_[k];
            lineto(pl.p, pl.p + (which == 0 ? pl.fwd : pl.vel) * (4.0 * pl.len2), which == 0 ? HEAD : COURSE, 0.35f, 1.0f);
        }
    }
    if (opt.los && si >= 0 && si != pi && placed_.count(pi) && placed_.count(si) && !cockpit)
        lineto(placed_[pi].p, placed_[si].p, LOS, 0.4f, 1.0f);
    if (g->nverts()) out.push_back(line_item(g, 3.0f, true));
}

static std::string two(int v) { char b[8]; std::snprintf(b, sizeof b, "%02d", v); return b; }

double Scene::follow_edge(double hi) const {
    double edge = hi;
    for (auto& ti : tracks_) {
        const Track& tr = *ti.tr;
        size_t n = tr.t.size();
        if (n < 2 || (tr.raw && tr.raw->has_removed)) continue;
        double last = tr.t.back(), step = 0;
        for (size_t i = n - 1; i >= 1 && i + 4 >= n; i--) step = std::max(step, tr.t[i] - tr.t[i - 1]);
        if (!(step > 0) || hi - last > 1.5 * step + 0.02) continue;
        edge = std::min(edge, last);
    }
    return edge;
}

std::string Scene::label_report() const {
    std::string r;
    for (auto& lb : labels_) r += "label " + lb.l1 + (lb.l2.empty() ? "" : " / " + lb.l2) + " " + lb.col + "\n";
    for (auto& tg : tags_) r += "tag " + tg.text + " " + tg.col + "\n";
    for (auto& d : details_) r += "details " + d + "\n";
    return r;
}

int Scene::details_track() const {
    int si = secondary_idx();
    if (si >= 0 && si < (int)tracks_.size() && at_clk(*tracks_[si].tr, clock_)) return si;
    int pi = primary_idx();
    return pi >= 0 && pi < (int)tracks_.size() ? pi : -1;
}

static std::string grouped(long long v) {
    std::string d = std::to_string(v < 0 ? -v : v), o = v < 0 ? "-" : "";
    for (size_t i = 0; i < d.size(); i++) { if (i && (d.size() - i) % 3 == 0) o += ','; o += d[i]; }
    return o;
}

void Scene::overlay_state() {
    labels_.clear();
    details_.clear();
    int pi = primary_idx(), si = secondary_idx();
    if (opt.details) {
        int k = details_track();
        if (k >= 0) {
            const TrackInfo& ti = tracks_[k];
            const Track& tr = *ti.tr;
            const Identity& id = ti.id;
            details_col_ = colour_of(k);
            details_.push_back(id.display);
            std::string what = id.type.empty() ? tr.raw->name() : id.type;
            if (!id.unit.empty()) what += ", " + id.unit;
            if (!id.nation.empty()) what += " (" + id.nation + ")";
            details_.push_back(what);
            if (!at_clk(tr, clock_)) details_.push_back(clock_ < tr.t.front() ? "not in the air yet" : "no longer in the recording");
            else {
                auto get = [&](const char* c) { double v = tr.has(c) ? tr.at(c, clock_) : NaN; return std::isfinite(v) ? v : (double)NaN; };
                double ias = get("IAS"), tas = get("tas"), alt = get("alt"), vs = get("vs");
                char b[96];
                double spd = std::isfinite(ias) ? ias : tas;
                const char* sl = std::isfinite(ias) ? "indicated" : "true";
                if (std::isfinite(spd)) {
                    if (opt.metric) std::snprintf(b, sizeof b, "Speed %lld km/h %s", (long long)std::llround(spd * 3.6), sl);
                    else std::snprintf(b, sizeof b, "Speed %lld knots %s", (long long)std::llround(spd * KT), sl);
                    details_.push_back(b);
                }
                if (std::isfinite(alt)) details_.push_back("Altitude " + grouped(std::llround(opt.metric ? alt : alt * FT)) + (opt.metric ? " m" : " ft"));
                Attitude a = attitude_at(tr, clock_);
                if (std::isfinite(a.yaw)) {
                    int h = (int)std::lround(py_mod(a.yaw * 180 / M_PI, 360.0)) % 360;
                    std::snprintf(b, sizeof b, "Heading %03d", h);
                    std::string hs = b;
                    if (std::isfinite(vs)) {
                        long long c = opt.metric ? std::llround(vs) : std::llround(vs * FT * 60 / 100) * 100;
                        hs += std::string(", ") + (c > 0 ? "climbing " : c < 0 ? "diving " : "level") + (c ? grouped(c < 0 ? -c : c) + (opt.metric ? " m/s" : " ft/min") : std::string());
                    }
                    details_.push_back(hs);
                }
                double fuel = get("Fuel"), ammo = get("Ammo"), dmg = get("Damaged");
                std::string st;
                if (std::isfinite(fuel)) { std::snprintf(b, sizeof b, "Fuel %d%%", (int)std::lround(fuel)); st = b; }
                if (std::isfinite(ammo)) st += (st.empty() ? "" : ", ") + std::string("ammunition ") + grouped(std::llround(ammo)) + " rounds";
                if (!st.empty()) details_.push_back(st);
                std::vector<std::string> flags;
                if (std::isfinite(dmg) && dmg >= 0.5) flags.push_back("damaged");
                if (std::isfinite(fuel) && fuel < 0.5) flags.push_back("out of fuel");
                if (std::isfinite(ammo) && ammo < 0.5) flags.push_back("out of ammunition");
                if (tr.raw->has_removed && std::isfinite(tr.raw->removed_at) && clock_ >= tr.t.back() - 0.5) flags.push_back("leaving the recording (shot down or landed)");
                if (std::isfinite(fuel) || std::isfinite(dmg)) {
                    std::string f = "Status: ";
                    if (flags.empty()) f += "no damage";
                    for (size_t i = 0; i < flags.size(); i++) f += (i ? ", " : "") + flags[i];
                    details_.push_back(f);
                } else details_.push_back("Fuel, ammunition and damage: not in this recording");
            }
        }
    }
    for (size_t k = 0; k < tracks_.size() && opt.labels; k++) {
        const Track& tr = *tracks_[k].tr;
        if (!at_clk(tr, clock_)) continue;
        V3 p = scene_pos(tr, clock_);
        double alt = tr.at("alt", clock_);
        double vs = tr.has("vs") ? tr.at("vs", clock_) : 0.0;
        double tas = tr.has("tas") ? tr.at("tas", clock_) : NaN;
        double m = std::isfinite(tas) ? tas / speed_of_sound(alt) : NaN;
        char b1[32], b2[96];
        if (std::isfinite(m)) std::snprintf(b1, sizeof b1, "%.2f", m); else std::snprintf(b1, sizeof b1, "--");
        std::snprintf(b2, sizeof b2, "%d %s %s", (int)std::lround(alt * FT / 100.0), vs >= 0 ? "\xe2\x86\x91" : "\xe2\x86\x93", b1);
        double gz = 0.0;
        if (terrain_) gz = (terrain_->height_at(p.x + cx_, p.y + cy_) - floor_) * zx_;
        labels_.push_back({p, V3(p.x, p.y, gz + 1.0), tracks_[k].id.display, tracks_[k].id.nation.empty() ? std::string(b2) : std::string(), colour_of((int)k)});
    }
    has_rel_ = false;
    if (si >= 0 && si != pi && at_clk(*tracks_[pi].tr, clock_) && at_clk(*tracks_[si].tr, clock_)) {
        V3 pp = scene_pos(*tracks_[pi].tr, clock_), ps = scene_pos(*tracks_[si].tr, clock_);
        Attitude a = attitude_at(*tracks_[si].tr, clock_);
        Vec3 f, r, u;
        body_axes(a.yaw, a.pitch, a.roll, &f, &r, &u);
        V3 rv = pp - ps;
        double rng = rv.norm(), aa = 0;
        std::string side = "L", name = "Drag";
        if (rng >= 1e-6) {
            double cosa = std::min(std::max((V3(-f.x, -f.y, -f.z)).dot(rv) / rng, -1.0), 1.0);
            aa = std::acos(cosa) * 180 / M_PI;
            side = rv.dot(V3(r.x, r.y, r.z)) > 0 ? "R" : "L";
            name = aa >= 150 ? "Hot" : aa >= 110 ? "Flanking" : aa >= 70 ? "Beam" : "Drag";
        }
        char buf[96], rs[48];
        if (rng < NM) std::snprintf(rs, sizeof rs, "%lld ft", (long long)std::llround(rng * FT));
        else std::snprintf(rs, sizeof rs, "%.2f nm", rng / NM);
        if (rng < NM) {
            std::string d = std::to_string((long long)std::llround(rng * FT)), o;
            for (size_t i = 0; i < d.size(); i++) { if (i && (d.size() - i) % 3 == 0) o += ','; o += d[i]; }
            std::snprintf(rs, sizeof rs, "%s ft", o.c_str());
        }
        std::snprintf(buf, sizeof buf, "%d%s %s / %s", (int)std::lround(aa), side.c_str(), name.c_str(), rs);
        rel_text_ = buf; rel_a_ = pp; rel_b_ = ps; has_rel_ = true;
        auto g = std::make_shared<Geom>();
        float c[4] = {1, 1, 1, 0.85f};
        push_line(*g, pp, ps, c, c);
        Item it = line_item(g, 1.5f, false);
        dyn_.insert(dyn_.begin(), it);
    }
    if (has_ref_dt_) {
        long long e = ref_epoch_ + (long long)std::floor(clock_);
        long long days = e >= 0 ? e / 86400 : -((-e + 86399) / 86400), sec = e - days * 86400;
        long long z = days + 719468, era = (z >= 0 ? z : z - 146096) / 146097, doe = z - era * 146097;
        long long yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365, y = yoe + era * 400;
        long long doy = doe - (365 * yoe + yoe / 4 - yoe / 100), mp = (5 * doy + 2) / 153;
        long long d = doy - (153 * mp + 2) / 5 + 1, m = mp < 10 ? mp + 3 : mp - 9;
        if (m <= 2) y++;
        char b[32];
        std::snprintf(b, sizeof b, "%04lld-%02lld-%02lld", y, m, d);
        date_txt_ = b;
        clock_txt_ = two((int)(sec / 3600)) + ":" + two((int)(sec / 60 % 60)) + ":" + two((int)(sec % 60));
    } else {
        int c = (int)clock_;
        date_txt_ = "";
        clock_txt_ = two(c / 3600) + ":" + two(c / 60 % 60) + ":" + two(c % 60);
    }
    banners_.clear();
    for (auto& l : locks_)
        if (at_clk(*tracks_[l.first].tr, clock_) && at_clk(*tracks_[l.second].tr, clock_))
            banners_.push_back({"LOCKED ON: " + tracks_[l.first].id.display + " > " + tracks_[l.second].id.display, "#ff00cc"});
    for (auto& ev : sim_events_) {
        if (!(clock_ - 3.0 <= ev.t && ev.t <= clock_) || ev.text.compare(0, 8, "Message|") != 0) continue;
        std::vector<std::string> parts;
        size_t s = 0;
        for (;;) {
            size_t q = ev.text.find('|', s);
            parts.push_back(ev.text.substr(s, q == std::string::npos ? q : q - s));
            if (q == std::string::npos) break;
            s = q + 1;
        }
        if (parts.size() < 3) continue;
        auto strip = [](std::string v) {
            size_t a = v.find_first_not_of(" \t\r\n"), b = v.find_last_not_of(" \t\r\n");
            return a == std::string::npos ? std::string() : v.substr(a, b - a + 1);
        };
        auto low = [](std::string v) { for (auto& c : v) c = (char)std::tolower((unsigned char)c); return v; };
        auto who = names_.find(low(strip(parts[1])));
        std::string msg = strip(parts.back());
        size_t e2 = msg.size(), b2 = e2;
        while (b2 > 0 && std::isxdigit((unsigned char)msg[b2 - 1])) b2--;
        if (b2 < e2 && (b2 == 0 || !(std::isalnum((unsigned char)msg[b2 - 1]) || msg[b2 - 1] == '_'))) {
            auto nm = names_.find(low(msg.substr(b2)));
            if (nm != names_.end()) msg = msg.substr(0, b2) + nm->second.first;
        }
        banners_.push_back({(who != names_.end() ? who->second.first + " " : std::string()) + msg,
                            who != names_.end() ? who->second.second : "#666666"});
    }
}

Frame Scene::frame(int w, int h) {
    Frame f;
    f.w = w; f.h = h;
    f.proj = proj_matrix(w, h);
    f.view = view_matrix();
    double bg[3];
    hex_rgb(gold_ ? "#cfe3f2" : "#14181f", bg);
    for (int i = 0; i < 3; i++) f.bg[i] = (float)bg[i];
    std::vector<Item> all;
    auto geom_item = [&](std::shared_ptr<Geom> g, int depth, const M4& m) {
        Item it;
        it.g = g; it.depth = depth; it.model = m;
        all.push_back(it);
    };
    M4 bd;
    bd.translate(backdrop_c_.x, backdrop_c_.y, 0.0);
    if (sky_) geom_item(sky_, 30, bd);
    if (ground_) { geom_item(ground_, 20, bd); all.back().bias = opt.ground_bias; }
    if (grid_) {
        Item it;
        it.g = grid_; it.lines = true; it.smooth = true; it.blend = true;
        if (gold_) {
            if (terrain_) it.g = nullptr;
            it.depth = -1;
            it.model.translate(std::round(backdrop_c_.x / 1000.0) * 1000.0, std::round(backdrop_c_.y / 1000.0) * 1000.0, 0.0);
        }
        if (it.g) all.push_back(it);
    }
    size_t pos = 0;
    if (!dyn_.empty() && dyn_[0].lines && has_rel_) pos = 1;
    std::vector<Item> dyn = dyn_;
    std::vector<Item> ordered(dyn.begin(), dyn.begin() + pos);
    if (tmesh_) {
        Item it;
        it.g = tmesh_;
        ordered.push_back(it);
    }
    ordered.insert(ordered.end(), dyn.begin() + pos, dyn.end());
    M4 vm = f.view;
    for (auto& it : ordered) {
        if (it.actor >= 0) {
            const ActorPl& a = actors_[it.actor];
            double rgb[3];
            hex_rgb(a.colour, rgb);
            auto g = std::make_shared<Geom>();
            const Model* mdl = a.shape ? nullptr : model_for(a.kind);
            if (a.shape) {
                const Shape& sh = *a.shape;
                const double sc = a.L / HALF_LEN;
                const V3 eye = eye_pos();
                const V3 lightd = V3(0.35, 0.6, 0.72).unit();
                for (size_t fi = 0; fi < sh.f.size(); fi++) {
                    const auto& tri = sh.f[fi];
                    const V3 &A = sh.v[tri[0]], &B = sh.v[tri[1]], &C = sh.v[tri[2]];
                    V3 n = (B - A).cross(C - A).unit();
                    V3 nw = a.fwd * n.x + a.right * n.y + a.up * n.z;
                    V3 wc = a.p + a.fwd * ((A.x + B.x + C.x) / 3 * sc) + a.right * ((A.y + B.y + C.y) / 3 * sc) +
                            a.up * ((A.z + B.z + C.z) / 3 * sc);
                    if (nw.dot(eye - wc) < 0) nw = nw * -1.0;
                    V3 ne = vm.map_vector(nw).unit();
                    double p = std::max(ne.dot(lightd), 0.0), lit = 0.38 + 0.8 * p;
                    for (const V3* v : {&A, &B, &C}) {
                        V3 wp = a.p + a.fwd * (v->x * sc) + a.right * (v->y * sc) + a.up * (v->z * sc);
                        g->pos.push_back((float)wp.x); g->pos.push_back((float)wp.y); g->pos.push_back((float)wp.z);
                        for (int k = 0; k < 3; k++)
                            g->col.push_back((float)(std::min(std::max(0.7 * sh.col[fi][k] + 0.3 * rgb[k], 0.0), 1.0) * lit));
                        g->col.push_back(1.0f);
                        g->idx.push_back((uint32_t)g->idx.size());
                    }
                }
                Item gi;
                gi.g = g;
                all.push_back(gi);
            } else if (mdl) {
                for (size_t fi = 0; fi < mdl->f.size(); fi++) {
                    const auto& tri = mdl->f[fi];
                    const V3 &A = mdl->v[tri[0]], &B = mdl->v[tri[1]], &C = mdl->v[tri[2]];
                    V3 n = (B - A).cross(C - A).unit();
                    V3 nw = a.fwd * n.x + a.right * (-n.y) + a.up * n.z;
                    V3 ne = vm.map_vector(nw).unit();
                    V3 lightd = V3(0.35, 0.6, 0.72).unit();
                    double p = std::max(ne.dot(lightd), 0.0), lit = 0.38 + 0.8 * p;
                    for (const V3* v : {&A, &B, &C}) {
                        V3 wp = a.p + a.fwd * (v->x * a.L) + a.right * (-v->y * a.L) + a.up * (v->z * a.L);
                        g->pos.push_back((float)wp.x); g->pos.push_back((float)wp.y); g->pos.push_back((float)wp.z);
                        for (int k = 0; k < 3; k++)
                            g->col.push_back((float)(std::min(std::max(mdl->sh[fi] * rgb[k], 0.0), 1.0) * lit));
                        g->col.push_back(1.0f);
                        g->idx.push_back((uint32_t)g->idx.size());
                    }
                }
                Item gi;
                gi.g = g;
                all.push_back(gi);
            } else {
                static const double ICON[22][3] = {
                    {1, 0, 0}, {-1, 0, 0}, {0.25, 0, 0}, {-0.30, 0.95, 0}, {-0.30, 0.95, 0}, {-0.15, 0, 0},
                    {0.25, 0, 0}, {-0.30, -0.95, 0}, {-0.30, -0.95, 0}, {-0.15, 0, 0}, {-0.75, 0, 0}, {-1.0, 0.38, 0},
                    {-1.0, 0.38, 0}, {-0.95, 0, 0}, {-0.75, 0, 0}, {-1.0, -0.38, 0}, {-1.0, -0.38, 0}, {-0.95, 0, 0},
                    {-0.65, 0, 0}, {-1.05, 0, 0.45}, {-1.05, 0, 0.45}, {-0.95, 0, 0}};
                float c[4] = {(float)rgb[0], (float)rgb[1], (float)rgb[2], 1.0f};
                for (int i = 0; i + 1 < 22; i += 2) {
                    V3 q[2];
                    for (int j = 0; j < 2; j++)
                        q[j] = a.p + a.fwd * (ICON[i + j][0] * a.L) + a.right * (-ICON[i + j][1] * a.L) + a.up * (ICON[i + j][2] * a.L);
                    push_line(*g, q[0], q[1], c, c);
                }
                Item gi = line_item(g, 2.5f, true);
                all.push_back(gi);
            }
        } else {
            all.push_back(it);
        }
    }
    std::stable_sort(all.begin(), all.end(), [](const Item& a, const Item& b) { return a.depth < b.depth; });
    f.items = std::move(all);
    build_overlay(f, opt.overlay);
    return f;
}

static bool rects_intersect(double ax, double ay, double aw, double ah, double bx, double by, double bw, double bh) {
    return ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah;
}

static void col4(float* c, const std::string& hex, float a) {
    double r[3];
    hex_rgb(hex, r);
    c[0] = (float)r[0]; c[1] = (float)r[1]; c[2] = (float)r[2]; c[3] = a;
}

void Scene::build_overlay(Frame& f, bool full) const {
    const int w = f.w, h = f.h;
    for (auto& tg : tags_) {
        double q[3];
        if (!project(tg.p, w, h, q)) continue;
        Prim tx;
        tx.kind = Prim::Text; tx.x = q[0]; tx.y = q[1]; tx.text = tg.text; tx.face = SANS; tx.px = 10 * 96.0 / 72;
        col4(tx.stroke, tg.col, 1.0f);
        f.overlay.push_back(tx);
    }
    if (!full) return;
    const double PX = 12.0, TEXT_H = font_height(SANS, PX), TEXT_ASCENT = font_ascent(SANS, PX);
    auto box = [&](double x, double y, double bw, double bh, const std::string& colhex, const std::vector<std::string>& lines,
                   float fillA) {
        Prim r;
        r.kind = Prim::Rect; r.x = x; r.y = y; r.w = bw; r.h = bh;
        r.fill[0] = r.fill[1] = r.fill[2] = 1; r.fill[3] = fillA;
        col4(r.stroke, colhex, 1.0f);
        r.sw = 1.6f;
        f.overlay.push_back(r);
        for (size_t i = 0; i < lines.size(); i++) {
            Prim t;
            t.kind = Prim::Text; t.x = x + 4; t.y = y + 2 + TEXT_ASCENT + i * TEXT_H; t.text = lines[i];
            t.face = SANS; t.px = PX;
            col4(t.stroke, colhex, 1.0f);
            f.overlay.push_back(t);
        }
    };
    if (has_rel_) {
        double a[3], b[3];
        if (project(rel_a_, w, h, a) && project(rel_b_, w, h, b)) {
            std::vector<std::string> lines;
            size_t s = 0;
            for (;;) {
                size_t q = rel_text_.find(" / ", s);
                lines.push_back(rel_text_.substr(s, q == std::string::npos ? q : q - s));
                if (q == std::string::npos) break;
                s = q + 3;
            }
            double bw = 0;
            for (auto& l : lines) bw = std::max(bw, text_width(l, SANS, PX));
            bw += 8;
            double bh = TEXT_H * lines.size() + 4;
            box((a[0] + b[0]) / 2 + 6, (a[1] + b[1]) / 2 + 6, bw, bh, "#555555", lines, 235.0f / 255);
        }
    }
    if (!labels_.empty()) {
        struct D { double q[3]; const Lbl* lb; };
        std::vector<D> drawn;
        for (auto& lb : labels_) {
            D d;
            d.lb = &lb;
            if (project(lb.p, w, h, d.q) && d.q[0] > -50 && d.q[0] < w + 50 && d.q[1] > -50 && d.q[1] < h + 50) drawn.push_back(d);
        }
        std::vector<D> near_first = drawn;
        std::stable_sort(near_first.begin(), near_first.end(), [](const D& a, const D& b) { return a.q[2] < b.q[2]; });
        struct R { double x, y, w, h; bool moved; };
        std::vector<R> placed;
        std::map<const Lbl*, R> spots;
        for (auto& d : near_first) {
            double bw = std::max(text_width(d.lb->l1, SANS, PX), text_width(d.lb->l2, SANS, PX)) + 8, bh = TEXT_H * (d.lb->l2.empty() ? 1 : 2) + 4;
            R rect{d.q[0] + 8, d.q[1] - 10 - bh, bw, bh, false};
            for (int k = 1; k < 14; k++) {
                bool hit = false;
                for (auto& r : placed) if (rects_intersect(rect.x, rect.y, rect.w, rect.h, r.x - 2, r.y - 2, r.w + 4, r.h + 4)) { hit = true; break; }
                if (!hit) break;
                double step = (bh + 4) * ((k + 1) / 2) * (k % 2 ? -1 : 1);
                rect = R{d.q[0] + 8, d.q[1] - 10 - bh + step, bw, bh, true};
            }
            placed.push_back(rect);
            spots[d.lb] = rect;
        }
        std::vector<D> far_first = drawn;
        std::stable_sort(far_first.begin(), far_first.end(), [](const D& a, const D& b) { return a.q[2] > b.q[2]; });
        for (auto& d : far_first) {
            double g[3];
            if (project(d.lb->g, w, h, g)) {
                double rx = std::max(3.0, std::min(22.0, 60.0 * 900.0 / g[2] / 30.0));
                Prim e;
                e.kind = Prim::Ellipse; e.x = g[0]; e.y = g[1]; e.w = rx; e.h = rx * 0.35;
                e.fill[0] = 20.0f / 255; e.fill[1] = 30.0f / 255; e.fill[2] = 20.0f / 255; e.fill[3] = 90.0f / 255;
                f.overlay.push_back(e);
            }
            R r = spots[d.lb];
            if (r.moved) {
                Prim l;
                l.kind = Prim::Line; l.x = d.q[0]; l.y = d.q[1]; l.w = r.x; l.h = (r.y + r.h) < d.q[1] ? r.y + r.h : r.y;
                col4(l.stroke, d.lb->col, 1.0f);
                l.sw = 1.0f;
                f.overlay.push_back(l);
            }
            if (d.lb->l2.empty()) box(r.x, r.y, r.w, r.h, d.lb->col, {d.lb->l1}, 215.0f / 255);
            else box(r.x, r.y, r.w, r.h, d.lb->col, {d.lb->l1, d.lb->l2}, 215.0f / 255);
        }
    }
    if (opt.mode == CamMode::Cockpit && hud_.valid) paint_hud(f);
    Prim p;
    p.kind = Prim::Rect; p.x = 8; p.y = 8; p.w = 232; p.h = 86;
    p.fill[0] = 235.0f / 255; p.fill[1] = 244.0f / 255; p.fill[2] = 252.0f / 255; p.fill[3] = 170.0f / 255;
    f.overlay.push_back(p);
    Prim t;
    t.kind = Prim::Text; t.x = 16; t.y = 30; t.text = date_txt_; t.face = MONO; t.px = 16;
    col4(t.stroke, "#7a8794", 1.0f);
    f.overlay.push_back(t);
    Prim c;
    c.kind = Prim::Text; c.x = 14; c.y = 80; c.text = clock_txt_; c.face = MONO_BOLD; c.px = 32 * 96.0 / 72;
    col4(c.stroke, "#10161c", 1.0f);
    f.overlay.push_back(c);
    double y = 8;
    const double BPX = 16.0, BH = font_height(SANS_BOLD, BPX), BASC = font_ascent(SANS_BOLD, BPX);
    for (size_t i = 0; i < banners_.size() && i < 3; i++) {
        double bw = text_width(banners_[i].first, SANS_BOLD, BPX) + 18;
        Prim r;
        r.kind = Prim::Rect; r.x = 250; r.y = y; r.w = bw; r.h = BH + 8;
        col4(r.fill, banners_[i].second, 1.0f);
        f.overlay.push_back(r);
        Prim tx;
        tx.kind = Prim::Text; tx.x = 259; tx.y = y + 4 + BASC; tx.text = banners_[i].first; tx.face = SANS_BOLD; tx.px = BPX;
        tx.stroke[0] = tx.stroke[1] = tx.stroke[2] = tx.stroke[3] = 1;
        f.overlay.push_back(tx);
        y += BH + 12;
    }
    if (!details_.empty()) {
        const double DPX = 13.0, DH = font_height(SANS, DPX), DASC = font_ascent(SANS, DPX), BPX2 = 14.0;
        double bw = 0;
        for (size_t i = 0; i < details_.size(); i++) bw = std::max(bw, text_width(details_[i], i ? SANS : SANS_BOLD, i ? DPX : BPX2));
        bw = std::min(bw + 16, std::max(120.0, w - 24.0));
        double bh = DH * details_.size() + 12, y0 = 100;
        Prim r;
        r.kind = Prim::Rect; r.x = 8; r.y = y0; r.w = bw; r.h = bh;
        r.fill[0] = r.fill[1] = r.fill[2] = 1; r.fill[3] = 225.0f / 255;
        col4(r.stroke, details_col_, 1.0f);
        r.sw = 2.0f;
        f.overlay.push_back(r);
        for (size_t i = 0; i < details_.size(); i++) {
            Prim tx;
            tx.kind = Prim::Text; tx.x = 16; tx.y = y0 + 6 + DASC + i * DH; tx.text = details_[i];
            tx.face = i ? SANS : SANS_BOLD; tx.px = i ? DPX : BPX2;
            col4(tx.stroke, i ? std::string("#10161c") : details_col_, 1.0f);
            f.overlay.push_back(tx);
        }
    }
    V3 d = f.view.map_vector(V3(0, 1, 0));
    double ang = std::atan2(d.x, d.y);
    Prim a;
    a.kind = Prim::Poly;
    double pts[4][2] = {{0, -26}, {15, 18}, {0, 8}, {-15, 18}};
    for (auto& q : pts) {
        a.pts.push_back(w - 44 + q[0] * std::cos(ang) - q[1] * std::sin(ang));
        a.pts.push_back(50 + q[0] * std::sin(ang) + q[1] * std::cos(ang));
    }
    col4(a.fill, "#e02020", 1.0f);
    col4(a.stroke, "#8a1010", 1.0f);
    a.sw = 1.2f;
    f.overlay.push_back(a);
}

#include "scene_hud.inc"

std::string Scene::describe() const {
    char b[512];
    V3 e = eye_pos();
    std::snprintf(b, sizeof b,
                  "centre %.3f %.3f %.3f dist %.3f el %.4f az %.4f eye %.3f %.3f %.3f origin %.3f %.3f floor %.1f zx %.3f ext %.3f clock %.3f",
                  centre_.x, centre_.y, centre_.z, dist_, el_, az_, e.x, e.y, e.z, cx_, cy_, floor_, zx_, ext_, clock_);
    std::string r = b;
    if (tmesh_) {
        double sz = 0, sc = 0;
        for (size_t i = 0; i < tmesh_->nverts(); i++) { sz += tmesh_->pos[3 * i + 2]; sc += tmesh_->col[4 * i] + tmesh_->col[4 * i + 1] + tmesh_->col[4 * i + 2]; }
        std::snprintf(b, sizeof b, "\nterrain verts %zu faces %zu sumz %.3f sumcol %.3f box %.1f %.1f %.1f %.1f", tmesh_->nverts(),
                      tmesh_->idx.size() / 3, sz, sc, box_[0], box_[1], box_[2], box_[3]);
        r += b;
    }
    return r;
}

}
