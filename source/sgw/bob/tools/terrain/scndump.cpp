// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "../../SRC/compat/bob_scenery.cpp"
#include <set>
#include <map>

extern "C" unsigned char* bob_rtt_read_last(int*, int*) { return 0; }
int bob_sea_rgb_at(int, int, unsigned char*) { return 0; }
int bob_mr_keepzone(int, int, const unsigned char** m) { if (m) *m = 0; return 0; }
extern "C" int bob_scenery_ground_cm(long, long, long* alt, unsigned char* type) { *alt = 0; if (type) *type = 0; return 2; }
extern "C" int bob_coarse_ground_cm(long, long) { return 0; }
extern "C" int bob_sim_towns_flat(void) { return 1; }
extern "C" int bob_scenery_ab_suppress(void) { return 0; }
extern "C" int bob_video_scenery_state(struct BobScnState*) { return 0; }
int bob_afd_collect(const struct BobScnState*) { return 0; }
void bob_afd_draw(const struct BobScnState*, int, float, float, float) {}
int bob_landmarks_collect(const struct BobScnState*) { return 0; }
void bob_landmarks_draw(int) {}

static std::map<std::pair<uint64_t, uint64_t>, int> s_bnd;
static long s_hc[2];
static void hstat(uint64_t f0, uint64_t f1, int trees)
{
	const uint64_t lo = f0 < f1 ? f0 : f1, hi = f0 < f1 ? f1 : f0;
	s_bnd[std::make_pair(lo, hi)] = trees; s_hc[trees ? 1 : 0]++;
}

int main(int argc, char** argv)
{
	if (argc < 5) { fprintf(stderr, "usage: scndump OBJ.bin STR.bin LUC.bin OUT.bin [HEDGE_STATS.txt]\n"); return 2; }
	setenv("BOB_SCENERY_FILE", argv[1], 1);
	setenv("BOB_SCENERY_STREETS_FILE", argv[2], 1);
	setenv("BOB_PERIOD_GROUND_FILE", argv[3], 1);
	unsetenv("BOB_SCENERY_PARTS"); unsetenv("BOB_SCENERY_STREETS");
	if (!scn_on() || !scn_file()) return 1;
	if (!bob_pg_field_at(300000.0, 330000.0)) fprintf(stderr, "scndump: warning: no field mosaic (period ground off?)\n");
	g_hedgeStat = hstat;
	FILE* f = fopen(argv[4], "wb");
	if (!f) return 1;
	uint32_t hdr[2] = { 0, 8 };
	fwrite("BOBSCN1\0", 1, 8, f); fwrite(hdr, 4, 2, f);
	uint32_t count = 0; long nt = 0, nb = 0, nf = 0;
	const int all = s_parts;
	for (int zb = 0; zb < NBLK; zb++) for (int xb = 0; xb < NBLK; xb++) {
		const size_t e = ((size_t)zb * NBLK + xb) * 2;
		if (!s_index[e + 1] && (s_index2.empty() || !s_index2[e + 1])) continue;
		Block b; s_parts = all;
		if (!build_block(xb, zb, b)) continue;
		std::vector<std::pair<float, float>> base;
		if (!b.bld.empty()) {
			Block nfb; s_parts = all & ~PART_FARM;
			const long dT = s_shoreDropT, dB = s_shoreDropB;
			build_block(xb, zb, nfb);
			s_shoreDropT = dT; s_shoreDropB = dB;
			for (const Inst& q : nfb.bld) base.push_back(std::make_pair(q.du, q.dv));
			std::sort(base.begin(), base.end());
		}
		for (int pass = 0; pass < 2; pass++)
			for (const Inst& q : pass ? b.bld : b.inst) {
				uint32_t src = pass ? (std::binary_search(base.begin(), base.end(), std::make_pair(q.du, q.dv)) ? 1u : 2u) : 0u;
				float r[8] = { (float)(xb * BLOCK_M + q.du), (float)(zb * BLOCK_M + q.dv), q.yaw, q.sxz, q.sz, q.sy, q.kind, 0.f };
				memcpy(&r[7], &src, 4);
				fwrite(r, 4, 8, f); count++;
				if (!pass) nt++; else if (src == 1) nb++; else nf++;
			}
	}
	fseek(f, 8, SEEK_SET); fwrite(&count, 4, 1, f); fclose(f);
	fprintf(stderr, "scndump: %u instances: %ld trees, %ld buildings, %ld farmstead buildings; shore band dropped %ld trees, %ld buildings -> %s\n",
	        count, nt, nb, nf, s_shoreDropT, s_shoreDropB, argv[4]);
	if (argc > 5) {
		long bt = 0; for (auto& kv : s_bnd) bt += kv.second;
		FILE* h = fopen(argv[5], "w");
		if (h) {
			fprintf(h, "hedgerow cells with a boundary choice: %ld, with trees %ld (%.1f %%)\n", s_hc[0] + s_hc[1], s_hc[1],
			        100.0 * s_hc[1] / (double)(s_hc[0] + s_hc[1] ? s_hc[0] + s_hc[1] : 1));
			fprintf(h, "boundaries (field pairs, a field's road side counting as one): %zu, with trees %ld (%.1f %%); share setting %.3f\n",
			        s_bnd.size(), bt, 100.0 * bt / (double)(s_bnd.size() ? s_bnd.size() : 1), hedge_share());
			fclose(h);
		}
	}
	return 0;
}
