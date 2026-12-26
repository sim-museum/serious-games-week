// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "analysis_panel.h"

#include <algorithm>
#include <cmath>
#include <cstdio>

namespace replaylab {

namespace {

const char* const GOLD = "#c9a227";
const char* const BLUE = "#2f7de1";
const char* const RUNWAY_ROWS[3] = {"hat", "gp_dev", "rwy_xtrack"};
const char* const GROUPS[AnalysisPanel::NGROUPS][5] = {
    {"alt", "gs", "vs", "g", nullptr},
    {"IAS", "AOA", "pitch", "roll", nullptr},
    {"course", "turn", "fpa", "AGL", nullptr},
    {"Throttle", "RPM", "FuelKg", nullptr, nullptr},
};
const char* const GROUP_NAMES[AnalysisPanel::NGROUPS] = {"alt gs vs g", "IAS AOA pitch roll", "course turn fpa AGL", "engine"};

const char* unit_of(const std::string& c) {
    static const struct { const char* k; const char* u; } U[] = {
        {"hat", "m"}, {"gp_dev", "m"}, {"gp_dev_deg", "deg"}, {"rwy_dist", "m"}, {"rwy_xtrack", "m"}, {"alt", "m"}, {"x", "m"}, {"y", "m"},
        {"gs", "m/s"}, {"tas", "m/s"}, {"vs", "m/s"}, {"sink", "m/s"}, {"IAS", "m/s"}, {"TAS", "m/s"}, {"dist", "m"}, {"roll", "deg"},
        {"pitch", "deg"}, {"yaw", "deg"}, {"heading", "deg"}, {"course", "deg"}, {"turn", "deg/s"}, {"fpa", "deg"}, {"g", "g"},
        {"AOA", "deg"}, {"AGL", "m"}, {"cross_track", "m"}};
    for (auto& e : U) if (c == e.k) return e.u;
    return "";
}

void rgba(float* o, const std::string& hex, float a) {
    double c[3];
    hex_rgb(hex, c);
    o[0] = (float)c[0]; o[1] = (float)c[1]; o[2] = (float)c[2]; o[3] = a;
}
void rgbaf(float* o, float r, float g, float b, float a) { o[0] = r; o[1] = g; o[2] = b; o[3] = a; }

std::string f1(double v) {
    if (!std::isfinite(v)) return "-";
    char b[32];
    std::snprintf(b, sizeof b, "%.1f", v);
    return b;
}
std::string fmt(const char* f, double v) { char b[64]; std::snprintf(b, sizeof b, f, v); return b; }

double nice_step(double span, int n) {
    if (!(span > 0)) return 1;
    double raw = span / n, p = std::pow(10.0, std::floor(std::log10(raw))), m = raw / p;
    return (m < 1.5 ? 1 : m < 3.5 ? 2 : m < 7.5 ? 5 : 10) * p;
}

const double PX = 12.0;
}

void AnalysisPanel::attach(Scene* sc) {
    sc_ = sc;
    bursts_.clear();
    key_mode_ = -1;
    cmp_ok_ = false;
    mode = OFF;
    group = 0;
    if (!sc || !sc->recording()) return;
    const Recording* rec = sc->recording();
    bursts_ = hit_bursts(sc->sim_events(), sc->names(), [rec](double t) { return clock_text(*rec, t); });
}

void AnalysisPanel::refresh_data(bool with_bursts) {
    key_mode_ = -1;
    cmp_ok_ = false;
    if (!with_bursts) return;
    bursts_.clear();
    if (!sc_ || !sc_->recording()) return;
    const Recording* rec = sc_->recording();
    bursts_ = hit_bursts(sc_->sim_events(), sc_->names(), [rec](double t) { return clock_text(*rec, t); });
}

std::string AnalysisPanel::mode_label() const {
    static const char* const N[NMODES] = {"off", "plots", "compare time", "compare distance", "compare place", "compare runway", "landing"};
    return std::string("Analysis: ") + N[mode];
}
std::string AnalysisPanel::group_label() const { return std::string("Plots: ") + GROUP_NAMES[group]; }

std::vector<std::string> AnalysisPanel::channels() const {
    std::vector<std::string> c;
    for (int i = 0; i < 5 && GROUPS[group][i]; i++) c.push_back(GROUPS[group][i]);
    return c;
}

void AnalysisPanel::ensure_compare() {
    int ref = sc_->primary_track(), cmp = sc_->secondary_track();
    if (key_mode_ == (int)mode && key_ref_ == ref && key_cmp_ == cmp && key_group_ == group) return;
    key_mode_ = (int)mode; key_ref_ = ref; key_cmp_ = cmp; key_group_ = group;
    cmp_ok_ = false;
    have_runway_ = false;
    cmp_msg_.clear();
    if (cmp < 0 || cmp == ref) { cmp_msg_ = "Choose a second aircraft with the Target button to compare with the primary one."; return; }
    Track* r = sc_->track_mut(ref);
    Track* c = sc_->track_mut(cmp);
    cmp_chans_ = channels();
    CompareArgs a;
    switch (mode) {
        case CMP_TIME: a.mode = "time"; break;
        case CMP_DIST: a.mode = "dist"; break;
        case CMP_PLACE: a.mode = "place"; break;
        default: a.mode = "runway"; break;
    }
    if (mode == CMP_RUNWAY) {
        std::string err;
        if (!infer_runway(*r, &runway_, &err)) { cmp_msg_ = err; return; }
        have_runway_ = true;
        runway_channels(*r, runway_);
        runway_channels(*c, runway_);
        std::vector<std::string> ch(RUNWAY_ROWS, RUNWAY_ROWS + 3);
        for (auto& k : cmp_chans_) if (std::find(ch.begin(), ch.end(), k) == ch.end()) ch.push_back(k);
        cmp_chans_ = ch;
    }
    std::string err;
    if (!compare(*r, *c, cmp_chans_, a, &cmp_, &err)) { cmp_msg_ = err; return; }
    if (cmp_.axis.empty()) { cmp_msg_ = "The two flights do not overlap on this axis."; return; }
    cmp_ok_ = true;
}

bool AnalysisPanel::seek_time(double x, int w, double* t) const {
    if (!sc_ || !active() || mode == LANDING) return false;
    double px0 = 52, px1 = w - 10;
    if (px1 <= px0) return false;
    double f = std::min(1.0, std::max(0.0, (x - px0) / (px1 - px0)));
    double a = x0_ + f * (x1_ - x0_);
    if (mode == PLOTS) { *t = a; return true; }
    if (!cmp_ok_) return false;
    double rt, ct;
    cmp_.times_at(a, &rt, &ct);
    if (!std::isfinite(rt)) return false;
    *t = rt;
    return true;
}

Frame AnalysisPanel::frame(int w, int h) {
    Frame f;
    f.w = w; f.h = h;
    f.bg[0] = 0.07f; f.bg[1] = 0.09f; f.bg[2] = 0.13f;
    if (!sc_ || !active()) return f;
    auto rect = [&](double x, double y, double rw, double rh, const float* fill) {
        Prim p; p.kind = Prim::Rect; p.x = x; p.y = y; p.w = rw; p.h = rh;
        for (int i = 0; i < 4; i++) p.fill[i] = fill[i];
        f.overlay.push_back(p);
    };
    auto line = [&](double xa, double ya, double xb, double yb, const float* col, float sw) {
        Prim p; p.kind = Prim::Line; p.x = xa; p.y = ya; p.w = xb; p.h = yb; p.sw = sw;
        for (int i = 0; i < 4; i++) p.stroke[i] = col[i];
        f.overlay.push_back(p);
    };
    auto text = [&](double x, double y, const std::string& s, const float* col, Face face = SANS, double px = PX, bool right = false) {
        Prim p; p.kind = Prim::Text; p.x = right ? x - text_width(s, face, px) : x; p.y = y; p.text = s; p.face = face; p.px = px;
        for (int i = 0; i < 4; i++) p.stroke[i] = col[i];
        f.overlay.push_back(p);
    };
    float white[4], grey[4], panel[4], grid[4], red[4];
    rgbaf(white, 0.90f, 0.90f, 0.90f, 1); rgbaf(grey, 0.76f, 0.80f, 0.86f, 1);
    rgbaf(panel, 0.04f, 0.05f, 0.08f, 1); rgbaf(grid, 0.45f, 0.5f, 0.55f, 0.25f); rgbaf(red, 0.95f, 0.35f, 0.3f, 1);
    const double asc = font_ascent(SANS, PX), lh = font_height(SANS, PX);

    if (mode == LANDING) {
        std::vector<std::pair<std::string, std::string>> lines;
        landing_lines(lines);
        double y = 4 + font_ascent(MONO, 12);
        double step = font_height(MONO, 12) + 1;
        for (auto& l : lines) {
            if (y > h) break;
            float c[4];
            rgba(c, l.second.empty() ? "#e6e6e6" : l.second, 1);
            text(8, y, l.first, c, MONO, 12);
            y += step;
        }
        return f;
    }

    std::vector<Row> rows;
    std::string xlabel = "seconds";
    double cursor = NaN, vlo = 0, vhi = 1;
    int pri = sc_->primary_track(), sec = sc_->secondary_track();
    if (mode == PLOTS) {
        std::vector<int> who;
        who.push_back(pri);
        if (sec >= 0 && sec != pri) who.push_back(sec);
        sc_->t_range(&vlo, &vhi);
        for (auto& c : channels()) {
            Row r;
            r.name = c;
            r.unit = unit_of(c);
            for (int k : who) {
                const Track* tr = sc_->track_mut(k);
                if (!tr || !tr->has(c)) continue;
                Row::S s;
                s.x = &tr->t;
                s.y = tr->path_breaks((*tr)[c]);
                s.col = sc_->track_colour(k);
                s.label = sc_->track_label(k);
                r.series.push_back(std::move(s));
            }
            if (!r.series.empty()) rows.push_back(std::move(r));
        }
        cursor = sc_->clock();
    } else {
        ensure_compare();
        if (!cmp_ok_) {
            float c[4];
            rgbaf(c, 0.95f, 0.8f, 0.4f, 1);
            text(8, 4 + asc, cmp_msg_, c);
            x0_ = 0; x1_ = 1;
            return f;
        }
        std::vector<std::string> names = cmp_chans_;
        for (auto& c : names) {
            if (!cmp_.ref_vals.count(c)) continue;
            Row r;
            r.name = c;
            r.unit = unit_of(c);
            r.series.push_back({&cmp_.axis, cmp_.ref_vals.at(c), GOLD, "gold"});
            r.series.push_back({&cmp_.axis, cmp_.cmp_vals.at(c), BLUE, "you"});
            rows.push_back(std::move(r));
        }
        if (mode == CMP_PLACE) {
            Row r;
            r.name = "cross_track";
            r.unit = "m";
            r.series.push_back({&cmp_.axis, cmp_.cross_track, "#9b4dca", "cross-track"});
            rows.push_back(std::move(r));
        }
        vlo = cmp_.axis.front(); vhi = cmp_.axis.back();
        xlabel = cmp_.axis_label;
        cursor = cmp_.axis_at_ref_time(sc_->clock());
    }
    x0_ = vlo; x1_ = vhi;
    if (rows.empty()) {
        text(8, 4 + asc, "No recorded channel of this set for the selected aircraft.", grey);
        return f;
    }
    const double L = 52, R = 10, T = 3, B = 32;
    const double pw = w - L - R;
    const double rh = (h - T - B) / rows.size();
    if (pw < 20 || rh < 20) return f;
    const double span = vhi > vlo ? vhi - vlo : 1.0;
    auto X = [&](double v) { return L + (v - vlo) / span * pw; };

    for (size_t ri = 0; ri < rows.size(); ri++) {
        Row& row = rows[ri];
        const double py = T + ri * rh + 2, ph = rh - 4;
        rect(L, py, pw, ph, panel);
        double lo = INFINITY, hi = -INFINITY;
        for (auto& s : row.series)
            for (size_t i = 0; i < s.y.size(); i++) {
                double xv = (*s.x)[i];
                if (xv < vlo || xv > vhi || !std::isfinite(s.y[i])) continue;
                lo = std::min(lo, s.y[i]); hi = std::max(hi, s.y[i]);
            }
        if (!(lo <= hi)) { lo = 0; hi = 1; }
        if (hi - lo < 1e-9) { lo -= 1; hi += 1; }
        double pad = (hi - lo) * 0.06;
        lo -= pad; hi += pad;
        auto Y = [&](double v) { return py + ph - (v - lo) / (hi - lo) * ph; };
        double ys = nice_step(hi - lo, std::max(2, (int)(ph / 36)));
        for (double v = std::ceil(lo / ys) * ys; v <= hi; v += ys) {
            line(L, Y(v), L + pw, Y(v), grid, 1);
            char b[32];
            std::snprintf(b, sizeof b, std::fabs(ys) < 1 ? "%.2f" : "%.0f", v);
            text(L - 4, Y(v) + asc / 2 - 1, b, grey, MONO, PX, true);
        }
        double xs = nice_step(span, std::max(2, (int)(pw / 90)));
        for (double v = std::ceil(vlo / xs) * xs; v <= vhi; v += xs) line(X(v), py, X(v), py + ph, grid, 1);
        if (ri + 1 == rows.size()) {
            for (double v = std::ceil(vlo / xs) * xs; v <= vhi; v += xs) {
                char b[32];
                std::snprintf(b, sizeof b, xs < 1 ? "%.1f" : "%.0f", v);
                text(X(v) - text_width(b, MONO, PX) / 2, py + ph + 2 + asc, b, grey, MONO);
            }
            text(L + pw, py + ph + 4 + asc + lh, xlabel, grey, SANS, PX, true);
        }
        Prim clip; clip.kind = Prim::Clip; clip.on = true; clip.x = L; clip.y = py; clip.w = pw; clip.h = ph;
        f.overlay.push_back(clip);
        for (auto& s : row.series) {
            Prim p; p.kind = Prim::Strip;
            rgba(p.stroke, s.col, 1);
            p.sw = row.series.size() <= 2 ? 1.6f : 1.0f;
            const Array& xv = *s.x;
            size_t n = xv.size();
            size_t i0 = (size_t)(std::lower_bound(xv.begin(), xv.end(), vlo) - xv.begin());
            size_t i1 = (size_t)(std::upper_bound(xv.begin(), xv.end(), vhi) - xv.begin());
            if (i0 > 0) i0--;
            if (i1 < n) i1++;
            bool raw = (i1 - i0) <= (size_t)(2 * pw);
            long curcol = -1;
            double ymin = 0, ymax = 0, first = 0;
            size_t imin = 0, imax = 0;
            auto flush = [&]() {
                if (curcol < 0) return;
                double cx = L + curcol + 0.5;
                if (imin <= imax) { p.pts.push_back(cx); p.pts.push_back(Y(ymin)); p.pts.push_back(cx); p.pts.push_back(Y(ymax)); }
                else { p.pts.push_back(cx); p.pts.push_back(Y(ymax)); p.pts.push_back(cx); p.pts.push_back(Y(ymin)); }
                curcol = -1;
            };
            (void)first;
            for (size_t i = i0; i < i1; i++) {
                double yv = s.y[i];
                if (!std::isfinite(yv)) {
                    flush();
                    p.pts.push_back(NaN); p.pts.push_back(NaN);
                    continue;
                }
                if (raw) { p.pts.push_back(X(xv[i])); p.pts.push_back(Y(yv)); continue; }
                long col = (long)std::floor((xv[i] - vlo) / span * pw);
                if (col != curcol) { flush(); curcol = col; ymin = ymax = yv; imin = imax = i; }
                if (yv < ymin) { ymin = yv; imin = i; }
                if (yv > ymax) { ymax = yv; imax = i; }
            }
            flush();
            f.overlay.push_back(p);
        }
        if (std::isfinite(cursor) && cursor >= vlo && cursor <= vhi) line(X(cursor), py, X(cursor), py + ph, white, 1.2f);
        Prim noclip; noclip.kind = Prim::Clip; noclip.on = false;
        f.overlay.push_back(noclip);
        std::string lab = row.name;
        if (mode == PLOTS) {
            for (auto& s : row.series) {
                double v = np_interp(sc_->clock(), *s.x, s.y, NaN, NaN);
                lab += "  " + f1(v);
            }
            lab += " " + row.unit;
        } else if (row.name == "cross_track") {
            lab = "cross-track " + fmt("%+.1f", cmp_.interp(cmp_.cross_track, cursor)) + " m (+ = right of gold)";
        } else if (std::isfinite(cursor)) {
            lab += "  gold " + f1(cmp_.interp(cmp_.ref_vals.at(row.name), cursor)) + "  you " + f1(cmp_.interp(cmp_.cmp_vals.at(row.name), cursor)) +
                   "  d " + fmt("%+.1f", cmp_.interp(cmp_.diff.at(row.name), cursor)) + " " + row.unit;
        }
        text(L + 5, py + 2 + asc, lab, white);
        if (ri == 0) {
            double lx = L + pw - 6, ly = py + 2 + asc;
            for (size_t k = row.series.size(); k-- > 0;) {
                float c[4];
                rgba(c, row.series[k].col, 1);
                text(lx, ly, row.series[k].label, c, SANS, PX, true);
                lx -= text_width(row.series[k].label, SANS, PX) + 14;
            }
            if (mode != PLOTS && std::isfinite(cursor)) {
                double rt, ct;
                cmp_.times_at(cursor, &rt, &ct);
                std::string tl = std::string(mode == CMP_TIME ? "t " : "d ") + f1(cursor) + "  |  gold " + f1(rt) + " s  you " + f1(ct) + " s";
                if (mode == CMP_RUNWAY) tl += cursor < 0 ? "  |  " + fmt("%.0f", -cursor) + " m to threshold" : "  |  " + fmt("%.0f", cursor) + " m past threshold";
                text(lx - 6, ly, tl, grey, SANS, PX, true);
            }
        }
    }
    return f;
}

void AnalysisPanel::landing_lines(std::vector<std::pair<std::string, std::string>>& L) {
    auto add = [&](const std::string& s, const char* col = "") { L.push_back(std::make_pair(s, std::string(col))); };
    int pri = sc_->primary_track(), sec = sc_->secondary_track();
    Track* ref = sc_->track_mut(pri);
    Track* mine = sec >= 0 && sec != pri ? sc_->track_mut(sec) : nullptr;
    if (!ref) { add("No aircraft."); return; }
    Runway rwy;
    std::string err;
    if (!infer_runway(*ref, &rwy, &err)) {
        add("Landing analysis: " + err, "#f0a050");
        add("");
        add("The runway is inferred from the primary aircraft's landing (the gold flight). Pick an aircraft that lands with the", "#9aa4b0");
        add("Aircraft button; with a second aircraft chosen by Target it is compared with it.", "#9aa4b0");
        return;
    }
    const Track* trs[2] = {ref, mine};
    runway_channels(*ref, rwy);
    if (mine) runway_channels(*mine, rwy);
    Touchdown td[2];
    bool ok[2] = {false, false};
    for (int k = 0; k < 2; k++) {
        if (!trs[k]) continue;
        ok[k] = touchdown(*trs[k], &td[k]);
        if (!ok[k]) ok[k] = touchdown(*trs[k], &td[k], true, rwy.elev);
        if (ok[k]) runway_coords(rwy, td[k].x, td[k].y, &td[k].rwy_dist, &td[k].rwy_xtrack);
    }
    add("gold: " + ref->label, GOLD);
    if (mine) add("you : " + mine->label, BLUE);
    add(rwy.describe());
    add("");
    int nk = mine ? 2 : 1;
    if (!ok[0] && !ok[1]) add("touchdown: no recording touches down");
    else {
        char b[200];
        if (mine) std::snprintf(b, sizeof b, "touchdown          %12s %12s %10s", "gold", "you", "delta");
        else std::snprintf(b, sizeof b, "touchdown          %12s", "gold");
        add(b);
        struct R { const char* name; double Touchdown::*m; const char* unit; };
        static const R rows[] = {{"point", &Touchdown::rwy_dist, "m past threshold"}, {"centreline", &Touchdown::rwy_xtrack, "m (+ right)"},
                                 {"ground speed", &Touchdown::gs, "m/s"}, {"sink rate", &Touchdown::sink, "m/s"},
                                 {"pitch", &Touchdown::pitch, "deg"}, {"peak g", &Touchdown::peak_g, "g"}};
        for (auto& r : rows) {
            double v[2] = {ok[0] ? td[0].*r.m : NaN, ok[1] ? td[1].*r.m : NaN};
            if (mine) std::snprintf(b, sizeof b, "  %-14s %12.2f %12.2f %+10.2f  %s", r.name, v[0], v[1], v[1] - v[0], r.unit);
            else std::snprintf(b, sizeof b, "  %-14s %12.2f  %s", r.name, v[0], r.unit);
            add(b);
        }
        for (int k = 0; k < nk; k++) {
            const char* who = k ? "you" : "gold";
            if (ok[k] && td[k].extrapolated != 0.0) {
                std::snprintf(b, sizeof b, "  (%s: the recording ends %.1f m above the ground, still sinking; contact projected)", who, td[k].extrapolated);
                add(b);
            }
            if (!ok[k]) add(std::string("  (") + who + " did not touch down in this recording)");
            else if (std::fabs(td[k].rwy_xtrack) > 100.0 || td[k].rwy_dist < -500.0) {
                std::snprintf(b, sizeof b, "  ! %s ground contact is NOT on the runway: %.1f km %s the threshold, %.1f km %s of the centreline, sinking %.1f m/s",
                              k ? "your" : "the gold", std::fabs(td[k].rwy_dist) / 1000, td[k].rwy_dist < 0 ? "before" : "past",
                              std::fabs(td[k].rwy_xtrack) / 1000, td[k].rwy_xtrack > 0 ? "right" : "left", td[k].sink);
                add(b, "#f0a050");
            }
        }
    }
    add("");
    add(mine ? "approach gates     height above runway | glide-path dev | centreline | ground speed  (gold / you)"
             : "approach gates     height above runway | glide-path dev | centreline | ground speed  (gold)");
    std::vector<Gate> gg = gate_values(*ref), gm;
    if (mine) gm = gate_values(*mine);
    auto cell = [](const Gate* g, const char* k, const char* f, int width) {
        char b[64];
        if (!g || !g->ok || !g->v.count(k)) { std::snprintf(b, sizeof b, "%*s", width, "-"); return std::string(b); }
        std::snprintf(b, sizeof b, f, g->v.at(k));
        return std::string(b);
    };
    for (int gi = 0; gi < 5; gi++) {
        const Gate* ga = &gg[gi];
        const Gate* gb = mine ? &gm[gi] : nullptr;
        if (!ga->ok && !(gb && gb->ok)) continue;
        std::string s = fmt("  %4.1f nm  ", GATES_NM[gi]) + cell(ga, "hat", "%7.1f", 7);
        if (mine) s += " / " + cell(gb, "hat", "%7.1f", 7);
        s += " m | " + cell(ga, "gp_dev", "%+6.1f", 6);
        if (mine) s += " / " + cell(gb, "gp_dev", "%+6.1f", 6);
        s += " m | " + cell(ga, "rwy_xtrack", "%+6.1f", 6);
        if (mine) s += " / " + cell(gb, "rwy_xtrack", "%+6.1f", 6);
        s += " m | " + cell(ga, "gs", "%5.1f", 5);
        if (mine) s += " / " + cell(gb, "gs", "%5.1f", 5);
        add(s + " m/s");
    }
    for (int k = 0; k < nk; k++) {
        const std::vector<Gate>& gv = k ? gm : gg;
        bool any = false;
        for (auto& g : gv) any |= g.ok;
        if (any) continue;
        double d = -INFINITY;
        for (double v : (*trs[k])["rwy_dist"]) if (std::isfinite(v)) d = std::max(d, v);
        char b[160];
        std::snprintf(b, sizeof b, "  (%s reaches no gate: closest approach %.1f nm %s the threshold)", k ? "you" : "gold", std::fabs(d) / NM, d < 0 ? "before" : "past");
        add(b);
    }
}

}
