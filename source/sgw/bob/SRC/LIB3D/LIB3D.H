#ifndef LIB3D_Included
#define LIB3D_Included

#define _NO_VERTEX_SHARING_HDR

#include <d3dtypes.h>

#ifdef LIB3D_EXPORTS
#define LIB3D_API __declspec(dllexport)
#else
#define LIB3D_API __declspec(dllimport)
#endif

const ULong FORCE_TO_BACK_Z = 3;
const ULong NUM_Z_LAYERS = 4;

#ifndef DOUBLE_MATRIXES
typedef D3DVALUE R3DMATRIX_VAL;
struct R3DMATRIX
{
	union 
	{
		struct {
#pragma warning( disable : 4201)
            D3DVALUE        _11, _12, _13, _14;
            D3DVALUE        _21, _22, _23, _24;
            D3DVALUE        _31, _32, _33, _34;
            D3DVALUE        _41, _42, _43, _44;
        };
		D3DVALUE m[4][4];
	};
    R3DMATRIX() { }
    R3DMATRIX(  D3DVALUE _m00, D3DVALUE _m01, D3DVALUE _m02, D3DVALUE _m03,
                D3DVALUE _m10, D3DVALUE _m11, D3DVALUE _m12, D3DVALUE _m13,
                D3DVALUE _m20, D3DVALUE _m21, D3DVALUE _m22, D3DVALUE _m23,
                D3DVALUE _m30, D3DVALUE _m31, D3DVALUE _m32, D3DVALUE _m33
        )
        {
                m[0][0] = _m00; m[0][1] = _m01; m[0][2] = _m02; m[0][3] = _m03;
                m[1][0] = _m10; m[1][1] = _m11; m[1][2] = _m12; m[1][3] = _m13;
                m[2][0] = _m20; m[2][1] = _m21; m[2][2] = _m22; m[2][3] = _m23;
                m[3][0] = _m30; m[3][1] = _m31; m[3][2] = _m32; m[3][3] = _m33;
        }
	operator const D3DMATRIX() const 
	{
		const D3DMATRIX* tmp = (D3DMATRIX*)m;
		return *tmp;
	}
	bool operator== ( const R3DMATRIX& other ) const
	{
		for (ULong i=16,*aptr=(ULong*)&_11,*bptr=(ULong*)&other._11;i!=0;aptr++,bptr++)
			if (*aptr!=*bptr) return false;
		return true;
	}

};
#else
typedef double R3DMATRIX_VAL;
struct R3DMATRIX
{
    union {
        struct {
            R3DMATRIX_VAL        _11, _12, _13, _14;
            R3DMATRIX_VAL        _21, _22, _23, _24;
            R3DMATRIX_VAL        _31, _32, _33, _34;
            R3DMATRIX_VAL        _41, _42, _43, _44;
        };
        double m[4][4];
    };
    R3DMATRIX() { }
    R3DMATRIX(  R3DMATRIX_VAL _m00, R3DMATRIX_VAL _m01, R3DMATRIX_VAL _m02, R3DMATRIX_VAL _m03,
                R3DMATRIX_VAL _m10, R3DMATRIX_VAL _m11, R3DMATRIX_VAL _m12, R3DMATRIX_VAL _m13,
                R3DMATRIX_VAL _m20, R3DMATRIX_VAL _m21, R3DMATRIX_VAL _m22, R3DMATRIX_VAL _m23,
                R3DMATRIX_VAL _m30, R3DMATRIX_VAL _m31, R3DMATRIX_VAL _m32, R3DMATRIX_VAL _m33
        )
        {
                m[0][0] = _m00; m[0][1] = _m01; m[0][2] = _m02; m[0][3] = _m03;
                m[1][0] = _m10; m[1][1] = _m11; m[1][2] = _m12; m[1][3] = _m13;
                m[2][0] = _m20; m[2][1] = _m21; m[2][2] = _m22; m[2][3] = _m23;
                m[3][0] = _m30; m[3][1] = _m31; m[3][2] = _m32; m[3][3] = _m33;
        }

	R3DMATRIX( const D3DMATRIX& convert )
	{
		D3DVALUE* pother = (D3DVALUE*)&convert;
		R3DMATRIX_VAL* pv = (R3DMATRIX_VAL*)&_11;
		for ( int i = 0; i<16; i++ )
		{
			*pv++=*pother++;			
		}
	}
	
	operator const D3DMATRIX() const  
	{
		D3DMATRIX t;
		D3DVALUE* pt = (D3DVALUE*)&t;
		R3DMATRIX_VAL* pv = (R3DMATRIX_VAL*)&_11;
		for ( int i = 0; i<16; i++ )
		{
			*pt++=*pv++;			
		}
		return	t;		
	}

