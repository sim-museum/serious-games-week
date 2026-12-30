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

#define F_GRAFIX
#define F_SOUNDS
#define F_BATTLE

#include "DOSDEFS.H"
#include "FILEMAN.H"
#include "FILES.G"
#include "IMAGEMAP.H"
#include "IMAGEMAP.G"
#include "MIGLAND.H"
#include "DISPLAY.H"
#include "WORLDINC.H"
#include "3DCODE.H"
#include "MYMATH.H"
#include "TILEMAKE.H"
#include "GAMESET.H"
#include "WORLD.H"
#include "SHAPES.H"
#include "SHPINSTR.H"
#include "SAVEGAME.H"
#include "AREATYPE.H"
#include "OVERLAY.H"
#include "SHAPENUM.G"
#include "FASTMATH.H"
#include "../LIB3D/LIB3D.H"
#if BOB_LINUX
#include "bob_period_sea.h"
#endif
#if BOB_LINUX
#include "bob_period_ground.h"
static ImageMapDesc* bob_pgImg = NULL;
static ImageMapDesc* bob_sfImg = NULL;
static ImageMapDesc* bob_pvImg = NULL;
unsigned g_bob_land_session = 0;
static unsigned bob_pvSession = 0;
static int bob_replayroads_old(void)
{
	static int v = -1;
	if (v < 0) { const char* e = getenv("BOB_REPLAYROADS_OLD"); v = (e && *e && *e != '0') ? 1 : 0; }
	return v;
}
static void bob_tex_session(ImageMapDesc* img, unsigned& session)
{
	if (img && session != g_bob_land_session && !bob_replayroads_old())
	{
		if (img->hTextureMap != 0 && getenv("BOB_TRACE_PERIOD"))
			fprintf(stderr, "[ppave] session %u: the paving image's texture handle %u from session %u forgotten (re-uploaded)\n",
			        g_bob_land_session, (unsigned)img->hTextureMap, session);
		img->hTextureMap = 0;
	}
	session = g_bob_land_session;
}
#define BOB_PG_HIREZ(at) (IsHirez(at) && !pgSwap)
#include "bob_period_maproads.h"
#include "bob_period_rivers.h"
#include "bob_period_surf.h"
#include "bob_period_paving.h"
static inline int bob_mr_polykind(ULong at)
{
	switch ((at - RT_Lowest) & AT_ROT0)
	{
	case RA_AROAD: case RA_BROAD: case RA_ROADJUNCTION: case RA_CROSSING3:
	case RA_MAJORRAIL: case RA_MINORRAIL: case RA_RAILJUNCTION: case RA_MAJRAILROADJUNCT: case RA_MINRAILROADJUNCT:
	case RA_CROSSING1: case RA_CROSSING2: case RA_CROSSING4:
		return 1;
	case RA_RIVAROADJUNCT: case RA_RIVBROADJUNCT: case RA_RIVMINRAILJUNCT: case RA_RIVMAJRAILJUNCT:
		return 2;
	}
	return 0;
}
enum { BOB_MR_MAXPOLY = 4096 };
static UByte bob_mrPolyOff[BOB_MR_MAXPOLY];
#else
#define BOB_PG_HIREZ(at) IsHirez(at)
#endif

const	SWord	SHIFT_StartIndex		=	4;
const	SWord	SHIFT_MultIndex			=	8;

const R3DVALUE DIV_SCALE = D3DVALUE(1.f/256.f);

#define MAKE_SHIFT(p1) SWord(SHIFT_StartIndex+((p1)*(SHIFT_MultIndex+SHIFT_StartIndex)))

const	SWord	SHIFT_MajorRiver		=	MAKE_SHIFT ( 1 );
const	SWord	SHIFT_MinorRiver		=	MAKE_SHIFT ( 1 );
const	SWord	SHIFT_Tributary			=	MAKE_SHIFT ( 1 );
const	SWord	SHIFT_MinorRoad			=	MAKE_SHIFT ( 2 );
const	SWord	SHIFT_FootPath			=	MAKE_SHIFT ( 2 );
const	SWord	SHIFT_MajorRail			=	MAKE_SHIFT ( 3 );
const	SWord	SHIFT_MinorRail			=	MAKE_SHIFT ( 3 );
const	SWord	SHIFT_ARoad				=	MAKE_SHIFT ( 4 );
const	SWord	SHIFT_BRoad				=	MAKE_SHIFT ( 4 );
const	SWord	SHIFT_AirFieldRT		=	MAKE_SHIFT ( 9 );
const	SWord	SHIFT_BlendGrassOther	=	MAKE_SHIFT ( 5 );
const	SWord	SHIFT_BlendSeaLand		=	MAKE_SHIFT ( 6 );
const	SWord	SHIFT_BlendSeaBeach		=	MAKE_SHIFT ( 7 );
const	SWord	SHIFT_CliffTopBaseBlend	=	MAKE_SHIFT ( 8 );

TMake* tMake=NULL;

