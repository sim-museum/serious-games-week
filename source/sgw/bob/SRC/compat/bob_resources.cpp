// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifdef FF_LINUX

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstdint>

extern "C" FILE* fopen_nocase(const char* path, const char* mode);

typedef void* HMODULE_T;

struct BobResModule {
	uint8_t* buf;
	size_t   size;
	uint32_t resBaseOff;
	struct Sec { uint32_t vaddr, vsize, rawoff, rawsize; } sec[32];
	int nsec;
};

static BobResModule* g_resModule = NULL;

static inline uint16_t rd16(const uint8_t* p){ return (uint16_t)(p[0]|(p[1]<<8)); }
static inline uint32_t rd32(const uint8_t* p){ return (uint32_t)(p[0]|(p[1]<<8)|(p[2]<<16)|((uint32_t)p[3]<<24)); }

static uint32_t rva2off(BobResModule* m, uint32_t rva){
	for (int i=0;i<m->nsec;i++)
		if (rva >= m->sec[i].vaddr && rva < m->sec[i].vaddr + m->sec[i].vsize)
			return rva - m->sec[i].vaddr + m->sec[i].rawoff;
	return 0;
}

static const uint8_t* res_find_entry(BobResModule* m, uint32_t dirOff, uint32_t id, uint32_t* outOff, int* outIsDir){
	const uint8_t* dir = m->buf + m->resBaseOff + dirOff;
	uint16_t nNamed = rd16(dir+12), nId = rd16(dir+14);
	const uint8_t* e = dir + 16 + (size_t)nNamed*8;
	for (int i=0;i<nId;i++,e+=8){
		uint32_t nameId = rd32(e);
		if ((nameId & 0x7fffffff) == id && !(nameId & 0x80000000)){
			uint32_t off = rd32(e+4);
			*outOff = off & 0x7fffffff; *outIsDir = (off & 0x80000000)?1:0;
			return e;
		}
	}
	return NULL;
}
static int res_first_child(BobResModule* m, uint32_t dirOff, uint32_t* outOff, int* outIsDir){
	const uint8_t* dir = m->buf + m->resBaseOff + dirOff;
	uint16_t nNamed = rd16(dir+12), nId = rd16(dir+14);
	if (nNamed + nId == 0) return 0;
	const uint8_t* e = dir + 16;
	uint32_t off = rd32(e+4);
	*outOff = off & 0x7fffffff; *outIsDir = (off & 0x80000000)?1:0;
	return 1;
}

static const uint8_t* res_get(BobResModule* m, uint32_t type, uint32_t id, uint32_t* outSize){
	if (!m) return NULL;
	uint32_t off; int isDir;
	if (!res_find_entry(m, 0, type, &off, &isDir) || !isDir) return NULL;
	uint32_t typeDir = off;
	if (!res_find_entry(m, typeDir, id, &off, &isDir) || !isDir) return NULL;
	uint32_t nameDir = off;
	if (!res_first_child(m, nameDir, &off, &isDir) || isDir) return NULL;
	const uint8_t* leaf = m->buf + m->resBaseOff + off;
	uint32_t dataRva = rd32(leaf), sz = rd32(leaf+4);
	uint32_t doff = rva2off(m, dataRva);
	if (!doff || doff + sz > m->size) return NULL;
	if (outSize) *outSize = sz;
	return m->buf + doff;
}

