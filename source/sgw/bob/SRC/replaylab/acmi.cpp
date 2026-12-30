// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "acmi.h"

#include <algorithm>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <sstream>
#include <stdexcept>

#include "zipread.h"

namespace replaylab {

const char* const POSE_NAMES[NPOSE] = {"lon", "lat", "alt", "roll", "pitch", "yaw", "u", "v", "heading"};

namespace {

const int T_COUNTS[] = {3, 5, 6, 9};
const Pose T3[] = {LON, LAT, ALT};
const Pose T5[] = {LON, LAT, ALT, U, V};
const Pose T6[] = {LON, LAT, ALT, ROLL, PITCH, YAW};
const Pose T9[] = {LON, LAT, ALT, ROLL, PITCH, YAW, U, V, HEADING};

const Pose* t_fields(size_t n) {
    switch (n) { case 3: return T3; case 5: return T5; case 6: return T6; case 9: return T9; }
    return nullptr;
}

bool is_space(char c) { return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\v' || c == '\f'; }

std::string strip(const std::string& s) {
    size_t a = 0, b = s.size();
    while (a < b && is_space(s[a])) a++;
    while (b > a && is_space(s[b - 1])) b--;
    return s.substr(a, b - a);
}

std::string lower(std::string s) {
    for (auto& c : s) if (c >= 'A' && c <= 'Z') c = (char)(c - 'A' + 'a');
    return s;
}

bool special_key(const std::string& k) {
    return k == "Color" || k == "Name" || k == "Type" || k == "Pilot" || k == "Group" || k == "CallSign" ||
           k == "Coalition" || k == "Country" || k == "Parent" || k == "ShortName";
}

std::vector<std::string> logical_lines(const std::string& text) {
    std::vector<std::string> out;
    std::string pending;
    size_t i = 0, n = text.size();
    while (i < n) {
        size_t j = i;
        while (j < n && text[j] != '\n' && text[j] != '\r') j++;
        std::string line = text.substr(i, j - i);
        if (j < n) { if (text[j] == '\r' && j + 1 < n && text[j + 1] == '\n') j++; j++; }
        i = j;
        size_t L = line.size();
        if (L >= 1 && line[L - 1] == '\\' && !(L >= 2 && line[L - 2] == '\\')) {
            pending += line.substr(0, L - 1);
            pending += '\n';
            continue;
        }
        line = pending + line;
        pending.clear();
        std::string s = strip(line);
        if (s.empty() || s.compare(0, 2, "//") == 0) continue;
        out.push_back(std::move(s));
    }
    if (!strip(pending).empty()) out.push_back(strip(pending));
    return out;
}

bool utf8_valid(const std::string& s) {
    size_t i = 0, n = s.size();
    while (i < n) {
        unsigned char c = (unsigned char)s[i];
        if (c < 0x80) { i++; continue; }
        int len; unsigned cp;
        if (c >= 0xC2 && c <= 0xDF) { len = 2; cp = c & 0x1F; }
        else if (c >= 0xE0 && c <= 0xEF) { len = 3; cp = c & 0x0F; }
        else if (c >= 0xF0 && c <= 0xF4) { len = 4; cp = c & 0x07; }
        else return false;
        if (i + len > n) return false;
        for (int k = 1; k < len; k++) {
            unsigned char d = (unsigned char)s[i + k];
            if ((d & 0xC0) != 0x80) return false;
            cp = (cp << 6) | (d & 0x3F);
        }
        if ((len == 3 && cp < 0x800) || (len == 4 && (cp < 0x10000 || cp > 0x10FFFF)) || (cp >= 0xD800 && cp <= 0xDFFF)) return false;
        i += len;
    }
    return true;
}

std::string latin1_to_utf8(const std::string& s) {
    std::string o; o.reserve(s.size() + s.size() / 8);
    for (unsigned char c : s) {
        if (c < 0x80) o.push_back((char)c);
        else { o.push_back((char)(0xC0 | (c >> 6))); o.push_back((char)(0x80 | (c & 0x3F))); }
    }
    return o;
}

}

RawObject::RawObject(const std::string& oid) : id(oid) {
    for (int k = 0; k < NPOSE; k++) state[k] = NaN;
}

std::string RawObject::prop(const std::string& k) const {
    auto it = props.find(k);
    return it == props.end() ? std::string() : it->second;
}

std::string RawObject::name() const {
    std::string n = prop("Name");
    if (!n.empty()) return n;
    n = prop("ShortName");
    return n.empty() ? id : n;
}

std::string RawObject::label() const {
    std::string s = name();
    if (!prop("Pilot").empty()) s += " (" + prop("Pilot") + ")";
    if (!prop("Color").empty()) s += " " + prop("Color");
    return s + " #" + id;
}

RawObject* Recording::get(const std::string& id) const {
    auto it = by_id.find(id);
    return it == by_id.end() ? nullptr : it->second;
}

std::vector<RawObject*> Recording::aircraft() const {
    std::vector<RawObject*> out;
    for (auto& o : objects) {
        std::string ty = o->prop("Type");
        if (ty.find("Projectile") != std::string::npos) continue;
        if (ty.find("Air") != std::string::npos || (ty.empty() && !o->t.empty())) out.push_back(o.get());
    }
    return out;
}

std::vector<RawObject*> Recording::projectiles() const {
    std::vector<RawObject*> out;
    for (auto& o : objects)
        if (o->prop("Type").find("Projectile") != std::string::npos && !o->t.empty()) out.push_back(o.get());
    return out;
}

RawObject* Recording::find(const std::string& key) const {
    if (RawObject* o = get(key)) return o;
    std::string k = lower(key);
    for (auto& o : objects)
        if (k == "player" && lower(o->prop("Pilot")) == "player") return o.get();
    for (auto& o : objects)
        if (lower(o->name()) == k) return o.get();
    return nullptr;
}

std::vector<Recording::ObjEvent> Recording::object_events(const std::string& oid_in) const {
    std::string oid = lower(oid_in);
    std::vector<ObjEvent> out;
    for (auto& e : events) {
        std::vector<std::string> parts;
        size_t a = 0;
        for (;;) { size_t b = e.text.find('|', a); parts.push_back(e.text.substr(a, b == std::string::npos ? b : b - a)); if (b == std::string::npos) break; a = b + 1; }
        if (parts.size() >= 3)
            for (size_t i = 1; i + 1 < parts.size(); i++)
                if (lower(strip(parts[i])) == oid) { out.push_back({e.t, parts[0], parts.back()}); break; }
    }
    return out;
}

double parse_num(const std::string& s0, bool* ok) {
    *ok = false;
    std::string s = strip(s0);
    if (s.empty() || s.find_first_of("xXpP") != std::string::npos) return NaN;
    const char* b = s.c_str(); char* e = nullptr;
    double v = std::strtod(b, &e);
    if (e == b || *e != '\0' || !std::isfinite(v)) return NaN;
    *ok = true;
    return v;
}

std::vector<std::string> split_props(const std::string& s) {
    std::vector<std::string> out; std::string cur;
    size_t i = 0;
    while (i < s.size()) {
        char ch = s[i];
        if (ch == '\\' && i + 1 < s.size()) { cur.push_back(s[i + 1]); i += 2; continue; }
        if (ch == ',') { out.push_back(cur); cur.clear(); } else cur.push_back(ch);
        i++;
    }
    out.push_back(cur);
    std::vector<std::string> merged;
    for (auto& f : out) {
        if (!merged.empty() && f.find('=') == std::string::npos) merged.back() += "," + f;
        else merged.push_back(f);
    }
    return merged;
}

static void ingest_line(Recording& rec, double& t, std::string line) {
        if (line.size() >= 3 && (unsigned char)line[0] == 0xEF && (unsigned char)line[1] == 0xBB && (unsigned char)line[2] == 0xBF) line = line.substr(3);
        if (line[0] == '#') {
            bool ok; double v = parse_num(line.substr(1), &ok);
            if (ok) t = v;
            return;
        }
        if (line.compare(0, 9, "FileType=") == 0 || line.compare(0, 12, "FileVersion=") == 0) {
            size_t e = line.find('=');
            rec.globals[line.substr(0, e)] = line.substr(e + 1);
            return;
        }
        if (line[0] == '-') {
            if (RawObject* o = rec.get(lower(strip(line.substr(1))))) { o->has_removed = true; o->removed_at = t; }
            return;
        }
        size_t comma = line.find(',');
        if (comma == std::string::npos) return;
        std::string oid = lower(strip(line.substr(0, comma)));
        std::vector<std::string> parts = split_props(line.substr(comma + 1));
        if (oid == "0") {
            for (auto& p : parts) {
                size_t e = p.find('=');
                std::string k = p.substr(0, e), v = e == std::string::npos ? "" : p.substr(e + 1);
                if (k == "Event") rec.events.push_back({t, v});
                else rec.globals[k] = v;
            }
            bool ok;
            if (rec.globals.count("ReferenceLongitude")) { double v = parse_num(rec.globals["ReferenceLongitude"], &ok); rec.ref_lon = ok ? v : 0.0; }
            if (rec.globals.count("ReferenceLatitude")) { double v = parse_num(rec.globals["ReferenceLatitude"], &ok); rec.ref_lat = ok ? v : 0.0; }
            return;
        }
        RawObject* o = rec.get(oid);
        if (!o) {
            rec.objects.emplace_back(new RawObject(oid));
            o = rec.objects.back().get();
            rec.by_id[oid] = o;
        }
        bool moved = false;
        for (auto& p : parts) {
            size_t e = p.find('=');
            std::string k = p.substr(0, e), v = e == std::string::npos ? "" : p.substr(e + 1);
            if (k == "T") {
                std::vector<std::string> fields; size_t a = 0;
                for (;;) { size_t b = v.find('|', a); fields.push_back(v.substr(a, b == std::string::npos ? b : b - a)); if (b == std::string::npos) break; a = b + 1; }
                const Pose* names = t_fields(fields.size());
                if (!names) continue;
                for (size_t i = 0; i < fields.size(); i++) {
                    if (fields[i].empty()) continue;
                    bool ok; double x = parse_num(fields[i], &ok);
                    if (!ok) continue;
                    if (names[i] == LON) x += rec.ref_lon;
                    else if (names[i] == LAT) x += rec.ref_lat;
                    o->state[names[i]] = x;
                }
                moved = true;
            } else {
                bool ok; double x = parse_num(v, &ok);
                if (ok && !special_key(k)) { o->num[k] = x; moved = true; }
                else if ((k == "CallSign" || k == "Group") && o->props.count(k)) {  }
                else o->props[k] = v;
            }
        }
        if (moved && std::isfinite(o->state[ALT])) {
            if (!o->t.empty() && o->t.back() == t) {
                for (int k = 0; k < NPOSE; k++) o->pose[k].back() = o->state[k];
                for (auto& kv : o->num) {
                    auto it = o->channels.find(kv.first);
                    if (it == o->channels.end()) it = o->channels.emplace(kv.first, std::vector<double>(o->t.size(), NaN)).first;
                    it->second.back() = kv.second;
                }
                return;
            }
            o->t.push_back(t);
            for (int k = 0; k < NPOSE; k++) o->pose[k].push_back(o->state[k]);
            for (auto& kv : o->channels) {
                auto it = o->num.find(kv.first);
                kv.second.push_back(it == o->num.end() ? NaN : it->second);
            }
            for (auto& kv : o->num)
                if (!o->channels.count(kv.first)) {
                    std::vector<double> v(o->t.size(), NaN); v.back() = kv.second;
                    o->channels[kv.first] = std::move(v);
                }
        }
}

std::unique_ptr<Recording> read_text(const std::string& text_in, const std::string& source) {
    std::unique_ptr<Recording> rp(new Recording);
    Recording& rec = *rp;
    rec.source = source;
    double t = 0.0;
    std::string conv;
    const std::string* tp = &text_in;
    if (!utf8_valid(text_in)) { conv = latin1_to_utf8(text_in); tp = &conv; }
    const std::string& text = *tp;
    size_t skip = (text.size() >= 3 && (unsigned char)text[0] == 0xEF && (unsigned char)text[1] == 0xBB && (unsigned char)text[2] == 0xBF) ? 3 : 0;
    for (std::string line : logical_lines(skip ? text.substr(skip) : text)) ingest_line(rec, t, std::move(line));
    return rp;
}

std::unique_ptr<Recording> read(const std::string& path) {
    std::ifstream f(path, std::ios::binary);
    if (!f) throw std::runtime_error("cannot open " + path);
    std::stringstream ss; ss << f.rdbuf();
    std::string data = ss.str();
    if (data.size() >= 2 && data[0] == 'P' && data[1] == 'K') data = zip_first_entry(data);
    return read_text(data, path);
}

void LiveReader::feed(const std::string& chunk_in) {
    std::string conv;
    const std::string* tp = &chunk_in;
    if (!utf8_valid(chunk_in)) { conv = latin1_to_utf8(chunk_in); tp = &conv; }
    std::string text = *tp;
    if (first_) {
        first_ = false;
        if (text.size() >= 3 && (unsigned char)text[0] == 0xEF && (unsigned char)text[1] == 0xBB && (unsigned char)text[2] == 0xBF) text.erase(0, 3);
    }
    for (std::string line : logical_lines(text)) ingest_line(*rec_, t_, std::move(line));
}

bool LiveReader::poll() {
    std::ifstream f(path_, std::ios::binary);
    if (!f) return false;
    f.seekg(0, std::ios::end);
    unsigned long long size = (unsigned long long)f.tellg();
    if (size < off_) {
        rec_.reset(new Recording);
        rec_->source = path_;
        held_.clear(); off_ = 0; t_ = 0.0; first_ = true;
        restarts++;
    }
    if (size == off_) return false;
    f.seekg((std::streamoff)off_);
    std::string buf((size_t)(size - off_), '\0');
    f.read(&buf[0], (std::streamsize)buf.size());
    buf.resize((size_t)f.gcount());
    off_ += buf.size();
    held_ += buf;
    size_t q = held_.rfind("\n#");
    if (q == std::string::npos) return false;
    size_t cut = q + 1;
    std::string done = held_.substr(0, cut);
    held_.erase(0, cut);
    feed(done);
    return true;
}

void LiveReader::finish() {
    size_t nl = held_.rfind('\n');
    if (nl == std::string::npos) return;
    std::string done = held_.substr(0, nl + 1);
    held_.erase(0, nl + 1);
    feed(done);
}

}