namespace TileMake
{

const SLong _wholeAreaSizeMAX=33;
const SLong _wholeAreaSizeMIN=17;
const SLong _cornerLengthMAX=_wholeAreaSizeMAX+1;
const SLong _cornerLengthMIN=_wholeAreaSizeMIN+1;
const SLong _areaBufferSizeMAX=_wholeAreaSizeMAX*_wholeAreaSizeMAX;
const SLong _areaBufferSizeMIN=_wholeAreaSizeMIN*_wholeAreaSizeMIN;
const SLong _cornerBufferSizeMAX=_cornerLengthMAX*_cornerLengthMAX;
const SLong _cornerBufferSizeMIN=_cornerLengthMIN*_cornerLengthMIN;

const SLong Grid_Width=131072;
const ULong Grid_Mask=~ULong(Grid_Width-1);

const SLong DataGridSizeMAX=33;
const SLong DataGridSizeMIN=17;

const SLong Max_TextureLevelsMAX=6;
const SLong Max_TextureLevelsMIN=5;

const SLong Max_Edges=256;
const SLong Indexable_Edges=Max_Edges;
const SLong Real_Max_Edges=Max_Edges+2048;

const SLong Max_Textures=32;
const SLong Max_Scales=4;

const FileNum BaseTexture=FIL_IMG0000;

const SLong TextureWidth=256;
const SWord SpanMin=0;
const SWord SSpanMax=SWord(TextureWidth-1);
const SWord ESpanMax=SWord(TextureWidth);

const UByte cf_null=0;
const UByte cf_top=1;
const UByte cf_bot=2;
const UByte cf_lft=4;
const UByte cf_rgt=8;
const UByte cf_all=cf_top+cf_bot+cf_lft+cf_rgt;

const UWord _offleft=0x0001;
const UWord _offright=0x0002;
const UWord _offtop=0x0004;
const UWord _offbottom=0x0008;

static ShapeNum noShadowShapes[]=
{
TREE1,
TREE2,
SHCKWV,
EMPTY,
EMPTY2,
CTRPTC,
CRKPTC
};

static ShapeNum noShadowGroups[]=
{
R_CL_1,
R_CL_2,
R_CL_3,
R_CHL_1,
R_CHL_2,
R_CHL_3,
EMPTY
};

const SLong noShadowShapeEntries=sizeof(noShadowShapes)/sizeof(ShapeNum);
const SLong noShadowGroupEntries=sizeof(noShadowGroups)/sizeof(ShapeNum);

inline bool groupHasShadow(ShapeNum grp)
{
 	for (int i=noShadowGroupEntries-1;i>=0;i--)
		if (noShadowGroups[i]==grp)
			return false;
	return true;
}

inline bool shapeHasShadow(ShapeNum shp)
{
 	for (int i=noShadowShapeEntries-1;i>=0;i--)
		if (noShadowShapes[i]==shp)
			return false;
	return true;
}

template<class t> inline t Min(const t a,const t b) 
							{return (a<b)?a:b;}
template<class t> inline t Max(const t a,const t b) 
							{return (a>b)?a:b;}
template<class t> inline t Abs(const t a) 
							{return (a>t(0))?a:-a;}
template<class t> inline t Clamp(const t a,const t min,const t max)
							{return (a<min)?min:(a>max)?max:a;}
template<class t> inline t Absolute(const t i,const t j,t& k)
							{return ((i-j)*(k=((i-j)<0?-1:1)));}

template<class t>
inline
void ClipResult(const t x,const t z,const Rect& r,UWord& flags,UWord& edges)
{
	if (x<r.l) 		flags=_offleft;
	else if (x>r.r) flags=_offright;
	else 			flags=0;

	if (z<r.t) 		flags+=_offtop;
	else if (z>r.b) flags+=_offbottom;

	if (x==r.l) 		edges=_offleft;
	else if (x==r.r)	edges=_offright;
	else				edges=0;
		
	if (z==r.t)			edges+=_offtop;
	else if (z==r.b)	edges+=_offbottom;
}

typedef struct EdgeTag
{
	SLong 	ymin,
			ymax;
	SLong 	xi,
			dxi;
}
Edge,*EdgePtr;

typedef struct EdgeTag2
{
	Edge	tri;
	Edge	texture;
}
Edge2,Edge2Ptr;
	
typedef struct VDataTag
{
	SWord v;
	SWord x;
	SWord y;
}
VData,*VDataPtr;

typedef struct VTriTag
{
	VData v1,v2,v3;
}
VTri,*VTriPtr;



typedef struct XDataTag : VData
{
	UByte cf;
}
XData,*XDataPtr;

typedef struct BoxTag
{
	SLong left,top,right,bottom;
}
Box,*BoxPtr;

UByte* 		imageData[Max_Textures];
ImageMapDesc* imagePtrs[Max_Textures];
PointDef* 	pointdef;

SLong gridRecordBase_x;
SLong gridRecordBase_z;

DataRecord*	gridRecords;

struct vector2d
{
	float x;
	float z;
};

WorldStuff* worldPtr;
static SLong shadowDX,shadowDZ;
static float shadowDXf,shadowDZf;

static bool 	loadedTextures=false;
static CLib3D*	g_lpLib3d=NULL;

const	float	SHAD_CUT_OFF = 18. / float(SUNELEVDIST);

const	float	shadNearMin = 110;
const	float	shadNearMax = 128;
const	ULong	shadColour = 0x101010;

static	ULong	shadNearAlpha = shadNearMin;
static	ULong	shadFarAlpha = shadNearMin;
static	ULong	shadColourNear = shadColour;
static	ULong	shadColourFar = shadColour;

inline void ClearTexturePointers();
void SetTexturePointers()
{
	SWord fileNumOffset;
	SWord i,j;
	FileNum fn;
	fileblockptr fbp;

	if (loadedTextures) ClearTexturePointers();		

	loadedTextures=true;

	fileNumOffset=SWord(FIL_IMG0000H-FIL_IMG0000);

	for (j=0;j<Max_Textures;j++)
	{
		fn=FileNum(j+BaseTexture+fileNumOffset);
		fileblock fb(fn);
		imagePtrs[j]=new ImageMapDesc;
		imagePtrs[j]->FixLbmImageMap(&fb);
		imagePtrs[j]->hTextureMap=0;
#pragma warnmsg ( "rob - why do I need this???" )
		imagePtrs[j]->isMasked=0;
		imageData[j]=imagePtrs[j]->body;

	}
}
ImageMapDescPtr GetImageFromArea(UByte at)
{
 	ImageMapDescPtr imgp;
	imgp=imagePtrs[(at&0x1F)];
	return imgp;
}
inline void ClearTexturePointers()
{
	SWord i;

	if (loadedTextures)
	{
		for (i=0;i<Max_Textures;i++) delete imagePtrs[i],imagePtrs[i]=NULL;
		loadedTextures=false;
	}
}

inline SLong MakeDataGridIndex(const UWord offset)
{
	return (SLong)offset;
}

inline void RenderShadow(CLib3D* lib3d, vector2d* corners, float& shapeDX, float& shapeDZ )
{

	for ( int i = 0; i<4; i++ )
	{
		if ( corners[i].x < 1 || corners[i].z < 1 ||
			 corners[i].x > 254 || corners[i].z > 254 )
		{
			NOP;
			return;
		}

	}
	
	Lib3DPoint* verts = lib3d->BeginPoly( NULL_MATERIAL, 6 );

	verts[0].setPosition( corners[3].x,			corners[3].z, 0.f );
	verts[1].setPosition( corners[0].x,			corners[0].z, 0.f );
	verts[2].setPosition( corners[1].x,			corners[1].z, 0.f );
	verts[3].setPosition( corners[1].x-shapeDX,	corners[1].z-shapeDZ, 0.f );
	verts[4].setPosition( corners[2].x-shapeDX,	corners[2].z-shapeDZ, 0.f );
	verts[5].setPosition( corners[3].x-shapeDX,	corners[3].z-shapeDZ, 0.f );

	verts[0].setVertexCol(D3DCOLOR(shadColourNear));
	verts[1].setVertexCol(D3DCOLOR(shadColourNear));
	verts[2].setVertexCol(D3DCOLOR(shadColourNear));
	verts[3].setVertexCol(D3DCOLOR(shadColourFar));
	verts[4].setVertexCol(D3DCOLOR(shadColourFar));
	verts[5].setVertexCol(D3DCOLOR(shadColourFar));

	lib3d->EndPoly();
}

inline void RenderObjectShadow(CLib3D* lib3d,ShapeDescPtr sdp,SLong& x,SLong& z, SWord& hdg)
{
	if ( sdp->sy>>5 <1 )
		return;
	const float SHAPESCALE = 1.f/float( 1<<5 );
	float shapeRadx = sdp->sx*SHAPESCALE;
	float shapeHeight = sdp->sy*(SHAPESCALE*2);
	float shapeRadz = sdp->sz*SHAPESCALE;
	float shapeDX = shapeHeight*shadowDXf;
	float shapeDZ = shapeHeight*shadowDZf;

	vector2d corners[8];

	if ( hdg == 0 )
	{
		corners[0].x = -shapeRadx;
		corners[0].z = +shapeRadz;
		corners[1].x = +shapeRadx;
		corners[1].z = +shapeRadz;
		corners[2].x = +shapeRadx;
		corners[2].z = -shapeRadz;
		corners[3].x = -shapeRadx;
		corners[3].z = -shapeRadz;

	}
	else
	{
		double sinAng,cosAng;

		ANGLES hdgAng=(Angles)hdg;

		Math_Lib.high_sin_cos(hdgAng,sinAng,cosAng);

		float rotMat[4];
		rotMat[0]=rotMat[3]=cosAng;
		rotMat[1]=sinAng;
		rotMat[2]=-rotMat[1];
		
		corners[0].x = (-shapeRadx*rotMat[0])+(shapeRadz*rotMat[1]);
		corners[0].z = (-shapeRadx*rotMat[2])+(shapeRadz*rotMat[3]);
		corners[1].x = (shapeRadx*rotMat[0])+(shapeRadz*rotMat[1]);
		corners[1].z = (shapeRadx*rotMat[2])+(shapeRadz*rotMat[3]);
		corners[2].x = (shapeRadx*rotMat[0])+(-shapeRadz*rotMat[1]);
		corners[2].z = (shapeRadx*rotMat[2])+(-shapeRadz*rotMat[3]);
		corners[3].x = (-shapeRadx*rotMat[0])+(-shapeRadz*rotMat[1]);
		corners[3].z = (-shapeRadx*rotMat[2])+(-shapeRadz*rotMat[3]);

	}

	float max = 0.0;
	int index, maxI;
	for ( index = 0; index < 4; index++ )
	{
		float cur = corners[index].x*shapeDX + corners[index].z*shapeDZ;
		if ( cur > max )
		{
			max = cur;
			maxI = index;
		}
		corners[index].x+=x;
		corners[index].z+=z;
	}
	memcpy( corners+4, corners, sizeof( corners[0] ) *4 );
	RenderShadow( lib3d, corners+maxI, shapeDX, shapeDZ );
}

inline void UpdateGridRecords(const SLong x,const SLong z)
{
	DataRecord* pdr=gridRecords;
	SLong ox,oz,ix;
	SLong dataGridSize;

	dataGridSize=DataGridSizeMIN;

	ox=(x&Grid_Mask)-((dataGridSize>>1)*Grid_Width);
	oz=(z&Grid_Mask)-((dataGridSize>>1)*Grid_Width);

	SLong dx=Abs(gridRecordBase_x-ox);
	SLong dz=Abs(gridRecordBase_z-oz);

	if (dx!=0 || dz!=0)
	{
		gridRecordBase_x=ox;
		gridRecordBase_z=oz;

		for (int j=0;j<dataGridSize;j++)
		{
			ix=ox;
			for (int k=0;k<dataGridSize;k++)
			{
				*pdr++=Three_Dee.pMigLand->GetData(ix,oz);
				ix+=Grid_Width;
			}
			oz+=Grid_Width;
		}
	}
}

void InitGridRecords(const SLong x,const SLong z)
{
	SLong ox,oz,ix;
	SLong dataGridSize;
	DataRecord* pdr;

	dataGridSize=DataGridSizeMIN;

	pdr=gridRecords;
	ox=(x&Grid_Mask)-((dataGridSize>>1)*Grid_Width);
	oz=(z&Grid_Mask)-((dataGridSize>>1)*Grid_Width);

	gridRecordBase_x=ox;
	gridRecordBase_z=oz;

	for (int j=0;j<dataGridSize;j++)
	{
		ix=ox;
		for (int k=0;k<dataGridSize;k++)
		{
			*pdr++=Three_Dee.pMigLand->GetData(ix,oz);
			ix+=Grid_Width;
		}
		oz+=Grid_Width;
	} 
}

inline DataRecord GetBlock(const SLong x,const SLong z)
{
	SLong dataGridSize=DataGridSizeMIN;
	SLong ix=(x&Grid_Mask)-gridRecordBase_x;
	SLong iz=(z&Grid_Mask)-gridRecordBase_z;
	ix/=Grid_Width;
	iz/=Grid_Width;
	return gridRecords[(iz*dataGridSize)+ix];
}

void AllocateBuffers()
{

	{

  		gridRecords=new DataRecord[DataGridSizeMIN*DataGridSizeMIN];
	}

}

inline void ReleaseBuffers()
{
	delete[]gridRecords,gridRecords=NULL;
}

inline void FrameInit(WorldStuff *wP,LightVec& sunLight)
{
	float	zStretch = SHAD_CUT_OFF;
	worldPtr=wP;

	if (sunLight.nj.i > 0.f)
	{
		zStretch = 1.f/float(sunLight.nj.i);
		if (zStretch > SHAD_CUT_OFF)	zStretch = SHAD_CUT_OFF;
	}

	float	shadScale = zStretch / SHAD_CUT_OFF;

	shadNearAlpha = shadNearMin + (shadScale * (shadNearMax-shadNearMin));
	shadFarAlpha = shadNearAlpha - ((shadNearAlpha * shadScale));

	if ( zStretch < 0 )
		zStretch = -zStretch;

	shadowDXf = float(sunLight.ni.i)*zStretch;
	shadowDZf = float(sunLight.nk.i)*zStretch;

}

inline SWord RenderEdgeStrip(SWord x1,SWord y1,SWord x2,SWord y2,SWord right_ix,SWord shift)
{ 
	SWord xx[4],yy[4];
	SWord dx,dy;
	SWord left_ix;
	dy=(y2-y1);
	dx=(x2-x1);
	SWord len=fastMath.FastLen(dx,dy);
	if (len)
	{
		SWord tmp=dx;
		dx=-(dy<<2)/len;
		dy=(tmp<<2)/len;
		xx[0]=x1+dx;
		yy[0]=y1+dy;
		xx[1]=x2+dx;
		yy[1]=y2+dy;
		xx[2]=x2-dx;
		yy[2]=y2-dy;
		xx[3]=x1-dx;
		yy[3]=y1-dy;
		left_ix=right_ix&0xFF;
		right_ix=left_ix+len;

		Lib3DPoint *pRVert = g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(BLENDMAPNO)),4);

