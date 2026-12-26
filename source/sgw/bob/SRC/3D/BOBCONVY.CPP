// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#define F_GRAFIX
#define F_SOUNDS
#define F_BATTLE
#include "DOSDEFS.H"
#include "FILEMAN.H"
#include "FILES.G"
#include "IMAGEMAP.H"
#include "MIGLAND.H"
#include "DISPLAY.H"
#include "WORLDINC.H"
#include "3DCODE.H"
#include "BTREE.H"
#include "TILEMAKE.H"
#include "AREATYPE.H"
#include "MOVEMENT.H"
#include "bob_period_convoys.h"
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <map>
#include <vector>

namespace {
struct Mesh { std::vector<PointDef> pts; std::vector<unsigned char> tri; unsigned long used; };
std::map<int, Mesh> s_mesh;
const size_t MAXMESH = 64;
unsigned long s_frame = 0;
long s_vbx = -1000, s_vbz = -1000;
}

static UByte* block_data(int bx, int bz)
{
	if (labs(bx - s_vbx) > 6 || labs(bz - s_vbz) > 6) return NULL;
	if (!Three_Dee.pTMake || !Three_Dee.pMigLand) return NULL;
	const ULong wx = ULong(bx) << 17, wz = ULong(bz) << 17;
	DataRecord dr = Three_Dee.pTMake->GetBlock(SLong(wx), SLong(wz));
	if (!dr.pData || dr.x != wx || dr.z != wz) return NULL;
	const AltPointsHdr* h = (const AltPointsHdr*)dr.pData;
	if (h->vertexCount == 0) return NULL;
	return Three_Dee.pMigLand->MakeIData(dr, 0);
}

static void read_block(int bx, int bz, bool want_roads, bool want_mesh, bool dump_roads = false)
{
	UByte* p = block_data(bx, bz);
	if (!p) return;
	const AltPointsHdr& aph = *(const AltPointsHdr*)p;
	const int vc = aph.vertexCount;
	const PointDef* pd = (const PointDef*)(p + sizeof(AltPointsHdr));
	const DrawDataHdr& ddh = *(const DrawDataHdr*)(pd + vc);
	const double ox = double(bx) * 131072.0, oz = double(bz) * 131072.0;
	if (want_mesh) {
		Mesh& m = s_mesh[bz * 512 + bx];
		m.pts.assign(pd, pd + vc); m.tri.clear(); m.used = s_frame;
		const UByte* q = (const UByte*)(&ddh + 1);
		for (int i = 0; i < ddh.noOfPolys; i++) {
			q++;
			int fans = *q++;
			while (fans--) {
				int n = (*q++) + 2;
				const UByte* f = q; q += n;
				for (int k = 1; k + 1 < n; k++) { m.tri.push_back(f[0]); m.tri.push_back(f[k]); m.tri.push_back(f[k + 1]); }
			}
		}
		if (s_mesh.size() > MAXMESH) {
			std::map<int, Mesh>::iterator old = s_mesh.end();
			for (std::map<int, Mesh>::iterator it = s_mesh.begin(); it != s_mesh.end(); ++it)
				if (old == s_mesh.end() || it->second.used < old->second.used) old = it;
			if (old != s_mesh.end() && old->first != bz * 512 + bx) s_mesh.erase(old);
		}
	}
	if (want_roads) {
		bool river[256] = { false };
		const UByte* q = p + ddh.lineOffset;
		for (int i = 0; i < ddh.noOfLines; i++) {
			const UByte rt = *q++, cnt = *q++;
			if (rt == RT_MajorRiver || rt == RT_MinorRiver || rt == RT_Tributary) for (int k = 0; k < cnt; k++) river[q[k]] = true;
			q += cnt;
		}
		q = p + ddh.lineOffset;
		int nroad = 0, nbridge = 0;
		for (int i = 0; i < ddh.noOfLines; i++) {
			const UByte rt = *q++, cnt = *q++;
			const int cls = rt == RT_ARoad ? 1 : rt == RT_BRoad ? 2 : rt == RT_MinorRoad ? 3 : 0;
			if (cls) {
				nroad++;
				for (int k = 0; k + 1 < cnt; k++) {
					const PointDef& a = pd[q[k]]; const PointDef& b = pd[q[k + 1]];
					if (dump_roads) {
						fprintf(stderr, "[convoy] groad %d %.0f %.0f %.0f %.0f\n", cls, ox + a.x * 512.0, oz + (256 - a.z) * 512.0,
							ox + b.x * 512.0, oz + (256 - b.z) * 512.0);
						continue;
					}
					int span = -1;
					const int cross = river[q[k]] ? k : river[q[k + 1]] ? k + 1 : -1;
					if (cross >= 0) {
						const PointDef& s0 = pd[q[cross > 0 ? cross - 1 : 0]];
						const PointDef& s1 = pd[q[cross + 1 < cnt ? cross + 1 : cnt - 1]];
						span = bob_pc_add_span(ox + s0.x * 512.0, oz + (256 - s0.z) * 512.0, ox + s1.x * 512.0, oz + (256 - s1.z) * 512.0);
						nbridge++;
					}
					bob_pc_add_segment(ox + a.x * 512.0, oz + (256 - a.z) * 512.0, ox + b.x * 512.0, oz + (256 - b.z) * 512.0, cls, span);
				}
			}
			q += cnt;
		}
		bob_pc_block_done(bx, bz);
		if (bob_pc_trace()) fprintf(stderr, "[convoy] block %d %d: %d points, %d lines, %d road lines, %d bridge segments\n",
			bx, bz, vc, int(ddh.noOfLines), nroad, nbridge);
	}
}

