#ifndef	VECTOR_Included
#define	VECTOR_Included

#define	DEFAULT_VECTOR 0

class	sdlong;
class	vector;

typedef	class	sdlong	SDLong, *SDLongP;
typedef	class	vector	Vector,	*VectorP;

#if defined(BOB_LINUX)
static inline long long bob_sd_get(const void* p)
{ const SLong* s=(const SLong*)p; return ((long long)s[0]<<32) | (unsigned long long)(ULong)s[1]; }
static inline void bob_sd_set(void* p, long long v)
{ SLong* s=(SLong*)p; s[0]=(SLong)(v>>32); s[1]=(SLong)(ULong)(unsigned long long)v; }
#endif


#ifdef	__WATCOMC__

extern	SLong	LMulDiv(SLong, SLong, SLong);

#pragma	aux		LMulDiv =	\
				"imul	ebx"\
				"idiv	ecx"\
				parm	[eax] [ebx] [ecx] \
				modify	[edx] \
				value	[eax]

#else
#if defined(BOB_LINUX)
inline SLong LMulDiv( SLong num, SLong num2, SLong num3 )
{ return (SLong)((long long)num*(long long)num2/(long long)num3); }
#elif defined(__MSVC__)

inline SLong LMulDiv( SLong num, SLong num2, SLong num3 )
{
	SLong	retval;
   __asm
   {
	mov		eax,num;
	mov		ebx,num2;
	mov		ecx,num3;
	imul	ebx;
	idiv	ecx;
	mov		retval,eax
   }
   return retval;
}

#endif
#endif

#ifdef __WATCOMC__
extern	SLong	MakeSign(SLong );
#pragma	aux		MakeSign =	\
				"mov	edx,eax"\
				"sar	edx,0x1F"\
				parm	[eax]\
				value	[edx]
#else
#if defined(BOB_LINUX)
inline SLong MakeSign(SLong num)
{ return (SLong)(num >> 31); }
#elif defined(__MSVC__)

inline SLong MakeSign(SLong num)
{
	SLong retval;
	__asm
	{
		mov		eax,num;
		mov		edx,eax;
		sar		edx,0x1F;
		mov		retval,edx;
	}
	return retval;
}

#endif
#endif

#ifdef __WATCOMC__
extern	void	SDLongAdd(sdlong&, sdlong& );
#pragma	aux		SDLongAdd = \
				"mov	edx,[edi]"\
				"mov	eax,[edi+4]"\
				"add	[esi+4],eax"\
				"adc	[esi],edx"\
				parm	[esi] [edi]\
				modify	[eax edx]
#else
#if defined(BOB_LINUX)
inline void SDLongAdd(sdlong& num, sdlong& num2)
{ bob_sd_set(&num, bob_sd_get(&num) + bob_sd_get(&num2)); }
#elif defined(__MSVC__)
inline void SDLongAdd(sdlong& num, sdlong& num2)
{
	__asm
	{
		mov		esi,num;
		mov		edi,num2;
		mov		edx,[edi];
		mov		eax,[edi+4];
		add		[esi+4],eax;
		adc		[esi],edx;
	}
}
#endif
#endif

#ifdef __WATCOMC__
extern	void	SDLongSub(sdlong&, sdlong& );
#pragma	aux		SDLongSub = \
				"mov	edx,[edi]"\
				"mov	eax,[edi+4]"\
				"sub	[esi+4],eax"\
				"sbb	[esi],edx"\
				parm	[esi] [edi]\
				modify	[eax edx]
#else
#if defined(BOB_LINUX)
inline  void SDLongSub(sdlong& num1, sdlong& num2)
{ bob_sd_set(&num1, bob_sd_get(&num1) - bob_sd_get(&num2)); }
#elif defined(__MSVC__)
inline  void SDLongSub(sdlong& num1, sdlong& num2)
{
	__asm
	{
		mov		esi,num1;
		mov		edi,num2;
		mov		edx,[edi];
		mov		eax,[edi+4];
		sub		[esi+4],eax;
		sbb		[esi],edx;
	}
}
#endif
#endif

#ifdef __WATCOMC__
extern	void	SDLongMul(sdlong&, sdlong& );

