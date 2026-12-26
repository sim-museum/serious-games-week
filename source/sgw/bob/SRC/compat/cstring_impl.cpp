// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#define BOB_LINUX 1
#include "DOSDEFS.H"
#include "CSTRING.H"
#include <cstring>
#include <cstdlib>
#include <cstdio>
#include <cstdarg>
#include <cctype>
#include <cstdint>
#include <cstddef>
#include <string>
#include <vector>
#include <pthread.h>
#include <unistd.h>
#include <fcntl.h>

static struct { CStringData d; char z[8]; } rgInitData = { { -1, 0, 0 }, { 0 } };
static char* afxPchNil = (char*)(((unsigned char*)&rgInitData) + sizeof(CStringData));

const CString& AFXAPI AfxGetEmptyString()
{
	return *reinterpret_cast<const CString*>(&afxPchNil);
}

void CString::AllocBuffer(int nLen)
{
	if (nLen == 0)
		Init();
	else
	{
		CStringData* pData = (CStringData*)malloc(sizeof(CStringData) + (nLen + 1) * sizeof(TCHAR));
		pData->nRefs = 1;
		pData->data()[nLen] = '\0';
		pData->nDataLength = nLen;
		pData->nAllocLength = nLen;
		m_pchData = pData->data();
	}
}

void CString::Release()
{
	if (GetData()->nRefs >= 0)
	{
		if (--GetData()->nRefs <= 0)
			free(GetData());
		Init();
	}
}

void PASCAL CString::Release(CStringData* pData)
{
	if (pData->nRefs >= 0)
		if (--pData->nRefs <= 0)
			free(pData);
}

void CString::Empty()
{
	if (GetData()->nDataLength == 0)
		return;
	if (GetData()->nRefs >= 0)
		Release();
	else
		*this = "";
}

void CString::CopyBeforeWrite()
{
	if (GetData()->nRefs > 1)
	{
		CStringData* pData = GetData();
		Release();
		AllocBuffer(pData->nDataLength);
		memcpy(m_pchData, pData->data(), (pData->nDataLength + 1) * sizeof(TCHAR));
	}
}

void CString::AllocBeforeWrite(int nLen)
{
	if (GetData()->nRefs > 1 || nLen > GetData()->nAllocLength)
	{
		Release();
		AllocBuffer(nLen);
	}
}

void CString::AllocCopy(CString& dest, int nCopyLen, int nCopyIndex, int nExtraLen) const
{
	int nNewLen = nCopyLen + nExtraLen;
	if (nNewLen == 0)
		dest.Init();
	else
	{
		dest.AllocBuffer(nNewLen);
		memcpy(dest.m_pchData, m_pchData + nCopyIndex, nCopyLen * sizeof(TCHAR));
	}
}

void CString::AssignCopy(int nSrcLen, LPCTSTR lpszSrcData)
{
	AllocBeforeWrite(nSrcLen);
	memcpy(m_pchData, lpszSrcData, nSrcLen * sizeof(TCHAR));
	GetData()->nDataLength = nSrcLen;
	m_pchData[nSrcLen] = '\0';
}

void CString::ConcatCopy(int nSrc1Len, LPCTSTR lpszSrc1Data, int nSrc2Len, LPCTSTR lpszSrc2Data)
{
	int nNewLen = nSrc1Len + nSrc2Len;
	if (nNewLen != 0)
	{
		AllocBuffer(nNewLen);
		memcpy(m_pchData, lpszSrc1Data, nSrc1Len * sizeof(TCHAR));
		memcpy(m_pchData + nSrc1Len, lpszSrc2Data, nSrc2Len * sizeof(TCHAR));
	}
}

