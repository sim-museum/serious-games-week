// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <cstdio>

extern "C" unsigned* bob_gdi_dc_bits(int* w, int* h);

namespace {
struct BobBmp { int w, h; uint32_t* pix; };
void* g_lastDib = nullptr;
int   g_mapPaintActive = 0;

#pragma pack(push,1)
struct DibHdr { uint32_t biSize; int32_t biWidth; int32_t biHeight; uint16_t biPlanes;
                uint16_t biBitCount; uint32_t biCompression; uint32_t biSizeImage;
                int32_t biXPPM, biYPPM; uint32_t biClrUsed, biClrImportant; };
#pragma pack(pop)
}

extern "C" {

void* bob_bmp_create(int w, int h) {
    if (w <= 0 || h <= 0 || w > 8192 || h > 8192) return nullptr;
    BobBmp* b = (BobBmp*)calloc(1, sizeof(BobBmp));
    if (!b) return nullptr;
    b->w = w; b->h = h;
    b->pix = (uint32_t*)calloc((size_t)w * h, 4);
    if (!b->pix) { free(b); return nullptr; }
    return b;
}

void bob_bmp_free(void* h) { if (!h) return; BobBmp* b = (BobBmp*)h; free(b->pix); free(b); }

uint32_t* bob_bmp_pixels(void* h, int* w, int* ph) {
    if (!h) return nullptr; BobBmp* b = (BobBmp*)h;
    if (w) *w = b->w; if (ph) *ph = b->h; return b->pix;
}

void bob_bmp_dims(void* h, int* w, int* ph) {
    BobBmp* b = (BobBmp*)h; if (w) *w = b ? b->w : 0; if (ph) *ph = b ? b->h : 0;
}

void* bob_dib_decode(const void* info, const void* bits) {
    if (!info || !bits) return nullptr;
    const DibHdr* h = (const DibHdr*)info;
    int w = h->biWidth, hh = h->biHeight;
    bool topDown = hh < 0; if (hh < 0) hh = -hh;
    if (w <= 0 || hh <= 0 || w > 8192 || hh > 8192) return nullptr;
    if (h->biCompression != 0) return nullptr;
    int bpp = h->biBitCount;
    BobBmp* b = (BobBmp*)bob_bmp_create(w, hh);
    if (!b) return nullptr;

    const uint8_t* pal = (const uint8_t*)info + (h->biSize ? h->biSize : 40);
    const uint8_t* src = (const uint8_t*)bits;
    int srcRowBytes = ((w * bpp + 31) / 32) * 4;

    for (int row = 0; row < hh; row++) {
        int srow = topDown ? row : (hh - 1 - row);
        const uint8_t* sr = src + (size_t)srow * srcRowBytes;
        uint32_t* dr = b->pix + (size_t)row * w;
        for (int x = 0; x < w; x++) {
            uint32_t rgb;
            if (bpp == 8) {
                const uint8_t* q = pal + (size_t)sr[x] * 4;
                rgb = ((uint32_t)q[2] << 16) | ((uint32_t)q[1] << 8) | q[0];
            } else if (bpp == 24) {
                const uint8_t* q = sr + (size_t)x * 3;
                rgb = ((uint32_t)q[2] << 16) | ((uint32_t)q[1] << 8) | q[0];
            } else if (bpp == 32) {
                const uint8_t* q = sr + (size_t)x * 4;
                rgb = ((uint32_t)q[2] << 16) | ((uint32_t)q[1] << 8) | q[0];
            } else if (bpp == 4) {
                uint8_t idx = (x & 1) ? (sr[x >> 1] & 0x0f) : (sr[x >> 1] >> 4);
                const uint8_t* q = pal + (size_t)idx * 4;
                rgb = ((uint32_t)q[2] << 16) | ((uint32_t)q[1] << 8) | q[0];
            } else if (bpp == 1) {
                uint8_t idx = (sr[x >> 3] >> (7 - (x & 7))) & 1;
                const uint8_t* q = pal + (size_t)idx * 4;
                rgb = ((uint32_t)q[2] << 16) | ((uint32_t)q[1] << 8) | q[0];
            } else { rgb = 0; }
            dr[x] = rgb;
        }
    }
    g_lastDib = b;
    if (getenv("BOB_TRACE_BLIT")) { static int n=0; if(n++<12)
        fprintf(stderr, "[blit] dib decode %dx%d bpp%d %s -> bmp=%p\n", w, hh, bpp,
                topDown?"top-down":"bottom-up", (void*)b); }
    if (getenv("BOB_DUMP_BLIT")) {
        static int dn=0; char path[64]; snprintf(path,sizeof(path),"/tmp/blit_dib_%d.ppm",dn++);
        FILE* fp=fopen(path,"wb");
        if (fp) { fprintf(fp,"P6\n%d %d\n255\n",w,hh);
            for (int i=0;i<w*hh;i++){ uint32_t p=b->pix[i]; unsigned char rgb[3]={(unsigned char)(p>>16),(unsigned char)(p>>8),(unsigned char)p}; fwrite(rgb,1,3,fp); }
            fclose(fp); fprintf(stderr,"[blit] dumped decoded DIB -> %s\n",path); }
    }
    return b;
}

void bob_blit(int dstScreen, void* dstBmp, int dvpx, int dvpy,
              int dx, int dy, int w, int h,
              int srcScreen, void* srcBmp, int sx, int sy, unsigned long rop) {
    if (w <= 0 || h <= 0) return;
    uint32_t* dpix; int dw, dh;
    if (dstScreen) { int fw, fh; dpix = (uint32_t*)bob_gdi_dc_bits(&fw, &fh); dw = fw; dh = fh; dx += dvpx; dy += dvpy; }
    else { BobBmp* b = (BobBmp*)dstBmp; if (!b) return; dpix = b->pix; dw = b->w; dh = b->h; }
    if (!dpix) return;

    uint32_t* spix = nullptr; int sw = 0, sh = 0;
    if (srcScreen) { int fw, fh; spix = (uint32_t*)bob_gdi_dc_bits(&fw, &fh); sw = fw; sh = fh; }
    else if (srcBmp) { BobBmp* b = (BobBmp*)srcBmp; spix = b->pix; sw = b->w; sh = b->h; }

    for (int row = 0; row < h; row++) {
        int ty = dy + row; if (ty < 0 || ty >= dh) continue;
        int syy = sy + row;
        for (int col = 0; col < w; col++) {
            int tx = dx + col; if (tx < 0 || tx >= dw) continue;
            uint32_t s = 0;
            if (spix) { int sxx = sx + col;
                if (sxx >= 0 && sxx < sw && syy >= 0 && syy < sh) s = spix[(size_t)syy * sw + sxx]; }
            uint32_t* d = &dpix[(size_t)ty * dw + tx];
            switch (rop) {
                case 0x00CC0020: *d = s; break;
                case 0x008800C6: *d &= s; break;
                case 0x00EE0086: *d |= s; break;
                case 0x00660046: *d ^= s; break;
                case 0x00000042: *d = 0; break;
                case 0x00FF0062: *d = 0xFFFFFF; break;
                default: *d = s; break;
            }
        }
    }
}

void bob_stretchblit(int dstScreen, void* dstBmp, int dvpx, int dvpy,
                     int dx, int dy, int dwd, int dhd,
                     int srcScreen, void* srcBmp, int sx, int sy, int sws, int shs, unsigned long rop) {
    if (dwd <= 0 || dhd <= 0 || sws <= 0 || shs <= 0) return;
    uint32_t* dpix; int dw, dh;
    if (dstScreen) { int fw, fh; dpix = (uint32_t*)bob_gdi_dc_bits(&fw, &fh); dw = fw; dh = fh; dx += dvpx; dy += dvpy; }
    else { BobBmp* b = (BobBmp*)dstBmp; if (!b) return; dpix = b->pix; dw = b->w; dh = b->h; }
    if (!dpix) return;
    uint32_t* spix = nullptr; int sw = 0, sh = 0;
    if (srcScreen) { int fw, fh; spix = (uint32_t*)bob_gdi_dc_bits(&fw, &fh); sw = fw; sh = fh; }
    else if (srcBmp) { BobBmp* b = (BobBmp*)srcBmp; spix = b->pix; sw = b->w; sh = b->h; }
    if (!spix) return;
    for (int row = 0; row < dhd; row++) {
        int ty = dy + row; if (ty < 0 || ty >= dh) continue;
        int syy = sy + (int)((int64_t)row * shs / dhd);
        for (int col = 0; col < dwd; col++) {
            int tx = dx + col; if (tx < 0 || tx >= dw) continue;
            int sxx = sx + (int)((int64_t)col * sws / dwd);
            uint32_t s = (sxx >= 0 && sxx < sw && syy >= 0 && syy < sh) ? spix[(size_t)syy * sw + sxx] : 0;
            uint32_t* d = &dpix[(size_t)ty * dw + tx];
            if (rop == 0x008800C6) *d &= s; else if (rop == 0x00EE0086) *d |= s; else *d = s;
        }
    }
}

void bob_map_paint_begin(void) { g_mapPaintActive = 1; }
void bob_map_paint_end(void)   { g_mapPaintActive = 0; }

int bob_stretchdibits(int xd, int yd, int wd, int hd, int xs, int ys, int ws, int hs,
                      const void* bits, const void* info, unsigned long rop) {
    if (!g_mapPaintActive || !bits || !info) return 0;
    void* tmp = bob_dib_decode(info, bits);
    if (!tmp) return 0;
    bob_stretchblit( 1, NULL, 0, 0, xd, yd, wd, hd,
                    0, tmp, xs, ys, ws, hs, rop);
    bob_bmp_free(tmp);
    return hd;
}

void bob_gdi_fillrect(int x, int y, int w, int h, unsigned long rgb) {
    if (!g_mapPaintActive) return;
    int fw, fh; uint32_t* fb = (uint32_t*)bob_gdi_dc_bits(&fw, &fh); if (!fb) return;
    for (int row = 0; row < h; row++) { int ty = y + row; if (ty < 0 || ty >= fh) continue;
        for (int col = 0; col < w; col++) { int tx = x + col; if (tx < 0 || tx >= fw) continue;
            fb[(size_t)ty * fw + tx] = (uint32_t)rgb; } }
}

void bob_blit_selftest(void) {
    if (!g_lastDib) return;
    bob_blit( 1, NULL, 0, 0, 8, 8, 256, 192,
             0, g_lastDib, 0, 0, 0x00CC0020 );
}

}