static BobResModule* parse_pe(uint8_t* buf, size_t size){
	if (size < 0x40 || buf[0]!='M' || buf[1]!='Z') return NULL;
	uint32_t e_lfanew = rd32(buf+0x3C);
	if (e_lfanew + 24 > size || memcmp(buf+e_lfanew, "PE\0\0", 4)!=0) return NULL;
	uint32_t fh = e_lfanew + 4;
	uint16_t nsec = rd16(buf+fh+2);
	uint16_t optsz = rd16(buf+fh+16);
	uint32_t opt = fh + 20;
	if (rd16(buf+opt) != 0x10b) return NULL;
	uint32_t resRva = rd32(buf+opt+0x70);
	if (!resRva) return NULL;

	BobResModule* m = (BobResModule*)calloc(1, sizeof(BobResModule));
	m->buf = buf; m->size = size;
	uint32_t sec = opt + optsz;
	m->nsec = nsec > 32 ? 32 : nsec;
	for (int i=0;i<m->nsec;i++){
		uint32_t b = sec + i*40;
		m->sec[i].vsize  = rd32(buf+b+8);
		m->sec[i].vaddr  = rd32(buf+b+12);
		m->sec[i].rawsize= rd32(buf+b+16);
		m->sec[i].rawoff = rd32(buf+b+20);
	}
	m->resBaseOff = rva2off(m, resRva);
	if (!m->resBaseOff) { free(m); return NULL; }
	return m;
}

extern "C" HMODULE_T bob_LoadLibrary(const char* path){
	if (!path) return NULL;
	FILE* f = fopen_nocase(path, "rb");
	if (!f) return NULL;
	fseek(f, 0, SEEK_END); long sz = ftell(f); fseek(f, 0, SEEK_SET);
	if (sz <= 0) { fclose(f); return NULL; }
	uint8_t* buf = (uint8_t*)malloc(sz);
	size_t got = fread(buf, 1, sz, f); fclose(f);
	if (got != (size_t)sz) { free(buf); return NULL; }
	BobResModule* m = parse_pe(buf, sz);
	if (!m) { free(buf); return NULL; }
	if (getenv("BOB_TRACE_RES"))
		fprintf(stderr, "[res] loaded %s (%ld bytes, %d sections)\n", path, sz, m->nsec);
	return (HMODULE_T)m;
}

extern "C" void  bob_SetResourceHandle(HMODULE_T h){ if (h) g_resModule = (BobResModule*)h; }
extern "C" HMODULE_T bob_GetResourceHandle(void){ return (HMODULE_T)g_resModule; }

static const struct { unsigned id; const char* s; } bob_extra_strings[] = {
	{ 0xEF10, "Campaign" },
	{ 0xEF14, "Off" },
	{ 0xEF15, "On" },
	{ 0xEF9A, "Replay Lab" },
	{ 0xEF9B, "There is no Replay Lab recording yet. Every flight you fly is recorded; fly a mission and it will be listed here." },
};
static unsigned bob_override_id = 0;
static char bob_override_text[512];
extern "C" void bob_string_override(unsigned id, const char* text)
{
	if (!text) { bob_override_id = 0; return; }
	snprintf(bob_override_text, sizeof bob_override_text, "%s", text);
	bob_override_id = id;
}
static char bob_cp1252_ascii(unsigned wc){
	switch (wc) {
	case 0x2018: case 0x2019: case 0x201A: case 0x2032: return '\'';
	case 0x201C: case 0x201D: case 0x201E: case 0x2033: return '"';
	case 0x2010: case 0x2011: case 0x2012: case 0x2013: case 0x2014: case 0x2015: case 0x2212: return '-';
	case 0x2026: return '.';
	case 0x2022: return '*';
	}
	return '?';
}
extern "C" int bob_load_string(HMODULE_T h, unsigned id, char* buf, int maxlen){
	if (buf && maxlen>0) buf[0]=0;
	if (bob_override_id && id == bob_override_id && buf && maxlen > 0) {
		int n = (int)strlen(bob_override_text); if (n >= maxlen) n = maxlen - 1;
		memcpy(buf, bob_override_text, n); buf[n] = 0; return n;
	}
	if (buf && maxlen>0 && id >= 0xEF00 && id <= 0xEFFF) {
		for (unsigned k = 0; k < sizeof(bob_extra_strings)/sizeof(bob_extra_strings[0]); k++)
			if (bob_extra_strings[k].id == id) {
				int n = (int)strlen(bob_extra_strings[k].s); if (n >= maxlen) n = maxlen - 1;
				memcpy(buf, bob_extra_strings[k].s, n); buf[n] = 0; return n;
			}
		return 0;
	}
	BobResModule* m = h ? (BobResModule*)h : g_resModule;
	if (!m || !buf || maxlen<=0) return 0;
	uint32_t size=0;
	const uint8_t* p = res_get(m, 6 , (id>>4)+1, &size);
	if (!p) return 0;
	const uint8_t* end = p + size;
	unsigned idx = id & 15;
	for (unsigned k=0;k<idx;k++){
		if (p+2 > end) return 0;
		uint16_t n = rd16(p); p += 2 + (size_t)n*2;
	}
	if (p+2 > end) return 0;
	uint16_t n = rd16(p); p += 2;
	int o=0;
	for (uint16_t i=0;i<n && o<maxlen-1; i++){
		if (p+2 > end) break;
		uint16_t wc = rd16(p); p += 2;
		buf[o++] = (wc < 256) ? (char)wc : bob_cp1252_ascii(wc);
	}
	buf[o]=0;
	return o;
}