	bool operator== ( const R3DMATRIX& other ) const
	{
		for (ULong i=32,*aptr=(ULong*)&_11,*bptr=(ULong*)&other._11;i!=0;aptr++,bptr++)
			if (*aptr!=*bptr) return false;
		return true;
	}

};
#endif

#ifdef NDEBUG 
#define NODEFAULT   __assume(0)
#else
#ifdef _INSIDE_LIB3D_
#define NODEFAULT   default: INT3; break
#else
#define NODEFAULT	default: assert( 0 && "Default reached that doesn't exist" ); break
#endif
#endif

class F2UL_Round
{
	union
	{
		double f;
		ULong l[2];
	};
public:
	F2UL_Round( const double nf )
	{
		const double _BASE_ADD = (1024. * 1024. * 1024. * 1024. * 1024. * 4.);
		f=nf+_BASE_ADD;
	}
	inline operator ULong() 
	{
		return l[0];
	}
};

class F2UB_Clip
{
	union
	{
		float f;
		ULong l;
	};
public:
	F2UB_Clip( const float nf )
	{
		const double _BASE_ADD = 8388608.;
		f=nf+_BASE_ADD;
	}

	inline operator UByte()
	{
		if ( (l&0xFFFFFF00) != (0x4B000000) )
		{
			return (255-(l>>16))&0xFF;
		} else
		{
			return l&0xFF;
		}
	}
};

class R3DCOLOUR
{
public:
	union
	{
#pragma warning( disable : 4201)
		ULong all;
		struct
		{
#pragma warning( disable : 4201)
			UByte blue;
			UByte green;
			UByte red;
			UByte alpha;
		};
	};

#if !defined(BOB_LINUX)
	inline operator ULong()
	{
		return all;
	}
#endif
	inline operator ULong&()
	{
		return all;
	}

	inline operator const ULong() const
	{
		return all;
	}

	inline void set( UByte r, UByte g, UByte b )
	{
		red = r;
		green = g;
		blue = b;
	}

	inline R3DCOLOUR& operator= (const ULong t)
	{
		all = t;
		return *this;
	}

	inline void interpRGB( const R3DCOLOUR other, const double frac)
	{
		red+= UByte(double(other.red-red) * frac);
		green+= UByte(double(other.green-green) * frac);
		blue+= UByte(double(other.blue-blue) * frac);
	}

	inline void interpRGBA( const R3DCOLOUR other, const double frac)
	{
		red+= UByte(double(other.red-red) * frac);
		green+= UByte(double(other.green-green) * frac);
		blue+= UByte(double(other.blue-blue) * frac);
		alpha+= UByte(double(other.alpha-alpha) * frac);
	}

};

enum Angles : int;
const UWord NULL_LAND_TEXT_REF = 0xFFFF;

typedef ULong HDRIVER;
typedef ULong HMODE;
typedef ULong HTEXTUREMAP;

enum RENDERTARGET_TYPE {
	RENDERTARGET_PRIMARY = 0,
	RENDERTARGET_LANDSCAPE,
	RENDERTARGET_MIRROR
};

class HRENDERTARGET
{
	UByte targetType;
	UByte pad;
	UWord targetInstance;
public:
	HRENDERTARGET() { }
	HRENDERTARGET( ULong type )
	{
#ifndef NDEBUG
	if ( type == RENDERTARGET_LANDSCAPE )
		INT3;
#endif
		targetType = type;
	}
	HRENDERTARGET( ULong type, UWord instance )
	{
#ifndef NDEBUG
	if ( type != RENDERTARGET_LANDSCAPE )
		INT3;
#endif
		targetType = RENDERTARGET_LANDSCAPE;
		targetInstance = instance;
	}
	UByte getType() const { return targetType; }
	UWord getInstance() const { return targetInstance; }
};

#define	MAX_DRIVERS		16
#define	MAX_MODES		128
#define	MAX_TEXT_LENGTH	64

#define NUM_PALETTES	8

