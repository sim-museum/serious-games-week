/*
	 Battle of Britain
	 Copyright (C) 2000, 2001 Empire Interactive (Europe) Ltd,
	 677 High Road, North Finchley, London N12 0DA

	 Please see the document licence.doc for the full licence agreement

2. LICENCE
 2.1 	
 	Subject to the provisions of this Agreement we now grant to you the 
 	following rights in respect of the Source Code:
  2.1.1 
  	the non-exclusive right to Exploit  the Source Code and Executable 
  	Code on any medium; and 
  2.1.2 
  	the non-exclusive right to create and distribute Derivative Works.
 2.2 	
 	Subject to the provisions of this Agreement we now grant you the
	following rights in respect of the Object Code:
  2.2.1 
	the non-exclusive right to Exploit the Object Code on the same
	terms and conditions set out in clause 3, provided that any
	distribution is done so on the terms of this Agreement and is
	accompanied by the Source Code and Executable Code (as
	applicable).

3. GENERAL OBLIGATIONS
 3.1 
 	In consideration of the licence granted in clause 2.1 you now agree:
  3.1.1 
	that when you distribute the Source Code or Executable Code or
	any Derivative Works to Recipients you will also include the
	terms of this Agreement;
  3.1.2 
	that when you make the Source Code, Executable Code or any
	Derivative Works ("Materials") available to download, you will
	ensure that Recipients must accept the terms of this Agreement
	before being allowed to download such Materials;
  3.1.3 
	that by Exploiting the Source Code or Executable Code you may
	not impose any further restrictions on a Recipient's subsequent
	Exploitation of the Source Code or Executable Code other than
	those contained in the terms and conditions of this Agreement;
  3.1.4 
	not (and not to allow any third party) to profit or make any
	charge for the Source Code, or Executable Code, any
	Exploitation of the Source Code or Executable Code, or for any
	Derivative Works;
  3.1.5 
	not to place any restrictions on the operability of the Source 
	Code;
  3.1.6 
	to attach prominent notices to any Derivative Works stating
	that you have changed the Source Code or Executable Code and to
	include the details anddate of such change; and
  3.1.7 
  	not to Exploit the Source Code or Executable Code otherwise than
	as expressly permitted by  this Agreement.

questions about this file may be asked at bob@rowansoftware.com a
better place to ask is http://www.simhq.com/ or even :-
http://www.simhq.com/cgi-bin/boards/cgi-bin/forumdisplay.cgi?action=topics&forum=Battle+of+Britain&number=40&DaysPrune=20&LastLogin=
*/

	#include	"DOSDEFS.H"
	#include	"MYANGLES.H"
	#include	"DISPLAY.H"
	#include	"3DDEFS.H"
	#include	"WORLDINC.H"

	#include	"MATRIX.H"
	#include 	"MYMATH.H"
	#include	"VECTOR.H"
	#include	"VERTEX.H"
	#include	"ENUMBITS.M"
	#include	"POLYGON.H"

	class	matrix	_matrix;

#ifdef	__WATCOMC__
extern	"C"	SLong ASMTransform(MATRIX_PTR,SLong&,SLong&,SLong&);
#else
#if defined(BOB_LINUX) && !defined(__i386__)
extern	"C" int32_t MAR_Transform_c(const void*, int32_t*, int32_t*, int32_t*);
inline SLong ASMTransform(MATRIX_PTR a,SLong& b,SLong& c,SLong& d)
{	return MAR_Transform_c(a,&b,&c,&d);	}
#elif defined(BOB_LINUX)
extern	"C" void XASMTransform(void);
inline SLong ASMTransform(MATRIX_PTR a,SLong& b,SLong& c,SLong& d)
{
	SLong ret;
	__asm__ volatile("call XASMTransform" : "=a"(ret)
		: "a"(a), "d"(&b), "b"(&c), "c"(&d) : "esi","edi","cc","memory");
	return ret;
}
#elif defined(__MSVC__)
extern	"C" void XASMTransform(void);
#pragma warning (disable:4035)
inline SLong ASMTransform(MATRIX_PTR a,SLong& b,SLong& c,SLong& d)
{
	_asm
	{
		push	ecx
		mov		eax,a
		mov		edx,b
		mov		ebx,c
		mov		ecx,d
		call	XASMTransform
		pop		ecx
	}
}
#pragma warning (default:4035)
#endif
#endif

#ifdef	__WATCOMC__
extern	"C" Bool ASMDoBigXProd(SLong,SLong,SLong,SLong);
#else
#if defined(BOB_LINUX) && !defined(__i386__)
extern	"C" int MAR_DoBigXProd_c(int32_t, int32_t, int32_t, int32_t);
inline	Bool ASMDoBigXProd(SLong a,SLong b,SLong c,SLong d)
{	return (Bool)MAR_DoBigXProd_c(a,b,c,d);	}
#elif defined(BOB_LINUX)
extern	"C" void XASMDoBigXProd(void);
inline	Bool ASMDoBigXProd(SLong a,SLong b,SLong c,SLong d)
{
	int ret;
	__asm__ volatile("call XASMDoBigXProd" : "=a"(ret)
		: "a"(a),"d"(b),"b"(c),"c"(d) : "esi","edi","cc","memory");
	return (Bool)(ret & 0xff);
}
#elif defined(__MSVC__)
extern	"C" void XASMDoBigXProd(void);
#pragma warning (disable:4035)
inline	Bool ASMDoBigXProd(SLong a,SLong b,SLong c,SLong d)
{
	_asm {
		push	ecx
		mov		eax,a
		mov		edx,b
		mov		ebx,c
		mov		ecx,d
		call	XASMDoBigXProd
		pop		ecx
	}
}
#pragma warning (default:4035)
#endif
#endif