static int ground(double x, double z, double* y)
{
	const int bx = int(floor(x / 131072.0)), bz = int(floor(z / 131072.0));
	std::map<int, Mesh>::iterator it = s_mesh.find(bz * 512 + bx);
	if (it == s_mesh.end()) { read_block(bx, bz, false, true); it = s_mesh.find(bz * 512 + bx); }
	if (it == s_mesh.end()) return 0;
	Mesh& m = it->second; m.used = s_frame;
	const double lx = (x - bx * 131072.0) / 512.0, lz = 256.0 - (z - bz * 131072.0) / 512.0;
	for (size_t i = 0; i + 2 < m.tri.size(); i += 3) {
		const PointDef& a = m.pts[m.tri[i]]; const PointDef& b = m.pts[m.tri[i + 1]]; const PointDef& c = m.pts[m.tri[i + 2]];
		const double d = double(b.z - c.z) * (a.x - c.x) + double(c.x - b.x) * (a.z - c.z);
		if (d == 0) continue;
		const double wa = (double(b.z - c.z) * (lx - c.x) + double(c.x - b.x) * (lz - c.z)) / d;
		const double wb = (double(c.z - a.z) * (lx - c.x) + double(a.x - c.x) * (lz - c.z)) / d;
		const double wc = 1.0 - wa - wb;
		if (wa >= -1e-6 && wb >= -1e-6 && wc >= -1e-6) { *y = (wa * a.alt + wb * b.alt + wc * c.alt) * _altitudeScale; return 1; }
	}
	return 0;
}

void bob_convoy_draw(Obj3D* o, SLong viewer_x, SLong viewer_y, SLong viewer_z)
{
	if (!bob_pc_enabled() || !o || !o->ItemPtr) return;
	if (o->copySize != FORMATIONSIZE) return;
	formationitem* it = (formationitem*)(item*)o->ItemPtr;
	switch (int(it->movecode)) {
	case GROUND_TAXI: case GROUND_CORNERUPTO: case GROUND_CORNERTURN: case GROUND_TOGLOBREF: case GROUND_HALTTRUCK: break;
	default: return;
	}
	static bool init = false;
	static void* firstkey = NULL;
	if (!init) { init = true; bob_pc_set_ground(ground); bob_pc_game_source(); }
	if (firstkey == NULL || firstkey == (void*)it) { firstkey = (void*)it; s_frame++; }
	s_vbx = viewer_x >> 17; s_vbz = viewer_z >> 17;
	const double x = double(viewer_x) + o->Body.X.f, y = double(viewer_y) + o->Body.Y.f, z = double(viewer_z) + o->Body.Z.f;
	static const bool dump = getenv("BOB_TRACE_CONVOYS_GAMEROADS") && atoi(getenv("BOB_TRACE_CONVOYS_GAMEROADS")) == 1;
	if (bob_pc_game_source() || dump) {
		const int bx = int(floor(x / 131072.0)), bz = int(floor(z / 131072.0));
		for (int r = bz - 1; r <= bz + 1; r++) for (int c = bx - 1; c <= bx + 1; c++)
			if (!bob_pc_block_state(c, r)) read_block(c, r, true, false, !bob_pc_game_source());
	}
	const double hdg = double(UWord(int(o->AngH))) * (2.0 * M_PI / 65536.0);
	double nx, ny, nz, nh;
	const int moved = bob_pc_snap((void*)it, x, y, z, hdg, double(it->vel_), &nx, &ny, &nz, &nh);
	if (moved) {
		o->Body.X.f = float(nx - double(viewer_x));
		o->Body.Y.f = float(ny - double(viewer_y));
		o->Body.Z.f = float(nz - double(viewer_z));
		o->AngH = (ANGLES)(Angles)(int(lround(nh * 65536.0 / (2.0 * M_PI))) & 0xFFFF);
	}
	if (bob_pc_trace()) {
		static std::map<void*, unsigned long> said;
		unsigned long& f = said[(void*)it];
		if (s_frame - f >= 200 || f == 0) {
			f = s_frame;
			BobRoadHit h; const int near = bob_pc_nearest_road(x, z, 100000.0, &h);
			double gy = 0; const int hasg = ground(x, z, &gy);
			fprintf(stderr, "[convoy] f=%lu uid=%d shape=%d mc=%d v=%d at (%.0f,%.0f,%.0f) ground=%s%.0f hdg=%.1f road=%s%.1fm rhdg=%.1f cls=%d bridge=%d"
				" drawn (%.0f,%.0f,%.0f) hdg=%.1f%s\n", s_frame, int(it->uniqueID.count), int(it->shape), int(it->movecode), int(it->vel_),
				x, y, z, hasg ? "" : "?", gy, hdg * 180 / M_PI, near ? "" : ">", near ? h.dist / 100 : 1000.0,
				near ? atan2(h.dx, h.dz) * 180 / M_PI : 0.0, near ? h.cls : 0, near ? h.bridge : 0,
				nx, ny, nz, nh * 180 / M_PI, moved ? " SNAP" : "");
		}
	}
}