typedef enum HMATRIX : intptr_t {MATRIX_PROJECTION,MATRIX_VIEWER,MATRIX_OBJECT} HMATRIX;
typedef enum HAXIS {AXIS_PITCH,AXIS_HEADING,AXIS_ROLL} HAXIS;
typedef enum LIGHTFLAG {
	LF_ALPHA,
	LF_LIGHTSOURCE,
	LF_VERTEX,
	LF_FONT,
	LF_DEPTH,
	LF_AMBIENT,
	LF_LIGHTING,
	LF_SPECULAR,
	LF_MAPCOLBIT = 8,
	LF_DUMMY = 0xff
} LIGHTFLAG;
typedef enum HINTS {
	HINT_TRILINEAR,			HINT_BILINEAR,			HINT_NOBLEND,
	HINT_FULL_RES_TEXTURE,	HINT_HALF_RES_TEXTURE,	HINT_QUARTER_RES_TEXTURE,	HINT_EIGHTH_RES_TEXTURE,
	HINT_ALIASEDGES,		HINT_ALIASNONE,			HINT_CLIPPING_OFF,			HINT_CLIPPING_ON,
	HINT_2DRENDER,			HINT_3DRENDER,
	HINT_MAX_HINT
}
HINTS;
typedef enum TOGGLES {
	TOGGLE_GLOBALALPHA=0,
	TOGGLE_GLOBALTRANSPARENCY=TOGGLE_GLOBALALPHA,
	TOGGLE_GLOBALLUMINOSITY=TOGGLE_GLOBALALPHA,
	TOGGLE_GLOBAL2DZDEPTH,
	TOGGLE_TEXTURE_ZBIAS,
	TOGGLE_TRANSPARENT_ZBIAS,
	TOGGLE_TEXTURE_QUALITY
}
TOGGLES;
typedef enum TRANSFORMFLAGS {
	TF_NULL=0,
	TF_NOCOPY
}
TRANSFORMFLAGS;
typedef enum TCFLAGS {
	TC_NULL			= 0x00000000,
	TC_RENDERTARGET	= 0x00000001
}
TCFLAGS;
typedef struct MAPDESC
{
	UWord		w,h;
	UByteP		body;
	UByteP		alpha;
	UByteP		palette;
	UByte		paletteindex:4,
				isMasked:1,
				blendType:3;
	HTEXTUREMAP	hTextureMap;
}
MAPDESC;
typedef struct LIGHTINGDESC
{
	ULong		lowRGB;
	ULong		highRGB;
	ULong		ambientRGB;
	R3DCOLOUR	specularRGB;
	D3DVALUE	lowDot,highDot;
}
LIGHTINGDESC;
enum TextIdType {
	TIT_LOADED			= 0x0000,
	TIT_LANDSCAPE		= 0x8000,
	TIT_PLAIN			= 0xC000,
	TIT_MASK_INDEX		= 0x07FF,
	TIT_MASK_TYPE		= 0xC000,
	TIT_MASK_SECONDARY	= 0x3800,
	TIT_BASE_SECONDARY	= 0x0800,
	TIT_NULL			= 0xFFFF
};

enum { MSK_NONE = 0, MSK_MASKED, MSK_TRANS };
enum	AlphaBlendTypes {
	BLEND_NULL=0,
	BLEND_SRCALPHA_DESTSOLID,
	BLEND_ADDALPHA = BLEND_SRCALPHA_DESTSOLID,
	BLEND_SRCALPHA_DESTINVSRCALPHA,
	BLEND_AVERAGEALPHA = BLEND_SRCALPHA_DESTINVSRCALPHA,
	BLEND_SRCSOLID_DESTSOLID,
	BLEND_ADD = BLEND_SRCSOLID_DESTSOLID,
	BLEND_SRCRGB_DESTRBG,
	BLEND_MULTIPLY = BLEND_SRCRGB_DESTRBG,
	BLEND_SRCSOLID_DESTINVSRCALPHA,
	BLEND_GAY = BLEND_SRCSOLID_DESTINVSRCALPHA
};
typedef struct Material
{
	MAPDESC *p[3];
	float	tsW[3],tsH[3];
	ULong	isLand;
	UWord	uniqueTextID;
	UByte	materialFlags;
	UByte	c;
	UByte	f;
	UByte	isMasked;
	UByte	pad0,pad1;
	Material(UByte cc)
	{
		c=cc; 
		f=0x00;
		isLand=0;
		isMasked=MSK_NONE;
		uniqueTextID = TIT_PLAIN+cc;
		p[0]=p[1]=p[2]=NULL;
	}
	Material() 
	{
		p[0]=p[1]=p[2]=NULL;
		isMasked=MSK_NONE;
		f=0;
		c=0;
		isLand=0;
		uniqueTextID = TIT_NULL;
	}
	Material(MAPDESC *p0,MAPDESC *p1=NULL,MAPDESC *p2=NULL)
	{
		c=0;
		p[0]=p0; 
		p[1]=p1; 
		p[2]=p2; 
		f=0x00;
		if ( p[0]->isMasked )
		{
			isMasked=MSK_MASKED;
		} else 
		{
			if ( p[0]->alpha!=NULL )
				isMasked=MSK_TRANS;
			else
				isMasked=MSK_NONE;
		}

		isLand=0;
		for (int i=2;i>=0;i--)
			if (p[i]) 
			{
				tsW[i]=1.f/float(p[i]->w);
				tsH[i]=1.f/float(p[i]->h);
				f++;
			}

		uniqueTextID = p[0]->hTextureMap;
	}
}
HMATERIAL;

const HMATERIAL NULL_MATERIAL( UByte(0) );
const HMATERIAL FONTCOL_MATERIAL( UByte(254) );

inline ULong RGBMake(UByte r,UByte g,UByte b) { return (ULong(r)<<16)+(ULong(g)<<8)+ULong(b); }