		pRVert->setPosition( xx[0], yy[0], 0.f );
		pRVert->setIMapCoords( left_ix, shift );
		pRVert++;

		pRVert->setPosition( xx[1], yy[1], 0.f );
		pRVert->setIMapCoords( right_ix, shift );
		pRVert++;

		pRVert->setPosition( xx[2], yy[2], 0.f );
		pRVert->setIMapCoords( right_ix, 8+shift );
		pRVert++;

		pRVert->setPosition( xx[3], yy[3], 0.f );
		pRVert->setIMapCoords( left_ix, 8+shift );

		g_lpLib3d->EndPoly();
		
	}
	return right_ix;
}

#if BOB_LINUX
static SWord bob_mr_strip(float x1, float y1, float x2, float y2, SWord right_ix, SWord shift, float hw)
{
	float dx = x2 - x1, dy = y2 - y1;
	float len = sqrtf(dx*dx + dy*dy);
	if (len < 0.05f) return right_ix;
	float nx = -dy * hw / len, ny = dx * hw / len;
	SWord left_ix = right_ix & 0xFF;
	SWord ilen = SWord(len + 0.5f);
	right_ix = left_ix + (ilen ? ilen : 1);
	Lib3DPoint *pRVert = g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(BLENDMAPNO)),4);
	pRVert->setPosition( x1 + nx, y1 + ny, 0.f ); pRVert->setIMapCoords( left_ix, shift ); pRVert++;
	pRVert->setPosition( x2 + nx, y2 + ny, 0.f ); pRVert->setIMapCoords( right_ix, shift ); pRVert++;
	pRVert->setPosition( x2 - nx, y2 - ny, 0.f ); pRVert->setIMapCoords( right_ix, 8+shift ); pRVert++;
	pRVert->setPosition( x1 - nx, y1 - ny, 0.f ); pRVert->setIMapCoords( left_ix, 8+shift );
	g_lpLib3d->EndPoly();
	return right_ix;
}
#endif

static ULong DebugRecs[256*256];