extern "C" const void* bob_res_get(HMODULE_T h, unsigned type, unsigned id, unsigned* outSize){
	BobResModule* m = h ? (BobResModule*)h : g_resModule;
	uint32_t sz=0; const uint8_t* p = res_get(m, type, id, &sz);
	if (outSize) *outSize = sz;
	return p;
}

static int res_enum_ids(BobResModule* m, uint32_t dirOff,
                        int (*cb)(void* ctx, uint32_t id, uint32_t off, int isDir), void* ctx){
	const uint8_t* dir = m->buf + m->resBaseOff + dirOff;
	uint16_t nNamed = rd16(dir+12), nId = rd16(dir+14);
	const uint8_t* e = dir + 16 + (size_t)nNamed*8;
	int n = 0;
	for (int i=0;i<nId;i++,e+=8){
		uint32_t nameId = rd32(e);
		if (nameId & 0x80000000) continue;
		uint32_t off = rd32(e+4);
		if (!cb(ctx, nameId, off & 0x7fffffff, (off & 0x80000000)?1:0)) return n;
		n++;
	}
	return n;
}
static const uint8_t* res_leaf(BobResModule* m, uint32_t nameDirOff, uint32_t* outSize){
	uint32_t off; int isDir;
	if (!res_first_child(m, nameDirOff, &off, &isDir) || isDir) return NULL;
	const uint8_t* leaf = m->buf + m->resBaseOff + off;
	uint32_t dataRva = rd32(leaf), sz = rd32(leaf+4);
	uint32_t doff = rva2off(m, dataRva);
	if (!doff || doff + sz > m->size) return NULL;
	if (outSize) *outSize = sz;
	return m->buf + doff;
}

static int sz_or_ord(const uint8_t* b, uint32_t n, uint32_t o, char* out, int outsz){
	if (out && outsz>0) out[0]=0;
	if (o+2 > n) return -1;
	uint16_t w = rd16(b+o);
	if (w == 0x0000) return (int)(o+2);
	if (w == 0xFFFF){
		if (o+4 > n) return -1;
		if (out) snprintf(out, outsz, "#%u", rd16(b+o+2));
		return (int)(o+4);
	}
	int k = 0;
	while (o+2 <= n){
		uint16_t c = rd16(b+o); o += 2;
		if (c == 0) return (int)o;
		if (out && k < outsz-1) out[k++] = (c < 256) ? (char)c : '?';
		if (out) out[k] = 0;
	}
	return -1;
}

struct DlgEnumCtx {
	BobResModule* m;
	void (*itemcb)(void* ctx, int dlgId, int ctrlId, int x, int y, int w, int h, const char* cls);
	void* ctx;
	int count;
};