typedef float D3DVALUE, *LPD3DVALUE;

class TextCoords
{
public:
	union {	SWord x;			D3DVALUE u; };
	union { SWord y;			D3DVALUE v; };
};

typedef D3DVECTOR R3DVECTOR;

class R3DVERTEX
{
public:

	union {	D3DVALUE x;			D3DVALUE sx; };
	union {	D3DVALUE y;			D3DVALUE sy; };
	union {	D3DVALUE z;			D3DVALUE sz; };
	union { D3DVALUE nx;		D3DVALUE rhw; };
	union { D3DVALUE ny;		R3DCOLOUR color; };
	union {	D3DVALUE nz; 		R3DCOLOUR specular; };
	union 
	{
		struct
		{
#pragma warning( disable : 4201)
			union {	SWord ix;			D3DVALUE tu; };
			union { SWord iy;			D3DVALUE tv; };
		};
		TextCoords	t[1];
	};
};

class R3DVERTEX2 : public R3DVERTEX
{
public:
	union {D3DVALUE tu1; D3DVALUE dvTU1; SWord ix1;};     
	union {D3DVALUE tv1; D3DVALUE dvTV1; SWord iy1;}; 
};

class _R3DVERTEX3 : public R3DVERTEX2
{
public:
	ULong pad0;
	ULong pad1;
};

#ifndef _NO_VERTEX_SHARING_HDR

const UWord UNIQUE_DOPOINTNUM = 0x0000;
#endif

enum DoPointFlags {
	ALL_INVALID			= 0x00000000,
	TEXTURE_COUNT1		= 1,
	TEXTURE_COUNT2		= 1<<1,
	LANDSCAPE_TEXTURE	= 1<<2,
	WORLD_COORDS		= 1<<3,
	TEXTURE_COORDS		= 1<<4,
	TEXTURE1_COORDS		= 1<<5,
	LIGHT_NORMAL		= 1<<6,
	DO_CLIP				= 1<<7,
	DO_SW_FOG			= 1<<8,
	ALL_VALID			= (WORLD_COORDS|TEXTURE_COORDS|TEXTURE1_COORDS |LIGHT_NORMAL),
	TEXTURE_COUNT_MASK	= (TEXTURE_COUNT1|TEXTURE_COUNT2),
	ALL_TEXT_COORDS		= (TEXTURE_COORDS|TEXTURE1_COORDS ),

	PLAINCOL_FLAG		= 1<<31,
};

#ifndef _NO_VERTEX_SHARING_HDR
class DoPointManagment
{
private:
	union
	{
#pragma warning( disable : 4201)
		ULong flags;
		struct
		{
#pragma warning( disable : 4201)
			ULong	flagBits:9,
					lightModeCount:22,
					plainColFlag:1;
		};
	};
	UWord doPointNum;
public:
	DoPointManagment( void )
	{
		setUnique();
	}

	UWord getDoPointNum( void ) const		{ return doPointNum; }
	void setDoPointNum(const UWord newVal)	{ doPointNum = newVal; }

	ULong getFlags( void ) const			{ return flags; }
	ULong getLightModeCount( void ) const		{ return lightModeCount; }
	void setLightModeCount( ULong val )		{ lightModeCount = val; }
	void setUnique( void )					{ memset( this, 0, sizeof(DoPointManagment) ); }
	void setAllValid( void )				{ flagBits = ALL_VALID; }
	void setAllInvalid( void )				{ flags = ALL_INVALID; }
	bool isAllValid( void ) const			{ return flags==ALL_VALID; }
	void setInvalidWorld( void )			{ flags&=~WORLD_COORDS; }
	void setValidWorld( void )				{ flags|=WORLD_COORDS; }
	ULong isWorldValid( void ) const		{ return flags&WORLD_COORDS; }
	void setInvalidTexture( void )			{ flags&=~TEXTURE_COORDS; }
	ULong isTextureValid( void ) const		{ return flags&TEXTURE_COORDS; }
	void setInvalidTexture1( void )			{ flags&=~TEXTURE1_COORDS; }
	ULong isTexture1Valid( void ) const		{ return flags&TEXTURE1_COORDS; }
	void setInvalidNormal( void )			{ flags&=~LIGHT_NORMAL; }
	ULong isNormalValid( void ) const		{ return flags&LIGHT_NORMAL; }
	void addToFlags( const int i )			{ flags+= i; }
	void clearLightModeFlags( void )		{ lightModeCount = 0; }

};
#endif

class DoPointStruc : 
#ifndef _INSIDE_LIB3D_
	protected R3DVERTEX2
#else
	public R3DVERTEX2