inline bool HasSheep(UByte at)
{
	if ( at<RT_Lowest )
	{
		ULong at_shift = 1UL<<(at&AT_MASK);
		const ULong at_shift_mask =
					(1UL<<(AT_spread1)) |
					(1UL<<(AT_spread2)) |
					(1UL<<(AT_spread3)) |
					(1UL<<(AT_spread4)) |
					(1UL<<(AT_spread5)) |
					(1UL<<(AT_rough)) |
					(1UL<<(AT_roughGrass)) |
					(1UL<<(AT_patchyGrass));
		return ( (at_shift&at_shift_mask) != 0 );
	} else return false;
}
inline bool HasCows(UByte at)
{
	if ( at<RT_Lowest )
	{
		ULong at_shift = 1UL<<(at&AT_MASK);
		const ULong at_shift_mask =
					(1UL<<(AT_midGrass)) |
					(1UL<<(AT_darkGrass));
		return ( (at_shift&at_shift_mask) != 0 );
	} else return false;

}
inline bool HasHayStacks(UByte at)
{
	if ( at<RT_Lowest )
	{
		ULong at_shift = 1UL<<(at&AT_MASK);
		const ULong at_shift_mask =
					(1UL<<(AT_field1)) |
					(1UL<<(AT_field2));
		return ( (at_shift&at_shift_mask) != 0 );
	} else return false;
}

inline void Render2Surface(const HTEXT& hTexture,UByte rezTexture,UWord offset)
{
#if BOB_LINUX
	bob_pg_tile_start();
#endif
	
	SLong dgi=MakeDataGridIndex(offset);

	DataRecord& currentData=gridRecords[dgi];
	UByte* pdata=Three_Dee.pMigLand->MakeIData(currentData,0);

	static D3DVECTOR preTrans={-0.49f,0.49f,0.f };
	D3DVECTOR tv={-.5f,-.5f,0.f};
	D3DVECTOR sf={2.f,2.f,1.f};

	g_lpLib3d->BeginScene( HRENDERTARGET( RENDERTARGET_LANDSCAPE, UWord(hTexture.textureHandle) ) );
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

	g_lpLib3d->Translate(MATRIX_OBJECT,preTrans);
	g_lpLib3d->Scale(MATRIX_OBJECT,(DIV_SCALE));
	g_lpLib3d->Translate(MATRIX_OBJECT,tv);
	g_lpLib3d->Scale(MATRIX_OBJECT,sf);

	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->LoadIdentity(MATRIX_PROJECTION); 

	g_lpLib3d->GiveHint( HINT_2DRENDER );

	g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 5 );
	
	AltPointsHdr*	aph;
	DrawDataHdr*	ddh;

	aph=(AltPointsHdr*)pdata;

	if (rezTexture<4)
	{
		SLong vc=aph->vertexCount-1;
		for (SLong h=vc;h>=0;h--)
			for (SLong w=vc,hi=h<<8;w>=0;w--) DebugRecs[hi++]=0UL;
	}

	SWord edge_points=aph->leftEdgePoints+aph->rightEdgePoints+aph->topEdgePoints+aph->bottomEdgePoints+4;

	pdata+=sizeof(AltPointsHdr);

	pointdef=(PointDef*)pdata;

	pdata+=aph->vertexCount*sizeof(PointDef);

	ddh=(DrawDataHdr*)pdata;
	pdata+=sizeof(DrawDataHdr);

	SWord primCount=ddh->noOfPolys;

	UByte *savedata=pdata;
#if BOB_LINUX
	static ImageMapDesc* bob_seaImg = NULL;
	bool bobSea = false;
	if (bob_sea_tile_begin(rezTexture))
	{
		static int sexy[2*256];
		const int npt = aph->vertexCount < 256 ? int(aph->vertexCount) : 256;
		for (int k = 0; k < npt; k++) { sexy[2*k] = pointdef[k].x; sexy[2*k+1] = 256 - pointdef[k].z; }
		if (!bob_seaImg) { bob_seaImg = ImageMap_Desc::init(256,256); bob_seaImg->palette = new UByte[3*256]; }
		if (bob_sea_build(sexy, npt, savedata, ddh->noOfPolys, bob_seaImg->body, bob_seaImg->palette))
		{
			g_lpLib3d->SetMaterial(HMATERIAL(Image_Map.GetImageMapPtr(BLENDMAPNO)));
			g_lpLib3d->SetMaterial(HMATERIAL(bob_seaImg));
			bobSea = bob_seaImg->hTextureMap != 0;
		}
	}
#endif

#if BOB_LINUX
	ImageMapDesc* pgImg = NULL;
	UByte* const bobSfPolys = savedata;
	bool pgSwap = false;
	int pgRoutes = 0;
	if (bob_pg_tile_begin(rezTexture))
	{
		pgRoutes = Save_Data.detail_3d[DETAIL3D_ROUTES] ? bob_mr_tile_begin() : 0;
		if (ddh->noOfPolys > BOB_MR_MAXPOLY)
			pgRoutes = 0;
		if (!bob_pgImg)
		{
			bob_pgImg = ImageMap_Desc::init(256,256);
			bob_pgImg->palette = new UByte[3*256];
		}
		else
			g_lpLib3d->UnloadTexture(bob_pgImg);
		static int pgxy[2*260], pgalt[260];
		for (int a = 0; a < Max_Textures; a++)
		{
			ImageMapDesc* im = imagePtrs[a];
			bob_pg_image(a, im ? im->body : NULL, im ? im->palette : NULL, im ? int(im->w) : 0, im ? int(im->h) : 0);
		}
		UByte* q = savedata;
		for (SWord pc = ddh->noOfPolys, pi = 0; pc > 0; pc--, pi++)
		{
			ULong at2 = *q++;
			UByte fc = *q++;
			bool sw = at2 < RT_Lowest && bob_pg_swappable(int(at2 & AT_MASK));
			if (pgRoutes)
			{
				bob_mrPolyOff[pi] = 0;
				int kind = at2 >= RT_Lowest ? bob_mr_polykind(at2) : 0;
				if (kind)
				{
					bool keep = false;
					UByte* q2 = q;
					for (UByte f2 = fc; f2 && !keep; f2--)
					{
						int n2 = 2 + *q2++;
						for (int k = 0; k < n2 && !keep; k++)
							keep = bob_mr_keep(float(pointdef[q2[k]].x), float(256 - pointdef[q2[k]].z)) != 0;
						q2 += n2;
					}
					if (!keep)
					{
						bob_mrPolyOff[pi] = UByte(kind);
						bob_mr_count(0, 1);
						if (kind == 1)
						{
							sw = true;
							bob_pg_poly(AT_midGrass, 0, 0);
						}
					}
				}
				if (sw && at2 < RT_Lowest)
					bob_pg_poly(int(at2 & AT_MASK), int(((at2|AT_MASK) >> 5) & 3), IsHirez(UByte(at2)) ? 1 : 0);
			}
			else if (sw)
				bob_pg_poly(int(at2 & AT_MASK), int(((at2|AT_MASK) >> 5) & 3), IsHirez(UByte(at2)) ? 1 : 0);
			while (fc--)
			{
				int n = 2 + *q++;
				if (sw)
				{
					for (int k = 0; k < n; k++) { pgxy[2*k] = pointdef[q[k]].x; pgxy[2*k+1] = 256 - pointdef[q[k]].z; pgalt[k] = pointdef[q[k]].alt; }
					bob_pg_fan_alt(pgxy, pgalt, n);
				}
				q += n;
			}
		}
		if (bob_pg_tile_build(bob_pgImg->body, bob_pgImg->palette))
		{
			g_lpLib3d->SetMaterial(HMATERIAL(bob_pgImg));
			if (bob_pgImg->hTextureMap != 0)
				pgImg = bob_pgImg;
		}
	}
	if (!pgImg)
		pgRoutes = 0;
	const int pgRivers = (pgImg && Save_Data.detail_3d[DETAIL3D_ROUTES]) ? bob_rv_tile_begin() : 0;
	int bobPi = -1;
