// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <cmath>

namespace replaylab {

struct V3 {
    double x = 0, y = 0, z = 0;
    V3() {}
    V3(double a, double b, double c) : x(a), y(b), z(c) {}
    V3 operator+(const V3& o) const { return V3(x + o.x, y + o.y, z + o.z); }
    V3 operator-(const V3& o) const { return V3(x - o.x, y - o.y, z - o.z); }
    V3 operator*(double k) const { return V3(x * k, y * k, z * k); }
    double dot(const V3& o) const { return x * o.x + y * o.y + z * o.z; }
    V3 cross(const V3& o) const { return V3(y * o.z - z * o.y, z * o.x - x * o.z, x * o.y - y * o.x); }
    double norm() const { return std::sqrt(dot(*this)); }
    V3 unit() const { double n = norm(); return n > 0 ? *this * (1.0 / n) : *this; }
    bool finite() const { return std::isfinite(x) && std::isfinite(y) && std::isfinite(z); }
};

struct M4 {
    double a[4][4];
    M4() { for (int i = 0; i < 4; i++) for (int j = 0; j < 4; j++) a[i][j] = i == j; }
    M4 operator*(const M4& o) const {
        M4 r;
        for (int i = 0; i < 4; i++)
            for (int j = 0; j < 4; j++) {
                double s = 0;
                for (int k = 0; k < 4; k++) s += a[i][k] * o.a[k][j];
                r.a[i][j] = s;
            }
        return r;
    }
    M4& translate(double x, double y, double z) {
        for (int i = 0; i < 4; i++) a[i][3] += a[i][0] * x + a[i][1] * y + a[i][2] * z;
        return *this;
    }
    M4& rotate(double deg, double x, double y, double z) {
        double n = std::sqrt(x * x + y * y + z * z);
        if (n == 0) return *this;
        x /= n; y /= n; z /= n;
        double r = deg * M_PI / 180.0, c = std::cos(r), s = std::sin(r), t = 1 - c;
        M4 q;
        q.a[0][0] = t * x * x + c;     q.a[0][1] = t * x * y - s * z; q.a[0][2] = t * x * z + s * y;
        q.a[1][0] = t * x * y + s * z; q.a[1][1] = t * y * y + c;     q.a[1][2] = t * y * z - s * x;
        q.a[2][0] = t * x * z - s * y; q.a[2][1] = t * y * z + s * x; q.a[2][2] = t * z * z + c;
        *this = *this * q;
        return *this;
    }
    static M4 frustum(double l, double r, double b, double t, double n, double f) {
        M4 m;
        m.a[0][0] = 2 * n / (r - l); m.a[0][1] = 0; m.a[0][2] = (r + l) / (r - l); m.a[0][3] = 0;
        m.a[1][0] = 0; m.a[1][1] = 2 * n / (t - b); m.a[1][2] = (t + b) / (t - b); m.a[1][3] = 0;
        m.a[2][0] = 0; m.a[2][1] = 0; m.a[2][2] = -(f + n) / (f - n); m.a[2][3] = -2 * f * n / (f - n);
        m.a[3][0] = 0; m.a[3][1] = 0; m.a[3][2] = -1; m.a[3][3] = 0;
        return m;
    }
    static M4 look_at(const V3& eye, const V3& centre, const V3& up) {
        V3 fwd = (centre - eye).unit(), side = fwd.cross(up).unit(), u = side.cross(fwd);
        M4 m;
        m.a[0][0] = side.x; m.a[0][1] = side.y; m.a[0][2] = side.z;
        m.a[1][0] = u.x;    m.a[1][1] = u.y;    m.a[1][2] = u.z;
        m.a[2][0] = -fwd.x; m.a[2][1] = -fwd.y; m.a[2][2] = -fwd.z;
        m.translate(-eye.x, -eye.y, -eye.z);
        return m;
    }
    V3 map(const V3& p, double* w = nullptr) const {
        double x = a[0][0] * p.x + a[0][1] * p.y + a[0][2] * p.z + a[0][3];
        double y = a[1][0] * p.x + a[1][1] * p.y + a[1][2] * p.z + a[1][3];
        double z = a[2][0] * p.x + a[2][1] * p.y + a[2][2] * p.z + a[2][3];
        double ww = a[3][0] * p.x + a[3][1] * p.y + a[3][2] * p.z + a[3][3];
        if (w) *w = ww;
        return V3(x, y, z);
    }
    V3 map_vector(const V3& p) const {
        return V3(a[0][0] * p.x + a[0][1] * p.y + a[0][2] * p.z, a[1][0] * p.x + a[1][1] * p.y + a[1][2] * p.z,
                  a[2][0] * p.x + a[2][1] * p.y + a[2][2] * p.z);
    }
};

}