extern	void ASMBody2Screen(SLong&,SLong&,SLong&,SLong&,SLong&,SLong&);
#ifdef __WATCOMC__
#pragma	aux	 ASMBody2Screen			=		\
"		fild	dword ptr ds:[ecx]			"\
"		fabs								"\
"		mov		ecx,00800000h				"\
"		fild	dword ptr ds:[edx]			"\
"		push	ecx							"\
"		fmulp	st(1),st					"\
"		fild	dword ptr ss:[esp]			"\
"		fdivrp	st(1),st					"\
"		add		esp,4						"\
"		fld		st(0)						"\
"		fild	dword ptr ds:[eax]			"\
"		fmulp	st(1),st					"\
"		fild	dword ptr ds:[ebx]			"\
"		fmulp	st(2),st					"\
"		fistp	dword ptr ds:[esi]			"\
"		fchs								"\
"		fistp	dword ptr ds:[edi]			"\
parm	[eax] [ebx] [ecx] [edx] [esi] [edi]	\
modify	[ecx]
#else
#if defined(BOB_LINUX)
inline 	void ASMBody2Screen(SLong& num1,SLong& num2,SLong& num3,SLong& num4,SLong& num5,SLong& num6)
{
	double K = 8388608.0 / (__builtin_fabs((double)num3) * (double)num4);
	num5 = (SLong)__builtin_lrint((double)num1 * K);
	num6 = (SLong)__builtin_lrint(-(double)num2 * K);
}
#elif defined(__MSVC__)
inline 	void ASMBody2Screen(SLong& num1,SLong& num2,SLong& num3,SLong& num4,SLong& num5,SLong& num6)
{
    __asm
    {
		mov eax,num1;
		mov ebx,num2;
		mov ecx,num3;
		mov edx,num4;
		mov esi,num5;
		mov edi,num6;
		fild	dword ptr ds:[ecx];
		fabs;
		mov		ecx,00800000h;
		fild	dword ptr ds:[edx];
		push	ecx;
		fmulp	st(1),st;
		fild	dword ptr ss:[esp];
		fdivrp	st(1),st;
		add		esp,4;
		fld		st(0);
		fild	dword ptr ds:[eax];
		fmulp	st(1),st;
		fild	dword ptr ds:[ebx];
		fmulp	st(2),st;
		fistp	dword ptr ds:[esi];
		fchs;
		fistp	dword ptr ds:[edi];
    }
}

#endif
#endif

extern	void fpSin_Cos(Angles angle, Float& sin_ang, Float& cos_ang);
#ifdef __WATCOMC__
#pragma	aux	 fpSin_Cos =					\
"		and		eax,0x0000FFFF				"\
"		fldpi								"\
"		push	eax							"\
"		fild	dword ptr ss:[esp]			"\
"		fmulp	st(1),st					"\
"		mov		dword ptr ss:[esp],32768	"\
"		fild	dword ptr ss:[esp]			"\
"		fdivp	st(1),st					"\
"		fsincos								"\
"		fstp	qword ptr ds:[ebx]			"\
"		fstp	qword ptr ds:[edx]			"\
"		add		esp,4						"\
parm	[eax] [edx] [ebx]					\
modify	[eax]
#else
#if defined(BOB_LINUX)
inline	void fpSin_Cos(ANGLES angle, Float& sin_ang, Float& cos_ang)
{
	double rad = (double)((int)angle & 0xFFFF) * 3.14159265358979323846 / 32768.0;
	sin_ang = (Float)__builtin_sin(rad);
	cos_ang = (Float)__builtin_cos(rad);
}
inline void fpTan(ANGLES ang,Float& tanAng)
{
	double rad = (double)((int)ang & 0xFFFF) * 3.14159265358979323846 / 32768.0;
	tanAng = (Float)(__builtin_sin(rad) / __builtin_cos(rad));
}
#elif defined(__MSVC__)
inline	void fpSin_Cos(ANGLES angle, Float& sin_ang, Float& cos_ang)
{
	int	iang = angle;
    __asm
    {
		mov eax,iang;
		mov edx,sin_ang;
		mov ebx,cos_ang;
		and		eax,0x0000FFFF;
		fldpi;
		push	eax;
		fild	dword ptr ss:[esp];
		fmulp	st(1),st;
		mov		dword ptr ss:[esp],32768;
		fild	dword ptr ss:[esp];
		fdivp	st(1),st;
		fsincos;
		fstp	qword ptr ds:[ebx];
		fstp	qword ptr ds:[edx];
		add		esp,4;
    }
}

inline void fpTan(ANGLES ang,Float& tanAng)
{
	int iang=ang;
	_asm
	{
	mov eax,iang;
	mov edx,tanAng;
	and eax,0x0000FFFF;
	fldpi;
	push eax;
	fild dword ptr ss:[esp];
	fmulp st(1),st;
	mov dword ptr ss:[esp],32768;
	fild dword ptr ss:[esp];
	fdivp st(1),st;
	fsincos;
	fdivp st(1),st;
	fstp qword ptr ds:[edx];
	add esp,4;
	}
}

#endif
#endif