void CString::ConcatInPlace(int nSrcLen, LPCTSTR lpszSrcData)
{
	if (nSrcLen == 0)
		return;
	if (GetData()->nRefs > 1 || GetData()->nDataLength + nSrcLen > GetData()->nAllocLength)
	{
		CStringData* pOldData = GetData();
		ConcatCopy(GetData()->nDataLength, m_pchData, nSrcLen, lpszSrcData);
		CString::Release(pOldData);
	}
	else
	{
		memcpy(m_pchData + GetData()->nDataLength, lpszSrcData, nSrcLen * sizeof(TCHAR));
		GetData()->nDataLength += nSrcLen;
		m_pchData[GetData()->nDataLength] = '\0';
	}
}

CString::CString()
{
	Init();
}

CString::CString(const CString& stringSrc)
{
	if (stringSrc.GetData()->nRefs >= 0)
	{
		m_pchData = stringSrc.m_pchData;
		GetData()->nRefs++;
	}
	else
	{
		Init();
		*this = stringSrc.m_pchData;
	}
}

CString::CString(TCHAR ch, int nLength)
{
	Init();
	if (nLength >= 1)
	{
		AllocBuffer(nLength);
		memset(m_pchData, ch, nLength);
	}
}

CString::CString(LPCSTR lpsz)
{
	Init();
	int nLen = SafeStrlen(lpsz);
	if (nLen != 0)
	{
		AllocBuffer(nLen);
		memcpy(m_pchData, lpsz, nLen * sizeof(TCHAR));
	}
}

CString::CString(LPCTSTR lpch, int nLength)
{
	Init();
	if (nLength != 0)
	{
		AllocBuffer(nLength);
		memcpy(m_pchData, lpch, nLength * sizeof(TCHAR));
	}
}

CString::~CString()
{
	if (GetData() != (CStringData*)&rgInitData)
		if (--GetData()->nRefs <= 0)
			free(GetData());
}

const CString& CString::operator=(const CString& stringSrc)
{
	if (m_pchData != stringSrc.m_pchData)
	{
		if ((GetData()->nRefs < 0 && GetData() != (CStringData*)&rgInitData) ||
			stringSrc.GetData()->nRefs < 0)
		{
			AssignCopy(stringSrc.GetData()->nDataLength, stringSrc.m_pchData);
		}
		else
		{
			Release();
			m_pchData = stringSrc.m_pchData;
			GetData()->nRefs++;
		}
	}
	return *this;
}

const CString& CString::operator=(LPCSTR lpsz)
{
	AssignCopy(SafeStrlen(lpsz), lpsz);
	return *this;
}

const CString& CString::operator+=(LPCTSTR lpsz)
{
	ConcatInPlace(SafeStrlen(lpsz), lpsz);
	return *this;
}

const CString& CString::operator+=(const CString& string)
{
	ConcatInPlace(string.GetData()->nDataLength, string.m_pchData);
	return *this;
}

const CString& CString::operator+=(TCHAR ch)
{
	ConcatInPlace(1, &ch);
	return *this;
}

CString AFXAPI operator+(const CString& string1, const CString& string2)
{
	CString s;
	s.ConcatCopy(string1.GetData()->nDataLength, string1.m_pchData,
				 string2.GetData()->nDataLength, string2.m_pchData);
	return s;
}

CString AFXAPI operator+(const CString& string, LPCTSTR lpsz)
{
	CString s;
	s.ConcatCopy(string.GetData()->nDataLength, string.m_pchData,
				 CString::SafeStrlen(lpsz), lpsz);
	return s;
}

CString AFXAPI operator+(LPCTSTR lpsz, const CString& string)
{
	CString s;
	s.ConcatCopy(CString::SafeStrlen(lpsz), lpsz,
				 string.GetData()->nDataLength, string.m_pchData);
	return s;
}

CString AFXAPI operator+(const CString& string, TCHAR ch)
{
	CString s;
	s.ConcatCopy(string.GetData()->nDataLength, string.m_pchData, 1, &ch);
	return s;
}

CString AFXAPI operator+(TCHAR ch, const CString& string)
{
	CString s;
	s.ConcatCopy(1, &ch, string.GetData()->nDataLength, string.m_pchData);
	return s;
}

int CString::Find(TCHAR ch) const
{
	LPTSTR lpsz = (LPTSTR)strchr(m_pchData, ch);
	return (lpsz == NULL) ? -1 : (int)(lpsz - m_pchData);
}

