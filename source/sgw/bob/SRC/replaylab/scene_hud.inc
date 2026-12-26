// replaylab C++ -- cockpit HUD (RL-3), included by scene.cpp. Port of viewer.py _hud_state and scene3d.py _paint_hud / _tape.
// Same drawing order, geometry and pen/brush state as the Python; text is drawn in Sans at Qt's point size * 96 / 72 pixels.

void Scene::hud_state(int k, double t) {
    const Track& tr = *tracks_[k].tr;
    Attitude a = attitude_at(tr, t);
    auto get = [&](const char* c) { double v = tr.has(c) ? tr.at(c, t) : NaN; return std::isfinite(v) ? v : (double)NaN; };
    double ias = get("IAS"), tas = get("tas"), g = get("g"), fpa = get("fpa"), course = get("course"), aoa = get("AOA");
    double alt = tr.at("alt", t);
    if (!std::isfinite(aoa) && std::isfinite(fpa) && tr.has("pitch")) aoa = a.pitch * 180 / M_PI - fpa;   // nose above the path
    double sk = opt.metric ? 1.0 : KT, ak = opt.metric ? 1.0 : FT;
    Hud h;
    h.valid = true;
    h.metric = opt.metric;
    h.yaw = a.yaw; h.pitch = a.pitch; h.roll = a.roll;
    h.fpa = fpa;
    h.course = std::isfinite(course) ? course : a.yaw * 180 / M_PI;
    bool use_ias = std::isfinite(ias);
    double spd = use_ias ? ias : tas;
    h.spd = std::isfinite(spd) ? spd * sk : NaN;
    h.spd_label = use_ias ? "IAS" : "TAS";
    h.alt = alt * ak;
    h.aoa = aoa;
    h.mach = std::isfinite(tas) ? tas / speed_of_sound(alt) : NaN;
    h.g = g;
    hud_ = h;
}

static const char* HUD_INK = "#7dfff0";

// printf with a double argument; "%d" formats take the value as an integer (Python's % on an int / rounded value)
static std::string pyfmt(const char* f, double v) {
    char b[64];
    if (std::strchr(f, 'd')) std::snprintf(b, sizeof b, f, (int)std::lround(v));
    else std::snprintf(b, sizeof b, f, v);
    return b;
}

void Scene::tape(Frame& f, double x, double cy, double th, bool has, double val, int minor, int major, double pxu_units, bool right,
                 Face fc, double fpx, double spx, const std::string& label) const {
    const double fh = font_height(fc, fpx), asc = font_ascent(fc, fpx);
    auto text = [&](double tx, double ty, const std::string& s, Face face, double px) {
        Prim p;
        p.kind = Prim::Text; p.x = tx; p.y = ty; p.text = s; p.face = face; p.px = px;
        col4(p.stroke, HUD_INK, 1.0f);
        f.overlay.push_back(p);
    };
    auto line = [&](double x0, double y0, double x1, double y1) {
        Prim p;
        p.kind = Prim::Line; p.x = x0; p.y = y0; p.w = x1; p.h = y1; p.sw = 1.5f;
        col4(p.stroke, HUD_INK, 1.0f);
        f.overlay.push_back(p);
    };
    auto clip = [&](bool on, double cx0, double cy0, double cw, double ch) {
        Prim p;
        p.kind = Prim::Clip; p.on = on; p.x = cx0; p.y = cy0; p.w = cw; p.h = ch;
        f.overlay.push_back(p);
    };
    double pxu = th / pxu_units;
    if (!has) { text(x, cy, "--", fc, fpx); return; }
    clip(true, x - th * 0.5, cy - th / 2, th, th);
    double lo = std::floor((val - th / 2 / pxu) / minor) * minor;
    for (double v = lo; v < val + th / 2 / pxu + minor; v += minor) {
        double y = cy - (v - val) * pxu;
        bool is_major = py_mod(v, major) == 0;
        double ln = is_major ? 9 : 5, sg = right ? -1 : 1;
        line(x, y, x + sg * ln, y);
        if (is_major && std::fabs(y - cy) > fh * 0.8) {
            std::string lab = pyfmt("%d", v);
            text(x + sg * 12 - (right ? text_width(lab, fc, fpx) : 0), y + asc / 2 - 1, lab, fc, fpx);
        }
    }
    clip(false, 0, 0, 0, 0);
    line(x, cy - th / 2, x, cy + th / 2);                                   // the tape's spine
    std::string s = pyfmt("%d", std::nearbyint(val));
    double bw = text_width("00000", fc, fpx) + 12, bx = right ? x - bw - 4 : x + 4;
    Prim r;
    r.kind = Prim::Rect; r.x = bx; r.y = cy - fh / 2 - 1; r.w = bw; r.h = fh + 2;
    r.fill[0] = 15.0f / 255; r.fill[1] = 25.0f / 255; r.fill[2] = 35.0f / 255; r.fill[3] = 190.0f / 255;
    col4(r.stroke, HUD_INK, 1.0f);
    r.sw = 1.5f;
    f.overlay.push_back(r);
    text(bx + bw - 5 - text_width(s, fc, fpx), cy + asc / 2 - 1, s, fc, fpx);
    if (!label.empty()) text(bx + 2, cy - th / 2 - 4, label, SANS, spx);
}