#pragma	aux		SDLongMul = \
				"mov	edx,[esi]"	\
				"mov	eax,[edi]"	\
				"sar	edx,0x1F"	\
				"sar	eax,0x1F"	\
				"mov	ebx,eax"	\
				"xor	ebx,edx"	\
				"push	ebx"		\
				"mov	ebx,edx"	\
				"mov	edx,[esi]"	\
				"mov	eax,[esi+4]"\
				"xor	edx,ebx"	\
				"xor	eax,ebx"	\
				"sub	eax,ebx"	\
				"sbb	edx,ebx"	\
				"mov	[esi],edx"	\
				"mov	[esi+4],eax"\
				"mov	edx,[edi]"	\
				"mov	ebx,edx"	\
				"sar	ebx,0x1F"	\
				"mov	eax,[edi+4]"\
				"xor	edx,ebx"	\
				"xor	eax,ebx"	\
				"sub	eax,ebx"	\
				"sbb	edx,ebx"	\
				"push	eax"		\
				"push	edx"		\
				"mov	ecx,[esi]"	\
				"mul	ecx"		\
				"mov	ebx,eax"	\
				"pop	edx"		\
				"pop	eax"		\
				"mov	ecx,[esi+4]"\
				"mul	ecx"		\
				"add	edx,ebx"	\
				"pop	ebx"		\
				"add	eax,ebx"	\
				"adc	edx,ebx"	\
				"xor	eax,ebx"	\
				"xor	edx,ebx"	\
				"mov	[esi],edx"	\
				"mov	[esi+4],eax"\
				parm	[esi] [edi]	\
				modify	[eax ebx ecx edx]
#else
#if defined(BOB_LINUX)
inline void SDLongMul(sdlong& num1, sdlong& num2)
{ bob_sd_set(&num1, bob_sd_get(&num1) * bob_sd_get(&num2)); }
#elif defined(__MSVC__)

inline void SDLongMul(sdlong& num1, sdlong& num2)
{
	__asm
	{
		mov esi,num1;
		mov edi,num2;
		mov	edx,[esi];
		mov	eax,[edi];
		sar	edx,0x1F;
		sar	eax,0x1F;
		mov	ebx,eax;
		xor	ebx,edx;
		push	ebx;
		mov	ebx,edx;
		mov	edx,[esi];
		mov	eax,[esi+4];
		xor	edx,ebx;
		xor	eax,ebx;
		sub	eax,ebx;
		sbb	edx,ebx;
		mov	[esi],edx;
		mov	[esi+4],eax;
		mov	edx,[edi];
		mov	ebx,edx;
		sar	ebx,0x1F;
		mov	eax,[edi+4];
		xor	edx,ebx;
		xor	eax,ebx;
		sub	eax,ebx;
		sbb	edx,ebx;
		push	eax;
		push	edx;
		mov	ecx,[esi];
		mul	ecx;
		mov	ebx,eax;
		pop	edx;
		pop	eax;
		mov	ecx,[esi+4];
		mul	ecx;
		add	edx,ebx;
		pop	ebx;
		add	eax,ebx;
		adc	edx,ebx;
		xor	eax,ebx;
		xor	edx,ebx;
		mov	[esi],edx;
		mov	[esi+4],eax;
	}
}
#endif
#endif

#ifdef __WATCOMC__

extern	void	SDLongAbs(sdlong&);

#pragma	aux		SDLongAbs = \
				"mov	edx,[esi]"	\
				"mov	ebx,edx"	\
				"sar	ebx,0x1F"	\
				"mov	eax,[esi+4]"\
				"xor	edx,ebx"	\
				"xor	eax,ebx"	\
				"sub	eax,ebx"	\
				"sbb	edx,ebx"	\
				"mov	[esi+4],eax"\
				"mov	[esi],edx"	\
				parm	[esi]		\
				modify	[eax edx]

#else
#if defined(BOB_LINUX)
inline void SDLongAbs(sdlong& num)
{ long long v=bob_sd_get(&num); bob_sd_set(&num, v<0?-v:v); }
#elif defined(__MSVC__)

inline void SDLongAbs(sdlong& num)
{
	__asm
	{
		mov	esi,num;
		mov	edx,[esi];
		mov	ebx,edx;
		sar	ebx,0x1F;
		mov	eax,[esi+4];
		xor	edx,ebx;
		xor	eax,ebx;
		sub	eax,ebx;
		sbb	edx,ebx;
		mov	[esi+4],eax;
		mov	[esi],edx;
	}
}
#endif
#endif

