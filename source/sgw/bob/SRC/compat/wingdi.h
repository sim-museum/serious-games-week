// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()

#ifndef FF_COMPAT_WINGDI_H
#define FF_COMPAT_WINGDI_H

#ifdef FF_LINUX

#include "compat_types.h"

#ifndef RGB
#define RGB(r, g, b) ((COLORREF)(((BYTE)(r)) | ((WORD)((BYTE)(g)) << 8) | ((DWORD)((BYTE)(b)) << 16)))
#endif
#define GetRValue(rgb) ((BYTE)(rgb))
#define GetGValue(rgb) ((BYTE)(((WORD)(rgb)) >> 8))
#define GetBValue(rgb) ((BYTE)((rgb) >> 16))
#define PALETTERGB(r, g, b)   (0x02000000 | RGB(r, g, b))
#define PALETTEINDEX(i)       ((COLORREF)(0x01000000 | (DWORD)(WORD)(i)))

typedef struct tagPALETTEENTRY {
    BYTE peRed;
    BYTE peGreen;
    BYTE peBlue;
    BYTE peFlags;
} PALETTEENTRY, *PPALETTEENTRY, *LPPALETTEENTRY;

#define PC_RESERVED   0x01
#define PC_EXPLICIT   0x02
#define PC_NOCOLLAPSE 0x04

typedef struct tagLOGPALETTE {
    WORD palVersion;
    WORD palNumEntries;
    PALETTEENTRY palPalEntry[1];
} LOGPALETTE, *PLOGPALETTE, *LPLOGPALETTE;

typedef struct tagRGBQUAD {
    BYTE rgbBlue;
    BYTE rgbGreen;
    BYTE rgbRed;
    BYTE rgbReserved;
} RGBQUAD;

typedef struct tagRGBTRIPLE {
    BYTE rgbtBlue;
    BYTE rgbtGreen;
    BYTE rgbtRed;
} RGBTRIPLE;

#pragma pack(push, 2)
typedef struct tagBITMAPFILEHEADER {
    WORD  bfType;
    DWORD bfSize;
    WORD  bfReserved1;
    WORD  bfReserved2;
    DWORD bfOffBits;
} BITMAPFILEHEADER, *PBITMAPFILEHEADER, *LPBITMAPFILEHEADER;
#pragma pack(pop)

typedef struct tagBITMAPINFOHEADER {
    DWORD biSize;
    LONG  biWidth;
    LONG  biHeight;
    WORD  biPlanes;
    WORD  biBitCount;
    DWORD biCompression;
    DWORD biSizeImage;
    LONG  biXPelsPerMeter;
    LONG  biYPelsPerMeter;
    DWORD biClrUsed;
    DWORD biClrImportant;
} BITMAPINFOHEADER, *PBITMAPINFOHEADER, *LPBITMAPINFOHEADER;

typedef struct tagBITMAPINFO {
    BITMAPINFOHEADER bmiHeader;
    RGBQUAD          bmiColors[1];
} BITMAPINFO, *PBITMAPINFO, *LPBITMAPINFO;

typedef struct tagBITMAP {
    LONG   bmType;
    LONG   bmWidth;
    LONG   bmHeight;
    LONG   bmWidthBytes;
    WORD   bmPlanes;
    WORD   bmBitsPixel;
    LPVOID bmBits;
} BITMAP, *PBITMAP, *LPBITMAP;

#define BI_RGB       0
#define BI_RLE8      1
#define BI_RLE4      2
#define BI_BITFIELDS 3

#define DIB_RGB_COLORS 0
#define DIB_PAL_COLORS 1

#define LF_FACESIZE 32

typedef struct tagLOGFONTA {
    LONG lfHeight;
    LONG lfWidth;
    LONG lfEscapement;
    LONG lfOrientation;
    LONG lfWeight;
    BYTE lfItalic;
    BYTE lfUnderline;
    BYTE lfStrikeOut;
    BYTE lfCharSet;
    BYTE lfOutPrecision;
    BYTE lfClipPrecision;
    BYTE lfQuality;
    BYTE lfPitchAndFamily;
    CHAR lfFaceName[LF_FACESIZE];
} LOGFONTA, *PLOGFONTA, *LPLOGFONTA;
typedef LOGFONTA LOGFONT, *PLOGFONT, *LPLOGFONT;

#pragma pack(push,1)
typedef struct tagTEXTMETRICA {
    LONG tmHeight;
    LONG tmAscent;
    LONG tmDescent;
    LONG tmInternalLeading;
    LONG tmExternalLeading;
    LONG tmAveCharWidth;
    LONG tmMaxCharWidth;
    LONG tmWeight;
    LONG tmOverhang;
    LONG tmDigitizedAspectX;
    LONG tmDigitizedAspectY;
    BYTE tmFirstChar;
    BYTE tmLastChar;
    BYTE tmDefaultChar;
    BYTE tmBreakChar;
    BYTE tmItalic;
    BYTE tmUnderlined;
    BYTE tmStruckOut;
    BYTE tmPitchAndFamily;
    BYTE tmCharSet;
} TEXTMETRICA, *PTEXTMETRICA, *LPTEXTMETRICA;
#pragma pack(pop)
typedef TEXTMETRICA TEXTMETRIC, *PTEXTMETRIC, *LPTEXTMETRIC;

