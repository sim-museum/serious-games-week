#ifndef	MATH_Included
#define	MATH_Included

#if defined(BOB_LINUX)
#include <cmath>
#else
extern "C" {
extern double	pow( double __x, double __y );
extern double	exp( double __x );
}
#endif


#define	DEFAULT_MATH 0

#include "MYANGLES.H"

#include	"MATHASM.H"

enum	RndVal {	RndValMIN=0,
					RND10PC=6553,
					RND25PC=16384,
					RND33PC=21843,
					RND50PC=32768,
					RND67PC=43686,
					RND75PC=49152,
					RND90PC=58982,
					RND99PC=64880,
					RndValMAX=65535};

class	MathLib
{
static	UWord	bval,cval;
		UWord	rndcount;
static	SWord	matan[],
				sincos_table[],
				tan_table[];
static	UWord	rndlookup[],
				Days_in_Month[];
void	sin_cos(ANGLES ang, SWord& sin_ang, SWord& cos_ang);
	void	FillFastSqrt();
public:
	enum	{MAX_RND=64};

	MathLib ()
	{
		rndcount = 0;
	}

	UWord GetRndCount () { return rndcount; }
	ULong StateHash ();
	void ResetRndCount () { rndcount = 0; }

	UWord MathLib::GetRndLookUp (UWord n);
	void MathLib::SetRndLookUp (UWord n, UWord val);

	UWord Getbval() { return bval; }
	UWord Getcval() { return cval; }

	void Setbval(UWord val) { bval = val; }
	void Setcval(UWord val) { cval = val; }

	enum	SignType {POSITIVE=0,NEGATIVE=-1,SIGN_ALIGN=0x7fff};
	ANGLES	arcsin(SWord);

	ANGLES	high_arc_sin(SWord );
	ANGLES	high_arc_cos(SWord );

	ANGLES	ATan256(int index0to256)	{return Angles(matan[index0to256]);}
	SWord	tan(ANGLES);

	ULong	distance3d(SLong,SLong,SLong);
	UWord	Distance_Unsigned(UWord,UWord);
ULong	a2iend(string&	srctxt);
ULong	a2iend(string&	srctxt,ULong& datalength);
void	high_sin_cos(ANGLES ang, SWord& sin_ang, SWord& cos_ang);
void	high_sin_cos(ANGLES ang, Float& sin_ang, Float& cos_ang);
int		K8sin128(int v)	{return sincos_table[(v>>3)&0x3ff]>>8;}
int		K8cos128(int v)	{return sincos_table[(v>>3)&0x3ff]>>8;}
int		K8cos(int v)	{return sincos_table[(v>>3)&0x3ff];}
ANGLES	arctan(SLong dx, SLong dy);
ANGLES	HighArcTan(SLong, SLong);
void    InterceptHdg(ULong Wx1, ULong Wz1, ULong Wx2, ULong Wz2, ULong &dist, UWord &hdg);
ULong   Distance2d(SLong dx, SLong dy);
static ULong	DistAbsSum(SLong x,SLong y,SLong z=0,SLong w=0);
static Float	DistanceSquared(Float x,Float y)						{return (x*x+y*y);}
static Float	DistanceSquared(Float x,Float y,Float z)				{return (x*x+y*y+z*z);}
static Float	DistanceSquared(Float x,Float y,Float z,Float w)		{return (x*x+y*y+z*z+w*w);}
#ifndef __BCPLUSPLUS__
static	double	SquareRoot(double d)	{return SQUARE_ROOT(d);}
#endif
void	HighIntercept (SLong deltax,SLong deltay,SLong deltaz,
				SLong &Range,SWord &HdgIntercept,SWord &PitchIntercept);
void	HighIntercept (SLong deltax,SLong deltay,SLong deltaz,
				SLong &Range,ANGLES &HdgIntercept,ANGLES &PitchIntercept)
		{HighIntercept(deltax,deltay,deltaz,Range,
					(SWord&)HdgIntercept,(SWord&)PitchIntercept);}

void	Intercept (SLong deltax,SLong deltay,SLong deltaz,
				SLong &Range,SWord &HdgIntercept,SWord &PitchIntercept);
void	Intercept (SLong deltax,SLong deltay,SLong deltaz,
				SLong &Range,ANGLES &HdgIntercept,ANGLES &PitchIntercept)
		{Intercept(deltax,deltay,deltaz,Range,
					(SWord&)HdgIntercept,(SWord&)PitchIntercept);}

static	void 	Pos (SWord inputvar, UWord &posvar,SWord &signvar)
{
	signvar=mathlib_w_getsign(inputvar);
	posvar=mathlib_w_applysign(inputvar,signvar);
}
static	void 	Pos (SLong inputvar, ULong &posvar,SLong &signvar)
{
	signvar=mathlib_l_getsign(inputvar);
	posvar=mathlib_l_applysign(inputvar,signvar);
}
static	SWord 	GetSign (SWord inputvar)
{	return(mathlib_w_getsign(inputvar));}
static	SLong 	GetSign (SLong inputvar)
{	return(mathlib_l_getsign(inputvar));}
static	SWord 	GetSign (ANGLES inputvar)
{	return(mathlib_w_getsign(inputvar));}

static	UWord 	UseSign (SWord inputvar, SWord signvar)
{	return(mathlib_w_applysign(inputvar,signvar));}
static	SLong 	UseSign (SLong inputvar, SLong signvar)
{	return(mathlib_l_applysign(inputvar,signvar));}

static	UWord	AbsSign(SWord	inputvar)
{	return(UseSign(inputvar,GetSign(inputvar)));}
static	SLong	AbsSign(SLong	inputvar)
{	return(UseSign(inputvar,GetSign(inputvar)));}
static	UWord	AbsSign(ANGLES	inputvar)
{	return(UseSign((SWord)inputvar,GetSign(inputvar)));}

SWord MonthFromDays (SWord daysinyear, SWord &daysinfullmonth,SWord leapyear );
void DateFromSecs (SLong secs, SWord &day, SWord &month, SWord &year);
SWord YearFromDays (SWord day, SWord &daysinfullyears, SWord &leapyear);
SWord YearFromSecs (SLong secs);
void TimeFromSecs (SLong secs, SWord &hr, SWord &mins);
void SunPosFromSecs(SLong secs, ANGLES& pos);


SWord DofCampFromSecs (SLong secs,SLong beginning);

RndVal	rnd();
RndVal	Query();

SLong	rnd(SLong	M)	{return MULSHSIN(rnd(),M,16);}
Angles	rnd(ANGLES M)	{return (Angles)MULSHSIN(rnd(),M,16);}

SWord Cos_ArcSin(SWord);
};

inline	Angles	operator + (ANGLES a,RndVal b)	{return (Angles)((SWord)a+(SWord)b);}

extern	MathLib	Math_Lib;
#if defined(BOB_LINUX)
inline Float FPATan(Float opp,Float adj){ return (Float)__builtin_atan2((double)opp,(double)adj); }
inline Float FPACos(Float x){ return (Float)__builtin_acos((double)x); }
#elif !defined(__BCPLUSPLUS__)
inline Float FPATan(Float opp,Float adj)
{
	Float	ans;
	_asm
	{
		fld		opp
		fld		adj
		fpatan
		fstp	ans
	}
	return ans;
}

inline Float FPACos(Float x)
{
	Float ans;

	_asm
	{
		fld1;
		fld x;
		fmul st,st(0);
		fld st;
		fsubp st(2),st;
		fdivp st(1),st;
		fsqrt;
		fld1;
		fpatan;
		fstp ans;
	}

	return ans;
}

#endif



#endif