void matrix::generate(ANGLES heading, ANGLES pitch, ANGLES roll, MATRIX_PTR matrix)
{
	SWord	sh,sp,sr,ch,cp,cr;

	Math_Lib.high_sin_cos(heading,sh,ch);
	Math_Lib.high_sin_cos(pitch,sp,cp);

	Math_Lib.high_sin_cos(roll,sr,cr);

	SWord	sr_sh,sr_ch,cr_sh,cr_ch;

	sr_sh = (sh * sr)>>15;

	sr_ch = (sr * ch)>>15;

	cr_sh = (cr * sh)>>15;

	cr_ch = (cr * ch)>>15;

	matrix->L11 = cr_ch - ((sp * sr_sh)>>15);

	matrix->L21 = -(sr_ch + ((sp * cr_sh)>>15));

	matrix->L31 = -((cp * sh)>>15);



	matrix->L12 = (sr * cp)>>15;

	matrix->L22 = (cp * cr)>>15;

	matrix->L32 = -sp;



	matrix->L13 = ((sp * sr_ch)>>15) + cr_sh;

	matrix->L23 = ((sp * cr_ch)>>15) - sr_sh;

	matrix->L33 = (cp * ch)>>15;

}

void matrix::generate2(ANGLES heading, ANGLES pitch, ANGLES roll, MATRIX_PTR matrix)
{
	SWord	sh,sp,sr,ch,cp,cr;

	SWord	sp_sh,sr_ch,sp_ch,ch_cr;

	Math_Lib.high_sin_cos(heading,sh,ch);

	Math_Lib.high_sin_cos(pitch,sp,cp);

	Math_Lib.high_sin_cos(roll,sr,cr);

	sp_sh = (sp * sh)>>15;

	sr_ch = (sr * ch)>>15;

	sp_ch = (sp * ch)>>15;

	ch_cr = (ch * cr)>>15;

	matrix->L11 = ch_cr + ((sp_sh * sr)>>15);

	matrix->L12 = sr_ch - ((sp_sh * cr)>>15);

	matrix->L13 = (cp * sh)>>15;

	matrix->L21 = -((sr *cp)>>15);

	matrix->L22 = (cp * cr)>>15;

	matrix->L23 = sp;

	matrix->L31 = ((sp * sr_ch)>>15) - ((sh * cr)>>15);

	matrix->L32 = -(((cr * sp_ch)>>15) + ((sh * sr)>>15));

	matrix->L33 = (cp * ch)>>15;
}

void matrix::generater(ANGLES roll,MATRIX_PTR m)
{
	SWord	sin_roll,cos_roll;

	roll = ANGLES_0Deg-roll;

	Math_Lib.high_sin_cos(roll,sin_roll,cos_roll);

	m->L11 =
		m->L22 = cos_roll;

	m->L21 = sin_roll;

	m->L12 = -sin_roll;

	m->L31 = m->L32 = m->L13 = m->L23 = 0;
	
	m->L33 = 0x07FFF;
}

void matrix::generatep(ANGLES pitch, MATRIX_PTR m)
{
	SWord	sin_pitch,cos_pitch;

	pitch = ANGLES_0Deg-pitch;

	Math_Lib.high_sin_cos(pitch,sin_pitch,cos_pitch);

	m->L11 = 0x07FFF;

	m->L21 = m->L31 = m->L12 = m->L13 = 0;

	m->L22 = m->L33 = cos_pitch;

	m->L32 = sin_pitch;

	m->L23 = -sin_pitch;
}

void matrix::generateh(ANGLES hdg,MATRIX_PTR m)
{
	SWord	sin_hdg,cos_hdg;

	Math_Lib.high_sin_cos(hdg,sin_hdg,cos_hdg);

	m->L11 =
		m->L33 = cos_hdg;

	m->L31 = -sin_hdg;

	m->L13 = sin_hdg;

	m->L21 = m->L12 = m->L32 = m->L23 = 0;

	m->L22 = 0x07FFF;
}

void matrix::inverse(ANGLES heading, ANGLES pitch, ANGLES roll, MATRIX_PTR matrix)
{
	SWord	sh,sp,sr,ch,cp,cr;

	SLong	cr_ch,sr_sp,cr_sp,temp;

	Math_Lib.high_sin_cos(heading,sh,ch);

	Math_Lib.high_sin_cos(pitch,sp,cp);

	Math_Lib.high_sin_cos(roll,sr,cr);

	cr_ch = cr * ch;
	sr_sp = sr * sp;
	cr_sp = cr * sp;

	temp		=	cr_ch - ((sr_sp>>15) * sh);
	matrix->L11	=	temp>>15;

	temp		=	sr * cp;
	matrix->L21	=	temp>>15;

	temp		=	((sr_sp>>15) * ch) + (cr * sh);
	matrix->L31	=	temp>>15;

	temp		=	-(sr * ch) - ((cr_sp>>15) * sh);
	matrix->L12	=	temp>>15;

	temp		=	cr * cp;
	matrix->L22	=	temp>>15;

	temp		=	((cr_ch>>15) * sp)-(sr * sh);
	matrix->L32	=	temp>>15;

	temp		=	-(cp * sh);
	matrix->L13	=	temp>>15;

	matrix->L23	=	-sp;

	temp		=	cp * ch;
	matrix->L33	=	temp>>15;

}

	extern SLong TestOFlowY(SLong a);