#endif

#ifdef DO_TEST_TILE
	Lib3DPoint *pRVert = g_lpLib3d->BeginFan( HMATERIAL(imagePtrs[2]),4);
	for ( int v = 0; v<4; v++ )
	{
		pRVert->setIMapCoords( pointdef[v].x, 256-pointdef[v].z );
		pRVert->setPosition( pointdef[v].x, 256-pointdef[v].z, 0.f );
		pRVert++;

	}
	g_lpLib3d->EndFan();
#else
	while (primCount--)
	{
		ULong at,atMask;
		int rotation;
		at=*pdata;
		HMATERIAL hMat;
#if BOB_LINUX
		pgSwap = false;
		bobPi++;
#endif
		if ( at<RT_Lowest )
		{
			rotation = (at|AT_MASK);
			at&=AT_MASK;
			hMat=HMATERIAL(imagePtrs[at]);
#if BOB_LINUX
			if ( pgImg && bob_pg_swappable(int(at)) )
			{
				pgSwap = true;
				hMat = HMATERIAL(pgImg);
				rotation = AT_ROT0;
			}
			if ( bobSea && at==AT_sea && bob_sea_poly(bobPi) )
			{
				pgSwap = true;
				hMat = HMATERIAL(bob_seaImg);
				rotation = AT_ROT0;
			}
#endif
		} else {
			UByte ra = at - RT_Lowest;
			ra&=AT_ROT0;
			rotation = AT_ROT0;
			switch ( ra )
			{
				case RA_AROAD:
				case RA_BROAD:
				case RA_ROADJUNCTION:
				case RA_CROSSING3:
				case RA_RIVAROADJUNCT:
				case RA_RIVBROADJUNCT:
					g_lpLib3d->SetFontColour( 0x424242 );
					hMat=HMATERIAL( 8 );
				break;
				case RA_MAJORRAIL:
				case RA_MINORRAIL:
				case RA_RAILJUNCTION:
				case RA_MAJRAILROADJUNCT:
				case RA_MINRAILROADJUNCT:
				case RA_CROSSING1:
				case RA_CROSSING2:
				case RA_CROSSING4:
				case RA_RIVMINRAILJUNCT:
				case RA_RIVMAJRAILJUNCT:
					g_lpLib3d->SetFontColour( 0x3C3C2C );
					hMat=HMATERIAL( 47 );
				break;
				case RA_MAJORRIVER:
				case RA_MINORRIVER:
					g_lpLib3d->SetFontColour( 0x192942 );
					hMat=HMATERIAL( 131 );
				break;
				default:
					at = AT_midGrass;
					hMat=HMATERIAL(imagePtrs[at]);
				break;
			}
#if BOB_LINUX
			if ( pgRoutes && bob_mrPolyOff[bobPi] == 1 )
			{
				pgSwap = true;
				hMat = HMATERIAL(pgImg);
			}
			else if ( pgRoutes && bob_mrPolyOff[bobPi] == 2 )
			{
				g_lpLib3d->SetFontColour( 0x192942 );
				hMat=HMATERIAL( 131 );
			}
#endif
			at=AT_cityBase;
		}
		atMask=1<<at;
		pdata++;

		UByte fanCount=*pdata++;

		hMat.isMasked = MSK_NONE;

		switch (rotation)
		{
		case AT_ROT0:
			while (fanCount--)
			{
				ULong triCount=2+*pdata++;
				Lib3DPoint *pRVert = g_lpLib3d->BeginFan(hMat,triCount);

				SWord v,last_v,first_v;
				v=first_v=*pdata++;
				triCount--;

				pRVert->setIMapCoords( pointdef[v].x, 256-pointdef[v].z );
				if ( BOB_PG_HIREZ(at) )
					pRVert->setIMapCoords( pRVert->getIMapX()<<1, pRVert->getIMapY()<<1 );
				pRVert->setPosition( pointdef[v].x, 256-pointdef[v].z, 0.f );
				pRVert++;
				while (triCount--)
				{
					last_v=v;
					v=*pdata++;
					if (v>=edge_points || last_v>=edge_points)
					{
						DebugRecs[(v<<8)+last_v]|=atMask;
						DebugRecs[(last_v<<8)+v]|=atMask;
					}

					pRVert->setIMapCoords( pointdef[v].x, 256-pointdef[v].z );
					if ( BOB_PG_HIREZ(at) )
						pRVert->setIMapCoords( pRVert->getIMapX()<<1, pRVert->getIMapY()<<1 );
					pRVert->setPosition( pointdef[v].x, 256-pointdef[v].z, 0.f );
					pRVert++;
				}

				g_lpLib3d->EndFan();

				if (v>=edge_points || first_v>=edge_points)
				{
					DebugRecs[(v<<8)+first_v]|=atMask;
					DebugRecs[(first_v<<8)+v]|=atMask;
				}
			}
			break;
		case AT_ROT1:
			while (fanCount--)
			{
				ULong triCount=2+*pdata++;
				Lib3DPoint *pRVert = g_lpLib3d->BeginFan(hMat,triCount);

				SWord v,last_v,first_v;
				v=first_v=*pdata++;
				triCount--;
				pRVert->setIMapCoords( 256-pointdef[v].z, 256-pointdef[v].x );
				if ( IsHirez(at) )
					pRVert->setIMapCoords( pRVert->getIMapX()<<1, pRVert->getIMapY()<<1 );
				pRVert->setPosition( pointdef[v].x, 256-pointdef[v].z, 0.f );
				pRVert++;
				while (triCount--)
				{
					last_v=v;
					v=*pdata++;
					if (v>=edge_points || last_v>=edge_points)
					{
						DebugRecs[(v<<8)+last_v]|=atMask;
						DebugRecs[(last_v<<8)+v]|=atMask;
					}
					pRVert->setIMapCoords( 256-pointdef[v].z, 256-pointdef[v].x );
					if ( IsHirez(at) )
						pRVert->setIMapCoords( pRVert->getIMapX()<<1, pRVert->getIMapY()<<1 );
					pRVert->setPosition( pointdef[v].x, 256-pointdef[v].z, 0.f );
					pRVert++;
				}
				g_lpLib3d->EndFan();
				if (v>=edge_points || first_v>=edge_points)
				{
					DebugRecs[(v<<8)+first_v]|=atMask;
					DebugRecs[(first_v<<8)+v]|=atMask;
				}
			}
			break;
		case AT_ROT2:
			while (fanCount--)
			{
				ULong triCount=2+*pdata++;
				Lib3DPoint *pRVert = g_lpLib3d->BeginFan(hMat,triCount);

				SWord v,last_v,first_v;
				v=first_v=*pdata++;
				triCount--;
				pRVert->setIMapCoords( 256-pointdef[v].x, pointdef[v].z );
				if ( IsHirez(at) )
					pRVert->setIMapCoords( pRVert->getIMapX()<<1, pRVert->getIMapY()<<1 );
				pRVert->setPosition( pointdef[v].x, 256-pointdef[v].z, 0.f );
				pRVert++;
				while (triCount--)
				{
					last_v=v;
					v=*pdata++;
					if (v>=edge_points || last_v>=edge_points)
					{
						DebugRecs[(v<<8)+last_v]|=atMask;
						DebugRecs[(last_v<<8)+v]|=atMask;
					}
					pRVert->setIMapCoords( 256-pointdef[v].x, pointdef[v].z );
					if ( IsHirez(at) )
						pRVert->setIMapCoords( pRVert->getIMapX()<<1, pRVert->getIMapY()<<1 );
					pRVert->setPosition( pointdef[v].x, 256-pointdef[v].z, 0.f );
					pRVert++;
				}
				g_lpLib3d->EndFan();

				if (v>=edge_points || first_v>=edge_points)
				{
					DebugRecs[(v<<8)+first_v]|=atMask;
					DebugRecs[(first_v<<8)+v]|=atMask;
				}
			}
			break;
		case AT_ROT3:
			while (fanCount--)
			{
				ULong triCount=2+*pdata++;
				Lib3DPoint *pRVert = g_lpLib3d->BeginFan(hMat,triCount);

				SWord v,last_v,first_v;
				v=first_v=*pdata++;
				triCount--;
				pRVert->setIMapCoords( pointdef[v].x, pointdef[v].z );
				if ( IsHirez(at) )
					pRVert->setIMapCoords( pRVert->getIMapX()<<1, pRVert->getIMapY()<<1 );
				pRVert->setPosition( pointdef[v].x, 256-pointdef[v].z, 0.f );
				pRVert++;
				while (triCount--)
				{
					last_v=v;
					v=*pdata++;
					if (v>=edge_points || last_v>=edge_points)
					{
						DebugRecs[(v<<8)+last_v]|=atMask;
						DebugRecs[(last_v<<8)+v]|=atMask;
					}
					pRVert->setIMapCoords( pointdef[v].x, pointdef[v].z );
					if ( IsHirez(at) )
						pRVert->setIMapCoords( pRVert->getIMapX()<<1, pRVert->getIMapY()<<1 );
					pRVert->setPosition( pointdef[v].x, 256-pointdef[v].z, 0.f );
					pRVert++;
				}
				g_lpLib3d->EndFan();
				if (v>=edge_points || first_v>=edge_points)
				{
					DebugRecs[(v<<8)+first_v]|=atMask;
					DebugRecs[(first_v<<8)+v]|=atMask;
				}
			}
			break;
			NODEFAULT;
		}

	}

	g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 4 );

	primCount=(rezTexture<4 && Save_Data.detail_3d[DETAIL3D_ROUTES])?ddh->noOfLines:0;

	while (primCount--)
	{
		UByte lineCol(0);
		SWord shift;
#if BOB_LINUX
		UByte bobRt = *pdata;
		bool bobMrOff = pgRoutes && (bobRt == RT_ARoad || bobRt == RT_BRoad || bobRt == RT_MinorRoad ||
		                             bobRt == RT_Footpath || bobRt == RT_MajorRail || bobRt == RT_MinorRail);
		bool bobRvOff = pgRivers && (bobRt == RT_MajorRiver || bobRt == RT_MinorRiver || bobRt == RT_Tributary);
#endif

		switch (*pdata++)
		{
		case RT_Cliff:
			shift=SHIFT_CliffTopBaseBlend;
			break;
		case RT_AirField:
			shift=SHIFT_AirFieldRT;
			break;
		case RT_MajorRiver:
			shift=SHIFT_MajorRiver;
			break;
		case RT_MinorRiver:
			shift=SHIFT_MinorRiver;
			break;
		case RT_Tributary:
			shift=SHIFT_Tributary;
			break;
		case RT_MinorRoad:
			shift=SHIFT_MinorRoad;
			break;
		case RT_Footpath:
			shift=SHIFT_FootPath;
			break;
		case RT_MajorRail:
			shift=SHIFT_MajorRail;
			break;
		case RT_MinorRail:
			shift=SHIFT_MinorRail;
			break;
		case RT_ARoad:
			shift=SHIFT_ARoad;
			break;
		case RT_BRoad:
			shift=SHIFT_BRoad;
			break;
		case RT_HedgerowThick:
		case RT_HedgerowThin:
			shift=SHIFT_BlendGrassOther;
#if BOB_LINUX
			if (bob_pg_no_hedges())
				shift=0;
#endif
			break;
		default:
			{
				lineCol=ARTWORKMASK;
				UByte sectionCount=*pdata++;
				pdata+=sectionCount;
				continue;
			}
			break;
		}

		UByte sectionCount=*pdata++;

		{
			SWord v,last_v;
			SWord right_ix=0;
			v=*pdata++;
			SLong x2,y2;
			x2=pointdef[v].x;
			y2=256-pointdef[v].z;
			while (--sectionCount!=0)
			{
				SLong x1,y1;
				x1=x2;
				y1=y2;
				last_v=v;
				v=*pdata++;
				DebugRecs[(v<<8)+last_v]=
				DebugRecs[(last_v<<8)+v]=0UL;
				x2=pointdef[v].x;
				y2=256-pointdef[v].z;
#if BOB_LINUX
				if ((bobMrOff && !bob_mr_keep(float(x1), float(y1)) && !bob_mr_keep(float(x2), float(y2)) &&
				     !bob_mr_keep(0.5f*(x1+x2), 0.5f*(y1+y2))) ||
				    (bobRvOff && !bob_rv_keep(float(x1), float(y1)) && !bob_rv_keep(float(x2), float(y2)) &&
				     !bob_rv_keep(0.5f*(x1+x2), 0.5f*(y1+y2))))
				{
					SWord sdx = SWord(x2-x1), sdy = SWord(y2-y1);
					SWord slen = fastMath.FastLen(sdx,sdy);
					if (slen)
						right_ix = (right_ix&0xFF) + slen;
					if (bobRvOff) bob_rv_count(1, 0); else bob_mr_count(1, 0);
					continue;
				}
				if (shift)
#endif
				right_ix=RenderEdgeStrip(x1,y1,x2,y2,right_ix,shift);
			}
		}
	}


	g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 3 );

	primCount=rezTexture<4?ddh->noOfPolys:0;
	const ULong grassyMask=	
							(1<<AT_darkGrass)+
							(1<<AT_midGrass)+
							(1<<AT_lightGrass)+
							(1<<AT_garden)+
							(1<<AT_golfCourse)+
							(1<<AT_field1)+
							(1<<AT_field2)+
							(1<<AT_field3)+
							(1<<AT_field4)+
							(1<<AT_field5)+
							(1<<AT_spread1)+
							(1<<AT_spread2)+
							(1<<AT_spread3)+
							(1<<AT_spread4)+
							(1<<AT_spread5)+
							(1<<AT_swamp)+
							(1<<AT_rough)+
							(1<<AT_roughGrass)+
							(1<<AT_patchyGrass);	
	const ULong grassMask=
							(1<<AT_darkGrass)+
							(1<<AT_midGrass)+
							(1<<AT_lightGrass)+
							(1<<AT_garden)+
							(1<<AT_golfCourse);
	
	while (primCount--)
	{
		ULong at,atMask;
		at=*savedata;
		if ( at<RT_Lowest )
		{
			at&=0x1F;
		} else
		{
			at=AT_cityBase;
		}
		atMask=1<<at;
		savedata++;
		UByte fanCount=*savedata++;

		SWord right_ix=0;
		
		while (fanCount--)
		{
			R3DVERTEX *pRVert;
			ULong triCount=2+*savedata++;
			
			for (int this_i=0;this_i<triCount;this_i++)
			{
				int next_i=this_i+1;
				if (next_i==triCount) next_i=0;

				int last_v=savedata[this_i];
				int next_v=savedata[next_i];

				ULong mask=DebugRecs[(next_v<<8)+last_v];

				if (mask!=0)
				{
					SWord shift=0;

 if (at==AT_sea)
					{
						if ((mask&(1<<AT_sand))!=0)
							shift=SHIFT_BlendSeaBeach;
						else if ((mask&~(1<<AT_sea))!=0)
							shift=SHIFT_BlendSeaLand;
#if BOB_LINUX
						if (pgImg && bob_pg_tile_inland_water()) shift=0;
						if (pgImg && bob_pg_tile_shore()) shift=0;
#endif
					}
					else if ((grassyMask&atMask)!=0)
					{
						if (
							 (((mask&~atMask)&grassyMask)!=0) &&
							 ((mask&(~grassMask)) || (atMask&(~grassMask)) )
							)
							shift=SHIFT_BlendGrassOther;
#if BOB_LINUX
						if (pgImg)
							shift=0;
#endif
					}
					if (shift)
					{
						DebugRecs[(next_v<<8)+last_v]=
							DebugRecs[(last_v<<8)+next_v]=0UL;
						SLong x2,y2;
						x2=pointdef[last_v].x;
						y2=256-pointdef[last_v].z;
						SLong x1,y1;
						x1=x2;
						y1=y2;
						x2=pointdef[next_v].x;
						y2=256-pointdef[next_v].z;
						right_ix=RenderEdgeStrip(x1,y1,x2,y2,right_ix,shift);
					}
				}
			}
			savedata+=triCount;
		}
	}

