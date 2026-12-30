// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <typeinfo>
#include <map>
#include <vector>
#include <cstdio>
#include <cstdlib>

typedef long (*bob_mm_thunk)(void* self, intptr_t a, intptr_t b);

namespace {

struct Key {
    const std::type_info* cls;
    unsigned msg;
    bool operator<(const Key& o) const {
        if (cls != o.cls) return cls < o.cls;
        return msg < o.msg;
    }
};

std::map<Key, bob_mm_thunk>& table() {
    static std::map<Key, bob_mm_thunk> t;
    return t;
}

std::map<const std::type_info*, const std::type_info*>& chain() {
    static std::map<const std::type_info*, const std::type_info*> c;
    return c;
}

}

std::vector<std::pair<const std::type_info*, int (*)(void*)> >& probes() {
    static std::vector<std::pair<const std::type_info*, int (*)(void*)> > p;
    return p;
}

namespace {

bool trace() { return getenv("BOB_TRACE_MSG") != 0; }

}

extern "C" void bob_msgmap_add(const void* tinfo, unsigned msg, bob_mm_thunk fn)
{
    if (!tinfo || !fn) return;
    Key k; k.cls = (const std::type_info*)tinfo; k.msg = msg;
    table()[k] = fn;
}

std::vector<std::pair<const std::type_info*, int (*)(void*)> >& probes();

extern "C" void bob_msgmap_probe(const void* tinfo, int (*fn)(void*))
{
    if (!tinfo || !fn) return;
    probes().push_back(std::make_pair((const std::type_info*)tinfo, fn));
}

extern "C" void bob_msgmap_chain(const void* derived, const void* base)
{
    if (!derived || !base || derived == base) return;
    chain()[(const std::type_info*)derived] = (const std::type_info*)base;
}

extern "C" int bob_msgmap_call(const void* tinfo, unsigned msg, void* self,
                               intptr_t a, intptr_t b, long* out)
{
    if (!tinfo || !self) return 0;
    const std::type_info* c = (const std::type_info*)tinfo;
    for (int depth = 0; c && depth < 16; depth++) {
        Key k; k.cls = c; k.msg = msg;
        std::map<Key, bob_mm_thunk>::iterator it = table().find(k);
        if (it != table().end()) {
            long r = it->second(self, a, b);
            if (out) *out = r;
            if (trace()) {
                static int shown = 0;
                if (shown < 40) {
                    shown++;
                    fprintf(stderr, "[msg] DISPATCHED 0x%03x (WM_USER+%d) to %s (depth %d) -> %ld\n",
                            msg, (int)msg - 0x400, c->name(), depth, r);
                }
            }
            return 1;
        }
        std::map<const std::type_info*, const std::type_info*>::iterator ch = chain().find(c);
        c = (ch == chain().end()) ? 0 : ch->second;
    }

    for (size_t i = 0; i < probes().size(); i++) {
        const std::type_info* cand = probes()[i].first;
        Key k; k.cls = cand; k.msg = msg;
        std::map<Key, bob_mm_thunk>::iterator it = table().find(k);
        if (it == table().end()) continue;
        if (!probes()[i].second(self)) continue;
        long r = it->second(self, a, b);
        if (out) *out = r;
        if (trace()) {
            static int shown = 0;
            if (shown < 40) {
                shown++;
                fprintf(stderr, "[msg] DISPATCHED 0x%03x (WM_USER+%d) to %s (via probe) -> %ld\n",
                        msg, (int)msg - 0x400, cand->name(), r);
            }
        }
        return 1;
    }
    return 0;
}

extern "C" void bob_msgmap_stats(int* entries, int* classes)
{
    if (entries) *entries = (int)table().size();
    if (classes) *classes = (int)chain().size();
}
