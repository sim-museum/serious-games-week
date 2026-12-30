// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <pthread.h>

#if UINTPTR_MAX > 0xffffffffu

static const uint32_t PH_BASE = 0xF0000000u;
#define PH_CHUNK_BITS 14
#define PH_CHUNK (1u << PH_CHUNK_BITS)
#define PH_MAXCHUNKS ((0x0FFFFFFFu >> PH_CHUNK_BITS) + 1)

static void** ph_chunks[PH_MAXCHUNKS];
static uint32_t ph_count;
static pthread_mutex_t ph_lock = PTHREAD_MUTEX_INITIALIZER;
static uintptr_t* ph_keys;
static uint32_t*  ph_vals;
static uint32_t   ph_cap;

static inline uint32_t ph_hash(uintptr_t v)
{
	v ^= v >> 33; v *= 0xff51afd7ed558ccdull; v ^= v >> 33;
	return (uint32_t)v;
}

static void ph_grow()
{
	uint32_t ncap = ph_cap ? ph_cap * 2 : 4096;
	uintptr_t* nk = (uintptr_t*)calloc(ncap, sizeof(uintptr_t));
	uint32_t*  nv = (uint32_t*)calloc(ncap, sizeof(uint32_t));
	if (!nk || !nv) { fprintf(stderr, "[handles] out of memory\n"); abort(); }
	for (uint32_t i = 0; i < ph_cap; i++)
		if (ph_vals[i]) {
			uint32_t j = ph_hash(ph_keys[i]) & (ncap - 1);
			while (nv[j]) j = (j + 1) & (ncap - 1);
			nk[j] = ph_keys[i]; nv[j] = ph_vals[i];
		}
	free(ph_keys); free(ph_vals);
	ph_keys = nk; ph_vals = nv; ph_cap = ncap;
}

uint32_t port_ptr2h(const void* p)
{
	uintptr_t v = (uintptr_t)p;
	if (v < PH_BASE || v >= 0xFFFFFFFF00000000ull) return (uint32_t)v;
	pthread_mutex_lock(&ph_lock);
	if (ph_count * 2 >= ph_cap) ph_grow();
	uint32_t j = ph_hash(v) & (ph_cap - 1);
	while (ph_vals[j] && ph_keys[j] != v) j = (j + 1) & (ph_cap - 1);
	uint32_t idx;
	if (ph_vals[j]) idx = ph_vals[j] - 1;
	else {
		idx = ph_count;
		if (idx >= PH_MAXCHUNKS * PH_CHUNK - 1) { fprintf(stderr, "[handles] table full\n"); abort(); }
		void**& c = ph_chunks[idx >> PH_CHUNK_BITS];
		if (!c) c = (void**)calloc(PH_CHUNK, sizeof(void*));
		c[idx & (PH_CHUNK - 1)] = (void*)p;
		ph_keys[j] = v; ph_vals[j] = idx + 1;
		__atomic_store_n(&ph_count, idx + 1, __ATOMIC_RELEASE);
	}
	pthread_mutex_unlock(&ph_lock);
	return PH_BASE + idx;
}

void* port_h2ptr(uint32_t h)
{
	if (h < PH_BASE) return (void*)(uintptr_t)h;
	uint32_t idx = h - PH_BASE;
	if (idx < __atomic_load_n(&ph_count, __ATOMIC_ACQUIRE))
		return ph_chunks[idx >> PH_CHUNK_BITS][idx & (PH_CHUNK - 1)];
	return (void*)(intptr_t)(int32_t)h;
}

__attribute__((destructor)) static void ph_report()
{
	if (getenv("BOB_TRACE_HANDLES"))
		fprintf(stderr, "[handles] %u pointer handles issued\n", ph_count);
}

#endif