#if BOB_LINUX
	if (pgRivers && rezTexture<4 && Save_Data.detail_3d[DETAIL3D_ROUTES])
	{
		g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 3 );
		const int nrv = bob_rv_lines();
		for (int i = 0; i < nrv; i++)
		{
			int cls, wq, fl, np;
			const short* q = bob_rv_line(i, &cls, &wq, &fl, &np);
			const float hw = float(wq) * (1.f/8.f);
			SWord rix = 0;
			for (int k = 1; k < np; k++)
			{
				const float ax = q[2*k-2]*(1.f/16.f), ay = q[2*k-1]*(1.f/16.f), bx = q[2*k]*(1.f/16.f), by = q[2*k+1]*(1.f/16.f);
				if (bob_rv_keep(0.5f*(ax+bx), 0.5f*(ay+by))) { rix = 0; continue; }
				rix = bob_mr_strip(ax, ay, bx, by, rix, cls == 4 ? SHIFT_Tributary : SHIFT_MinorRiver, hw);
				bob_rv_count(0, 1);
			}
		}
	}
	bool bobSf = false;
	if (rezTexture<6 && !(pgImg && bob_pg_tile_shore()) && bob_sf_tile_begin(rezTexture))
	{
		static int sfxy[2*256];
		const int npt = aph->vertexCount < 256 ? int(aph->vertexCount) : 256;
		for (int k = 0; k < npt; k++) { sfxy[2*k] = pointdef[k].x; sfxy[2*k+1] = 256 - pointdef[k].z; }
		const int nq = bob_sf_build(sfxy, npt, bobSfPolys, ddh->noOfPolys);
		if (nq && !bob_sfImg)
		{
			bob_sfImg = ImageMap_Desc::init(256,256,true);
			bob_sfImg->palette = new UByte[3*256];
			bob_sf_image(bob_sfImg->body, bob_sfImg->palette, bob_sfImg->alpha, 256, 256);
		}
		if (nq)
		{
			g_lpLib3d->SetMaterial(HMATERIAL(Image_Map.GetImageMapPtr(BLENDMAPNO)));
			g_lpLib3d->SetMaterial(HMATERIAL(bob_sfImg));
			bobSf = bob_sfImg->hTextureMap != 0;
		}
		if (bobSf) g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 2 );
		for (int i = 0; bobSf && i < nq; i++)
		{
			int band; const float* c = bob_sf_quad(i, &band);
			Lib3DPoint *pRVert = g_lpLib3d->BeginPoly(HMATERIAL(bob_sfImg),4);
			for (int k = 0; k < 4; k++, pRVert++)
			{ pRVert->setPosition( c[2*k], c[2*k+1], 0.f ); pRVert->setIMapCoords( SWord((k==1||k==2)?256:0), SWord(band*4+2) ); }
			g_lpLib3d->EndPoly();
		}
	}
	if (pgRoutes && rezTexture<4 && Save_Data.detail_3d[DETAIL3D_ROUTES] && !bob_pv_active())
	{
		g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 3 );
		const int nmr = bob_mr_lines();
		for (int i = 0; i < nmr; i++)
		{
			int cls, wq, fl, np;
			const short* q = bob_mr_line(i, &cls, &wq, &fl, &np);
			const float hw = float(wq) * (1.f/8.f);
			SWord rix = 0;
			for (int k = 1; k < np; k++)
				rix = bob_mr_strip(q[2*k-2]*(1.f/16.f), q[2*k-1]*(1.f/16.f), q[2*k]*(1.f/16.f), q[2*k+1]*(1.f/16.f),
				                   rix, SHIFT_ARoad, hw);
		}
	}
	{
		const int npv = pgImg ? bob_pv_tile_begin(rezTexture) : 0;
		if (npv)
		{
			if (!bob_pvImg)
			{
				bob_pvImg = ImageMap_Desc::init(256,256,true);
				bob_pvImg->palette = new UByte[3*256];
				bob_pv_image(bob_pvImg->body, bob_pvImg->palette, bob_pvImg->alpha, 256, 256);
			}
			bob_tex_session(bob_pvImg, bob_pvSession);
			g_lpLib3d->SetMaterial(HMATERIAL(Image_Map.GetImageMapPtr(BLENDMAPNO)));
			g_lpLib3d->SetMaterial(HMATERIAL(bob_pvImg));
			if (bob_pvImg->hTextureMap != 0)
			{
				g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 2 );
				for (int i = 0; i < npv; i++)
				{
					int u; const int* v4; const float* c = bob_pv_quad(i, &u, &v4);
					Lib3DPoint *pRVert = g_lpLib3d->BeginPoly(HMATERIAL(bob_pvImg),4);
					for (int k = 0; k < 4; k++, pRVert++)
					{ pRVert->setPosition( c[2*k], c[2*k+1], 0.f ); pRVert->setIMapCoords( SWord(u), SWord(v4[k]) ); }
					g_lpLib3d->EndPoly();
				}
			}
		}
		bob_pv_tile_end();
	}