#endif
{
public:
#ifndef _NO_VERTEX_SHARING_HDR
	mutable DoPointManagment info;
	UWord uploadPass;
#endif

	DoPointStruc& operator = ( const DoPointStruc& source )
	{
		memcpy( this, &source, sizeof( R3DVERTEX2 ) );
#ifndef _NO_VERTEX_SHARING_HDR
		info.setAllInvalid();
#endif
		return *this;
	}
	
	const R3DVERTEX2& getR3DVert() const { return *((R3DVERTEX2*)this); }

	void setPosition( const D3DVALUE newX, const D3DVALUE newY, const D3DVALUE newZ )
	{
		x = newX;
		y = newY;
		z = newZ;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidWorld();
#endif
	}
	void setPosition( const D3DVALUE newX, const D3DVALUE newY )
	{
		x = newX;
		y = newY;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidWorld();
#endif
	}
	void getPosition( D3DVALUE &rx, D3DVALUE &ry, D3DVALUE &rz ) const
	{
		rx = x;
		ry = y;
		rz = z;
	}
	D3DVALUE getPosX( void ) const
	{
		return x;
	}
	D3DVALUE getPosY( void ) const
	{
		return y;
	}
	D3DVALUE getPosZ( void ) const
	{
		return z;
	}
	void setPosX( const D3DVALUE nx )
	{
		x = nx;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidWorld();
#endif
	}

	void setPosY( const D3DVALUE ny )
	{
		y = ny;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidWorld();
#endif
	}

	void setPosZ( const D3DVALUE nz )
	{
		z = nz;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidWorld();
#endif
	}

	void incPosX( const D3DVALUE offset )
	{
		x += offset;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidWorld();
#endif
	}

	void incPosY( const D3DVALUE offset )
	{
		y += offset;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidWorld();
#endif
	}

	void incPosZ( const D3DVALUE offset )
	{
		z += offset;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidWorld();
#endif
	}

	void incPos( const D3DVALUE xOff, const D3DVALUE yOff, const D3DVALUE zOff )
	{
		x+=xOff;
		y+=yOff;
		z+=zOff;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidWorld();
#endif
	}

	void setNormal( const R3DVECTOR& newVec )
	{
		memcpy( &nx, &newVec, sizeof( R3DVECTOR ) );
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidNormal();
#endif
	}

	void setNormal( const D3DVALUE newX, const D3DVALUE newY, const D3DVALUE newZ )
	{
		nx = newX;
		ny = newY;
		nz = newZ;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidNormal();
#endif
	}
	void setRHW( const D3DVALUE newrhw )
	{
		rhw = newrhw;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidNormal();
#endif
	}
	void getNormal( D3DVALUE &rx, D3DVALUE &ry, D3DVALUE &rz ) const
	{
		rx = nx;
		ry = ny;
		rz = nz;
	}
	void setVertexCol( const R3DCOLOUR newCol )
	{
		color = newCol;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidNormal();
#endif
	}

	void setVertexCol( const D3DCOLOR newCol )
	{
		color = newCol;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidNormal();
#endif
	}


	D3DVALUE getNormalX( void ) const
	{
		return nx;
	}
	D3DVALUE getNormalY( void ) const
	{
		return ny;
	}
	D3DVALUE getNormalZ( void ) const
	{
		return nz;
	}

	D3DCOLOR getVertexCol( void ) const
	{
		return ULong(color);
	}	


	void setIMapCoords( const SWord newX, const SWord newY )
	{
		ix = newX;
		iy = newY;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidTexture();
#endif
	}
	void getIMapCoords( SWord &rx, SWord &ry ) const
	{
		rx = ix;
		ry = iy;
	}
	SWord getIMapX( void  ) const
	{
		return ix;
	}
	SWord getIMapY( void  ) const
	{
		return iy;
	}
	void setIMapCoords1( const SWord newX, const SWord newY )
	{
		ix1 = newX;
		iy1 = newY;
#ifndef _NO_VERTEX_SHARING_HDR
		info.setInvalidTexture1();
#endif
	}
	void getIMapCoords1( SWord &rx, SWord &ry ) const
	{
		rx = ix1;
		ry = iy1;
	}
	SWord getIMapX1( void  ) const
	{
		return ix1;
	}
	SWord getIMapY1( void  ) const
	{
		return iy1;
	}

};

class SVertex : public DoPointStruc
{
	friend class CLib3D;
public:
	SVertex *pNext;			
#ifndef _NO_VERTEX_SHARING_HDR
	SVertex *identical;
#endif
	R3DMATRIX_VAL hw;
	ULong clipcode;			
	UWord vertIndex;
	static UWord copyCount;
	enum COUNTFLAGS {
		ODD_FRAME=1<<15,
		EVEN_FRAME=1<<14,
		FRAME_MASK=ODD_FRAME+EVEN_FRAME,
		COUNT_MASK=~FRAME_MASK
	};


	SVertex( void )
	{
#ifndef _NO_VERTEX_SHARING_HDR
		identical = NULL;
#endif
	}