void Scene::paint_hud(Frame& f) const {
    const Hud& H = hud_;
    const int w = f.w, h = f.h;
    const double cx = w / 2.0, cy = h / 2.0;
    const double side = std::min(h * 0.46, w * 0.3);
    const double rl = cx - side * 0.5, rt = cy - side * 0.62, rw = side, rh = side * 1.05;
    {
        Prim r;
        r.kind = Prim::Rect; r.x = rl; r.y = rt; r.w = rw; r.h = rh;
        r.fill[0] = 20.0f / 255; r.fill[1] = 30.0f / 255; r.fill[2] = 40.0f / 255; r.fill[3] = 85.0f / 255;
        f.overlay.push_back(r);
    }
    const int fs = std::max(9, (int)(side / 26));
    const double fpx = fs * 96.0 / 72, spx = std::max(6, fs - 3) * 96.0 / 72;
    const double fh = font_height(SANS, fpx), asc = font_ascent(SANS, fpx);
    auto text = [&](double tx, double ty, const std::string& s, double px = -1, double rot = 0) {
        Prim p;
        p.kind = Prim::Text; p.x = tx; p.y = ty; p.text = s; p.face = SANS; p.px = px < 0 ? fpx : px; p.rot = rot;
        col4(p.stroke, HUD_INK, 1.0f);
        f.overlay.push_back(p);
    };
    auto line = [&](double x0, double y0, double x1, double y1, bool dash = false) {
        Prim p;
        p.kind = Prim::Line; p.x = x0; p.y = y0; p.w = x1; p.h = y1; p.sw = 1.5f; p.dash = dash;
        col4(p.stroke, HUD_INK, 1.0f);
        f.overlay.push_back(p);
    };
    auto clip = [&](bool on, double x0, double y0, double cw, double ch) {
        Prim p;
        p.kind = Prim::Clip; p.on = on; p.x = x0; p.y = y0; p.w = cw; p.h = ch;
        f.overlay.push_back(p);
    };
    const double psi = H.yaw, theta0 = H.pitch;
    const V3 eye = eye_pos();
    auto dir_pt = [&](double ps, double th) {
        double c = std::cos(th);
        return V3(eye.x + 1000.0 * std::sin(ps) * c, eye.y + 1000.0 * std::cos(ps) * c, eye.z + 1000.0 * std::sin(th));
    };
    // pitch ladder: dashed rungs every 5 degrees, a short tick toward the horizon, numbers at the outer end
    clip(true, rl - 6, rt, rw + 12, rh);
    for (int deg = -60; deg <= 60; deg += 5) {
        if (std::fabs(deg * M_PI / 180 - theta0) > 28 * M_PI / 180) continue;
        double th = deg * M_PI / 180, a[3], b[3];
        if (!project(dir_pt(psi - 5 * M_PI / 180, th), w, h, a) || !project(dir_pt(psi + 5 * M_PI / 180, th), w, h, b)) continue;
        line(a[0], a[1], b[0], b[1], deg < 0);   // RL-4: solid above the horizon, dashed only below (as replaylab draws them)
        if (deg == 0) continue;
        double dx = b[0] - a[0], dy = b[1] - a[1], n = std::hypot(dx, dy);
        if (n == 0) n = 1.0;
        double sg = deg > 0 ? 1.0 : -1.0;
        for (const double* q : {a, b}) line(q[0], q[1], q[0] - dy / n * 9 * sg, q[1] + dx / n * 9 * sg);
        double ang = std::atan2(dy, dx);      // qp.translate(b); qp.rotate(ang); drawText((8, 4))
        text(b[0] + 8 * std::cos(ang) - 4 * std::sin(ang), b[1] + 8 * std::sin(ang) + 4 * std::cos(ang), pyfmt("%d", std::abs(deg)), -1, ang);
    }
    clip(false, 0, 0, 0, 0);
    // flight-path marker (velocity vector)
    if (std::isfinite(H.fpa)) {
        double q[3];
        if (project(dir_pt(H.course * M_PI / 180, H.fpa * M_PI / 180), w, h, q)) {
            double x = q[0], y = q[1];
            Prim e;
            e.kind = Prim::Ellipse; e.x = x; e.y = y; e.w = 7; e.h = 7; e.sw = 1.5f;
            col4(e.stroke, HUD_INK, 1.0f);
            f.overlay.push_back(e);
            line(x - 22, y, x - 7, y);
            line(x + 7, y, x + 22, y);
            line(x, y - 7, x, y - 14);
        }
    }
    // heading: the (MAG) label and a box with the value, a scrolling tape under it
    double hd = py_mod(H.yaw * 180 / M_PI, 360.0);
    std::string hs = pyfmt("%03d", std::fmod(std::nearbyint(hd), 360.0));
    double bw = text_width("000", SANS, fpx) + 12;
    text(cx - text_width("(MAG)", SANS, spx) / 2, rt - fh - 4, "(MAG)", spx);
    double top = rt - fh - 1;
    {
        Prim r;
        r.kind = Prim::Rect; r.x = cx - bw / 2; r.y = top; r.w = bw; r.h = fh + 2;
        r.fill[0] = 15.0f / 255; r.fill[1] = 25.0f / 255; r.fill[2] = 35.0f / 255; r.fill[3] = 150.0f / 255;
        col4(r.stroke, HUD_INK, 1.0f);
        r.sw = 1.5f;
        f.overlay.push_back(r);
    }
    text(cx - text_width(hs, SANS, fpx) / 2, top + asc + 1, hs);
    double ty = rt + fh + 6, pxd = rw * 0.85 / 50.0;
    clip(true, cx - rw * 0.43, rt, rw * 0.86, fh * 2 + 14);
    int base = (int)std::floor(hd / 5) * 5;
    for (int k = -12; k <= 12; k++) {
        int val = base + 5 * k;
        double x = cx + (val - hd) * pxd;
        bool major = py_mod(val, 10) == 0;
        line(x, ty, x, ty + (major ? 9 : 5));
        if (major) {
            int n = (int)py_mod(val, 360);
            std::string lab = n == 0 ? "N" : n == 90 ? "E" : n == 180 ? "S" : n == 270 ? "W" : pyfmt("%02d", n / 10);
            text(x - text_width(lab, SANS, fpx) / 2, ty + 9 + asc + 1, lab);
        }
    }
    clip(false, 0, 0, 0, 0);
    line(cx, ty - 2, cx - 4, ty - 8);
    line(cx, ty - 2, cx + 4, ty - 8);
    // speed (left) and altitude (right): vertical tapes just outside the HUD panel
    double ly = cy + side * 0.06, th = side * 0.62;
    bool mks = H.metric;
    tape(f, rl - side * 0.04, ly, th, std::isfinite(H.spd), H.spd, mks ? 5 : 10, mks ? 10 : 50, mks ? 60.0 : 120.0, false, SANS, fpx, spx, H.spd_label);
    tape(f, rl + rw + side * 0.04, ly, th, true, H.alt, mks ? 10 : 20, mks ? 50 : 100, mks ? 200.0 : 600.0, true, SANS, fpx, spx, "");
    // bottom-left block
    struct Ln { const char* n; double v; const char* fm; } lines[3] = {{"\xce\xb1", H.aoa, "%.1f"}, {"M", H.mach, "%.2f"}, {"G", H.g, "%.1f"}};
    double y = rt + rh - fh * 2.9;
    for (int k = 0; k < 3; k++) {
        text(rl + 10, y + k * (fh + 1) + asc, lines[k].n);
        text(rl + 10 + text_width("M ", SANS, fpx) + 8, y + k * (fh + 1) + asc, std::isfinite(lines[k].v) ? pyfmt(lines[k].fm, lines[k].v) : "");
    }
}