#endif

	if (rezTexture<3 && Save_Data.detail_3d[DETAIL3D_ITEMSHADOWS])
	{
		g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 2 );
 		g_lpLib3d->SetGlobal( TOGGLE_GLOBALALPHA, 100 );

		LIGHTFLAG	useLightFlag = LF_VERTEX;
		g_lpLib3d->SetObjectLighting(useLightFlag);

		shadColourNear = (shadColour & 0xFFFFFF) | (shadNearAlpha << 24);
		shadColourFar = (shadColour & 0xFFFFFF) | (shadFarAlpha << 24);

		item dummyItem,*itemPtr;
		UWord sec_x,sec_y;
		dummyItem.World.X=currentData.x+(Grid_Width>>1);
		dummyItem.World.Z=currentData.z+(Grid_Width>>1);
		worldPtr->getsectornos(&dummyItem,sec_x,sec_y);
		ULong sec_index=worldPtr->makeindex(sec_x,sec_y);
		itemPtr=worldPtr->getfirstitem(sec_index);

		while (itemPtr)
		{
			const SLong gridSx=currentData.x;
			const SLong gridSz=currentData.z;
			const SLong gridEx=gridSx+Grid_Width;
			const SLong gridEz=gridSz+Grid_Width;
			const SLong world2Pix=9;

		 	if (itemPtr->Status.size<=RotatedSize)
			{
				ShapeDescPtr shapePtr=SHAPESTUFF.GetShapePtr(itemPtr->shape);

				if (SHAPESTUFF.GetShapeScale(shapePtr)==SHP_GRP)
				{
					if (groupHasShadow(itemPtr->shape))
					{
						UByte* inst_ptr=(UByte*)shapePtr+shapePtr->liveshpref;

						for (SWord inst=*inst_ptr++;inst==dogroupno;inst=*inst_ptr++)
						{
							DOGROUP_PTR gptr=(DOGROUP_PTR)inst_ptr;

							SLong cx=itemPtr->World.X+gptr->xoffset;
							SLong cz=itemPtr->World.Z+gptr->zoffset;

							if (cx>gridSx && cx<gridEx && cz>gridSz && cz<gridEz && shapeHasShadow((ShapeNum)gptr->shapenum))
							{
								SWord hdg=gptr->angle;
								cx=(cx-gridSx)>>world2Pix;
								cz=(cz-gridSz)>>world2Pix;

								ShapeDescPtr groupPtr=SHAPESTUFF.GetShapePtr((ShapeNum)gptr->shapenum);

								RenderObjectShadow(g_lpLib3d,groupPtr,cx,cz,hdg);
							}
							inst_ptr+=sizeof(DOGROUP);
						}
					}
				}
				else if (	itemPtr->World.X>gridSx &&
							itemPtr->World.X<gridEx &&
							itemPtr->World.Z>gridSz &&
							itemPtr->World.Z<gridEz &&
							shapeHasShadow(itemPtr->shape))
				{
					SWord hdg;
					SLong tx,tz;
					hdg=itemPtr->Status.size<HdgSize?0:((hdgitem*)itemPtr)->hdg;

					tx=(itemPtr->World.X-gridSx)>>world2Pix;
					tz=(itemPtr->World.Z-gridSz)>>world2Pix;
					RenderObjectShadow(g_lpLib3d,shapePtr,tx,tz,hdg);

				}
			}
			itemPtr=itemPtr->Next;
		}

		g_lpLib3d->SetObjectLighting(useLightFlag);
	}