static int dlg_enum_one(void* vc, uint32_t dlgId, uint32_t off, int isDir){
	DlgEnumCtx* c = (DlgEnumCtx*)vc;
	if (!isDir) return 1;
	uint32_t n=0; const uint8_t* b = res_leaf(c->m, off, &n);
	if (!b || n < 18) return 1;
	int ex = (rd16(b) == 1 && rd16(b+2) == 0xFFFF);
	uint32_t style, o; uint16_t cdit;
	if (ex){ style = rd32(b+12); cdit = rd16(b+16); o = 26; }
	else   { style = rd32(b);    cdit = rd16(b+8);  o = 18; }
	char tmp[128];
	int r = sz_or_ord(b, n, o, NULL, 0); if (r < 0) return 1; o = r;
	r = sz_or_ord(b, n, o, NULL, 0);     if (r < 0) return 1; o = r;
	r = sz_or_ord(b, n, o, NULL, 0);     if (r < 0) return 1; o = r;
	if (style & 0x40){
		o += 2;
		if (ex) o += 4;
		r = sz_or_ord(b, n, o, NULL, 0); if (r < 0) return 1; o = r;
	}
	for (uint16_t i=0;i<cdit;i++){
		o = (o+3) & ~3u;
		int32_t x,y,w,h; uint32_t cid;
		if (ex){
			if (o+24 > n) return 1;
			x=(int16_t)rd16(b+o+12); y=(int16_t)rd16(b+o+14);
			w=(int16_t)rd16(b+o+16); h=(int16_t)rd16(b+o+18);
			cid = rd32(b+o+20); o += 24;
		} else {
			if (o+18 > n) return 1;
			x=(int16_t)rd16(b+o+8);  y=(int16_t)rd16(b+o+10);
			w=(int16_t)rd16(b+o+12); h=(int16_t)rd16(b+o+14);
			cid = rd16(b+o+16); o += 18;
		}
		r = sz_or_ord(b, n, o, tmp, sizeof tmp); if (r < 0) return 1; o = r;
		c->itemcb(c->ctx, (int)dlgId, (int)cid, x, y, w, h, tmp);
		c->count++;
		r = sz_or_ord(b, n, o, NULL, 0);         if (r < 0) return 1; o = r;
		if (o+2 > n) return 1;
		{ uint16_t cx = rd16(b+o); o += cx ? (ex ? 2u+cx : (uint32_t)cx) : 2u; }
	}
	return 1;
}

extern "C" int bob_res_enum_dialog_items(
		void (*itemcb)(void* ctx, int dlgId, int ctrlId, int x, int y, int w, int h, const char* cls),
		void* ctx){
	BobResModule* m = g_resModule;
	if (!m) return 0;
	uint32_t off; int isDir;
	if (!res_find_entry(m, 0, 5 , &off, &isDir) || !isDir) return 0;
	DlgEnumCtx c = { m, itemcb, ctx, 0 };
	res_enum_ids(m, off, dlg_enum_one, &c);
	return c.count;
}

struct InitEnumCtx {
	BobResModule* m;
	void (*initcb)(void* ctx, int dlgId, int ctrlId, const unsigned char* data, int len);
	void* ctx;
	int count;
};
static int init_enum_one(void* vc, uint32_t dlgId, uint32_t off, int isDir){
	InitEnumCtx* c = (InitEnumCtx*)vc;
	if (!isDir) return 1;
	uint32_t n=0; const uint8_t* b = res_leaf(c->m, off, &n);
	if (!b) return 1;
	uint32_t o = 0;
	while (o+8 <= n){
		uint16_t cid = rd16(b+o);
		if (cid == 0) break;
		uint32_t len = rd32(b+o+4);
		if (o+8+len > n) break;
		c->initcb(c->ctx, (int)dlgId, (int)cid, b+o+8, (int)len);
		c->count++;
		o += 8 + len;
	}
	return 1;
}
extern "C" int bob_res_enum_dlginit(
		void (*initcb)(void* ctx, int dlgId, int ctrlId, const unsigned char* data, int len),
		void* ctx){
	BobResModule* m = g_resModule;
	if (!m) return 0;
	uint32_t off; int isDir;
	if (!res_find_entry(m, 0, 240 , &off, &isDir) || !isDir) return 0;
	InitEnumCtx c = { m, initcb, ctx, 0 };
	res_enum_ids(m, off, init_enum_one, &c);
	return c.count;
}

#endif
