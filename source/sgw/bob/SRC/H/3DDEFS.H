#ifndef	D3DDEFS_Included
#define	D3DDEFS_Included

		#include	"PALETTE.H"
#include "../LIB3D/LIB3D.H"

#define	DEFAULT_D3DDEFS 0

#define	ZPlane	0x00010000
#define	ZMask	0xFFFF0000

enum	TRANSPARENCYTYPE
{
	SMOKED_INVISIBLE = 0x00,
	SMOKED_LIGHT = 63,
	SMOKED_ON = 127,
	SMOKED_DARK = 191,
	SMOKED_SOLID = 255,
	SMOKED_OFF = 255
};

enum	LUMINOSITYTYPE
{
	LUM_OFF = 0x00,
	LUM_ONE,
	LUM_TWO,
	LUM_THREE,
	LUM_FOUR,
	LUM_FIVE,
	LUM_SIX,
	LUM_SEVEN,
	LUM_MAX
};

enum	ObjectType : int {DUFF_OBJECT=0,
					STATIC_OBJECT,
					MOBILE_OBJECT,
					POSSMOVE_OBJECT,
					SHADOW_OBJECT,
					SMOKE_OBJECT,
					COCKPIT_OBJECT,
					MAP_OBJECT,
					SHADEOVERRIDE_OBJECT,
					XXX_DUMMYTYPE = 0x07FFF
					};

enum	TDFadeType {_BLACKOUT = 0,_REDOUT,_WHITEOUT,_NOWTOUT};

class	fileblock;

struct	ImageMap_Desc : public MAPDESC
{
	void	FixLbmImageMap(fileblock* fblockptr);

	CON	ImageMap_Desc()
	{
	  	w=h=0;
		body = palette = alpha = NULL;
		paletteindex = 0;
		isMasked = 0;
		hTextureMap = 0;
		blendType = BLEND_AVERAGEALPHA;
	};

	DES	~ImageMap_Desc()
	{

		delete []body;
		delete []palette;
		delete []alpha;

		body = palette = alpha = NULL;
		paletteindex = 0;
		isMasked = 0;
	};

	static ImageMap_Desc* init( const int& width, const int& height ,bool hasAlpha=false)
	{ 
		ImageMap_Desc* toCreate;
		if ( !hasAlpha )
		{
		    toCreate = (ImageMap_Desc*) new UByte[ sizeof( ImageMap_Desc ) + width*height ];
			toCreate->_init( width, height );
		} else
		{
			toCreate = (ImageMap_Desc*) new UByte[ sizeof( ImageMap_Desc ) + width*height*2 ];
			toCreate->_init( width, height );
			toCreate->alpha = toCreate->body;
			toCreate->body += width*height;
		}
		return toCreate;
	}

private:
	void _init( const int& width, const int& height )
	{ 
		w = width;
		h = height;
		body = ((UByteP)this)+sizeof( *this );
		palette = alpha = NULL;
		paletteindex = 0;
		isMasked = 0;
		hTextureMap = 0;
		blendType = BLEND_AVERAGEALPHA;
	}
};
struct 	ImageMap_Desc;
typedef ImageMap_Desc
				ImageMapDesc,
				*ImageMapDescPtr;

enum	TileSeg {
			TS_Whole=0,
			TS_TopLeft,
			TS_TopRight,
			TS_BottomLeft,
			TS_BottomRight,
			TS_NotATileMap,
			TileSeg_Align=255};

struct	LandMapDesc
{
	TileSeg			tileseg;
	ImageMapDesc	tilemap;
};

typedef	struct LandMapDesc *LandMapDescPtr;

struct	Base_Obj3D;
struct	Land_Obj;
struct	Vert_Ex;
struct	Obj_3D;

typedef	struct 	Base_Obj3D 	BaseObj3D,	*BaseObj3DPtr;
typedef	struct	Land_Obj 	LandObj3D,	*LandObj3DPtr;
typedef struct	Obj_3D		Obj3D,		*Obj3DPtr;

typedef float R3DVALUE;

struct	Base_Obj3D
{
	ObjectType		objtype;
	IFShare			realbz;
};

struct HTEXT
{
	UWord textureHandle;
	UWord operator() () {return textureHandle;}
	UWord operator() () const {return textureHandle;}
	HTEXT() : textureHandle(NULL_LAND_TEXT_REF) {}
	explicit HTEXT(UWord i) {textureHandle=i;}
};

#define HTEXTNULL HTEXT(NULL_LAND_TEXT_REF)

struct Dropped
{
	SWord num;
	HTEXT hText[17*17];
	Dropped() : num(0) {}
};

inline bool operator==(const HTEXT& a,const HTEXT& b)
{ return (a.textureHandle==b.textureHandle); }

inline bool operator!=(const HTEXT& a,const HTEXT& b)
{ return (!(a==b)); }

inline bool operator<(const HTEXT& a,const HTEXT& b)
{ return (a.textureHandle<b.textureHandle); }

inline HTEXT operator-(const HTEXT& a,const HTEXT& b)
{ return HTEXT(a.textureHandle-b.textureHandle); }