#define FW_DONTCARE   0
#define FW_THIN       100
#define FW_EXTRALIGHT 200
#define FW_ULTRALIGHT 200
#define FW_LIGHT      300
#define FW_NORMAL     400
#define FW_REGULAR    400
#define FW_MEDIUM     500
#define FW_SEMIBOLD   600
#define FW_DEMIBOLD   600
#define FW_BOLD       700
#define FW_EXTRABOLD  800
#define FW_ULTRABOLD  800
#define FW_HEAVY      900
#define FW_BLACK      900
#define ANSI_CHARSET      0
#define DEFAULT_CHARSET   1
#define SYMBOL_CHARSET    2
#define SHIFTJIS_CHARSET  128
#define HANGEUL_CHARSET   129
#define HANGUL_CHARSET    129
#define JOHAB_CHARSET     130
#define GB2312_CHARSET    134
#define CHINESEBIG5_CHARSET 136
#define GREEK_CHARSET     161
#define TURKISH_CHARSET   162
#define VIETNAMESE_CHARSET 163
#define HEBREW_CHARSET    177
#define ARABIC_CHARSET    178
#define BALTIC_CHARSET    186
#define RUSSIAN_CHARSET   204
#define THAI_CHARSET      222
#define EASTEUROPE_CHARSET 238
#define OEM_CHARSET       255
#define MAC_CHARSET       77
#define OUT_DEFAULT_PRECIS   0
#define OUT_STRING_PRECIS    1
#define OUT_CHARACTER_PRECIS 2
#define OUT_STROKE_PRECIS    3
#define OUT_TT_PRECIS        4
#define OUT_DEVICE_PRECIS    5
#define OUT_RASTER_PRECIS    6
#define OUT_TT_ONLY_PRECIS   7
#define OUT_OUTLINE_PRECIS   8
#define CLIP_DEFAULT_PRECIS  0
#define CLIP_CHARACTER_PRECIS 1
#define CLIP_STROKE_PRECIS   2
#define CLIP_MASK            0xf
#define CLIP_LH_ANGLES       (1 << 4)
#define CLIP_TT_ALWAYS       (2 << 4)
#define CLIP_DFA_DISABLE     (4 << 4)
#define CLIP_EMBEDDED        (8 << 4)
#define DEFAULT_QUALITY    0
#define DRAFT_QUALITY      1
#define PROOF_QUALITY      2
#define NONANTIALIASED_QUALITY 3
#define ANTIALIASED_QUALITY 4
#define DEFAULT_PITCH 0
#define FIXED_PITCH   1
#define VARIABLE_PITCH 2
#define FF_DONTCARE   (0 << 4)
#define FF_ROMAN      (1 << 4)
#define FF_SWISS      (2 << 4)
#define FF_MODERN     (3 << 4)
#define FF_SCRIPT     (4 << 4)
#define FF_DECORATIVE (5 << 4)

#define TRANSPARENT 1
#define OPAQUE      2
#define TA_LEFT     0
#define TA_RIGHT    2
#define TA_CENTER   6
#define TA_TOP      0
#define TA_BOTTOM   8

#define WHITE_BRUSH   0
#define LTGRAY_BRUSH  1
#define GRAY_BRUSH    2
#define DKGRAY_BRUSH  3
#define BLACK_BRUSH   4
#define NULL_BRUSH    5
#define WHITE_PEN     6
#define BLACK_PEN     7
#define NULL_PEN      8
#define SYSTEM_FONT   13
#define DEFAULT_PALETTE 15

#define SRCCOPY     0x00CC0020
#define SRCPAINT    0x00EE0086
#define SRCAND      0x008800C6
#define SRCINVERT   0x00660046
#define BLACKNESS   0x00000042
#define WHITENESS   0x00FF0062