	bool operator== (const SVertex& o) const
	{
		return (
			x	==	o.x		&&
			y	==	o.y		&&
			z	==	o.z		&&
			nx	==	o.nx	&&
			ny	==	o.ny	&&
			nz	==	o.nz	&&
			tu	==	o.tu	&&
			tv	==	o.tv	&&
			tu1	==	o.tu1	&&
			tv1	==	o.tv1	&&
			hw	==	o.hw	);
	}
	
	bool operator!= ( const SVertex& o) const
	{
		return ( !(*this==o) );
	}

	SVertex& operator= ( const DoPointStruc& source )
	{
		memcpy( this, &source, sizeof( DoPointStruc ) );
#ifndef _NO_VERTEX_SHARING_HDR
		source.info.setAllValid();
#endif
		return *this;
	}

	static void CountAndCopyReset( void )
	{
#ifndef _NO_VERTEX_SHARING_HDR
		if ( copyCount&ODD_FRAME )
		{ 
			copyCount=EVEN_FRAME;
		} else
		{
			copyCount=ODD_FRAME;
		}
#endif
	}

	void CountAndCopy( const DoPointStruc& source )
	{
#ifndef _NO_VERTEX_SHARING_HDR

		if ( !( source.info.getDoPointNum() & (copyCount&FRAME_MASK) ) )
		{
			source.info.setDoPointNum( ++copyCount );
			source.info.setAllInvalid();
		}
		memcpy( this, &source, sizeof( DoPointStruc ) );
		source.info.setAllValid();
		info.setDoPointNum( info.getDoPointNum()&COUNT_MASK );
#ifndef NDEBUG
		if ( copyCount == 1024 )
			INT3;
#endif
#else
		memcpy( this, &source, sizeof( DoPointStruc ) );
#endif
	}

	void Transform( const R3DMATRIX* mat )
	{
		R3DMATRIX_VAL tx = x;
		R3DMATRIX_VAL ty = y;
		R3DMATRIX_VAL tz = z;

 		x	= mat->_11*tx + mat->_21*ty + mat->_31*tz + mat->_41;
		y	= mat->_12*tx + mat->_22*ty + mat->_32*tz + mat->_42;
		z	= mat->_13*tx + mat->_23*ty + mat->_33*tz + mat->_43;
		hw	= mat->_14*tx + mat->_24*ty + mat->_34*tz + mat->_44;
	}

	void VolumetricSphere( D3DVALUE& radius)
	{

		D3DVALUE	oldZ = z;
		z -= radius;

		D3DVALUE fudgeScale = z/oldZ;
		radius *= fudgeScale;
		x *= fudgeScale;
		y *= fudgeScale;

	}

};

typedef SVertex Lib3DPoint;

typedef DWORD D3DCOLOR, *LPD3DCOLOR;

struct _DDCOLORKEY;
typedef _DDCOLORKEY DDCOLORKEY;
struct ROWANSURFACEDESC
{
	ULong	dwSize;
	ULong	dwFlags;
	ULong	dwHeight;
	ULong	dwWidth;
	union	{ULong	lPitch; ULong dwLinearSize;};
	ULong	dwBackBufferCount;
	union	{ULong dwMipMapCount; ULong dwRefreshRate;};
    ULong	dwAlphaBitDepth;
    ULong	dwReserved;
    void*	lpSurface;
	union	{DDCOLORKEY ddckCKDestOverlay; ULong dwEmptyFaceColor;};
    DDCOLORKEY    ddckCKDestBlt;
    DDCOLORKEY    ddckCKSrcOverlay;
    DDCOLORKEY    ddckCKSrcBlt;
    DDPIXELFORMAT ddpfPixelFormat;
    DDSCAPS2      ddsCaps;
	ULong	dwTextureStage;
};
struct UIDrivers
{
	ULong 	size;
	ULong 	numDrivers;

	struct UIDriver
	{
		SByte	name[MAX_TEXT_LENGTH];
		HDRIVER hDriver;
	}
	driver[MAX_DRIVERS];
};

struct UIModes
{
	ULong	size;
	ULong 	numModes;
	struct UIModeInfo
	{
		ULong width,height,bpp;
		HMODE hMode;
	}
	mode[MAX_MODES];
};

class LIB3D_API CLib3D 
{
public:
    virtual HRESULT	QueryInterface(REFIID,void**)=0;
    virtual ULong	AddRef()=0;
    virtual ULong	Release()=0;

	virtual HRESULT	Initialise(const HWND&, const ULong* sqrtTable)=0;
	virtual HRESULT	GetDrivers(UIDrivers&)=0;
	virtual HRESULT	GetModes(const HDRIVER&,UIModes&)=0;
	virtual HRESULT GetDefaultDriverAndMode(HDRIVER&,HMODE&)=0;

	virtual	HRESULT	SetDriverAndMode(const HDRIVER&,const HMODE&,const HWND&)=0;
	virtual HRESULT RestoreDisplayMode()=0;
	virtual HRESULT ChangeDisplaySettings(HWND,SWord,SWord,bool)=0;

