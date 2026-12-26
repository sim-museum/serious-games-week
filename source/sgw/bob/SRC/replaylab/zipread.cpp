// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "zipread.h"

#include <cstdint>
#include <cstring>
#include <stdexcept>
#include <vector>

namespace replaylab {
namespace {

struct Bits {
    const uint8_t* p; size_t n, pos = 0; uint32_t buf = 0; int cnt = 0;
    Bits(const uint8_t* d, size_t len) : p(d), n(len) {}
    int get(int need) {
        while (cnt < need) {
            if (pos >= n) throw std::runtime_error("zip: truncated deflate stream");
            buf |= (uint32_t)p[pos++] << cnt; cnt += 8;
        }
        int v = (int)(buf & ((1u << need) - 1)); buf >>= need; cnt -= need; return v;
    }
};

struct Huff { std::vector<uint16_t> count, symbol; };

Huff build(const uint8_t* len, int n) {
    Huff h; h.count.assign(16, 0); h.symbol.assign(n, 0);
    for (int i = 0; i < n; i++) h.count[len[i]]++;
    std::vector<uint16_t> offs(16, 0);
    for (int i = 1; i < 15; i++) offs[i + 1] = offs[i] + h.count[i];
    for (int i = 0; i < n; i++) if (len[i]) h.symbol[offs[len[i]]++] = (uint16_t)i;
    return h;
}

int decode(Bits& b, const Huff& h) {
    int code = 0, first = 0, index = 0;
    for (int l = 1; l <= 15; l++) {
        code |= b.get(1);
        int c = h.count[l];
        if (code - c < first) return h.symbol[index + (code - first)];
        index += c; first += c; first <<= 1; code <<= 1;
    }
    throw std::runtime_error("zip: bad huffman code");
}

const uint16_t LBASE[] = {3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258};
const uint16_t LEXT[] = {0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0};
const uint16_t DBASE[] = {1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577};
const uint16_t DEXT[] = {0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13};

void codes(Bits& b, std::string& out, const Huff& lc, const Huff& dc) {
    for (;;) {
        int s = decode(b, lc);
        if (s < 256) out.push_back((char)s);
        else if (s == 256) return;
        else {
            s -= 257; if (s >= 29) throw std::runtime_error("zip: bad length");
            int len = LBASE[s] + b.get(LEXT[s]);
            int d = decode(b, dc); if (d >= 30) throw std::runtime_error("zip: bad distance");
            size_t dist = DBASE[d] + b.get(DEXT[d]);
            if (dist > out.size()) throw std::runtime_error("zip: distance too far");
            size_t from = out.size() - dist;
            for (int i = 0; i < len; i++) out.push_back(out[from + i]);
        }
    }
}

std::string inflate(const uint8_t* d, size_t n, size_t expect) {
    Bits b(d, n); std::string out; out.reserve(expect);
    int last;
    do {
        last = b.get(1);
        int type = b.get(2);
        if (type == 0) {
            b.buf = 0; b.cnt = 0;
            if (b.pos + 4 > n) throw std::runtime_error("zip: truncated");
            unsigned len = d[b.pos] | (d[b.pos + 1] << 8); b.pos += 4;
            if (b.pos + len > n) throw std::runtime_error("zip: truncated");
            out.append((const char*)d + b.pos, len); b.pos += len;
        } else if (type == 1) {
            uint8_t l[288];
            for (int i = 0; i < 144; i++) l[i] = 8;
            for (int i = 144; i < 256; i++) l[i] = 9;
            for (int i = 256; i < 280; i++) l[i] = 7;
            for (int i = 280; i < 288; i++) l[i] = 8;
            Huff lc = build(l, 288);
            uint8_t dl[30]; for (int i = 0; i < 30; i++) dl[i] = 5;
            codes(b, out, lc, build(dl, 30));
        } else if (type == 2) {
            int nlen = b.get(5) + 257, ndist = b.get(5) + 1, ncode = b.get(4) + 4;
            static const uint8_t order[19] = {16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15};
            uint8_t lens[320]; std::memset(lens, 0, sizeof lens);
            for (int i = 0; i < ncode; i++) lens[order[i]] = (uint8_t)b.get(3);
            Huff cl = build(lens, 19);
            int idx = 0; uint8_t ll[320]; std::memset(ll, 0, sizeof ll);
            while (idx < nlen + ndist) {
                int s = decode(b, cl);
                if (s < 16) ll[idx++] = (uint8_t)s;
                else {
                    int rep, v = 0;
                    if (s == 16) { if (!idx) throw std::runtime_error("zip: bad repeat"); v = ll[idx - 1]; rep = 3 + b.get(2); }
                    else if (s == 17) rep = 3 + b.get(3);
                    else rep = 11 + b.get(7);
                    if (idx + rep > nlen + ndist) throw std::runtime_error("zip: bad repeat");
                    while (rep--) ll[idx++] = (uint8_t)v;
                }
            }
            codes(b, out, build(ll, nlen), build(ll + nlen, ndist));
        } else throw std::runtime_error("zip: bad block type");
    } while (!last);
    return out;
}

uint32_t rd32(const uint8_t* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }
uint16_t rd16(const uint8_t* p) { return (uint16_t)(p[0] | (p[1] << 8)); }

}

std::string zip_first_entry(const std::string& data) {
    const uint8_t* d = (const uint8_t*)data.data(); size_t n = data.size();
    if (n < 22) throw std::runtime_error("zip: too short");
    size_t e = n - 22; bool found = false;
    for (size_t k = 0; k <= 65557; k++) {
        if (rd32(d + e) == 0x06054b50) { found = true; break; }
        if (e == 0) break;
        e--;
    }
    if (!found) throw std::runtime_error("zip: no end-of-central-directory record");
    size_t cd = rd32(d + e + 16);
    if (cd + 46 > n || rd32(d + cd) != 0x02014b50) throw std::runtime_error("zip: bad central directory");
    int method = rd16(d + cd + 10);
    size_t csize = rd32(d + cd + 20), usize = rd32(d + cd + 24), lho = rd32(d + cd + 42);
    if (lho + 30 > n || rd32(d + lho) != 0x04034b50) throw std::runtime_error("zip: bad local header");
    size_t start = lho + 30 + rd16(d + lho + 26) + rd16(d + lho + 28);
    if (start + csize > n) throw std::runtime_error("zip: truncated entry");
    if (method == 0) return std::string((const char*)d + start, csize);
    if (method == 8) return inflate(d + start, csize, usize);
    throw std::runtime_error("zip: unsupported compression method");
}

}