#ifdef __WATCOMC__

extern	void	SDLongSHL(sdlong&,SLong );
#pragma	aux		SDLongSHL = \
				"mov	edx,[esi]"	\
				"mov	eax,[esi+4]"\
				"l1:"				\
				"add	eax,eax"	\
				"adc	edx,edx"	\
				"dec	ecx"		\
				"jnz	short l1"	\
				"mov	[esi],edx"	\
				"mov	[esi+4],eax"\
				parm	[esi] [ecx]	\
				modify	[eax ecx edx]

#else
#if defined(BOB_LINUX)
inline void SDLongSHL(sdlong& num1,SLong num2 )
{ long long v=bob_sd_get(&num1); if(num2>0) v=(num2>=64)?0:(v<<num2); bob_sd_set(&num1,v); }
#elif defined(__MSVC__)

inline void SDLongSHL(sdlong& num1,SLong num2 )
{
	__asm
	{
		mov esi,num1;
		mov ecx,num2;
		mov	edx,[esi];
		mov	eax,[esi+4];
		l1:;
		add	eax,eax;
		adc	edx,edx;
		dec	ecx;
		jnz	short l1;
		mov	[esi],edx;
		mov	[esi+4],eax;
	}
}
#endif
#endif

#ifdef __WATCOMC__
extern	void	SDLongSHR(sdlong&,SLong );
#pragma	aux		SDLongSHR = \
				"mov	edx,[esi]"	\
				"mov	eax,[esi+4]"\
				"l1:"				\
				"shr	edx,1"		\
				"rcr	eax,1"		\
				"dec	ecx"		\
				"jnz	short l1"	\
				"mov	[esi],edx"	\
				"mov	[esi+4],eax"\
				parm	[esi] [ecx]	\
				modify	[eax ecx edx]

#else
#if defined(BOB_LINUX)
inline	void	SDLongSHR(sdlong& num1,SLong num2)
{ unsigned long long v=(unsigned long long)bob_sd_get(&num1); if(num2>0) v=(num2>=64)?0:(v>>num2); bob_sd_set(&num1,(long long)v); }
#elif defined(__MSVC__)
inline	void	SDLongSHR(sdlong& num1,SLong num2)
{
	__asm
	{
		mov esi,num1;
		mov ecx,num2;
		mov	edx,[esi];
		mov	eax,[esi+4];
		l1:;
		shr	edx,1;
		rcr	eax,1;
		dec	ecx;
		jnz	short l1;
		mov	[esi],edx;
		mov	[esi+4],eax;
	}
}
#endif
#endif

#ifdef __WATCOMC__
extern	SLong	SDLongSGN(sdlong&);
#pragma	aux		SDLongSGN = \
				"mov	eax,[esi]"	\
				"shr	eax,0x1F"	\
				parm	[esi]		\
				value	[eax]

#else
#if defined(BOB_LINUX)
inline SLong SDLongSGN(sdlong& num)
{ return bob_sd_get(&num) < 0 ? 1 : 0; }
#elif defined(__MSVC__)

inline SLong SDLongSGN(sdlong& num)
{
	SLong retval;
	__asm
	{
		mov esi,num;
		mov	eax,[esi];
		shr	eax,0x1F;
		mov retval,eax;
	}
	return retval;
}
#endif
#endif

#ifdef __WATCOMC__

extern	Bool	SDLong2Long(sdlong&);
#pragma	aux		SDLong2Long = \
				"mov	eax,[esi]"		\
				"mov	edx,[esi+4]"	\
				"mov	ebx,eax"		\
				"sar	ebx,0x1F"		\
				"xor	eax,ebx"		\
				"xor	edx,ebx"		\
				"sub	eax,ebx"		\
				"mov	al,0"			\
				"jnz	short False"	\
				"sbb	edx,ebx"		\
				"and	edx,0x080000000"\
				"jnz	short False"	\
				"inc	al"				\
				"False:"				\
				parm	[esi]			\
				modify	[eax ebx edx]	\
				value	[al]