	virtual	HRESULT ScreenSwap()=0;
	virtual HRESULT SetPaletteTable(UByte*)=0;
	virtual HRESULT GetSurfaceDesc(ROWANSURFACEDESC*)=0;

	virtual	HRESULT BeginScene(const HRENDERTARGET)=0;
	virtual HRESULT End3DScene()=0;
	virtual HRESULT EndScene()=0;
	virtual HRESULT ClearTargetZ()=0;

	virtual HRESULT PushMatrix(const HMATRIX&)=0;
	virtual HRESULT PopMatrix(const HMATRIX&)=0;
	virtual HRESULT SetMatrix(const HMATRIX&,const R3DMATRIX&)=0;
	virtual HRESULT GetMatrix(const HMATRIX&,R3DMATRIX&)=0;
	virtual HRESULT LoadIdentity(const HMATRIX&)=0;
	virtual HRESULT Rotate(const HMATRIX&,const HAXIS&,const Angles&)=0;
	virtual HRESULT Scale(const HMATRIX&,const D3DVALUE&)=0;
	virtual HRESULT Scale(const HMATRIX&,const D3DVECTOR&)=0;
	virtual HRESULT Translate(const HMATRIX&,const D3DVECTOR&)=0;
	virtual HRESULT BodyToScreen(const R3DVERTEX&,D3DVALUE&,D3DVALUE&,D3DVALUE&,D3DVALUE* distAtZ=NULL)=0;
	virtual HRESULT Transform(const HMATRIX&,DoPointStruc&)=0;
	virtual HRESULT BackProjectViewCone(COORDS3D*)=0;

	virtual HRESULT VisibleCheck(D3DVECTOR*,ULong,ULong*)=0;
	virtual HRESULT VisibleCheck(D3DVECTOR*,D3DVALUE*,ULong,ULong*)=0;
	virtual HRESULT VisibleCheck(DoPointStruc*,ULong,ULong*)=0;

	virtual HRESULT SetProjectionMatrix(const Angles& fov,const D3DVALUE& aspect,const D3DVALUE& zN,const D3DVALUE& zF,const bool noFogInScene = false)=0;
	virtual HRESULT SetProjectionMatrix(const Angles& fov,const D3DVALUE& zN,const D3DVALUE& zF,const bool noFogInScene = false)=0;
	virtual HRESULT SetFogColour(const ULong&)=0;
	virtual HRESULT SetFontColour(const ULong&)=0;
	virtual void	EnableFogging(bool)=0;


	virtual HRESULT SetAmbientLighting(LIGHTINGDESC)=0;
	virtual HRESULT SetObjectLighting(LIGHTFLAG&)=0;
	virtual HRESULT SetLightVector(D3DVALUE,D3DVALUE,D3DVALUE)=0;
	virtual	HRESULT GetMaxLandDotProduct(D3DVALUE&)=0;

	virtual HRESULT SetGlobal(const TOGGLES&,const ULong)=0; 
	virtual HRESULT SetGlobal(const TOGGLES&,ULong*)=0; 
	virtual HRESULT IncGlobal(const TOGGLES&)=0; 
	virtual HRESULT DecGlobal(const TOGGLES&)=0; 

	virtual	HRESULT CreateTexture(MAPDESC*,const TCFLAGS&)=0;
	virtual HRESULT UploadTexture()=0;
	virtual HRESULT ReduceLandQuality(UWord& sourceTextIndex, UWord& destTextIndex )=0;


	virtual HRESULT AllocateLandscapeTextures()=0;
	virtual HRESULT FreeLandscapeTextures()=0;
	virtual HRESULT GetLandscapeTextureCount(SLong&,SLong&,SLong&,SLong&,
											SLong&,SLong&,SLong&,SLong&)=0;
	virtual HRESULT GetLandscapeTextureOnScreenMax(SLong&,SLong&,SLong&,SLong&,
											SLong&,SLong&,SLong&,SLong&)=0;

	virtual HRESULT	FreeLandscapeTexture(UWord)=0;
	virtual HRESULT	AllocateLandscapeTexture(UWord,UWord&)=0;

	virtual HRESULT SetMaterial(UWord,MAPDESC *pmap=NULL)=0;
	virtual HRESULT SetMaterial(const HMATERIAL& mat)=0;

	virtual Lib3DPoint* BeginPoly(const ULong&)=0;
	virtual Lib3DPoint* BeginPoly( const HMATERIAL& mat, const ULong& vertexCount )=0;
	virtual HRESULT EndPoly()=0;

	virtual Lib3DPoint* BeginFan( const ULong& vertexCount )=0;
	virtual Lib3DPoint* BeginFan( const HMATERIAL& mat, const ULong& vertexCount )=0;
	virtual HRESULT EndFan()=0;

