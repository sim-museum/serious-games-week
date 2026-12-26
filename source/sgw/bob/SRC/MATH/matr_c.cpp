// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdint.h>

typedef int32_t s32; typedef uint32_t u32; typedef int64_t s64; typedef uint64_t u64;

static inline u32 iabs32(s32 v) { u32 s = (u32)(v >> 31); return ((u32)v ^ s) - s; }
static inline int bsr32(u32 v) { return 31 - __builtin_clz(v); }

extern "C" int32_t MAR_Transform_c(const void* matrix, int32_t* px, int32_t* py, int32_t* pz)
{
	const int16_t* m = (const int16_t*)matrix;
	s32 x = *px, y = *py, z = *pz;
	s32 sf;
	s32 t = (s32)(iabs32(x) | iabs32(y) | iabs32(z));
	if (t < 0x7FFF) sf = 0;
	else {
		int c = bsr32((u32)t) - 14;
		x >>= (c & 31); y >>= (c & 31); z >>= (c & 31);
		sf = c;
	}
	s64 b[3];
	for (int r = 0; r < 3; r++) {
		u64 acc = (u64)((s64)m[3*r] * x) + (u64)((s64)m[3*r+1] * y) + (u64)((s64)m[3*r+2] * z);
		b[r] = (s64)(acc << 1);
	}
	u32 o = iabs32((s32)(u32)((u64)b[0] >> 16)) | iabs32((s32)(u32)((u64)b[1] >> 16))
	      | iabs32((s32)(u32)((u64)b[2] >> 16));
	if (o > 0x7FFF) {
		int c = bsr32(o) - 14;
		sf += c;
		for (int r = 0; r < 3; r++) b[r] >>= (c & 31);
	}
	*px = (s32)(u32)(u64)b[0];
	*py = (s32)(u32)(u64)b[1];
	*pz = (s32)(u32)(u64)b[2];
	return sf;
}

extern "C" int MAR_DoBigXProd_c(int32_t a, int32_t b, int32_t c, int32_t d)
{
	u64 r = (u64)((s64)a * d) - (u64)((s64)b * c);
	return (r >> 63) ? 0 : 1;
}