#ifdef __WATCOMC__
	#pragma aux TestOFlowY =					\
				"mov	edx,eax"				\
				"sar	edx,0x1F"				\
				"add	eax,eax"				\
				"adc	edx,edx"				\
				"mov	ebx,eax"				\
				"sar	ebx,0x1F"				\
				"xor	ebx,edx"				\
				"jz		short noover"			\
				"sar	edx,1"					\
				"rcr	eax,1"					\
			"noover:"							\
				parm	[eax]					\
				modify	[edx ebx]				\
				value	[eax]
#else
#if defined(BOB_LINUX)
inline  SLong TestOFlowY(SLong a)
{
	long long d2 = (long long)a * 2;
	return (d2 >= -2147483648LL && d2 <= 2147483647LL) ? (SLong)d2 : a;
}
#elif defined(__MSVC__)
inline  SLong TestOFlowY(SLong a)
{
	SLong	retval;
    __asm
    {
		mov eax,a;
		mov	edx,eax;
		sar	edx,0x1F;
		add	eax,eax;
		adc	edx,edx;
		mov	ebx,eax;
		sar	ebx,0x1F;
		xor	ebx,edx;
		jz		short noover;
		sar	edx,1;
		rcr	eax,1;
	noover:
		mov retval,eax;
    }
    return retval;
}

#endif
#endif

UWord matrix::transform(MATRIX_PTR T, SLong& x, SLong& y, SLong& z)
{
	return ((UWord )ASMTransform(T,x,y,z));
}

void matrix::rotate(MATRIX_PTR T, SLong& x, SLong& y, SLong& z)
{
	SLong txa,tya,tza;

	SLong txb,tyb,tzb;

	SLong txc,tyc,tzc;

	txa = (T->L11)*x; txb = (T->L12)*y; txc = (T->L13)*z;

	tya = (T->L21)*x; tyb = (T->L22)*y; tyc = (T->L23)*z;

	tza = (T->L31)*x; tzb = (T->L32)*y; tzc = (T->L33)*z;

	x = (txa + txb + txc)/ANGLES_FRACT;

	y = (tya + tyb + tyc)/ANGLES_FRACT;

	z = (tza + tzb + tzc)/ANGLES_FRACT;
}

void matrix::multiply(MATRIX_PTR t,MATRIX_PTR sip)
{
	MATRIX		tmat;
	MATRIX_PTR	dip = &tmat;

	SWord	*si,*di;

	si = &sip->L11;
	di = &dip->L11;

	int	j;

	SLong	temp;

	for(j=0;j<3;j++)
	{
		temp = (*si * t->L11)
			+ (*(si+1) * t->L21)
				+ (*(si+2) * t->L31);

		*di++ = (SWord )(temp>>15);

		temp = (*si * t->L12)
			+ (*(si+1) * t->L22)
				+ (*(si+2) * t->L32);

		*di++ = (SWord )(temp>>15);

		temp = (*si * t->L13)
			+ (*(si+1) * t->L23)
				+ (*(si+2) * t->L33);

		*di++ = (SWord )(temp>>15);

		si += 3;
	}

	si = &t->L11;
	di = &dip->L11;

	for(j=0;j<9;j++)
	{
		*si++ = *di++;
	}

}

#if defined(BOB_LINUX)
static SWord GetScale(SLong x,SLong y,SLong z)
{
	ULong m = (ULong)(x<0?-x:x) | (ULong)(y<0?-y:y) | (ULong)(z<0?-z:z);
	int hb = m ? (31 - __builtin_clz(m)) : 0;
	int scale = hb - 14;
	return (SWord)(scale < 0 ? 0 : scale);
}
#endif
UWord matrix::scaleto16bit(SLong& x, SLong& y, SLong& z)
{
extern SWord GetScale(SLong x,SLong y,SLong z);
#ifdef __WATCOMC__
#pragma aux GetScale =							\
			"mov	edx,eax"					\
			"sar	edx,0x1F"					\
			"xor	eax,edx"					\
			"sub	eax,edx"					\
			"mov	edx,ebx"					\
			"sar	edx,0x1F"					\
			"xor	ebx,edx"					\
			"sub	ebx,edx"					\
			"mov	edx,ecx"					\
			"sar	edx,0x1F"					\
			"xor	ecx,edx"					\
			"sub	ecx,edx"					\
			"or		eax,ebx"					\
			"or		ecx,eax"					\
			"bsr	eax,ecx"					\
			"sub	eax,0x0E"					\
			"jnc	short done"					\
			"xor	eax,eax"					\
			"done:"								\
			parm  	[eax] [ebx] [ecx]			\
			modify	[edx]						\
			value 	[ax]
#else
#if defined(BOB_LINUX)
#elif defined(__MSVC__)
inline  SWord GetScale(SLong x,SLong y,SLong z);
{
	SWord	retval;
    __asm
    {
		mov eax,x;
		mov ebx,y;
		mov ecx,z;
		mov	edx,eax;
		sar	edx,0x1F;
		xor	eax,edx;
		sub	eax,edx;
		mov	edx,ebx;
		sar	edx,0x1F;
		xor	ebx,edx;
		sub	ebx,edx;
		mov	edx,ecx;
		sar	edx,0x1F;
		xor	ecx,edx;
		sub	ecx,edx;
		or		eax,ebx;
		or		ecx,eax;
		bsr	eax,ecx;
		sub	eax,0x0E;
		jnc	short done;
		xor	eax,eax;
		done:;
		mov retval,ax;
    }
    return retval;
}

#endif
#endif

	SWord	ret_val;

	ret_val = GetScale(x,y,z);

	if(ret_val!=0)
	{
		x>>=ret_val;

		y>>=ret_val;

		z>>=ret_val;
	}

	return(ret_val);
}