	virtual HRESULT DrawSphere(const HMATERIAL&,const DoPointStruc&,const D3DVALUE&,const Angles,const SWord,const SWord,const SWord,const SWord)=0;
	virtual HRESULT DrawTransformedSphere(const HMATERIAL&,const DoPointStruc&,const D3DVALUE&,const Angles,const SWord,const SWord,const SWord,const SWord)=0;
	virtual HRESULT DrawLine(const HMATERIAL&,const DoPointStruc&,const DoPointStruc&)=0;	
	virtual HRESULT DrawTransformedLine(const HMATERIAL&,const DoPointStruc&,const DoPointStruc&)=0;	
	
	virtual HRESULT	GiveHint(const HINTS&)=0;

	virtual HRESULT DrawCylinder(const HMATERIAL&,const DoPointStruc&,const DoPointStruc&,
								const D3DVALUE&,const SWord,const SWord,const SWord,const SWord)=0;
	virtual	HRESULT CylinderOffsets(const DoPointStruc&,const DoPointStruc&,const D3DVALUE&,D3DVALUE&,D3DVALUE&,DoPointStruc&)=0;
	virtual	HRESULT DrawTransformedCylinder(const HMATERIAL&,const DoPointStruc&,const DoPointStruc&,const D3DVALUE&,const D3DVALUE&,const D3DVALUE&,const D3DVALUE&,const SWord,const SWord,const SWord,const SWord)=0;

	virtual HRESULT TestPoly(const HMATERIAL&)=0;
	virtual HRESULT UnloadTexture( MAPDESC* )=0;
	virtual HRESULT LoadBMP(UByte*)=0;
	virtual void	SetFogValues( const D3DVALUE& FogStart, const D3DVALUE& FogEnd )=0;

	virtual	void	GivePolyCount(int&)=0;
	virtual	void	GetTextureRAM(ULong&)=0;
	virtual ULong	GetFreeVideoMemory()=0;

	virtual	HRESULT DoFade( D3DCOLOR fadeCol, UByte fadeDepth )=0;
	virtual	HRESULT DoWhiteOut( const D3DCOLOR&, const UByte&, const D3DVALUE&,  const D3DVALUE&, const D3DVALUE&)=0;

	virtual	HRESULT FlushAsBackground( void )=0;
	virtual	HRESULT GetZDepth( ULong& )=0;
	virtual int ScreenShot( BITMAPINFOHEADER* pFile,void* imagebuffer=NULL )=0;

	virtual HRESULT DrawQuadSphere(const HMATERIAL&,const DoPointStruc&,const D3DVALUE&,const Angles,const SWord,const SWord,const SWord,const SWord)=0;
	virtual HRESULT DrawPivotedSphere(const HMATERIAL&,const DoPointStruc&,const D3DVALUE&,const Angles,const SWord,const SWord,const SWord,const SWord)=0;

	virtual HRESULT SetMirrorTexture( const HMATERIAL& )=0;

	virtual HRESULT Wipe( const D3DCOLOR )=0;

	virtual HRESULT SetGamma( double gammaAmount )=0;
	virtual HRESULT SetGammaLevel( ULong val )=0;
	virtual HRESULT UploadAsDitherTexture( MAPDESC *pmap )=0;
	virtual HRESULT UploadAsMipMapLevel( MAPDESC *destination, MAPDESC *source, int level )=0;

	virtual void GetDiagnosticString( char* &theString )=0;

	virtual HRESULT SetNearClipPlane( D3DVALUE dist )=0;
	virtual HRESULT SetFarClipPlane( D3DVALUE dist )=0;
	virtual void	SetMasterShading( LIGHTFLAG& lf )=0;

	virtual HRESULT	DrawPoint( const HMATERIAL&, const DoPointStruc& )=0;
	virtual HRESULT	DrawTransformedPoint( const HMATERIAL&, const DoPointStruc& )=0;
	virtual void GetViewPortDimensions( D3DVALUE &sx, D3DVALUE &sy, D3DVALUE &cx, D3DVALUE &cy ) = 0;
	virtual void ResetClipDistances( void ) = 0;

	virtual void GetTransformedLightColour( R3DVERTEX& vertex, const LIGHTFLAG lf ) = 0;
};

LIB3D_API CLib3D *Lib3DCreate(const GUID);

#endif

#ifdef	INITGUID	
#ifndef warnmsg
	#define _XSTR(x)         #x
	#define TOSTR(x)        _XSTR(x)

	#define __HERE__	__FILE__ "(" TOSTR(__LINE__) "): "
	#define	warnmsg(text)	message(__HERE__ "                 " text)
#endif
#pragma warnmsg("defining GUIDs")
#endif
DEFINE_GUID(IID_ILib3D,0x11038561, 0x95e1, 0x11d3, 0x87, 0x95, 0x0, 0x40, 0x5, 0x2c, 0x1f, 0x45);