int CString::Find(LPCTSTR lpszSub) const
{
	LPTSTR lpsz = (LPTSTR)strstr(m_pchData, lpszSub);
	return (lpsz == NULL) ? -1 : (int)(lpsz - m_pchData);
}

int CString::ReverseFind(TCHAR ch) const
{
	LPTSTR lpsz = (LPTSTR)strrchr(m_pchData, ch);
	return (lpsz == NULL) ? -1 : (int)(lpsz - m_pchData);
}

CString CString::Mid(int nFirst, int nCount) const
{
	if (nFirst < 0) nFirst = 0;
	if (nCount < 0) nCount = 0;
	int nLen = GetData()->nDataLength;
	if (nFirst + nCount > nLen) nCount = nLen - nFirst;
	if (nFirst > nLen) nCount = 0;
	CString dest;
	AllocCopy(dest, nCount, nFirst, 0);
	return dest;
}

CString CString::Mid(int nFirst) const
{
	return Mid(nFirst, GetData()->nDataLength - nFirst);
}

CString CString::Left(int nCount) const
{
	if (nCount < 0) nCount = 0;
	if (nCount > GetData()->nDataLength) nCount = GetData()->nDataLength;
	CString dest;
	AllocCopy(dest, nCount, 0, 0);
	return dest;
}

CString CString::Right(int nCount) const
{
	if (nCount < 0) nCount = 0;
	int nLen = GetData()->nDataLength;
	if (nCount > nLen) nCount = nLen;
	CString dest;
	AllocCopy(dest, nCount, nLen - nCount, 0);
	return dest;
}

void CString::TrimRight()
{
	CopyBeforeWrite();
	LPTSTR lpsz = m_pchData;
	LPTSTR lpszLast = NULL;
	while (*lpsz != '\0')
	{
		if (isspace((unsigned char)*lpsz))
		{ if (lpszLast == NULL) lpszLast = lpsz; }
		else lpszLast = NULL;
		lpsz++;
	}
	if (lpszLast != NULL)
	{
		*lpszLast = '\0';
		GetData()->nDataLength = (int)(lpszLast - m_pchData);
	}
}

void CString::TrimLeft()
{
	CopyBeforeWrite();
	LPCTSTR lpsz = m_pchData;
	while (isspace((unsigned char)*lpsz)) lpsz++;
	if (lpsz != m_pchData)
	{
		int nDataLength = GetData()->nDataLength - (int)(lpsz - m_pchData);
		memmove(m_pchData, lpsz, (nDataLength + 1) * sizeof(TCHAR));
		GetData()->nDataLength = nDataLength;
	}
}

LPTSTR CString::GetBuffer(int nMinBufLength)
{
	if (GetData()->nRefs > 1 || nMinBufLength > GetData()->nAllocLength)
	{
		CStringData* pOldData = GetData();
		int nOldLen = GetData()->nDataLength;
		if (nMinBufLength < nOldLen) nMinBufLength = nOldLen;
		AllocBuffer(nMinBufLength);
		memcpy(m_pchData, pOldData->data(), (nOldLen + 1) * sizeof(TCHAR));
		GetData()->nDataLength = nOldLen;
		CString::Release(pOldData);
	}
	return m_pchData;
}

void CString::ReleaseBuffer(int nNewLength)
{
	CopyBeforeWrite();
	if (nNewLength == -1)
		nNewLength = (int)strlen(m_pchData);
	GetData()->nDataLength = nNewLength;
	m_pchData[nNewLength] = '\0';
}

namespace {
	struct MapRange { uintptr_t lo, hi; };
	static std::vector<MapRange> g_maps;
	static int           g_nmaps = 0;
	static pthread_mutex_t g_mapsLock = PTHREAD_MUTEX_INITIALIZER;

