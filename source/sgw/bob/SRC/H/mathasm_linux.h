// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef MATHASM_LINUX_Included
#define MATHASM_LINUX_Included

#include <math.h>
#include <string.h>

#ifndef __fastcall
#define __fastcall
#endif
#ifndef _fastcall
#define _fastcall
#endif

static inline bool BITRESET(void* p, ULong bit) {
    unsigned char* a=(unsigned char*)p; unsigned char m=(unsigned char)(1u<<(bit&7)); ULong i=bit>>3;
    bool old=(a[i]&m)!=0; a[i]&=(unsigned char)~m; return old;
}
static inline ULong BITRESETI(ULong v, ULong bit) { return v & ~(1u<<(bit&31)); }

static inline bool BITSET(void* p, ULong bit) {
    unsigned char* a=(unsigned char*)p; unsigned char m=(unsigned char)(1u<<(bit&7)); ULong i=bit>>3;
    bool old=(a[i]&m)!=0; a[i]|=m; return old;
}
static inline ULong BITSETI(ULong v, ULong bit) { return v | (1u<<(bit&31)); }

static inline bool BITTEST(const void* p, ULong bit) {
    const unsigned char* a=(const unsigned char*)p; return (a[bit>>3]>>(bit&7))&1u;
}
static inline bool BITTESTI(int v, ULong bit) { return ((ULong)v>>(bit&31))&1u; }

static inline bool BITCOMP(void* p, ULong bit) {
    unsigned char* a=(unsigned char*)p; unsigned char m=(unsigned char)(1u<<(bit&7)); ULong i=bit>>3;
    bool old=(a[i]&m)!=0; a[i]^=m; return old;
}
static inline ULong BITCOMPI(ULong v, ULong bit) { return v ^ (1u<<(bit&31)); }

static inline ULong BITSCANLOWEST(ULong bits, ULong errcode=0) {
    return bits ? (ULong)__builtin_ctz(bits) : errcode;
}
static inline ULong BITSCANHIGHEST(ULong bits, ULong errcode=0) {
    return bits ? (ULong)(31 - __builtin_clz(bits)) : errcode;
}

static inline ULong MULSHUNS(ULong a, ULong b, UByte sh) {
    return (ULong)(((unsigned long long)a * b) >> (sh & 31));
}
static inline SLong MULSHSIN(SLong a, SLong b, UByte sh) {
    return (SLong)(((unsigned long long)((long long)a * (long long)b)) >> (sh & 31));
}
static inline ULong SHDIVUNS(ULong num1, UByte sh, ULong den) {
    return (ULong)(((unsigned long long)num1 << (sh & 63)) / den);
}
static inline ULong SHDIVSIN(SLong num1, UByte sh, ULong den) {
    return (ULong)(((long long)num1 << (sh & 63)) / (SLong)den);
}
static inline ULong MULDIVUNS(ULong a, ULong b, ULong c) {
    return (ULong)(((unsigned long long)a * b) / c);
}
static inline SLong MULDIVSIN(SLong a, SLong b, SLong c) {
    return (SLong)(((long long)a * (long long)b) / c);
}

static inline SWord mathlib_w_getsign(SWord num) { return (SWord)(num >> 15); }
static inline SWord mathlib_w_applysign(SWord num1, SWord num2) {
    return (SWord)((num1 ^ num2) - num2);
}
static inline SLong mathlib_l_getsign(SLong num) { return (SLong)(num >> 31); }
static inline SLong mathlib_l_applysign(SLong num1, SLong num2) {
    return (num1 ^ num2) - num2;
}

#if defined(__i386__) || defined(__x86_64__)
#if defined(__i386__) || defined(__x86_64__)
static inline UWord GETFPCW() {
    unsigned short v; __asm__ __volatile__("fnstcw %0" : "=m"(v)); return v;
}
static inline void SETFPCW(UWord w) {
    unsigned short v = w; __asm__ __volatile__("fldcw %0" : : "m"(v));
}
#else
static inline UWord GETFPCW() { return 0x037F; }
static inline void SETFPCW(UWord w) { (void)w; }
#endif
#else
static inline UWord GETFPCW() { return 0x037f; }
static inline void SETFPCW(UWord) {}
#endif
static inline void SETPREC(int p) {
    unsigned short v = GETFPCW(); v = (unsigned short)((v & 0xf0ff) | ((unsigned)p << 8));
    SETFPCW(v);
}
static inline int GETPREC() { return (GETFPCW() & 0x0f00) >> 8; }

static inline void repmovsd(void* s, void* d, int len) {
    memcpy(d, s, (size_t)len * 4);
}

static inline double SQUARE_ROOT(double w) { return __builtin_sqrt(w); }

#endif