Bool matrix::crossproduct(DoPointStruc &v1,DoPointStruc &v2,DoPointStruc &v3)
{
	Float	y[3],x[3];
	D3DVALUE	v1x,v1y,v1z;
	D3DVALUE	v2x,v2y,v2z;
	D3DVALUE	v3x,v3y,v3z;

	v1.getPosition(v1x,v1y,v1z);
	v2.getPosition(v2x,v2y,v2z);
	v3.getPosition(v3x,v3y,v3z);

	x[0]=v1x/v1z;
	y[0]=v1y/v1z;

	x[1]=v2x/v2z;
	y[1]=v2y/v2z;

	x[2]=v3x/v3z;
	y[2]=v3y/v3z;

	Float y2y1=y[1]-y[0];
	Float x2x3=x[1]-x[2];

	Float temp=y2y1*x2x3;

	Float x2x1=x[1]-x[0];
	Float y2y3=y[1]-y[2];

	Float temp2=x2x1*y2y3;

	temp-=temp2;

	if (temp<=0.)
		return TRUE;

	return FALSE;
}

Bool matrix::accuratecrossproduct(DoPointStruc &v1,DoPointStruc &v2,DoPointStruc &v3)
{

	return(FALSE);

}

void matrix::TransformAngles(	ANGLES thdg, ANGLES tpitch, ANGLES troll,
								ANGLES& dhdg, ANGLES& dpitch, ANGLES& droll)
{
	MATRIX	tma,tmb,tmc;

	MATRIX_PTR	mNegHdg =&tma;
	MATRIX_PTR	mTemp	=&tmb;
	MATRIX_PTR	mDelta 	=&tmc;

	ANGLES	a,b,c;
	ANGLES	cdhdg,cdpitch,cdroll;
	SLong	x, y, z;

	a = dpitch; b = dhdg; c = droll;

	generate2(b,a,c,mDelta);
	generate2(thdg,tpitch,troll,mTemp);
	multiply(mDelta,mTemp);

	x = 0; y = 0; z = 0x7FFF;

	rotate(mDelta,x,y,z);

	cdhdg = Math_Lib.HighArcTan((SWord )x,(SWord )z);

	generateh((Angles)(0-cdhdg), mNegHdg);
	rotate(mNegHdg,x,y,z);

	cdpitch = Math_Lib.HighArcTan((SWord )y,(SWord )z);

	x = 0; y = 0x7FFF; z = 0;

	rotate(mDelta,x,y,z);
	rotate(mNegHdg,x,y,z);
	generatep((Angles)(0-cdpitch), mTemp);
	rotate(mTemp,x,y,z);

	cdroll = Math_Lib.HighArcTan((SWord )x,(SWord )y);

	dpitch = cdpitch; dhdg = cdhdg; droll = cdroll;
}

void matrix::ViewAnglesTransform(	ANGLES thdg, ANGLES tpitch, ANGLES troll,
									ANGLES reqhdg, ANGLES reqpitch,
									ANGLES& dhdg, ANGLES& dpitch, ANGLES& droll)
{
	MATRIX	tma,tmb,tmc;

	MATRIX_PTR	mNegHdg =&tma;
	MATRIX_PTR	mTemp	=&tmb;
	MATRIX_PTR	mDelta 	=&tmc;

	ANGLES	a,b,c;
	ANGLES	cdhdg,cdpitch,cdroll;
	SLong	x, y, z;

	a = dpitch; b = dhdg; c = droll;

	generate2(b,a,c,mDelta);
	generate2(thdg,tpitch,troll,mTemp);
	multiply(mDelta,mTemp);

	cdhdg = reqhdg;
	cdpitch = reqpitch;

	x = 0; y = 0x7FFF; z = 0;

	generateh((Angles)(0-cdhdg), mNegHdg);
	rotate(mDelta,x,y,z);
	rotate(mNegHdg,x,y,z);
	generatep((Angles)(0-cdpitch), mTemp);
	rotate(mTemp,x,y,z);
	cdroll = Math_Lib.HighArcTan((SWord )x,(SWord )y);
	dhdg = reqhdg;
	dpitch = reqpitch;
	droll = cdroll;
}

void matrix::TransformAnglesB(	SLong	x, SLong y, SLong z,
							  	ANGLES& itemhdg,
								ANGLES& itempitch,
								ANGLES& itemroll,
								ANGLES&	relhdg,
								ANGLES&	relpitch)
{
	ANGLES	cdhdg,cdpitch,cdroll;

	MATRIX	tma,tmb,tmc,tmd,tme;

	MATRIX_PTR	mHdg,mPitch,mRoll,mNegHdg,mNegPitch;

	mHdg = &tma; mPitch = &tmb; mRoll = &tmc; mNegHdg = &tmd;

	mNegPitch = &tme;

	generateh((Angles )(0-itemhdg),mHdg);
	generatep((Angles )(0-itempitch),mPitch);
	generater((Angles )(0-itemroll),mRoll);

	(void )scaleto16bit(x,y,z);

	rotate(mRoll, x,y,z);
	rotate(mPitch, x,y,z);
	rotate(mHdg, x,y,z);

	x>>=1; y>>=1; z>>=1;

	cdhdg = Math_Lib.HighArcTan((SWord )x,(SWord )z);

	generateh((Angles )(0-cdhdg),mNegHdg);
	rotate(mNegHdg, x,y,z);

	x>>=1; y>>=1; z>>=1;

	cdpitch = Math_Lib.HighArcTan((SWord )y,(SWord )z);

	generatep((Angles )(0-cdpitch),mNegPitch);
	rotate(mNegPitch,x,y,z);
	x>>=1; y>>=1; z>>=1;
	cdroll = Math_Lib.HighArcTan((SWord )x,(SWord )y);

	relhdg = cdhdg; relpitch = cdpitch;

	TransformAngles(itemhdg,itempitch,itemroll,
					cdhdg,cdpitch,cdroll);

	itemhdg 	= cdhdg;
	itempitch 	= cdpitch;
	itemroll 	= cdroll;
}