	static void reload_maps_locked() {
		g_nmaps = 0; g_maps.clear();
		int fd = open("/proc/self/maps", O_RDONLY);
		if (fd < 0) return;
		std::string acc; char buf[8192]; ssize_t n;
		while ((n = read(fd, buf, sizeof buf)) > 0) acc.append(buf, (size_t)n);
		close(fd);
		size_t pos = 0;
		static int cap = -1;
		if (cap < 0) cap = getenv("BOB_CSFMT_CAP") ? atoi(getenv("BOB_CSFMT_CAP")) : 0;
		while (pos < acc.size() && (cap <= 0 || g_nmaps < cap)) {
			size_t eol = acc.find('\n', pos); if (eol == std::string::npos) eol = acc.size();
			unsigned long lo = 0, hi = 0; char perms[8] = {0};
			if (sscanf(acc.c_str() + pos, "%lx-%lx %4s", &lo, &hi, perms) == 3 && perms[0] == 'r')
				{ MapRange r; r.lo = lo; r.hi = hi; g_maps.push_back(r); g_nmaps++; }
			pos = eol + 1;
		}
	}
	static bool in_maps(uintptr_t a, uintptr_t b) {
		for (int i = 0; i < g_nmaps; i++) if (a >= g_maps[i].lo && b <= g_maps[i].hi) return true;
		return false;
	}
	static bool addr_readable(const void* p, size_t len) {
		if (!p) return false;
		uintptr_t a = (uintptr_t)p, b = a + len;
		if (b < a) return false;
		pthread_mutex_lock(&g_mapsLock);
		if (g_nmaps == 0) reload_maps_locked();
		bool ok = in_maps(a, b);
		if (!ok) { reload_maps_locked(); ok = in_maps(a, b); }
		pthread_mutex_unlock(&g_mapsLock);
		return ok;
	}
	__attribute__((no_sanitize_address))
	static const char* resolve_str_arg(void* a) {
		if (!a) return (const char*)a;
		if (!addr_readable(a, sizeof(void*))) {
			static int told = 0;
			if (told < 20 && getenv("BOB_TRACE_CSFMT")) { told++;
				fprintf(stderr, "[csfmt] reject(arg unreadable) a=%p maps=%d\n", a, g_nmaps); }
			return (const char*)a;
		}
		char* m = *(char**)a;
		if (m && addr_readable((const char*)m - sizeof(CStringData), sizeof(CStringData) + 1)) {
			CStringData* d = ((CStringData*)m) - 1;
			int dl = d->nDataLength, al = d->nAllocLength; long r = d->nRefs;
			if (dl >= 0 && al >= dl && al < (1 << 22) && (r > 0 || r == -1)
			    && addr_readable(m, (size_t)dl + 1) && m[dl] == '\0')
				return m;
		}
		return (const char*)a;
	}
	static bool format_has_s(const char* f) {
		for (; *f; f++) if (f[0] == '%') { if (f[1] == '%') f++; else { for (const char* g=f+1; *g; g++)
			if (*g=='s'){return true;} else if (strchr("diouxXeEfFgGaAcpn",*g)) break; } }
		return false;
	}
}

