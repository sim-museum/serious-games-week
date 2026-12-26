#define _XSTR(x)         #x
#define TOSTR(x)        _XSTR(x)
#define __HERE__	__FILE__ "(" TOSTR(__LINE__) "): "
#define	warnmsg(text)	message(__HERE__ "          \t       " text)
#define TODO(msg)		message(__HERE__ "          \tTO DO: " msg)
#ifndef NDEBUG
#ifndef	__BCPLUSPLUS__
#undef new
	void* __cdecl operator new(size_t nSize, const char* lpszFileName, int nLine);
	void __cdecl operator delete(void* p, const char* lpszFileName, int nLine);
	#define DEBUG_NEW new(THIS_FILE, __LINE__)
	#define	DEBUG_NEW_MODE
	#ifndef	THIS_FILE_DEFINED
		#define	THIS_FILE	__FILE__
	#endif
#else
	#define DEBUG_NEW new
#endif
#else

	#define DEBUG_NEW new
#endif
#define	new		DEBUG_NEW

#ifdef	__WATCOMC__
#undef new
	#pragma warning	690	2
#endif

#ifndef __BORLANDC__
#pragma pack (1)
#endif

#ifndef	dosdefs_Included
#define	dosdefs_Included

#ifdef	__SW_OM
#ifdef	__SW_OA
	#ifdef	__SW_OR
	#ifdef	__SW_OL
		#ifndef	__SW_OD
				#define	NDEBUG
		#endif
	#endif
	#endif
#endif
#endif

#ifdef __QNX
	#undef	__QNX
#endif

#ifdef	__NT__
	#define WIN95
#endif
#ifdef	_MSC_VER
#ifndef	__MSVC__
#define	__MSVC__
#endif
#ifndef	WIN95
#define	WIN95
#endif
#endif
#ifdef	__GNUC__
#ifndef	__MSVC__
#define	__MSVC__
#endif
#ifndef	WIN95
#define	WIN95
#endif
#ifndef	BOB_LINUX
#define	BOB_LINUX
#endif
#ifndef	__forceinline
#define	__forceinline	inline
#endif
#ifndef	__assume
#define	__assume(x)	((void)0)
#endif
#ifndef	_assume
#define	_assume(x)	((void)0)
#endif
#ifndef __MINGW32__
typedef long long           __int64;
#endif
typedef unsigned long long  __uint64;
#ifndef __cdecl
#define __cdecl
#endif
#ifndef _cdecl
#define _cdecl
#endif
#ifndef __stdcall
#define __stdcall
#endif
#ifndef _stdcall
#define _stdcall
#endif
#ifndef pascal
#define pascal
#endif
#ifndef _pascal
#define _pascal
#endif
#ifndef cdecl
#define cdecl
#endif
#endif
#ifdef	__WATCOMC__
#pragma warning	389	9
#pragma warning	14	8
#pragma warning	139	4
#pragma warning	7	7
#pragma warning	690	2
#endif
#ifdef __MSVC__

#pragma warning( disable : 4097 4510 4610 4725 4201 4200)
 
#pragma warning( disable : 4244 4103 4305 4003 4309 4514 4512 4201 4230 4710)
#pragma warning( disable : 4100 4239 4018 4127 4101 4245 4310) 

#pragma warning( disable :4505 4213 4711 4238 4063 4189)
#endif

#ifdef		PUBLICVERSION
	#define	DEBUGGING	0
#else
	
	#define	DEBUGGING	1

#endif

#define	NULL	0
#define	_	[0]

#define ZEROLOCK 0,0
#define LOWLOCK	1,3
#define MIDLOCK 4,6
#define HIGHLOCK 7,9

#ifdef	TRUE
#undef	TRUE
#undef	FALSE
#endif

#define	TRUE	BOOL_TRUE
#define	TRUEST	BOOL_TRUE
#define	FALSE	BOOL_FALSE
typedef	enum	Bool {BOOL_TRUE=1,BOOL_FALSE=0,BOOL_Align=255} Bool;

typedef	signed	char	SByte,*SByteP;
typedef	unsigned char	UByte,*UByteP;

typedef	signed	short	SWord,*SWordP;
typedef	unsigned short	UWord,*UWordP;