void matrix::SetZScale()
{
}

void matrix::generate(ANGLES heading, ANGLES pitch, ANGLES roll, FPMATRIX_PTR matrix)
{
	Float	sh,sp,sr,ch,cp,cr;

	fpSin_Cos(heading,	sh,	ch);
	fpSin_Cos(pitch,	sp,	cp);
	fpSin_Cos(roll,		sr,	cr);

	Float	sr_sh,sr_ch,cr_sh,cr_ch;

	sr_sh = sr * sh;
	sr_ch = sr * ch;
	cr_sh = cr * sh;
	cr_ch = cr * ch;

	matrix->L11 = cr_ch - (sp * sr_sh);
	matrix->L21 = -(sr_ch + (sp * cr_sh));
	matrix->L31 = -(cp * sh);

	matrix->L12 = sr * cp;
	matrix->L22 = cp * cr;
	matrix->L32 = -sp;

	matrix->L13 = (sp * sr_ch) + cr_sh;
	matrix->L23 = (sp * cr_ch) - sr_sh;
	matrix->L33 = cp * ch;
}

void matrix::generate2(ANGLES heading, ANGLES pitch, ANGLES roll, FPMATRIX_PTR matrix)
{
	Float	sh,sp,sr,ch,cp,cr;

	Float	sp_sh,sr_ch,sp_ch,ch_cr;

	fpSin_Cos(heading,	sh,	ch);
	fpSin_Cos(pitch,	sp,	cp);
	fpSin_Cos(roll,		sr,	cr);

	sp_sh = sp * sh;
	sr_ch = sr * ch;
	sp_ch = sp * ch;
	ch_cr = ch * cr;

	matrix->L11 = ch_cr + (sp_sh * sr);
	matrix->L12 = sr_ch - (sp_sh * cr);
	matrix->L13 = cp * sh;

	matrix->L21 = -(sr *cp);
	matrix->L22 = cp * cr;
	matrix->L23 = sp;

	matrix->L31 = (sp * sr_ch) - (sh * cr);
	matrix->L32 = -((cr * sp_ch) + (sh * sr));
	matrix->L33 = cp * ch;
}

void matrix::inverse(ANGLES heading, ANGLES pitch, ANGLES roll, FPMATRIX_PTR matrix)
{
	Float	sh,sp,sr,ch,cp,cr;

	Float	cr_ch,sr_sp,cr_sp,temp;

	fpSin_Cos(heading,	sh,	ch);
	fpSin_Cos(pitch,	sp,	cp);
	fpSin_Cos(roll,		sr,	cr);

	cr_ch = cr * ch;
	sr_sp = sr * sp;
	cr_sp = cr * sp;

	matrix->L11	=	cr_ch - (sr_sp * sh);
	matrix->L21	=	sr * cp;
	matrix->L31	=	(sr_sp * ch) + (cr * sh);

	matrix->L12	=	-(sr * ch) - (cr_sp * sh);
	matrix->L22	=	cr * cp;
	matrix->L32	=	(cr_ch * sp) - (sr * sh);

	matrix->L13	=	-(cp * sh);
	matrix->L23	=	-sp;
	matrix->L33	=	cp * ch;
}

void matrix::getxdeltas(FPMATRIX_PTR T, IFShare& x, IFShare& y, IFShare& z)
{
	x.f = T->L11;
	y.f = T->L21;
	z.f = T->L31;
}

void matrix::getzdeltas(FPMATRIX_PTR T, IFShare& x, IFShare& y, IFShare& z)
{
	x.f = T->L13;
	y.f = T->L23;
	z.f = T->L33;
}

UWord matrix::transform(FPMATRIX_PTR T, IFShare& x, IFShare& y, IFShare& z)
{
	Float	fx = (Float)x.i,
			fy = (Float)y.i,
			fz = (Float)z.i;

	x.f = (T->L11 * fx) + (T->L12 * fy) + (T->L13 * fz);
	y.f = (T->L21 * fx) + (T->L22 * fy) + (T->L23 * fz);
	z.f = (T->L31 * fx) + (T->L32 * fy) + (T->L33 * fz);

	return 0;
}

UWord matrix::transformNC(FPMATRIX_PTR T, IFShare& x, IFShare& y, IFShare& z)
{
	Float	fx = (Float)x.i,
			fy = (Float)y.i,
			fz = (Float)z.i;

	x.f = (T->L11 * fx);
	x.f += (T->L12 * fy);
	x.f += (T->L13 * fz);

	y.f = (T->L21 * fx);
	y.f += (T->L22 * fy);
	y.f += (T->L23 * fz);

	z.f = (T->L31 * fx);
	z.f += (T->L32 * fy);
	z.f += (T->L33 * fz);

	return 0L;
}