#else
#if defined(BOB_LINUX)
inline	Bool	SDLong2Long(sdlong& num)
{ long long v=bob_sd_get(&num); long long a=v<0?-v:v; return (a < 0x80000000LL) ? BOOL_TRUE : BOOL_FALSE; }
#elif defined(__MSVC__)
inline	Bool	SDLong2Long(sdlong& num)
{
	UByte retval;
	__asm
	{
		mov esi,num;
		mov	eax,[esi];
		mov	edx,[esi+4];
		mov	ebx,eax;
		sar	ebx,0x1F;
		xor	eax,ebx;
		xor	edx,ebx;
		sub	eax,ebx;
		mov	al,0;
		jnz	short False;
		sbb	edx,ebx;
		and	edx,0x080000000;
		jnz	short False;
		inc	al;
		False:;
		mov retval,al;
	}
	return (Bool)retval;
}
#endif
#endif



class	sdlong
{
	public:
		SLong	hi;
		ULong	lo;

		CON		sdlong()	{};

		CON		sdlong(SLong x)
				{
					lo = (ULong )x;
					hi = MakeSign(x);
				};

		friend	sdlong	operator+(sdlong,sdlong);
		friend	sdlong	operator-(sdlong,sdlong);
		friend	sdlong	operator*(sdlong,sdlong);
		friend	sdlong	operator/(sdlong,sdlong);

		friend	sdlong	operator<<(sdlong,SLong);
		friend	sdlong	operator>>(sdlong,SLong);

		sdlong&	operator+=(sdlong);
		sdlong&	operator-=(sdlong);
		sdlong&	operator*=(sdlong);
		sdlong&	operator/=(sdlong);

		sdlong&	operator>>=(SLong);
		sdlong&	operator<<=(SLong);

		friend	sdlong	operator|(sdlong,sdlong);
		friend	sdlong	operator&(sdlong,sdlong);
		friend	sdlong	operator^(sdlong,sdlong);

		sdlong&	operator|=(sdlong);
		sdlong&	operator&=(sdlong);
		sdlong&	operator^=(sdlong);

		friend	Bool	operator>(sdlong,sdlong);
		friend	Bool	operator>=(const sdlong&,const sdlong&);
		friend	Bool	operator==(sdlong,sdlong);
		friend	Bool	operator!=(sdlong,sdlong);
		friend	Bool	operator<=(sdlong,sdlong);
		friend	Bool	operator<(sdlong,sdlong);
};

inline	Bool operator==(sdlong a,sdlong b)
{
	if (a.hi != b.hi)	return	(Bool)FALSE;
	if (a.lo != b.lo)	return	(Bool)FALSE;
	return	(Bool)TRUE;
}

inline	Bool operator!=(sdlong a,sdlong b)
{
	if (a.hi != b.hi)	return	(Bool)TRUE;
	if (a.lo != b.lo)	return	(Bool)TRUE;
	return	(Bool)FALSE;
}

inline	Bool operator>(sdlong a,sdlong b)
{
	if (a.hi > b.hi)	return	(Bool)TRUE;
	
	if (a.hi < b.hi)	return	(Bool)FALSE;

	if (a.lo == b.lo)	return	(Bool)FALSE;

	if (a.hi >= 0)
	{
		if (a.lo > b.lo)return	(Bool)TRUE;
		return	(Bool)FALSE;
	}
	if (a.lo < b.lo)	return	(Bool)FALSE;
	return	(Bool)TRUE;
}

inline	Bool operator>=(const sdlong& a,const sdlong& b)
{
	if (a.hi > b.hi)	return	(Bool)TRUE;
	
	if (a.hi < b.hi)	return	(Bool)FALSE;

	if (a.lo == b.lo)	return	(Bool)TRUE;

	if (a.hi >= 0)
	{
		if (a.lo > b.lo)return	(Bool)TRUE;
		return	(Bool)FALSE;
	}
	if (a.lo < b.lo)	return	(Bool)FALSE;
	return	(Bool)TRUE;
}

inline	Bool operator<(sdlong a,sdlong b)
{
	if (a.hi < b.hi)	return	(Bool)TRUE;
	
	if (a.hi > b.hi)	return	(Bool)FALSE;

	if (a.lo == b.lo)	return	(Bool)FALSE;

	if (a.hi >= 0)
	{
		if (a.lo < b.lo)return	(Bool)TRUE;
		return	(Bool)FALSE;
	}
	if (a.lo > b.lo)	return	(Bool)FALSE;
	return	(Bool)TRUE;
}

