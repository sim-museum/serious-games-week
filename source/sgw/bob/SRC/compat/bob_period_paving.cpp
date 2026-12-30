// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_paving.h"
#include "bob_period_ground.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <fcntl.h>
#include <unistd.h>
#include <vector>

namespace {
enum { NB = 512, NK = 32, MAXN = 6 };
int s_on = -1, s_trace = -1, s_state = 0, s_fd = -1;
uint32_t s_dataOff = 0, s_idxOff = 0;
std::vector<uint32_t> s_index;
std::vector<float> s_q;
std::vector<int> s_qu;
std::vector<int> s_qv;
int s_bx = -1, s_bz = -1, s_lines = 0, s_rez = 0;

inline uint32_t rd32(const uint8_t* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }
inline uint16_t rd16(const uint8_t* p) { return (uint16_t)(p[0] | (p[1] << 8)); }

int pv_on(void)
{
	if (s_on < 0) { const char* e = getenv("BOB_PERIOD_PAVING"); s_on = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_on;
}
int pv_trace(void)
{
	if (s_trace < 0) { const char* e = getenv("BOB_TRACE_PERIOD"); s_trace = (e && *e && *e != '0') ? 1 : 0; }
	return s_trace;
}
int pv_open(void)
{
	if (s_state) return s_state > 0;
	s_state = -1;
	char path[1024];
	const char* e = getenv("BOB_PERIOD_PAVING_FILE");
	if (e && *e) snprintf(path, sizeof(path), "%s", e);
	else {
		const char* r = getenv("BOB_PERIOD_GROUND_FILE");
		if (!r || !*r) r = "Landscap/bobluc1.bin";
		const char* sl = strrchr(r, '/');
		if (sl) snprintf(path, sizeof(path), "%.*s/bobpav1.bin", (int)(sl - r), r);
		else snprintf(path, sizeof(path), "bobpav1.bin");
	}
	const int fd = ::open(path, O_RDONLY);
	if (fd < 0) { fprintf(stderr, "[ppave] cannot open %s: no paving\n", path); return 0; }
	uint8_t h[64];
	uint32_t v[10];
	bool ok = pread(fd, h, 64, 0) == 64 && memcmp(h, "BOBPAV1\0", 8) == 0;
	if (ok) for (int i = 0; i < 10; i++) v[i] = rd32(h + 8 + 4 * i);
	if (!ok || v[0] != 1 || v[1] != NB || v[2] != NB || v[3] != 131072 || v[4] != 16) {
		fprintf(stderr, "[ppave] %s: not a BOBPAV1 v1 file: no paving\n", path); ::close(fd); return 0; }
	s_idxOff = v[7]; s_dataOff = v[8];
	std::vector<uint8_t> buf((size_t)NB * NB * 8);
	if (pread(fd, buf.data(), buf.size(), s_idxOff) != (ssize_t)buf.size()) {
		fprintf(stderr, "[ppave] %s: short index: no paving\n", path); ::close(fd); return 0; }
	s_index.resize((size_t)NB * NB * 2);
	for (size_t i = 0; i < s_index.size(); i++) s_index[i] = rd32(&buf[i * 4]);
	s_fd = fd; s_state = 1;
	fprintf(stderr, "[ppave] PAVING-1214 %s: %u lines, %u points (BOB_PERIOD_PAVING=0 turns the paving off)\n", path, v[5], v[6]);
	return 1;
}
inline double r_of(int k) { return (k + 1) / 16.0; }
inline int n_of(int k) { return 2 * (int)ceil(r_of(k) + 1.0); }
}

int bob_pv_active(void) { return pv_on() && pv_open(); }

void bob_pv_image(unsigned char* body, unsigned char* pal, unsigned char* alpha, int w, int h)
{
	static const unsigned char rgb1214[4][3] = { { 92, 91, 88 }, { 108, 106, 101 }, { 124, 118, 104 }, { 146, 134, 110 } };
	static const unsigned char rgb1217[4][3] = { { 74, 73, 69 }, { 84, 82, 77 }, { 90, 86, 76 }, { 96, 88, 72 } };
	const char* e1214 = getenv("BOB_PERIOD_PAVING_1214");
	const int old = e1214 && *e1214 && *e1214 != '0';
	const unsigned char (*rgb)[3] = old ? rgb1214 : rgb1217;
	memset(pal, 0, 768);
	for (int g = 0; g < 4; g++) memcpy(pal + 3 * (g + 1), rgb[g], 3);
	memset(body, 1, (size_t)w * h);
	memset(alpha, 0, (size_t)w * h);
	for (int g = 0; g < 4; g++)
		for (int k = 0; k < NK; k++) {
			const double r = r_of(k); const int n = n_of(k);
			for (int j = 0; j < n && j < h; j++) {
				const double d = j + 0.5 - n * 0.5;
				double a = fmin(d + 0.5, r) - fmax(d - 0.5, -r);
				a = a < 0 ? 0 : a > 1 ? 1 : a;
				if (!old && r < 0.5) a *= 2.0 * r;
				for (int c = 0; c < 2; c++) {
					const int x = 64 * g + 2 * k + c;
					if (x < w) { body[j * w + x] = (unsigned char)(g + 1); alpha[j * w + x] = (unsigned char)(a * 255.0 + 0.5); }
				}
			}
		}
}

int bob_pv_tile_begin(int rezTexture)
{
	s_q.clear(); s_qu.clear(); s_qv.clear(); s_lines = 0; s_rez = rezTexture;
	if (rezTexture < 0 || rezTexture > 5 || !pv_on() || !bob_pg_tile_active() || !pv_open()) return 0;
	bob_pg_block(&s_bx, &s_bz);
	if (s_bx < 0 || s_bz < 0 || s_bx >= NB || s_bz >= NB) return 0;
	const size_t e = ((size_t)s_bz * NB + s_bx) * 2;
	const uint32_t off = s_index[e], len = s_index[e + 1];
	if (len < 8) return 0;
	std::vector<uint8_t> z(len);
	if (pread(s_fd, z.data(), len, (off_t)s_dataOff + off) != (ssize_t)len) return 0;
	const uint32_t rawn = rd32(z.data());
	if (rawn < 4 || rawn > (32u << 20)) return 0;
	std::vector<uint8_t> raw(rawn + 16);
	if (bob_pg_inflate(z.data() + 4, len - 4, raw.data(), raw.size()) != (long)rawn) return 0;
	const double p = 256.0 / (double)(1024 >> rezTexture);
	const uint32_t nl = rd32(raw.data()); size_t o = 4;
	for (uint32_t l = 0; l < nl && o + 8 <= rawn; l++) {
		const int kind = raw[o], wdm = raw[o + 1], np = rd16(&raw[o + 4]);
		o += 8;
		if (o + 4 * (size_t)np > rawn) break;
		const uint8_t* q = &raw[o]; o += 4 * (size_t)np;
		if (np < 2) continue;
		const int g = kind <= 2 ? 0 : kind == 3 || kind == 6 ? 1 : kind == 4 ? 2 : 3;
		const double hw = wdm * 0.1 * 0.5 / 5.12;
		int k = (int)floor(hw / p * 16.0 + 0.5) - 1; k = k < 0 ? 0 : k >= NK ? NK - 1 : k;
		const int n = n_of(k); const double Q = n * 0.5 * p;
		const int u = 64 * g + 2 * k + 1;
		std::vector<double> x(np), y(np);
		for (int i = 0; i < np; i++) { x[i] = (int16_t)rd16(q + 4 * i) / 16.0; y[i] = (int16_t)rd16(q + 4 * i + 2) / 16.0; }
		double x0 = 1e9, x1 = -1e9, y0 = 1e9, y1 = -1e9;
		for (int i = 0; i < np; i++) { x0 = fmin(x0, x[i]); x1 = fmax(x1, x[i]); y0 = fmin(y0, y[i]); y1 = fmax(y1, y[i]); }
		if (x1 < -Q || y1 < -Q || x0 > 256.0 + Q || y0 > 256.0 + Q) continue;
		s_lines++;
		std::vector<double> nx(np), ny(np); std::vector<char> ok(np, 0);
		for (int i = 0; i + 1 < np; i++) {
			const double dx = x[i + 1] - x[i], dy = y[i + 1] - y[i], L = sqrt(dx * dx + dy * dy);
			if (L < 1e-3) continue;
			nx[i] = -dy / L; ny[i] = dx / L; ok[i] = 1;
		}
		int prev = -1; double pox = 0, poy = 0;
		for (int i = 0; i + 1 < np; i++) {
			if (!ok[i]) continue;
			double sox = nx[i] * Q, soy = ny[i] * Q;
			if (prev >= 0 && prev == i - 1) { sox = pox; soy = poy; }
			double eox = nx[i] * Q, eoy = ny[i] * Q;
			int j = i + 1; while (j + 1 < np && !ok[j]) j++;
			if (j + 1 < np && ok[j] && j == i + 1) {
				double mx = nx[i] + nx[j], my = ny[i] + ny[j]; const double ml = sqrt(mx * mx + my * my);
				if (ml > 1e-6) { mx /= ml; my /= ml; const double c = mx * nx[i] + my * ny[i];
					if (c > 0.5) { eox = mx * Q / c; eoy = my * Q / c; pox = eox; poy = eoy; prev = i; }
					else prev = -1; }
				else prev = -1;
			} else prev = -1;
			const float qd[8] = { (float)(x[i] + sox), (float)(y[i] + soy), (float)(x[i + 1] + eox), (float)(y[i + 1] + eoy),
			                      (float)(x[i + 1] - eox), (float)(y[i + 1] - eoy), (float)(x[i] - sox), (float)(y[i] - soy) };
			s_q.insert(s_q.end(), qd, qd + 8);
			s_qu.push_back(u);
			const int vv[4] = { 0, 0, n, n };
			s_qv.insert(s_qv.end(), vv, vv + 4);
		}
	}
	return (int)s_qu.size();
}

const float* bob_pv_quad(int i, int* u, const int** v4)
{
	*u = s_qu[i]; *v4 = &s_qv[4 * i];
	return &s_q[8 * i];
}

void bob_pv_tile_end(void)
{
	if (pv_trace() && s_lines)
		fprintf(stderr, "[ppave] b=%d,%d rez=%d lines=%d strips=%zu\n", s_bx, s_bz, s_rez, s_lines, s_qu.size());
	s_lines = 0; s_q.clear(); s_qu.clear(); s_qv.clear();
}
