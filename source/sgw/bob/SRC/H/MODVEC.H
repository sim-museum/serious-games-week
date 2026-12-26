#ifndef	MODVEC_Included
#define	MODVEC_Included

#define	DEFAULT_MODVEC 0

#define F1PIE2	1.570796326795
#define FPIE	3.14159265359
#define F3PIE2	4.712388980385
#define F2PIE	6.28318530718

#define FANGLE_330	5.759586532

typedef float FP, *PFP;

typedef struct _fcrd {
			FP	x,y,z;
} FCRD, *PFCRD;

typedef struct _fcrdlong {
			Float x,y,z;
} FCRDlong, *PFCRDlong;

typedef struct _fori {
	_fcrd x,y,z;
} FORI, *PFORI;

#define RPM2RADSPERCSEC(spd) spd * 0.001047197
#define DEGS2ROWAN(ang) (SWord)((SLong)(ang * 182.04444444) & 0xffff)
#define DEGS2RADS(ang) ang / 57.29577951
#define RATEDTORQUE(p,s) ((p*1359.62*6000)/(s*F2PIE))
#define mBARS2PRESSURE(p) (p*0.01)
#define ROWAN2RADS(ang) ((FP)ang /  10430.37835047);
#define FEETPERMIN2MPS(val) (val * 0.00508)
#define FEET2CM(val) (val * 30.48)

void NullVec (FCRD&);
void NullVec (FCRDlong&);
void NullOri (FORI&);
void CopyVec (FCRD&, FCRD&);
void CopyOri (FORI&, FORI&);

#ifdef	__WATCOMC__

extern FP FSqrt(FP);
#pragma aux FSqrt parm [8087] = \
"fsqrt";

extern FP FSin(FP);
#pragma aux FSin parm [8087] = \
"fsin";

extern FP FCos(FP);
#pragma aux FCos parm [8087] = \
"fcos";

extern void FPATan(FP& opp, FP& adj, FP& ans);
#pragma aux	FPATan = 				\
"	fld		qword ptr ds:[eax]	"	\
"	fld		qword ptr ds:[ebx]	"	\
"	fpatan						"	\
"	fstp	qword ptr ds:[ecx]	"	\
parm	[eax] [ebx]	[ecx]			\

extern void FXPowerY (FP& x, FP& y, FP& ans);
#pragma aux FXPowerY = 				\
"	fld		qword ptr ds:[ebx]	"	\
"	fld		qword ptr ds:[eax]	"	\
"	fyl2x						"	\
"	f2xm1						"	\
"	fld1						"	\
"	fadd						"	\
"	fstp	qword ptr ds:[ecx]	"	\
parm	[eax] [ebx] [ecx]			\

#else
#if defined(BOB_LINUX)
inline FP FSqrt(FP n)     { return (FP)__builtin_sqrt((double)n); }
inline FP FSin(FP n)      { return (FP)__builtin_sin((double)n); }
inline FP FCos(FP n)      { return (FP)__builtin_cos((double)n); }
inline FP FXPowerY(FP x,FP y){ return (FP)__builtin_exp2((double)x * __builtin_log2((double)y)); }
#elif defined(__MSVC__)

inline FP FSqrt(FP n)
{
	_asm
	{
		fld		n
		fsqrt
		fstp	n
	}
	return n;
}

inline FP FSin(FP n)
{
	_asm
	{
		fld		n
		fsin
		fstp	n
	}
	return n;
}
inline FP FCos(FP n)
{
	_asm
	{
		fld		n
		fcos
		fstp	n
	}
	return n;
}
inline FP FXPowerY(FP x,FP y)
{
	FP	ans;
	_asm
	{
		fld		x
		fld		y
		fyl2x
		f2xm1
		fld1
		fadd
		fstp	ans
	}
	return ans;
}

#endif
#endif

SWord Rads2Rowan (FP);
FP Rads2Degs (FP);
SWord Degs2Rowan (FP);
FP Degs2Rads (FP);
FP Rowan2Rads (UWord);
FP Rowan2Degs (UWord);

FP Rpm2RadsPerCSec (FP);
SWord	RadPerCSec2RowanPerMin(FP);
SWord	RadPerCSec2RowanPerMin(FP	angle);
SWord	RadPerCSec2DegsPerMin(FP	angle);


FP CalcAngle (FP, FP);

FP VecLen2D (FP, FP);
FP VecLen (FCRD&);

Bool NrmVec2D (FP&, FP&);
Bool NrmVec (FCRD&, FCRD&);

void RotateVec2D (FP&, FP&, FP);

void RotVecXSC (FCRD&, FCRD&, FP, FP);
void RotVecYSC (FCRD&, FCRD&, FP, FP);
void RotVecZSC (FCRD&, FCRD&, FP, FP);

void TnsAxs (FCRD&, FCRD&, FORI&);
void TnsPnt (FCRD&, FCRD&, FORI&);

void AddVec (FCRD&, FCRD&, FCRD&);
void SubVec (FCRD&, FCRD&, FCRD&);

void AddVec (FCRDlong&, FCRDlong&, FCRDlong&);
void SubVec (FCRDlong&, FCRDlong&, FCRDlong&);

void CPrdX(FORI&);
void CPrdY(FORI&);
void CPrdZ(FORI&);
void CPrd (FCRD&, FCRD&, FCRD&);

FP DotPrd (FCRD&, FCRD&);

void RotOriXVec (FORI&, FP);
void RotOriYVec (FORI&, FP);
void RotOriZVec (FORI&, FP);

void SetOri (FORI&, FP, FP, FP);


#endif
