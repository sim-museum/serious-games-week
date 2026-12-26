// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <set>
#include <string>
#include <vector>
#include <typeinfo>
#include <stdio.h>
#include <stdlib.h>

extern "C" { long bob_evtA0 = 0, bob_evtA1 = 0; void* bob_evtP = 0; }

struct EvtEntry { const std::type_info* ti; int id; int dispid; void (*thunk)(void*); int idLast = 0; int passId = 0; };
static std::vector<EvtEntry>& evtmap() { static std::vector<EvtEntry> v; return v; }

extern "C" void bob_evt_register(const void* tinfo, int id, int dispid, void (*thunk)(void*)) {
    EvtEntry e; e.ti = (const std::type_info*)tinfo; e.id = id; e.dispid = dispid; e.thunk = thunk;
    evtmap().push_back(e);
    if (getenv("BOB_TRACE_OLE")) { static int n=0; if(++n<=3||(n%100)==0) fprintf(stderr,"[evt_register] #%d id=%d dispid=%d type=%s\n", n, id, dispid, e.ti?e.ti->name():"?"); }
}

extern "C" void bob_evt_register_range(const void* tinfo, int idFirst, int idLast, int dispid, void (*thunk)(void*)) {
    if (idLast < idFirst || getenv("BOB_NO_EVT_RANGE")) return;
    EvtEntry e; e.ti = (const std::type_info*)tinfo; e.id = idFirst; e.idLast = idLast; e.dispid = dispid;
    e.thunk = thunk; e.passId = 1;
    evtmap().push_back(e);
    if (getenv("BOB_TRACE_OLE"))
        fprintf(stderr, "[evt_register_range] ids %d..%d dispid=%d type=%s\n", idFirst, idLast, dispid, e.ti ? e.ti->name() : "?");
}

extern "C" int bob_evt_fire(void* dlg, const void* tinfo, int id, int dispid) {
    const std::type_info* dt = (const std::type_info*)tinfo;
    std::vector<EvtEntry>& v = evtmap();
    if (getenv("BOB_EVTREG_COUNT")) {
        static int told = 0;
        if (!told) { told = 1;
            std::set<std::string> types;
            for (size_t i = 0; i < v.size(); i++) if (v[i].ti) types.insert(v[i].ti->name());
            fprintf(stderr, "[evtreg] %d entries from %d distinct classes\n",
                    (int)v.size(), (int)types.size());
        }
    }
    if (getenv("BOB_EVT_DUPDUMP")) {
        static int told2 = 0;
        if (!told2) { told2 = 1; int nd = 0;
            for (size_t i = 0; i < v.size(); i++) {
                int c = 0, first = 1;
                for (size_t j = 0; j < v.size(); j++) {
                    if (v[j].ti && v[i].ti && *v[j].ti == *v[i].ti && v[j].id == v[i].id && v[j].idLast == v[i].idLast && v[j].dispid == v[i].dispid) { c++; if (j < i) first = 0; }
                }
                if (c > 1 && first) { nd++; fprintf(stderr, "[evtdup] %s id=%d..%d dispid=%d x%d\n", v[i].ti->name(), v[i].id, v[i].idLast, v[i].dispid, c); }
            }
            fprintf(stderr, "[evtdup] total %d multiply-registered handlers of %d entries\n", nd, (int)v.size());
        }
    }
    int fired = 0;
    for (size_t i = 0; i < v.size(); i++) {
        bool idMatch = v[i].passId ? (id >= v[i].id && id <= v[i].idLast) : (v[i].id == id);
        if (idMatch && v[i].dispid == dispid && v[i].ti && dt && *v[i].ti == *dt) {
            if (getenv("BOB_TRACE_OLE") || (v[i].passId && getenv("BOB_TRACE_EVT")))
                fprintf(stderr,"[evt_fire] id=%d dispid=%d type=%s -> HANDLER CALLED%s\n", id, dispid, dt->name(), v[i].passId ? " (range)" : "");
            long savedA0 = bob_evtA0;
            if (v[i].passId) bob_evtA0 = id;
            v[i].thunk(dlg); fired = 1;
            bob_evtA0 = savedA0;
        }
    }
    if (!fired && getenv("BOB_TRACE_EVT")) {
        static std::vector<long> seen;
        long key = ((long)id << 20) ^ ((long)dispid << 8) ^ (long)(size_t)dt;
        bool dup = false;
        for (size_t k = 0; k < seen.size(); k++) if (seen[k] == key) { dup = true; break; }
        if (!dup && seen.size() < 200) {
            seen.push_back(key);
            fprintf(stderr, "[evt_miss] id=%d dispid=%d fired-as=%s -- NO HANDLER",
                    id, dispid, dt ? dt->name() : "?");
            int shown = 0;
            for (size_t i = 0; i < v.size(); i++)
                if (v[i].id == id && v[i].dispid == dispid && v[i].ti && shown < 4) {
                    fprintf(stderr, "%s registered-on=%s", shown ? "," : "; ", v[i].ti->name());
                    shown++;
                }
            if (!shown) fprintf(stderr, "; nothing registered for this id/dispid");
            fprintf(stderr, "\n");
        }
    }
    return fired;
}