void CString::FormatV(LPCTSTR lpszFormat, va_list argList)
{
	if (!lpszFormat) { Empty(); return; }
	if (!format_has_s(lpszFormat)) {
		va_list argCopy; va_copy(argCopy, argList);
		int nLen = vsnprintf(NULL, 0, lpszFormat, argCopy);
		va_end(argCopy);
		if (nLen < 0) nLen = 0;
		LPTSTR p = GetBuffer(nLen + 1);
		vsnprintf(p, nLen + 1, lpszFormat, argList);
		ReleaseBuffer(nLen);
		return;
	}
	std::string out; char spec[80], tmp[1024];
	for (const char* f = lpszFormat; *f; ) {
		if (*f != '%') { out.push_back(*f++); continue; }
		const char* start = f++;
		if (*f == '%') { out.push_back('%'); f++; continue; }
		while (*f && strchr("-+ #0", *f)) f++;
		bool sw = false, sp = false;
		if (*f == '*') { sw = true; f++; } else while (isdigit((unsigned char)*f)) f++;
		if (*f == '.') { f++; if (*f == '*') { sp = true; f++; } else while (isdigit((unsigned char)*f)) f++; }
		int len = 0;
		if (*f=='l') { f++; if (*f=='l'){len=2;f++;} else len=1; }
		else if (*f=='h') { f++; if (*f=='h') f++; }
		else if (*f=='L') { len=5; f++; }
		else if (*f=='z') { len=6; f++; }
		else if (*f=='j') { len=7; f++; }
		else if (*f=='t') { len=8; f++; }
		char conv = *f ? *f++ : 0;
		int sl = (int)(f - start); if (sl >= (int)sizeof(spec)) sl = sizeof(spec) - 1;
		memcpy(spec, start, sl); spec[sl] = 0;
		int wa = sw ? va_arg(argList, int) : 0;
		int pa = sp ? va_arg(argList, int) : 0;
		tmp[0] = 0;
		#define EMIT(VAL) do { \
			if (sw && sp)   snprintf(tmp,sizeof tmp, spec, wa, pa, (VAL)); \
			else if (sw)    snprintf(tmp,sizeof tmp, spec, wa, (VAL)); \
			else if (sp)    snprintf(tmp,sizeof tmp, spec, pa, (VAL)); \
			else            snprintf(tmp,sizeof tmp, spec, (VAL)); } while (0)
		bool emitted = true;
		switch (conv) {
			case 's': { const char* s = resolve_str_arg(va_arg(argList, void*)); if (!s) s = "(null)"; EMIT(s); break; }
			case 'd': case 'i':
				if (len==2) EMIT(va_arg(argList,long long)); else if (len==1) EMIT(va_arg(argList,long));
				else if (len==6) EMIT(va_arg(argList,size_t)); else if (len==7) EMIT(va_arg(argList,intmax_t));
				else if (len==8) EMIT(va_arg(argList,ptrdiff_t)); else EMIT(va_arg(argList,int)); break;
			case 'u': case 'o': case 'x': case 'X':
				if (len==2) EMIT(va_arg(argList,unsigned long long)); else if (len==1) EMIT(va_arg(argList,unsigned long));
				else if (len==6) EMIT(va_arg(argList,size_t)); else EMIT(va_arg(argList,unsigned int)); break;
			case 'c': EMIT(va_arg(argList,int)); break;
			case 'f': case 'F': case 'e': case 'E': case 'g': case 'G': case 'a': case 'A':
				if (len==5) EMIT(va_arg(argList,long double)); else EMIT(va_arg(argList,double)); break;
			case 'p': EMIT(va_arg(argList,void*)); break;
			default: out += spec; emitted = false; break;
		}
		#undef EMIT
		if (emitted) out += tmp;
	}
	int nLen = (int)out.size();
	LPTSTR p = GetBuffer(nLen + 1);
	memcpy(p, out.data(), nLen); p[nLen] = 0;
	ReleaseBuffer(nLen);
}

void AFX_CDECL CString::Format(LPCTSTR lpszFormat, ...)
{
	va_list argList;
	va_start(argList, lpszFormat);
	FormatV(lpszFormat, argList);
	va_end(argList);
}

extern "C" void* bob_GetResourceHandle(void);
extern "C" int   bob_load_string(void* h, unsigned id, char* buf, int maxlen);
BOOL CString::LoadString(UINT nID)
{
	char tmp[4096];
	int n = bob_load_string(bob_GetResourceHandle(), nID, tmp, (int)sizeof(tmp));
	if (n > 0) { *this = tmp; return TRUE; }
	Empty();
	return FALSE;
}

BSTR CString::AllocSysString() const
{
	const char* s = (const char*)(LPCTSTR)*this;
	int n = s ? (int)strlen(s) : 0;
	wchar_t* b = (wchar_t*)malloc((size_t)(n + 1) * sizeof(wchar_t));
	for (int i = 0; i < n; i++) b[i] = (wchar_t)(unsigned char)s[i];
	b[n] = 0;
	return (BSTR)b;
}