inline	Bool operator<=(sdlong a,sdlong b)
{
	if (a.hi < b.hi)	return	(Bool)TRUE;
	
	if (a.hi > b.hi)	return	(Bool)FALSE;

	if (a.lo == b.lo)	return	(Bool)TRUE;

	if (a.hi >= 0)
	{
		if (a.lo < b.lo)return	(Bool)TRUE;
		return	(Bool)FALSE;
	}
	if (a.lo > b.lo)	return	(Bool)FALSE;
	return	(Bool)TRUE;
}

inline	sdlong&	sdlong::operator|=(sdlong a)
{
	hi |= a.hi; lo |= a.lo;

	return	*this;
}

inline	sdlong&	sdlong::operator&=(sdlong a)
{
	hi &= a.hi; lo &= a.lo;

	return	*this;
}

inline	sdlong&	sdlong::operator^=(sdlong a)
{
	hi ^= a.hi; lo ^= a.lo;

	return	*this;
}

inline	sdlong	operator|(sdlong a,sdlong b)
{
	sdlong	res = a;
	res	|= b;
	return	res;
}

inline	sdlong	operator&(sdlong a,sdlong b)
{
	sdlong	res = a;
	res	&= b;
	return	res;
}

inline	sdlong	operator^(sdlong a,sdlong b)
{
	sdlong	res	= a;
	res	^= b;
	return	res;
}

inline	sdlong& sdlong::operator+=(sdlong x)
{
	SDLongAdd(*this,x);
	return *this;
}

inline	sdlong	operator+(sdlong a,sdlong b)
{
	sdlong	sum = a;
	sum += b;
	return	sum;
}

inline	sdlong& sdlong::operator-=(sdlong x)
{
	SDLongSub(*this,x);
	return *this;
}

inline	sdlong	operator-(sdlong a,sdlong b)
{
	sdlong	dif = a;
	dif -= b;
	return	dif;
}

inline	sdlong& sdlong::operator*=(sdlong x)
{
	SDLongMul(*this,x);
	return *this;
}

inline	sdlong	operator*(sdlong a,sdlong b)
{
	sdlong	prod = a;
	prod *= b;
	return	prod;
}

inline	sdlong&	sdlong::operator<<=(SLong s)
{
	SDLongSHL(*this,s);
	return	*this;
}

inline	sdlong	operator<<(sdlong a,SLong s)
{
	sdlong	val = a;
	SDLongSHL(val,s);
	return	val;
}

inline	sdlong&	sdlong::operator>>=(SLong s)
{
	SDLongSHR(*this,s);
	return	*this;
}

inline	sdlong	operator>>(sdlong a,SLong s)
{
	sdlong	val = a;
	SDLongSHR(val,s);
	return	val;
}

extern	void	SDLongDivU(sdlong&, sdlong& );

inline	sdlong& sdlong::operator/=(sdlong x)
{
	sdlong	div_this= 	*this;

	sdlong	by_this	=	x;

	SDLongAbs (div_this);

	SDLongAbs (by_this);

	if (div_this < by_this)	return	*this = (SLong )0;




	SLong	shiftcount = 0;

	SLong	result = 0;

	sdlong	temp = by_this;

	if ( (temp == 0) || (div_this.hi > 0x20000000) )
		return *this;

	for (;;)
	{
		if (div_this < temp)	break;

		temp += temp;

		shiftcount++;
	}
	by_this=temp>>1;

	for(;--shiftcount;)
	{
		if (div_this >= by_this)
		{
			div_this -= by_this;
			result ++;
		}

		div_this<<=(SLong )1;

		result<<=1;
	}

	if (SDLongSGN(*this) != SDLongSGN(x))
		result = 0-result;

	return *this = result;
}

inline	sdlong	operator/(sdlong a,sdlong b)
{
	sdlong	div = a;
	div /= b;
	return	div;
}

class	vector
{
	public:

		SLong	a, b, c;

		CON		vector()	{};

		CON		vector(SLong x, SLong y, SLong z)
				{
					a = x; b = y; c = z;
				}

		DES		~vector()	{};

		friend	vector operator+(vector, vector);
		friend	vector operator-(vector, vector);
		friend	vector operator%(vector, vector);
		friend	SLong  operator*(vector, vector);

		friend	vector operator*(vector, SLong );
		friend	vector operator*(SLong, vector );
		friend	vector operator/(vector, SLong );
		friend	vector operator/(SLong, vector );

		friend	vector operator*(vector, SWord );
		friend	vector operator/(vector, SWord );