#include <stdint.h>
typedef	int32_t	SLong,*SLongP;
typedef	uint32_t	ULong,*ULongP;
typedef double 	Float,*FloatP;

typedef	char	*string,*String,
				**strind;

typedef union	ifshare
{
	SLong	i;
	float	f;
}
IFShare,*IFShareP;

#define	FULLW	25600
#define	FULLH	19200
#define	FULLW_2	(FULLW/2)
#define	FULLH_2	(FULLH/2)
#define	TAB		(FULLW/32)
#define	VTAB	(FULLH/8)
#define	PIXEL640 	40

#define MAPSCALE 1.1

#ifdef	__WATCOMC__
	#pragma	aux	INT3	= 0xCC
#else
	#ifdef	__MSVC__

#if defined(BOB_LINUX)
	#define	INT3	{}
	#define	NOP	((void)0)
#else
#ifndef 	NDEBUG
	#ifndef	_IHATEINT3_
		#define	INT3 _asm {int 3}
	#else
		#define	INT3 _asm {nop}
	#endif
#else
	#define	INT3	_asm	{}
#endif
#ifndef 	NDEBUG
	#define	NOP _asm {nop}
#else
	#define	NOP	{}
#endif
#endif

	#ifdef	LOG__CON
		static struct SSS{SSS(char*);} s_s_s(__HERE__ __DATE__ " " __TIME__);
	#endif
	#endif
#endif

#ifdef __BCPLUSPLUS__
	#define	INT3	{}
	#define	NOP		{}
#endif

#if defined(BOB_LINUX)
#define	MINMAX(typename,minval,maxval)				\
	enum	typename : int	{typename##MIN=minval,typename##MAX=maxval}
#else
#define	MINMAX(typename,minval,maxval)				\
	enum	typename {typename##MIN=minval,typename##MAX=maxval}
#endif

#define	CON
#define	DES

#define structptr(name)	struct	name;typedef name	*name##Ptr;
#define classptr(name)	class	name;typedef name	*name##Ptr;

#define	breakif(cond)	{if	(cond)	break;}
#define	elseif			else if
#define	forever			for(;;)
#define	RETURN(p)		return(p)
#define repeat			do
#define	until(x)		while(!(x))
#define	proc			void 
#define	NULLREF(t)		*(t*)NULL
#define	limitscope
#ifndef NDEBUG
#define	default_neverreferenced	default:	__assume(false)
#else
#define	default_neverreferenced	default:	assert(!"Just referenced never-reference default");__assume(false);break
#endif

typedef	struct	COORDS3D
{	SLong	X,Y,Z;
	COORDS3D&	operator = (const COORDS3D& src)	{X=src.X;Y=src.Y;Z=src.Z;return(*this);}
} Coords3D;


typedef	struct	fpCOORDS3D
{
	IFShare	X,Y,Z;
}
fpCOORDS3D;

	struct _DDSURFACEDESC;

struct _MDI_DRIVER;
typedef _MDI_DRIVER
MDI_DRIVER;
struct _DIG_DRIVER;
typedef _DIG_DRIVER
DIG_DRIVER;
struct _SEQUENCE;

#ifdef __WATCOMC__
     #pragma aux __cdecl "_*"		\
                parm caller []		\
				value struct float struct routine [eax] \
                modify [eax ebx ecx edx]
#endif

#if defined(BOB_LINUX)
#include <cstdio>
#elif defined(__MSVC__)
struct	_iobuf;
typedef	_iobuf	FILE;
#else
struct	__iobuf;
typedef	__iobuf	FILE;
#endif


struct _GUID;
typedef struct _GUID GUID;
typedef GUID *LPGUID;

template	<class	enumtype,int minval,int maxval> class	MakeField;
#define	MAKEFIELD(src,minval,maxval)		\
	typedef	MakeField<src,minval,maxval>	src##Field

#ifdef	__SW_EP
	extern "C" void ASM_TogglePrologCode(ULong,void*);
#endif

#ifdef __WATCOMC__
#define	DLLExport	_export
#define	__FAR		__far
#define	__NEAR		__near
#else
#ifdef __MSVC__
#define DLLExport	__declspec( dllexport )
#define __FAR
#define	__NEAR
#define db(p1)	__asm _emit p1
#define dw(p1)	__asm _emit p1/0x100 __asm _emit p1&0xFF
#endif
#endif

#endif