#endif
	g_lpLib3d->EndScene();
	g_lpLib3d->UploadTexture();
#if BOB_LINUX
	if (pgImg)
		g_lpLib3d->UnloadTexture(pgImg);
	if (bobSea)
		g_lpLib3d->UnloadTexture(bob_seaImg);
	bob_sea_tile_end();
	bob_mr_tile_end();
	bob_rv_tile_end();
	if (bobSf)
		g_lpLib3d->UnloadTexture(bob_sfImg);
	bob_sf_tile_end();
	bob_pg_tile_end();
#endif
}

bool CheckCache()
{
	for (int i=DataGridSizeMIN*DataGridSizeMIN-1;i>=0;i--)
	{
		AltPointsHdr *aph=(AltPointsHdr*)gridRecords[i].pData;
		if (!aph->CheckChecksum())
			return false;
	}
	return true;
}
void GetMinMaxAlt(const SLong x,const SLong z,const SWord dir,SLong& min,SLong& max)
{
	SLong dataGridSize=DataGridSizeMIN;
	SLong ix=(x&Grid_Mask)-gridRecordBase_x;
	SLong iz=(z&Grid_Mask)-gridRecordBase_z;
	ix/=Grid_Width;
	iz/=Grid_Width;

	DataRecord* dr=&gridRecords[(iz*dataGridSize)+ix];
	AltPointsHdr* aph=(AltPointsHdr*)dr->pData;

	min=aph->minAlt;
	max=aph->maxAlt;

	if (dir==0)			iz++;
	else if (dir==1)	ix++;
	else if (dir==2)	iz--;
	else if (dir==3)	ix--;

	dr=&gridRecords[(iz*dataGridSize)+ix];
	aph=(AltPointsHdr*)dr->pData;

	if (aph->minAlt<min) min=aph->minAlt;
	if (aph->maxAlt>max) max=aph->maxAlt;
}

void GetMinMaxAlt(const SLong x,const SLong z,SLong& min,SLong& max)
{
	SLong dataGridSize=DataGridSizeMIN;
	SLong ix=(x&Grid_Mask)-gridRecordBase_x;
	SLong iz=(z&Grid_Mask)-gridRecordBase_z;
	ix/=Grid_Width;
	iz/=Grid_Width;
	if (ix<0 || iz<0 || ix>=dataGridSize || iz>=dataGridSize)
	{
		min=0;
		max=257000/_altitudeScale;
	}
	else
	{
		DataRecord* dr=&gridRecords[(iz*dataGridSize)+ix];
		AltPointsHdr* aph=(AltPointsHdr*)dr->pData;
		min=aph->minAlt;
		max=aph->maxAlt;
	}
}

}

using namespace TileMake;

void TMake::Reinit(const SLong x,const SLong z,CLib3D* lib3d) const
{
	g_lpLib3d=lib3d;
	InitGridRecords(x,z);
}

void TMake::Init(const SLong x,const SLong z,CLib3D* lib3d) const
{
	OverLay.LoaderScreen((1<<8)+96);
	g_lpLib3d=lib3d;
#if BOB_LINUX
	g_bob_land_session++;
#endif
	SetTexturePointers();
	OverLay.LoaderScreen((1<<8)+128);
	OverLay.LoaderScreen((1<<8)+128+32);
	InitGridRecords(x,z);
	OverLay.LoaderScreen((1<<8)+128+64);
}

void TMake::Exit() const
{
#if BOB_LINUX
	if (bob_pvImg && g_lpLib3d && bob_pvSession == g_bob_land_session && !bob_replayroads_old())
		g_lpLib3d->UnloadTexture(bob_pvImg);
#endif
	ClearTexturePointers();
	g_lpLib3d=NULL;
}

void TMake::ChkUpdate(const SLong x,const SLong z) const
{
	UpdateGridRecords(x,z);
}

void TMake::FrameInit(WorldStuff* wp, LightVec& sunLight)
{
	TileMake::FrameInit( wp, sunLight );
}

DataRecord TMake::GetBlock(const SLong x,const SLong z) const
{
	return TileMake::GetBlock(x,z);
}

TMake::TMake()
{
	AllocateBuffers();
}

TMake::~TMake()
{
 	ReleaseBuffers();
}

void TMake::Render2Surface(const HTEXT& hTexture,UByte rezTexture,UWord offset)
{
	TileMake::Render2Surface(hTexture,rezTexture,offset);
}

void TMake::GetMinMaxAlt(const SLong x,const SLong z,const SWord dir,SLong& min,SLong& max)
{
	TileMake::GetMinMaxAlt(x,z,dir,min,max);
}

bool TMake::CheckCache()
{
	return TileMake::CheckCache();
}
ImageMapDescPtr TMake::GetImageFromArea(UByte at)
{
	return TileMake::GetImageFromArea(at);
}

