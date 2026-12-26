// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "identity.h"

#include <algorithm>
#include <cstdio>
#include <cmath>
#include <cstdlib>
#include <set>
#include <tuple>

namespace replaylab {

const char* const RED_SHADES[8] = {"#e00000", "#ff6f61", "#8b0000", "#ffa07a", "#c2185b", "#ff4081", "#6d1b1b", "#d2691e"};
const char* const BLUE_SHADES[8] = {"#1f5fff", "#66b2ff", "#0a2a8a", "#9ecbff", "#00a6c8", "#3f51b5", "#14507a", "#7aa7d9"};
const char* const NEUTRAL[8] = {"#c9a227", "#3aa655", "#9b4dca", "#e07b28", "#1aa3a3", "#c2559c", "#9aa0a6", "#b0b84a"};

namespace {

std::string lower(std::string s) { for (auto& c : s) if (c >= 'A' && c <= 'Z') c = (char)(c - 'A' + 'a'); return s; }
bool sp(char c) { return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\v' || c == '\f'; }
std::string strip(const std::string& s) {
    size_t a = 0, b = s.size();
    while (a < b && sp(s[a])) a++;
    while (b > a && sp(s[b - 1])) b--;
    return s.substr(a, b - a);
}
bool word(char c) { return (c >= '0' && c <= '9') || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_' || (unsigned char)c >= 0x80; }

struct Call { char side; int flight, element; std::string role; };

bool match_call(const std::string& s, Call* c) {
    size_t i = 0, n = s.size();
    auto skip = [&] { while (i < n && sp(s[i])) i++; };
    auto digits = [&](int* v) { size_t a = i; long x = 0; while (i < n && s[i] >= '0' && s[i] <= '9') { x = x * 10 + (s[i] - '0'); if (x > 1000000000) x = 1000000000; i++; } *v = (int)x; return i > a; };
    skip();
    if (i >= n || !(s[i] == 'R' || s[i] == 'B' || s[i] == 'r' || s[i] == 'b')) return false;
    c->side = (char)(s[i] & ~0x20); i++;
    skip();
    if (!digits(&c->flight)) return false;
    skip();
    if (i >= n || (s[i] != 'E' && s[i] != 'e')) return false;
    i++;
    if (!digits(&c->element)) return false;
    skip();
    if (i + 4 > n) return false;
    std::string w = lower(s.substr(i, 4));
    if (w != "lead" && w != "wing") return false;
    if (i + 4 < n && word(s[i + 4])) return false;
    c->role = w;
    return true;
}

long long hexkey(const std::string& s) {
    std::string t = strip(s);
    if (t.size() > 2 && t[0] == '0' && (t[1] == 'x' || t[1] == 'X')) t = t.substr(2);
    if (t.empty() || t.size() > 15) return 1LL << 62;
    long long v = 0;
    for (char ch : t) {
        int d = ch >= '0' && ch <= '9' ? ch - '0' : (ch >= 'a' && ch <= 'f' ? ch - 'a' + 10 : (ch >= 'A' && ch <= 'F' ? ch - 'A' + 10 : -1));
        if (d < 0) return 1LL << 62;
        v = v * 16 + d;
    }
    return v;
}

struct Info { std::string side; int flight, element; std::string role, name; };

}

std::string lighten(const std::string& hexcol, double f) {
    char out[16] = "#";
    int p = 1;
    for (int i = 1; i <= 5; i += 2) {
        int c = (int)std::strtol(hexcol.substr(i, 2).c_str(), nullptr, 16);
        int v = (int)(c + (255 - c) * f);
        p += std::snprintf(out + p, sizeof(out) - p, "%02x", v);
    }
    return out;
}

std::string kind_of(const std::string& name) {
    std::string n = lower(name);
    if (n.find("86") != std::string::npos || n.find("sabre") != std::string::npos) return "sabre";
    if (n.find("mig") != std::string::npos || n.find("15") != std::string::npos) return "mig";
    return "";
}

std::string side_of(const RawObject& o) {
    Call c;
    if (match_call(o.prop("CallSign"), &c)) return std::string(1, c.side);
    std::string col = lower(o.prop("Color"));
    if (col == "red" || col == "orange" || col == "yellow") return "R";
    if (col == "blue" || col == "cyan" || col == "violet") return "B";
    return "";
}

AircraftType aircraft_type(const std::string& name) {
    std::string n;
    for (char ch : lower(name)) if (ch != '-' && ch != ' ' && ch != '_' && ch != '.') n += ch;
    struct Row { const char* prefix; const char* key; const char* display; const char* nation; const char* role; };
    static const Row ROWS[] = {
        {"spitfire", "spitfire", "Spitfire", "RAF", "fighter"},   {"hurricane", "hurricane", "Hurricane", "RAF", "fighter"},
        {"bf109", "bf109", "Bf 109", "Luftwaffe", "fighter"},     {"me109", "bf109", "Bf 109", "Luftwaffe", "fighter"},
        {"bf110", "bf110", "Bf 110", "Luftwaffe", "fighter"},     {"me110", "bf110", "Bf 110", "Luftwaffe", "fighter"},
        {"he111", "he111", "He 111", "Luftwaffe", "bomber"},      {"do17", "do17", "Do 17", "Luftwaffe", "bomber"},
        {"ju88", "ju88", "Ju 88", "Luftwaffe", "bomber"},         {"ju87", "ju87", "Ju 87", "Luftwaffe", "bomber"},
    };
    for (const Row& r : ROWS)
        if (n.compare(0, std::string(r.prefix).size(), r.prefix) == 0) return {r.key, r.display, r.nation, r.role};
    std::string kk = kind_of(name);
    if (kk == "sabre") return {"sabre", "F-86", "", "fighter"};
    if (kk == "mig") return {"mig", "MiG-15", "", "fighter"};
    return {"", "", "", ""};
}

std::string combat_side_of(const RawObject& o) {
    AircraftType t = aircraft_type(o.name());
    if (!t.nation.empty()) return t.nation;
    std::string s = side_of(o);
    return s == "R" ? "Red" : (s == "B" ? "Blue" : "");
}

std::string bob_place(const std::string& nation, const std::string& role, int section, int slot, int slots_in_section) {
    if (section <= 0 || slot <= 0) return "";
    char b[64];
    if (nation == "RAF") {
        static const char* const COL[4] = {"Red", "Yellow", "Blue", "Green"};
        if (section <= 4) std::snprintf(b, sizeof b, "%s %d", COL[section - 1], slot);
        else std::snprintf(b, sizeof b, "Section %d, %d", section, slot);
        return b;
    }
    if (nation != "Luftwaffe") return "";
    if (role == "bomber") { std::snprintf(b, sizeof b, "Kette %d, No. %d", section, slot); return b; }
    int schwarm, rotte, inrotte;
    if (slots_in_section <= 2) { schwarm = (section + 1) / 2; rotte = (section - 1) % 2 + 1; inrotte = slot; }
    else { schwarm = section; rotte = (slot + 1) / 2; inrotte = (slot - 1) % 2 + 1; }
    std::snprintf(b, sizeof b, "Schwarm %d, Rotte %d, %s", schwarm, rotte, inrotte == 1 ? "leader" : "wingman");
    return b;
}

static void assign_bob(const std::vector<RawObject*>& objs, std::map<std::string, Identity>& out) {
    struct B { RawObject* o; AircraftType t; std::string nation, unit; int sec, slot; };
    std::vector<B> v;
    for (RawObject* o : objs) {
        AircraftType t = aircraft_type(o->name());
        std::string nat = o->prop("Coalition");
        if (nat != "RAF" && nat != "Luftwaffe") nat = t.nation;
        if (nat.empty()) continue;
        auto num = [&](const char* k) { auto it = o->num.find(k); return it != o->num.end() && std::isfinite(it->second) ? (int)it->second : 0; };
        v.push_back({o, t, nat, o->prop("Unit"), num("Section"), num("Slot")});
    }
    std::map<std::string, std::set<std::string>> units;
    std::map<std::pair<std::string, int>, int> maxslot;
    std::map<std::string, int> unit_maxslot;
    std::map<std::pair<std::string, std::string>, int> per_type;
    for (auto& b : v) {
        if (!b.unit.empty()) units[b.nation].insert(b.unit);
        int& m = unit_maxslot[b.nation + "|" + b.unit];
        m = std::max(m, b.slot);
        maxslot[{b.unit, b.sec}] = std::max(maxslot[{b.unit, b.sec}], b.slot);
        per_type[{b.nation, b.t.display}]++;
    }
    std::map<std::string, std::map<std::pair<std::string, int>, int>> shade;
    std::map<std::pair<std::string, std::string>, int> seen_type;
    std::sort(v.begin(), v.end(), [](const B& a, const B& b) { return hexkey(a.o->id) < hexkey(b.o->id); });
    for (auto& b : v) {
        Identity& id = out[b.o->id];
        id.nation = b.nation; id.type = b.t.display.empty() ? b.o->name() : b.t.display; id.unit = b.unit;
        id.section = b.sec; id.slot = b.slot;
        id.side = b.nation == "Luftwaffe" ? "R" : "B";
        auto& sh = shade[b.nation];
        auto key = std::make_pair(b.unit, b.sec);
        if (!sh.count(key)) { int n = (int)sh.size(); sh[key] = n; }
        id.colour = (b.nation == "Luftwaffe" ? RED_SHADES : BLUE_SHADES)[sh[key] % 8];
        id.place = bob_place(b.nation, b.t.role, b.sec, b.slot, unit_maxslot[b.nation + "|" + b.unit]);
        std::string nm;
        if (!id.place.empty()) nm = (units[b.nation].size() > 1 && !b.unit.empty() ? b.unit + " " : std::string()) + id.place;
        else {
            nm = id.type;
            int k = ++seen_type[{b.nation, b.t.display}];
            if (per_type[{b.nation, b.t.display}] > 1) nm += " no. " + std::to_string(k);
        }
        id.name = nm;
        id.flight = b.sec; id.element = b.slot;
        id.role = b.slot == 1 ? "lead" : "wing";
        id.display = nm + (id.player ? " (you)" : "");
    }
}

std::map<std::string, Identity> assign(const std::vector<RawObject*>& objs) {
    std::map<std::string, Info> info;
    std::map<std::string, std::vector<RawObject*>> fallback{{"R", {}}, {"B", {}}};
    for (RawObject* o : objs) {
        Call c;
        std::string side = side_of(*o);
        if (match_call(o->prop("CallSign"), &c)) info[o->id] = {side, c.flight, c.element, c.role, strip(o->prop("CallSign"))};
        else if (!side.empty()) fallback[side].push_back(o);
    }
    for (auto& kv : fallback) {
        auto& lst = kv.second;
        std::stable_sort(lst.begin(), lst.end(), [](RawObject* a, RawObject* b) { return hexkey(a->id) < hexkey(b->id); });
        for (size_t i = 0; i < lst.size(); i++) {
            int el = (int)(i / 2) + 1;
            const char* role = i % 2 == 0 ? "lead" : "wing";
            char nm[64]; std::snprintf(nm, sizeof nm, "%s1 E%d %s", kv.first.c_str(), el, role);
            info[lst[i]->id] = {kv.first, 1, el, role, nm};
        }
    }
    std::map<std::string, std::set<std::pair<int, int>>> pairs{{"R", {}}, {"B", {}}};
    for (auto& kv : info) pairs[kv.second.side].insert({kv.second.flight, kv.second.element});
    std::map<std::string, std::map<std::pair<int, int>, int>> index;
    for (auto& kv : pairs) { int i = 0; for (auto& p : kv.second) index[kv.first][p] = i++; }
    std::map<std::string, Identity> out;
    int k = 0;
    for (RawObject* o : objs) {
        Identity id;
        id.id = o->id;
        id.player = lower(o->prop("Pilot")) == "player";
        id.group = o->prop("Group");
        auto it = info.find(o->id);
        if (it != info.end()) {
            const Info& n = it->second;
            const char* const* shades = n.side == "R" ? RED_SHADES : BLUE_SHADES;
            id.name = n.name; id.side = n.side; id.flight = n.flight; id.element = n.element; id.role = n.role;
            id.colour = shades[index[n.side][{n.flight, n.element}] % 8];
        } else {
            id.name = o->label(); id.colour = NEUTRAL[k % 8]; k++;
        }
        id.display = id.name + (id.player ? " (Player)" : "");
        out[o->id] = id;
    }
    assign_bob(objs, out);
    return out;
}

}