void matrix::transform(FPMATRIX_PTR T, DoPointStruc& dp)
{
	D3DVALUE	fx,fy,fz;

	dp.getPosition(fx,fy,fz);

	dp.setPosition(	(T->L11 * fx) + (T->L12 * fy) + (T->L13 * fz),
					(T->L21 * fx) + (T->L22 * fy) + (T->L23 * fz),
					(T->L31 * fx) + (T->L32 * fy) + (T->L33 * fz)	);

}

UWord matrix::fptrans(FPMATRIX_PTR T, IFShare& x, IFShare& y, IFShare& z)
{
	Float	fx = x.f,
			fy = y.f,
			fz = z.f;
	x.f = (T->L11 * fx) + (T->L12 * fy) + (T->L13 * fz);
	y.f = (T->L21 * fx) + (T->L22 * fy) + (T->L23 * fz);
	z.f = (T->L31 * fx) + (T->L32 * fy) + (T->L33 * fz);

	UWord retval=0;
	return retval;
}

void matrix::transform_y(FPMATRIX_PTR T, SLong y,
						IFShare& rtx, IFShare& rty, IFShare& rtz)
{
	Float	fy = (Float)y;
	rtx.f = fy * T->L12;
	rty.f = fy * T->L22;
	rtz.f = fy * T->L32;
}

void matrix::multiply(FPMATRIX_PTR t, FPMATRIX_PTR sip)
{
	FPMATRIX		tmat;
	FPMATRIX_PTR	dip = &tmat;

	Float	*si,*di;

	int	j;

	si = &sip->L11;
	di = &dip->L11;

	for(j=0;j<3;j++)
	{
		*di++	= (*si * t->L11)
				+ (*(si+1) * t->L21)
				+ (*(si+2) * t->L31);

		*di++ 	= (*si * t->L12)
				+ (*(si+1) * t->L22)
				+ (*(si+2) * t->L32);

		*di++ 	= (*si * t->L13)
				+ (*(si+1) * t->L23)
				+ (*(si+2) * t->L33);

		si += 3;
	}

	*t = *dip;
}

void matrix::SetViewParams(Window* win,ANGLES viewCone,SLong viewRange)
{
}

void matrix::generateh(ANGLES hdg,FPMATRIX& m)
{
	Float sin_hdg,cos_hdg;
	fpSin_Cos(hdg,sin_hdg,cos_hdg);
	m.L11=m.L33=cos_hdg;
	m.L31=-sin_hdg;
	m.L13=sin_hdg;
	m.L21=m.L12=m.L32=m.L23=0.0;
	m.L22=1.0;
}

void matrix::generatep(ANGLES pitch, FPMATRIX& m)
{
	Float sin_pitch,cos_pitch;
	pitch=ANGLES_0Deg-pitch;
	fpSin_Cos(pitch,sin_pitch,cos_pitch);
	m.L11=1.0;
	m.L21=m.L31=m.L12=m.L13=0.0;
	m.L22=m.L33=cos_pitch;
	m.L32=sin_pitch;
	m.L23=-sin_pitch;
}

void matrix::generater(ANGLES roll,FPMATRIX& m)
{
	Float sin_roll,cos_roll;
	roll=ANGLES_0Deg-roll;
	fpSin_Cos(roll,sin_roll,cos_roll);
	m.L11=m.L22=cos_roll;
	m.L21=sin_roll;
	m.L12=-sin_roll;
	m.L31=m.L32=m.L13=m.L23=0.0;
	m.L33=1.0;
}

void matrix::inverseMobileMatrix(ANGLES hdg,ANGLES pitch,ANGLES roll,FPMATRIX& m)
{
	FPMATRIX h,p,r;

	hdg=ANGLES_0Deg-hdg;
	pitch=ANGLES_0Deg-pitch;
	roll=ANGLES_0Deg-roll;

	generateh(hdg,h);
	generatep(pitch,p);
	generater(roll,r);

	m=h;
	multiply(&m,&p);
	multiply(&m,&r);

}

void matrix::Generate(ANGLES heading,ANGLES pitch,ANGLES roll,FPMATRIX* matrix)
{
	Float	sh,sp,sr,ch,cp,cr;

	fpSin_Cos(heading,	sh,	ch);
	fpSin_Cos(pitch,	sp,	cp);
	fpSin_Cos(roll,		sr,	cr);

	Float	sr_sh,sr_ch,cr_sh,cr_ch;

	sr_sh = sr * sh;
	sr_ch = sr * ch;
	cr_sh = cr * sh;
	cr_ch = cr * ch;

	matrix->L11 = cr_ch - (sp * sr_sh);
	matrix->L21 = -(sr_ch + (sp * cr_sh));
	matrix->L31 = -(cp * sh);

	matrix->L12 = sr * cp;
	matrix->L22 = cp * cr;
	matrix->L32 = -sp;

	matrix->L13 = (sp * sr_ch) + cr_sh;
	matrix->L23 = (sp * cr_ch) - sr_sh;
	matrix->L33 = cp * ch;

	FPMATRIX viewMat;

	viewMat.L11=1./FoV;
	viewMat.L21=0.;
	viewMat.L31=0.;

	viewMat.L12=0.;
	viewMat.L22=1./aspectRatio;
	viewMat.L32=0.;

	viewMat.L13=0.;
	viewMat.L23=0.;
	viewMat.L33=1.;

	multiply(matrix,&viewMat);
}