		friend	Bool	operator==(vector,vector);
		friend	Bool	operator!=(vector,vector);

		vector&	operator+=(vector);
		vector&	operator-=(vector);
		vector&	operator%=(vector);
		SLong	operator*=(vector);

		vector& operator*=(SLong );
		vector& operator*=(SWord );

		vector& operator/=(SLong );
		vector& operator/=(SWord );

		static  SLong	RootGuess(SLong	guess,SLong squared);
		void	normalise();
		SLong	magnitude();
		vector  normal(vector, vector);
};

inline	vector& vector::operator+=(vector V)
{
	a += V.a; b += V.b; c += V.c;

	return *this;
}

inline	vector operator+(vector A, vector B)
{
	return vector(A.a + B.a, A.b + B.b, A.c + B.c);
}

inline 	vector& vector::operator-=(vector V)
{
	a -= V.a; b -= V.b; c -= V.c;

	return *this;
}

inline	vector operator-(vector A, vector B)
{
	return vector(A.a - B.a, A.b - B.b, A.c - B.c);
}

inline	SLong vector::operator*=(vector V)
{
	return	(a * V.a) + (b * V.b) + (c * V.c);
}

inline	SLong operator*(vector A, vector B)
{
	return	(A.a * B.a) + (A.b * B.b) + (A.c * B.c);
}

inline	vector& vector::operator%=(vector V)
{
	vector	retval(	(b * V.c - c * V.b),
					(c * V.a - a * V.c),
					(a * V.b - b * V.a)
				);

	*this = retval;

	return *this;
}

inline	vector operator%(vector A, vector B)
{
	vector	prod = A;

	prod %= B;

	return	prod;
}	

inline	vector& vector::operator*=(SLong S)
{
	a *= S; b *= S; c *= S;

	return *this;
}

inline vector& vector::operator*=(SWord S)
{
	return *this *= (SLong )S;
}

inline vector operator*(vector V, SLong S)
{
	vector prod = V;

	prod *= S;

	return prod;
}

inline vector operator*(SLong S, vector V)
{
	return V * S;
}

inline vector operator*(vector V, SWord S)
{
	return V * (SLong )S;
}

inline vector operator*(SWord S, vector V)
{
	return V * S;
}

inline	vector& vector::operator/=(SLong S)
{
	a /= S; b /= S; c /= S;

	return *this;
}

inline vector& vector::operator/=(SWord S)
{
	return *this /= (SLong )S;
}

inline vector operator/(vector V, SLong S)
{
	vector prod = V;

	prod /= S;

	return prod;
}

inline vector operator/(vector V, SWord S)
{
	return V / (SLong )S;
}

inline SLong vector::magnitude()
{
	SLong	max,med,min,temp;

	max = a<0?-a:a; med = b<0?-b:b; min = c<0?-c:c;

	if (max < med )
	{
		temp = max; max = med; med = temp;
	}

	if (max < min)
	{
		temp = max; max = min; min = max;
	}

	if (med < min)
	{
		temp = med; med = min; min = temp;
	}

	temp = med >> 2;

	med = temp;

	temp >>= 2;

	med += temp;

	temp >>= 1;

	med += temp;

	min	>>= 2;

	return max + med + min;
}

inline SLong	vector::RootGuess(SLong	guess,SLong squared)
{
	return ((squared / (guess<<1)) + (guess >> 1));
}

inline void vector::normalise()
{

	SLong	mag = RootGuess(magnitude(),a*a+b*b+c*c);

	a = LMulDiv(a,0x0100,mag);
	b = LMulDiv(b,0x0100,mag);
	c = LMulDiv(c,0x0100,mag);
}

inline vector vector::normal(vector A,vector B)
{
	vector	normal;

	normal = A % B;

	normal.normalise();

	return normal;
}

inline	Bool operator==(vector A,vector B)
{
	if (A.a != B.a)	return	(Bool)FALSE;
	if (A.b != B.b)	return	(Bool)FALSE;
	if (A.c != B.c)	return	(Bool)FALSE;
	return	(Bool)TRUE;
}

inline	Bool operator!=(vector A,vector B)
{
	if (A.a != B.a)	return	(Bool)TRUE;
	if (A.b != B.b)	return	(Bool)TRUE;
	if (A.c != B.c)	return	(Bool)TRUE;
	return	(Bool)FALSE;
}

const vector ORIGIN = vector(0,0,0);

#endif

