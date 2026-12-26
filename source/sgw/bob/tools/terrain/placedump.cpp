// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "../../SRC/compat/bob_scenery.cpp"
#include <zlib.h>

long bob_pg_inflate(const unsigned char* src, unsigned long n, unsigned char* out, unsigned long cap)
{
	uLongf d = cap;
	return uncompress(out, &d, src, n) == Z_OK ? (long)d : -1;
}
extern "C" uint64_t bob_pg_field_at(double, double) { return 0; }
extern "C" double bob_pg_hedge_trees_at(double, double, int*) { return -1.0; }
extern "C" int bob_scenery_ground_cm(long, long, long* alt, unsigned char* type) { *alt = 0; if (type) *type = 0; return 2; }
extern "C" int bob_coarse_ground_cm(long, long) { return 0; }
extern "C" int bob_sim_towns_flat(void) { return 1; }
extern "C" int bob_scenery_ab_suppress(void) { return 0; }
extern "C" int bob_video_scenery_state(struct BobScnState*) { return 0; }
int bob_afd_collect(const struct BobScnState*) { return 0; }
void bob_afd_draw(const struct BobScnState*, int, float, float, float) {}
int bob_landmarks_collect(const struct BobScnState*) { return 0; }
void bob_landmarks_draw(int) {}

int main(int argc, char** argv)
{
	if (argc != 4) { fprintf(stderr, "usage: placedump OBJ.bin STR.bin OUT.bin\n"); return 2; }
	setenv("BOB_SCENERY_FILE", argv[1], 1);
	setenv("BOB_SCENERY_STREETS_FILE", argv[2], 1);
	unsetenv("BOB_SCENERY_PARTS"); unsetenv("BOB_SCENERY_STREETS");
	if (!scn_on() || !scn_file()) return 1;
	FILE* f = fopen(argv[3], "wb");
	if (!f) return 1;
	uint32_t hdr[4] = { 0, 13, 0, 0 };
	fwrite("BOBBLD1\0", 1, 8, f); fwrite(hdr, 4, 2, f);
	uint32_t count = 0; long farms = 0;
	const int all = s_parts;
	for (int zb = 0; zb < NBLK; zb++) for (int xb = 0; xb < NBLK; xb++) {
		const size_t e = ((size_t)zb * NBLK + xb) * 2;
		if (!s_index[e + 1] && (s_index2.empty() || !s_index2[e + 1])) continue;
		Block b; s_parts = all;
		if (!build_block(xb, zb, b) || b.bld.empty()) continue;
		Block nf; s_parts = all & ~PART_FARM;
		build_block(xb, zb, nf);
		std::vector<std::pair<float, float>> base;
		for (const Inst& q : nf.bld) base.push_back(std::make_pair(q.du, q.dv));
		std::sort(base.begin(), base.end());
		double fth[16], fb[16][13], fcu[16], fcv[16];
		{ unsigned char frames[32]; const uint32_t len2 = s_index2.empty() ? 0 : s_index2[e + 1];
		  const int fr = len2 && s_bFrames && len2 > 32 && pread(s_fd, frames, 32, s_index2[e]) == 32;
		  for (int r = 0; r < 16; r++) {
			const uint64_t rkey = ((uint64_t)(zb * NBLK + xb) << 4) | (uint64_t)r;
			double thd, phase;
			if (fr && frames[2 * r] != 255) { thd = frames[2 * r]; phase = frames[2 * r + 1] / 256.0 * ST_D; }
			else { const uint64_t hr = splitmix64(rkey ^ 0xB10C000000000000ull); thd = (hr & 0xFFFF) / 65536.0 * 180.0; phase = 0.0; }
			fth[r] = thd * 3.141592653589793 / 180.0; fcu[r] = ((r & 3) + 0.5) * REG_M; fcv[r] = ((r >> 2) + 0.5) * REG_M;
			for (int k = -6; k <= 6; k++) {
				const uint64_t hk = splitmix64(((rkey << 32) | ((uint64_t)(k & 0xFFF) << 20)) ^ 0xB0B8000000000000ull);
				fb[r][k + 6] = k * ST_D + (hb8(hk, 0) - 0.5) * 8.0 + phase; } } }
		for (const Inst& q : b.bld) {
			const int farm = !std::binary_search(base.begin(), base.end(), std::make_pair(q.du, q.dv));
			farms += farm;
			uint32_t fsid = 0xFFFFFFFFu; float fa = 0.f, fox = 0.f, foy = 0.f, fdir = 0.f;
			const int rx = (int)floor(q.du / REG_M), rz = (int)floor(q.dv / REG_M), mk = ((int)q.kind) >> 5;
			if (!farm && rx >= 0 && rx < 4 && rz >= 0 && rz < 4 && (mk == 1 || mk == 2 || mk == 3 || mk == 7)) {
				const int r = rz * 4 + rx; const double th = fth[r];
				if (fabs(sin(q.yaw - th)) < 0.105) {
					const double ea_u = sin(th), ea_v = cos(th), eb_u = cos(th), eb_v = -sin(th);
					const double a = (q.du - fcu[r]) * ea_u + (q.dv - fcv[r]) * ea_v, bb = (q.du - fcu[r]) * eb_u + (q.dv - fcv[r]) * eb_v;
					double best = 1e9; int bk = -1;
					for (int k = 0; k < 13; k++) { const double sb = fabs(bb - fb[r][k]) - ST_W - q.sxz * 0.5;
						if (sb >= 0.5 && sb <= 10.5 && fabs(sb - 5.0) < best) { best = fabs(sb - 5.0); bk = k; } }
					if (bk >= 0) {
						fsid = (uint32_t)(((zb * NBLK + xb) * 16 + r) * 16 + bk); fa = (float)a; fdir = (float)th;
						fox = (float)(xb * BLOCK_M + fcu[r] + eb_u * fb[r][bk]); foy = (float)(zb * BLOCK_M + fcv[r] + eb_v * fb[r][bk]);
					}
				}
			}
			float r[13] = { (float)(xb * BLOCK_M + q.du), (float)(zb * BLOCK_M + q.dv), q.yaw, q.sxz, q.sz, q.sy - 0.8f,
			                (float)mk, (float)farm, 0.f, fa, fox, foy, fdir };
			memcpy(&r[8], &fsid, 4);
			fwrite(r, 4, 13, f); count++;
		}
	}
	fseek(f, 8, SEEK_SET); fwrite(&count, 4, 1, f); fclose(f);
	fprintf(stderr, "placedump: %u buildings (%ld in farmsteads) -> %s\n", count, farms, argv[3]);
	return 0;
}