void matrix::GenerateV(ANGLES heading,ANGLES pitch,ANGLES roll,FPMATRIX* matrix)
{
	Float	sh,sp,sr,ch,cp,cr;

	fpSin_Cos(heading,	sh,	ch);
	fpSin_Cos(pitch,	sp,	cp);
	fpSin_Cos(roll,		sr,	cr);

	Float	sr_sh,sr_ch,cr_sh,cr_ch;

	sr_sh = sr * sh;
	sr_ch = sr * ch;
	cr_sh = cr * sh;
	cr_ch = cr * ch;

	matrix->L11 = cr_ch - (sp * sr_sh);
	matrix->L21 = -(sr_ch + (sp * cr_sh));
	matrix->L31 = -(cp * sh);

	matrix->L12 = sr * cp;
	matrix->L22 = cp * cr;
	matrix->L32 = -sp;

	matrix->L13 = (sp * sr_ch) + cr_sh;
	matrix->L23 = (sp * cr_ch) - sr_sh;
	matrix->L33 = cp * ch;
}

void matrix::Generate2(	ANGLES heading,ANGLES pitch,ANGLES roll,
						Float scale,
						FPMATRIX* mp)
	{
	Float* matrix=(Float*)mp;
	Float sh,sp,sr,ch,cp,cr;
	Float sp_sh,sr_ch,sp_ch,ch_cr;

	fpSin_Cos(heading,sh,ch);
	fpSin_Cos(pitch,sp,cp);
	fpSin_Cos(roll,sr,cr);

	sp_sh=sp*sh;
	sr_ch=sr*ch;
	sp_ch=sp*ch;
	ch_cr=ch*cr;

	Float temp=Float(scale);
	matrix[0]=(ch_cr+(sp_sh*sr))*temp;
	matrix[1]=(sr_ch-(sp_sh*cr))*temp;
	matrix[2]=cp*sh*temp;

	matrix[3]=-sr*cp*temp;
	matrix[4]=cp*cr*temp;
	matrix[5]=sp*temp;

	matrix[6]=((sp*sr_ch)-(sh*cr))*temp;
	matrix[7]=-((cr*sp_ch)+(sh*sr))*temp;
	matrix[8]=cp*ch*temp;
}

void matrix::GenerateXY(Float	&xscale,Float	&yscale)
{
	xscale = 1./FoV;
	yscale = 1./aspectRatio;
}

void matrix::GenerateRadar(ANGLES heading,ANGLES pitch,ANGLES roll,FPMATRIX* matrix)
{
	Float	sh,sp,sr,ch,cp,cr;

	fpSin_Cos(-heading,	sh,	ch);
	fpSin_Cos(-pitch,	sp,	cp);
	fpSin_Cos(-roll,		sr,	cr);

	Float	sr_sh,sr_ch,cr_sh,cr_ch;

	sr_sh = sr * sh;
	sr_ch = sr * ch;
	cr_sh = cr * sh;
	cr_ch = cr * ch;

	matrix->L11 = cr_ch - (sp * sr_sh);
	matrix->L21 = -(sr_ch + (sp * cr_sh));
	matrix->L31 = -(cp * sh);

	matrix->L12 = sr * cp;
	matrix->L22 = cp * cr;
	matrix->L32 = -sp;

	matrix->L13 = (sp * sr_ch) + cr_sh;
	matrix->L23 = (sp * cr_ch) - sr_sh;
	matrix->L33 = cp * ch;

	FPMATRIX viewMat;

	Float	MYFoV;

	fpTan(ANGLES_10Deg,MYFoV);

	viewMat.L11=1./MYFoV;
	viewMat.L21=0.;
	viewMat.L31=0.;

	viewMat.L12=0.;
	viewMat.L22=1./MYFoV;
	viewMat.L32=0.;

	viewMat.L13=0.;
	viewMat.L23=0.;
	viewMat.L33=1.;

	multiply(matrix,&viewMat);
}

void	matrix::Transform(FPMATRIX_PTR T, Float& x, Float& y, Float& z)
{
	Float	tmpx = x;
	Float	tmpy = y;
	Float	tmpz = z;

	x = (T->L11 * tmpx) + (T->L12 * tmpy) + (T->L13 * tmpz);
	y = (T->L21 * tmpx) + (T->L22 * tmpy) + (T->L23 * tmpz);
	z = (T->L31 * tmpx) + (T->L32 * tmpy) + (T->L33 * tmpz);
}

void	matrix::Generate3DS(Float*	matrix, SWord& hdg, SWord& pitch, SWord& roll)
{
	Float	sh,sp,sr,ch,cp,cr;
	Float	sp_sh,sr_ch,sp_ch,ch_cr;
	ANGLES	aHdg = Angles(hdg);
	ANGLES	aPitch = Angles(pitch);
	ANGLES	aRoll = Angles(roll);

	fpSin_Cos(aHdg,		sh,	ch);
	fpSin_Cos(aPitch,	sp,	cp);
	fpSin_Cos(aRoll,	sr,	cr);

	sp_sh=sp*sh;
	sr_ch=sr*ch;
	sp_ch=sp*ch;
	ch_cr=ch*cr;

	matrix[0]=ch_cr+(sp_sh*sr);
	matrix[1]=cp*sh;
	matrix[2]=sr_ch-(sp_sh*cr);

	matrix[3]=(sp*sr_ch)-(sh*cr);
	matrix[4]=cp*ch;
	matrix[5]=-((cr*sp_ch)+(sh*sr));

	matrix[6]=-sr*cp;
	matrix[7]=sp;
	matrix[8]=cp*cr;
}