static inline HDC GetDC(HWND hWnd) { (void)hWnd; return NULL; }
static inline int ReleaseDC(HWND hWnd, HDC hDC) { (void)hWnd; (void)hDC; return 1; }
static inline HDC CreateCompatibleDC(HDC hdc) { (void)hdc; return NULL; }
static inline BOOL DeleteDC(HDC hdc) { (void)hdc; return TRUE; }
static inline HGDIOBJ SelectObject(HDC hdc, HGDIOBJ h) { (void)hdc; (void)h; return NULL; }
static inline BOOL DeleteObject(HGDIOBJ h) { (void)h; return TRUE; }
static inline HGDIOBJ GetStockObject(int i) { (void)i; return NULL; }
static inline COLORREF SetPixel(HDC hdc, int x, int y, COLORREF color) { (void)hdc; (void)x; (void)y; return color; }
static inline COLORREF GetPixel(HDC hdc, int x, int y) { (void)hdc; (void)x; (void)y; return 0; }
static inline BOOL BitBlt(HDC hdc, int x, int y, int cx, int cy, HDC hdcSrc, int x1, int y1, DWORD rop) {
    (void)hdc; (void)x; (void)y; (void)cx; (void)cy; (void)hdcSrc; (void)x1; (void)y1; (void)rop; return TRUE;
}
static inline BOOL StretchBlt(HDC hdcDest, int xDest, int yDest, int wDest, int hDest, HDC hdcSrc, int xSrc, int ySrc, int wSrc, int hSrc, DWORD rop) {
    (void)hdcDest; (void)xDest; (void)yDest; (void)wDest; (void)hDest; (void)hdcSrc; (void)xSrc; (void)ySrc; (void)wSrc; (void)hSrc; (void)rop; return TRUE;
}
static inline HBITMAP CreateCompatibleBitmap(HDC hdc, int cx, int cy) { (void)hdc; (void)cx; (void)cy; return NULL; }
static inline HBITMAP CreateDIBSection(HDC hdc, const BITMAPINFO *pbmi, UINT usage, void **ppvBits, HANDLE hSection, DWORD offset) {
    (void)hdc; (void)pbmi; (void)usage; (void)hSection; (void)offset;
    if (ppvBits) *ppvBits = NULL;
    return NULL;
}
static inline HFONT CreateFontA(int cHeight, int cWidth, int cEscapement, int cOrientation, int cWeight, DWORD bItalic,
                                DWORD bUnderline, DWORD bStrikeOut, DWORD iCharSet, DWORD iOutPrecision, DWORD iClipPrecision,
                                DWORD iQuality, DWORD iPitchAndFamily, LPCSTR pszFaceName) {
    (void)cHeight; (void)cWidth; (void)cEscapement; (void)cOrientation; (void)cWeight; (void)bItalic;
    (void)bUnderline; (void)bStrikeOut; (void)iCharSet; (void)iOutPrecision; (void)iClipPrecision;
    (void)iQuality; (void)iPitchAndFamily; (void)pszFaceName;
    return NULL;
}
#define CreateFont CreateFontA
static inline HFONT CreateFontIndirectA(const LOGFONTA *lplf) { (void)lplf; return NULL; }
#define CreateFontIndirect CreateFontIndirectA
static inline BOOL GetTextMetricsA(HDC hdc, LPTEXTMETRICA lptm) {
    (void)hdc; if (lptm) memset(lptm, 0, sizeof(*lptm)); return FALSE;
}
#define GetTextMetrics GetTextMetricsA
static inline BOOL TextOutA(HDC hdc, int x, int y, LPCSTR lpString, int c) {
    (void)hdc; (void)x; (void)y; (void)lpString; (void)c; return TRUE;
}
#define TextOut TextOutA
static inline COLORREF SetTextColor(HDC hdc, COLORREF color) { (void)hdc; return color; }
static inline COLORREF SetBkColor(HDC hdc, COLORREF color) { (void)hdc; return color; }
static inline int SetBkMode(HDC hdc, int mode) { (void)hdc; (void)mode; return 0; }
static inline BOOL GetTextExtentPoint32A(HDC hdc, LPCSTR lpString, int c, LPSIZE psizl) {
    (void)hdc; (void)lpString;
    if (psizl) { psizl->cx = c * 8; psizl->cy = 16; }
    return TRUE;
}
#define GetTextExtentPoint32 GetTextExtentPoint32A
static inline HPALETTE CreatePalette(const LOGPALETTE *plpal) { (void)plpal; return NULL; }
static inline HBRUSH CreateSolidBrush(COLORREF color) { (void)color; return NULL; }
static inline HPEN CreatePen(int iStyle, int cWidth, COLORREF color) { (void)iStyle; (void)cWidth; (void)color; return NULL; }
static inline BOOL Rectangle(HDC hdc, int left, int top, int right, int bottom) {
    (void)hdc; (void)left; (void)top; (void)right; (void)bottom; return TRUE;
}
static inline BOOL MoveToEx(HDC hdc, int x, int y, LPPOINT lppt) { (void)hdc; (void)x; (void)y; (void)lppt; return TRUE; }
static inline BOOL LineTo(HDC hdc, int x, int y) { (void)hdc; (void)x; (void)y; return TRUE; }
static inline int GetDeviceCaps(HDC hdc, int index) { (void)hdc; (void)index; return 0; }
static inline int GetDIBits(HDC hdc, HBITMAP hbm, UINT start, UINT cLines, LPVOID lpvBits, LPBITMAPINFO lpbmi, UINT usage) {
    (void)hdc; (void)hbm; (void)start; (void)cLines; (void)lpvBits; (void)lpbmi; (void)usage; return 0;
}
static inline int SetDIBits(HDC hdc, HBITMAP hbm, UINT start, UINT cLines, const void *lpBits, const BITMAPINFO *lpbmi, UINT colorUse) {
    (void)hdc; (void)hbm; (void)start; (void)cLines; (void)lpBits; (void)lpbmi; (void)colorUse; return 0;
}

#define HORZRES     8
#define VERTRES     10
#define BITSPIXEL   12
#define PLANES      14
#define RASTERCAPS  38
#define RC_PALETTE  0x0100
#define SIZEPALETTE 104
#define NUMRESERVED 106

#endif
#endif

#pragma pack(pop)