struct Land_Obj : public Base_Obj3D
{
	IFShare bodyz;
	Float bx[3],by[3],bz[3];
	SWord u[3],v[3];
	UWord clipFlags[3];
	HTEXT hMaterial;
};

typedef	DoPointStruc	*dopointptr;

typedef	struct	vertex	VERTEX, *VERTEX_PTR;

enum	OBJ3DTYPE {STATIC = 0, MOBILE};
enum	SCANLINETYPE {PLAIN=0,
						GOURAUD,
						NDGOURAUD,
						IMAPPED,
						IMAPPED_M,
						IMAPPED_S,
						IMAPPED_SH,
						NDIMAPPED_SH,
						OMAPPED,
						OMAPPED_M,
						IMAPPED_TF,
						IMAPPED_ALPHA,
						IMAPPED_C};

typedef void *HoriLineRtnPtr;

MINMAX		(ImageMapNumber,0,1023);

typedef SLong OpacityMapNumber;

struct	matrix_
		{
			SWord	L11,L12,L13,
					L21,L22,L23,
					L31,L32,L33;
		};


typedef struct matrix_ MATRIX, *MATRIX_PTR;

struct	fpmatrix_
		{
			Float	L11,L12,L13,
					L21,L22,L23,
					L31,L32,L33;
		};

typedef struct fpmatrix_ FPMATRIX, *FPMATRIX_PTR;

#define	THREE_DEE_WINDOW_X		32
#define	THREE_DEE_WINDOW_Y		20
#define	THREE_DEE_WINDOW_WIDTH	256
#define	THREE_DEE_WINDOW_HEIGHT	160

struct	Land_Obj;
struct	Vert_Ex;

struct	Vert_Ex
{
	SLong	wx,wz;
	IFShare	bodyx,
			bodyy,
			bodyz;
	IFShare	sx,
			sy;
	SWord	intensity;
	UByte	b2sflag;
};	

enum	GREY3DTYPE {NOGREY3D=0x00,
					CLOUD01,CLOUD02,CLOUD03,CLOUD04,
					CLOUD05,CLOUD06,CLOUD07,CLOUD08,
					CLOUD09,CLOUD0A,CLOUD0B,CLOUD0C,
					CLOUD0D,CLOUD0E,CLOUD0F,CLOUD10,
					CLOUD11,CLOUD12,CLOUD13,CLOUD14,
					CLOUD15,CLOUD16,CLOUD17,CLOUD18,
					CLOUD19,CLOUD1A,CLOUD1B,CLOUD1C,
					CLOUD1D,CLOUD1E,CLOUD1F,CLOUD20,
					};

const	SLong	LandTreeSize	 = 3*1024;
const	SLong	ObjectTreeSize	 = 1024;
const	SLong	AircraftTreeSize	= 64;

typedef
class PointType
{
	public:

	enum	PointTypes {
		PT_PlainColour=0,
		PT_ShadeColour=1,
		PT_MAX=0xFFFF
	};

	PointTypes	ptType;

	struct	vertex*	lpVertex;

	Colour	colour;

	CON	PointType(PointTypes ptype=PT_PlainColour)
	{
		ptType=ptype;
	}
	DES	~PointType() {};
}
POINTTYPE,
*LPPOINTTYPE;

typedef
class	LineType
{
	public:

	enum	LineTypes {
		LT_PlainColour=0,
		LT_ShadeColour=1,
		LT_MAX=0xFFFF
	};

	LineTypes	ltType;

	struct	vertex*	lpStartVertex;

	struct	vertex*	lpEndVertex;

	Colour	colour;

	CON	LineType(LineTypes ltype=LT_PlainColour)
	{
		ltType=ltype;
	}
	DES	~LineType() {};
}
LINETYPE,
*LPLINETYPE;

typedef
class PolyType
{
	public:
	
	enum	PolyTypes {
		PT_PlainColour=0,
		PT_ShadeColour=1,
		PT_PlainImagem=2,
		PT_ShadeImagem=3,
		PT_LandPoly=4,
		PT_MaskedImagem=5,
		PT_GColour=6,
		PT_HighLand=7,
		PT_FakeFog=8,
		PT_Max=0xFFFF
	};

	PolyTypes		ptType;

	UWord			points;

	struct vertex**	lplpVertices;

	union
	{
		Colour			colour;
		ImageMapNumber	imapno;
		ULong			hTexture;
	};

	ImageMapDescPtr	lpImageMap;

	CON	PolyType(PolyTypes ptype=PT_PlainColour)
	{
		ptType = ptype;
	}
	DES	~PolyType() {};
}
POLYTYPE,
*LPPOLYTYPE;

typedef
enum	TwoDeeEffect {
	TDE_NULL=0,
	TDE_INSIDE2OUT,
	TDE_OUTSIDE2IN,
	TDE_UNIFORM
}
TWODEFFECT,*LPTWODEFFECT;

typedef struct lightvec
{
	IFShare	ni, nj, nk;
}LightVec, *LightVecP;

struct CockpitBuf
{
	UWord hdg,pitch,roll;
	COORDS3D delta;
};
#endif

