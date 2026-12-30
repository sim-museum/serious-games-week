// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "DOSDEFS.H"
#include "WORLDINC.H"
#include "WORLD.H"
#include "PERSONS2.H"
#include "MOVEMENT.H"
#include "bob_period_routes.h"
#include <stdio.h>
#include <set>
#include <vector>
#include <algorithm>

static bool is_convoy_code(int mc)
{
	switch (mc) {
	case GROUND_TAXI: case GROUND_CORNERUPTO: case GROUND_CORNERTURN: case GROUND_TOGLOBREF: case GROUND_HALTTRUCK: return true;
	default: return false;
	}
}

static int free_waypoint_uids(void)
{
	int n = 0;
	for (int u = WayPointBAND; u < WayPointBANDEND; u++)
		if (!&Persons2::ConvertPtrUID(UniqueID(u))) n++;
	return n;
}

static void move_item(WorldStuff* world, ItemBasePtr it, SLong x, SLong z)
{
	if (world) world->RemoveFromWorld((itemptr)it);
	it->World.X = x; it->World.Z = z;
	if (world) world->AddToWorld((itemptr)it);
}

void bob_routes_apply(WorldStuff* world)
{
	if (!bob_pr_active()) return;
	bob_pr_mark_applied();
	const int freeuids = free_waypoint_uids();
	int budget = freeuids / 2 - 100; if (budget < 0) budget = 0;
	std::set<WayPoint*> done;
	std::vector<int32_t> moved_d;
	int ngroups = 0, nwp = 0, nmoved = 0, nkept = 0, nrel = 0, nshared = 0, ninserted = 0, nstart = 0, nnopath = 0, nbudget = 0;
	for (int uid = 1; uid < int(Persons2::PITEMTABLESIZE); uid++) {
		ItemBasePtr m = &Persons2::ConvertPtrUID(UniqueID(uid));
		if (!m || m->Status.size != FORMATIONSIZE) continue;
		FormationItemPtr lead = (FormationItemPtr)m;
		if (lead->leader || !is_convoy_code(int(lead->movecode)) || !lead->waypoint) continue;
		ngroups++;
		std::vector<WayPoint*> chain;
		{ std::set<WayPoint*> seen;
		  for (WayPoint* w = lead->waypoint; w && chain.size() < 2000 && !seen.count(w); w = w->next) { seen.insert(w); chain.push_back(w); } }
		const int n = int(chain.size()) + 1;
		std::vector<BobPrWp> in(n);
		in[0].x = lead->World.X; in[0].z = lead->World.Z; in[0].movable = 1;
		for (int i = 1; i < n; i++) {
			WayPoint* w = chain[i - 1];
			in[i].x = w->World.X; in[i].z = w->World.Z; in[i].movable = 1;
			if (w->target) { in[i].movable = 0; nrel++; }
			else if (done.count(w)) { in[i].movable = 0; nshared++; }
		}
		std::vector<BobPrOut> out;
		bob_pr_route(&in[0], n, &out);
		const UniqueID guid = lead->uniqueID.count;
		if (out[0].moved) {
			const SLong dx = out[0].x - in[0].x, dz = out[0].z - in[0].z;
			for (FormationItemPtr f = lead; f; f = f->follower)
				move_item(world, f, f->World.X + dx, f->World.Z + dz);
			nstart++;
		}
		if (bob_pr_trace())
			fprintf(stderr, "[routes] wp grp=%d i=0 start (%d,%d) -> (%d,%d) moved=%d d=%d line=%d bridge=%d via=%d\n", int(guid), int(in[0].x), int(in[0].z),
				int(out[0].x), int(out[0].z), out[0].moved, int(out[0].dist), int(out[0].line), out[0].bridge, int(out[0].via.size() / 2));
		for (int i = 1; i < n; i++) {
			WayPoint* w = chain[i - 1];
			if (in[i].movable) {
				done.insert(w); nwp++;
				if (out[i].moved) { w->World.X = out[i].x; w->World.Z = out[i].z; nmoved++; moved_d.push_back(out[i].dist); }
				else nkept += out[i].line < 0;
			}
			if (bob_pr_trace())
				fprintf(stderr, "[routes] wp grp=%d i=%d uid=%d (%d,%d) -> (%d,%d) moved=%d d=%d line=%d bridge=%d movable=%d via=%d\n", int(guid), i,
					int(w->uniqueID.count), int(in[i].x), int(in[i].z), int(out[i].x), int(out[i].z), out[i].moved, int(out[i].dist), int(out[i].line),
					out[i].bridge, in[i].movable, int(out[i].via.size() / 2));
		}
		for (int i = 0; i + 1 < n; i++) {
			if (!out[i].pathed) { if (out[i].line >= 0 && out[i + 1].line >= 0) nnopath++; continue; }
			const int nv = int(out[i].via.size() / 2);
			if (nv == 0) continue;
			if (nv > budget) { nbudget++; continue; }
			WayPoint* to = chain[i];
			WayPoint* prevwp = to->prev;
			WayPoint* first = NULL;
			for (int k = 0; k < nv; k++) {
				WayPoint* nw = new WayPoint;
				const UniqueID u = Persons2::assignuid(WayPointBAND);
				*nw = *to;
				nw->uniqueID.count = u;
				nw->World.X = out[i].via[2 * k]; nw->World.Z = out[i].via[2 * k + 1];
				nw->target = NULL; nw->ETA = 0; nw->action = wpacnoactionno; nw->wpname = WPNAME_None; nw->wpnum = 0;
				nw->prev = prevwp; nw->next = to;
				if (prevwp) prevwp->next = nw;
				to->prev = nw;
				prevwp = nw;
				Persons2::tabulateUID(nw);
				if (!first) first = nw;
				if (bob_pr_trace())
					fprintf(stderr, "[routes] via grp=%d before=%d k=%d uid=%d (%d,%d)\n", int(guid), i + 1, k, int(u), int(nw->World.X), int(nw->World.Z));
			}
			budget -= nv; ninserted += nv;
			if (i == 0)
				for (FormationItemPtr f = lead; f; f = f->follower)
					if (f->waypoint == to) f->waypoint = first;
		}
	}
	std::sort(moved_d.begin(), moved_d.end());
	const int med = moved_d.empty() ? 0 : moved_d[moved_d.size() / 2], mx = moved_d.empty() ? 0 : moved_d.back();
	fprintf(stderr, "[routes] applied (limit %d m): convoys=%d starts moved=%d waypoints=%d moved=%d no road near=%d relative kept=%d shared kept=%d"
		" moved median %d.%02d m max %d.%02d m; road waypoints inserted=%d (no road path=%d, over budget=%d, free uids %d)\n",
		bob_pr_limit_cm() / 100, ngroups, nstart, nwp, nmoved, nkept, nrel, nshared, med / 100, med % 100, mx / 100, mx % 100, ninserted, nnopath,
		nbudget, freeuids);
	fflush(stderr);
}
