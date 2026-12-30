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

#define _TILE_POSITIONS_IN_MATRIX
#ifndef	NDEBUG
#define _ALWAYS_FULL_REZ
#endif

#define CLIFFTWIDTH 128
#define CLIFFTHEIGHT 128

		#include "DOSDEFS.H"
		#include "MYSTACK.H"
#define F_GRAFIX
#define F_BATTLE
		#include "WORLDINC.H"
 
		#include "ENUMBITS.M"
		#include "PALETTE.H"
		#include "FILES.G"
		#include "3DDEFS.H"
		#include "IMAGEMAP.H" 
		#include "BTREE.H"
		#include "POLYGON.H"
#define MATRIX_CODE_REQ
		#include "MATRIX.H"
		#include "WORLDINC.H"
		#include "WORLD.H"
		#include "3DCODE.H"
		#include "3DCOM.H"
		#include "HARDPASM.H"
		#include	"GAMESET.H"
		#include "LANDSCAP.H"
		#include "MYMATH.H"
		#include "VIEWSEL.H"
		#include "COLLIDED.H"
		#include	"KEYTEST.H"
		#include	"FLYMODEL.H"

#include "IMAGEMAP.G"

		#include "MIGLAND.H"
		#include "SAVEGAME.H"
		#include	"MISSMAN2.H"

		#define	INIT_HDATA
		#include "HDATA.H"

		#include "MONOTXT.H"
		#include "PROF.H"
		#include	"MILES.H"
		#include "TILEMAKE.H"
	#include "OVERLAY.H"
	#include "AREATYPE.H"
#include "GRID.H"

#include "FASTMATH.H"
#include "SKY.H"
#include "MODEL.H"
#include "REPLAY.H"
#include "PERSONS2.H"
#if BOB_LINUX
#include "bob_period_ground.h"
#include "bob_scenery.h"
#include "bob_period_cumulus.h"
#endif

	class LandScape Land_Scape;
	TileElement* TileResList::theGrid = NULL;

UByte meshDetailLookup[5][9] =
{
	{ 1, 2, 3, 4, 6, 7, 7, 7, 7 },
	{ 0, 1, 2, 3, 4, 6, 7, 7, 7 },
	{ 0, 0, 1, 2, 3, 4, 6, 7, 7 },
	{ 0, 0, 1, 1, 2, 3, 4, 5, 6 },
	{ 0, 0, 0, 1, 1, 2, 3, 4, 4 },
};

UWord	Lib3DPoint::copyCount = 0;

int DitherLookUp[32]=
{
	0,
	0,
	0,
	0,
	0,
	1,
	1,
	1,
	1,
	1,
	2,
	2,	
	2,
	2,
	0,
	-1,
	2,	
	0,
	2,
	0,
	-1,
	-1,
	-1,
	-1,
	-1,
	-1,
	-1,
	3,
	4,
	5,
	3,
	-1
};

raiseTable RaiseLookUp[]=
{
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0}, 
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0}, 
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},										
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{WOODNO,1500,1500,1500,1500,1,1,1,1},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{TOWNANO,600,900,1200,1500,2,3,4,5},
	{NULLIMAGE,0,0,0,0},
	{CITYANO,1200,1500,2000,2500,6,7,8,9},
	{CITYBNO,1200,1500,2000,2500,10,11,12,13},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0},
	{NULLIMAGE,0,0,0,0}

};

SLong 	_cloudLayerHeight=15000*33;
SLong	lowestgroundpoint;

struct LandScape::RouteData{
 	UWord type;
	ULong width;
	ULong maxWidth;
	Colour colour;
	LandMapNum plainTexture;
	UWord pX0,pY0,pX1,pY1;
	LandMapNum maskedTexture;
	UWord mX0,mY0,mX1,mY1;
	RouteData() {}
	RouteData(	UWord a, ULong b, ULong bb, Colour c,
				LandMapNum d,UWord ax0,UWord ay0,UWord ax1,UWord ay1,
				LandMapNum e,UWord bx0,UWord by0,UWord bx1,UWord by1)
	{
		type=a;
		width=b;
		maxWidth=bb;
		colour=c;
		plainTexture=d; pX0=ax0; pY0=ay0; pX1=ax1; pY1=ay1;
		maskedTexture=d; mX0=bx0; mY0=by0; mX1=bx1; mY1=by1;
	}
	inline RouteData* find(UWord type){
	 	RouteData* srch=this;
		while (srch->type!=type && srch->type!=0xFFFF) srch++;
		if (srch->type==0xFFFF) return (RouteData*)NULL;
		return srch;
	}
};

void LandScape::ResetItemLog()
{
}

bool LandScape::LogItem(ULong vx,ULong vz,COORDS3D& pos)
{
	 return true;
}

struct BoundingBox
{
	SLong MIN(const SLong a,const SLong b) { return a<b?a:b; }
	SLong MAX(const SLong a,const SLong b) { return a>b?a:b; }

	const SLong ROUND_ERR_FIX;

	SLong	minx,maxx;
	SLong	miny,maxy;
	SLong	minz,maxz;

	BoundingBox() : ROUND_ERR_FIX(0) {}
	BoundingBox(int num,COORDS3D* pts) : ROUND_ERR_FIX(131072>>1)
	{
		minx=maxx=pts->X;
		miny=maxy=pts->Y;
		minz=maxz=pts->Z;
		for (int i=num-1;i>0;i--)
		{
			minx=MIN(minx,pts[i].X);	maxx=MAX(maxx,pts[i].X);
			miny=MIN(miny,pts[i].Y);	maxy=MAX(maxy,pts[i].Y);
			minz=MIN(minz,pts[i].Z);	maxx=MAX(maxz,pts[i].Z);
		}
		minx-=ROUND_ERR_FIX;
		miny-=ROUND_ERR_FIX;
		minz-=ROUND_ERR_FIX;
		maxx+=ROUND_ERR_FIX;
		maxy+=ROUND_ERR_FIX;
		maxz+=ROUND_ERR_FIX;
	}
	BoundingBox(const COORDS3D& ori,const COORDS3D& delta) : ROUND_ERR_FIX(0)
	{
		if (delta.X<0)	maxx=ori.X, minx=maxx+delta.X;
		else			minx=ori.X, maxx=minx+delta.X;
		if (delta.Y<0)	maxy=ori.Y, miny=maxy+delta.Y;
		else			miny=ori.Y, maxy=miny+delta.Y;
		if (delta.Z<0)	maxz=ori.Z, minz=maxz+delta.Z;
		else			minz=ori.Z, maxz=minz+delta.Z;
	}
	bool Overlap(const BoundingBox& box)
	{
		if (minx>box.maxx || maxx<box.minx || miny>box.maxy || maxy<box.miny || minx>box.maxz || maxz<box.minz)	return false;
		return true;
	}
};


const	SLong	MaxSmokeClouds = 48;
const	SLong	MaxTimeSmokeAlive = 60000;
const	int		SmokeAnimSize = 32;


static bool doneUpdateLandscape = false;
static SLong lastMeshDataX = -10000;
static SLong lastMeshDataZ = -10000;

void LandScape::RenderLandscape(	CLib3D *lib3d )
{
#if defined(BOB_LINUX)
	{ extern long g_bobLandFrames, g_bobLandSincePresent; g_bobLandFrames++; g_bobLandSincePresent++; }
#endif
	g_lpLib3d=lib3d;								    

	Bool	old_xprod;

	bool notMap=true;
	
	LIGHTINGDESC lightDesc;


	if (View_Point!=NULL)
		notMap=(View_Point->viewnum.viewmode!=VM_Map || (View_Point->viewnum.viewmode==VM_Map && OverLay.fZoomedMap))?true:false;

	if (View_Point->drawmap == FALSE)
	{
		lightDesc.lowRGB=currentLighting.landAmbientCollo.col();
		lightDesc.highRGB=currentLighting.landAmbientColhi.col();
		lightDesc.ambientRGB=currentLighting.sunCol.col();

		lightDesc.lowDot=0.f;
		g_lpLib3d->GetMaxLandDotProduct(lightDesc.highDot);
	} else
	{
		lightDesc.lowRGB=0x00FFFFFF;
		lightDesc.highRGB=0x00FFFFFF;
		lightDesc.ambientRGB=0x00FFFFFF;

		lightDesc.lowDot=0.f;
		lightDesc.highDot=1.f;
	}
	lightDesc.specularRGB=currentLighting.specularHighlight.col();

#if BOB_LINUX
	if (getenv("BOB_TRACE_LIGHT")) { static int n=0; if(n++<4) fprintf(stderr,
		"[light] lowRGB=%06lx highRGB=%06lx ambient(sun)=%06lx spec=%06lx drawmap=%d\n",
		(unsigned long)(lightDesc.lowRGB&0xffffff),(unsigned long)(lightDesc.highRGB&0xffffff),
		(unsigned long)(lightDesc.ambientRGB&0xffffff),(unsigned long)(lightDesc.specularRGB&0xffffff),
		(int)View_Point->drawmap); }
#endif
	g_lpLib3d->SetAmbientLighting(lightDesc);

	View_Ground_Height = SetViewDetail();

	g_lpLib3d->PushMatrix(MATRIX_OBJECT);
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

	D3DVECTOR viewMods;
	viewMods.x=(D3DVALUE)-viewer_x;
	viewMods.y=(D3DVALUE)-viewer_y;
	viewMods.z=(D3DVALUE)-viewer_z;
	g_lpLib3d->Translate( MATRIX_OBJECT, viewMods );

	if (View_Point && notMap)
	{
		g_lpLib3d->SetGlobal( TOGGLE_TEXTURE_ZBIAS, 2 );

		if (View_Point->drawmap == FALSE)
		{
			InfiniteStrip( View_Point->pitch, View_Point->roll );
			R3DVERTEX fakeVertex;
			fakeVertex.x = 
				fakeVertex.y = 
					fakeVertex.z =
						fakeVertex.nx =
							fakeVertex.nz = 0.0f;
			fakeVertex.ny = 1.0f;
			
			g_lpLib3d->GetTransformedLightColour( fakeVertex, LF_LIGHTING );
			lightDesc.ambientRGB=fakeVertex.color.all;
			g_lpLib3d->SetAmbientLighting(lightDesc);

#ifndef	_NOLANDSCAPE_
			DrawHorizon(); 
#endif
		}
		g_lpLib3d->SetGlobal( TOGGLE_TEXTURE_ZBIAS, 2 );

		lowestgroundpoint=0x7FFFFFFF;
#ifndef	_NOLANDSCAPE_
		GeneratePointData();
#endif
		AutoScaleFrameRate();

		if (lowestgroundpoint==0x07FFFFFFF)
			lowestgroundpoint=0;

		g_lpLib3d->SetGlobal( TOGGLE_TEXTURE_ZBIAS, 0U );

		if (View_Point->drawmap == FALSE)
		{
#ifndef	_NOCLOUDS_
			DistDrawClouds(0);
#endif
		}


	}
	g_lpLib3d->PopMatrix(MATRIX_OBJECT);

	doneUpdateLandscape = false;

}

void LandScape::RenderMirrorLandscape( void )
{
#ifndef	_NOLANDSCAPE_

	long mirCells = 0, mirDrawn = 0; int mirBranch = 0;

	LIGHTINGDESC lightDesc;

	lightDesc.lowRGB=currentLighting.landAmbientCollo.col();
	lightDesc.highRGB=currentLighting.landAmbientColhi.col();
	lightDesc.ambientRGB=currentLighting.sunCol.col();

	lightDesc.lowDot=0.0f;
	lightDesc.highDot=1.0f;
	lightDesc.specularRGB=currentLighting.specularHighlight.col();
	g_lpLib3d->SetAmbientLighting(lightDesc);

	LIGHTFLAG lf = LF_AMBIENT;
	g_lpLib3d->SetObjectLighting( lf );
	ULong old_view_dist = view_dist;
	view_dist = RANGE_FAR_MIRROR;

	InfiniteStrip( Persons2::PlayerSeenAC->pitch, Persons2::PlayerSeenAC->roll );
	lightDesc.ambientRGB=currentLighting.landAmbientColamb.col();
	if (getenv("BOB_TRACE_RTT")) { static int once=0; if(!once++) {
		unsigned long ac=(unsigned long)lightDesc.ambientRGB;
		fprintf(stderr,"[rtt] mirror landscape ambientRGB=0x%06lx (R%lu G%lu B%lu)\n",
		        ac,(ac>>16)&0xff,(ac>>8)&0xff,ac&0xff); fflush(stderr); } }
	g_lpLib3d->SetAmbientLighting(lightDesc);

	g_lpLib3d->PushMatrix( MATRIX_OBJECT );
	g_lpLib3d->LoadIdentity( MATRIX_OBJECT );
	D3DVECTOR viewMods;
	viewMods.x=(D3DVALUE)-viewer_x;
	{ static float yoff = -1.f;
	  if (yoff < 0.f) { const char* e = getenv("BOB_MIRROR_YOFF"); yoff = e ? (float)atof(e) : 500.f; }
	  viewMods.y=(D3DVALUE)-(viewer_y+yoff); }
	viewMods.z=(D3DVALUE)-viewer_z;
	g_lpLib3d->Translate( MATRIX_OBJECT, viewMods );

	DoPointStruc* offPos = horizPoint;

	if ( Save_Data.detail_3d[DETAIL3D_HORIZONDIST] )
	{

		ULong flags[_horizonPoints*_horizonPoints];

		g_lpLib3d->VisibleCheck(horizPoint,_horizonPoints*_horizonPoints,flags);

		if (getenv("BOB_TRACE_RTT"))
		{
			static long nnM = 0;
			if ((nnM++ % 600) == 0)
			{
				const ULong kR=0x1, kL=0x2, kT=0x4, kBo=0x8, kBack=0x10, kFront=0x20;
				long in=0, cF=0, cB=0, cL=0, cR=0, cT=0, cBo=0;
				const ULong tot = _horizonPoints*_horizonPoints;
				for (ULong q = 0; q < tot; q++)
				{
					ULong f = flags[q];
					if (!f) { in++; continue; }
					if (f & kFront)  cF++;
					if (f & kBack)   cB++;
					if (f & kL)   cL++;
					if (f & kR)  cR++;
					if (f & kT)    cT++;
					if (f & kBo) cBo++;
				}
				fprintf(stderr, "[clip] mirror  of %lu cells: inside=%ld  FRONT=%ld BACK=%ld LEFT=%ld RIGHT=%ld TOP=%ld BOTTOM=%ld\n",
				        (unsigned long)tot, in, cF, cB, cL, cR, cT, cBo), fflush(stderr);
			}
		}

		ULong *lowf=flags, *lowf2;
		DoPointStruc* offPos2;

		Lib3DPoint* cornerVert;

		for (int sz=0;sz<_horizonAreaSize;sz++)
		{
			lowf2=lowf;
			lowf+=_horizonPoints;
			offPos2=offPos;
			offPos+=_horizonPoints;

			for (int sx=0;sx<_horizonAreaSize;sx++,lowf2++,offPos2++)
			{
				ULong flag=lowf2[0]&lowf2[1]&lowf2[_horizonPoints]&lowf2[_horizonPoints+1];
				mirCells++; mirBranch=1;
				if ( !flag )
				{
					mirDrawn++;

					cornerVert = g_lpLib3d->BeginPoly(HMATERIAL(horizonImg),4);

					cornerVert[0] = offPos2[0];
					cornerVert[1] = offPos2[_horizonPoints];
					cornerVert[2] = offPos2[_horizonPoints+1];
					cornerVert[3] = offPos2[1];
#ifndef	_NO_VERTEX_SHARING_HDR
					cornerVert[0].info.setUnique();
					cornerVert[1].info.setUnique();
					cornerVert[2].info.setUnique();
					cornerVert[3].info.setUnique();

#endif
				
					g_lpLib3d->EndPoly();
				}
			}
		}

	} else
	{

		int x = viewer_x>>Grid_Base::WORLDSPACEMOD;
		int z = viewer_z>>Grid_Base::WORLDSPACEMOD;

		if ( gridOffs.needColMapUpdate( x, z ) )
		{
			UpdateHorizTexture( x, z );
		}

		ULong flags[_cornerLengthMIN*_cornerLengthMIN];

		g_lpLib3d->VisibleCheck(horizPoint,_cornerLengthMIN*_cornerLengthMIN,flags);

		ULong *lowf=flags, *lowf2;
		DoPointStruc* offPos2;

		Lib3DPoint* cornerVert;

		for (int sz=0;sz<_wholeAreaSizeMIN;sz++)
		{
			lowf2=lowf;
			lowf+=_cornerLengthMIN;
			offPos2=offPos;
			offPos+=_cornerLengthMIN;
			
			for (int sx=0;sx<_wholeAreaSizeMIN;sx++,lowf2++,offPos2++)
			{

				ULong flag=lowf2[0]&lowf2[1]&lowf2[_cornerLengthMIN]&lowf2[_cornerLengthMIN+1];
				mirCells++; mirBranch=2;
				if ( !flag )
				{
					mirDrawn++;

					cornerVert = g_lpLib3d->BeginPoly(HMATERIAL(horizonImg),4);

					cornerVert[0] = offPos2[0];
					cornerVert[1] = offPos2[_cornerLengthMIN];
					cornerVert[2] = offPos2[_cornerLengthMIN+1];
					cornerVert[3] = offPos2[1];
#ifndef	_NO_VERTEX_SHARING_HDR
					cornerVert[0].info.setUnique();
					cornerVert[1].info.setUnique();
					cornerVert[2].info.setUnique();
					cornerVert[3].info.setUnique();
#endif
					g_lpLib3d->EndPoly();

				}
			}
		}

	}

	if (getenv("BOB_TRACE_RTT")) { static long n=0;
		if ((n++ % 600) == 0)
			fprintf(stderr,"[rtt] mirror horizon: branch=%d cells=%ld drawn=%ld  HORIZONDIST=%d view_dist=%lu\n",
			        mirBranch, mirCells, mirDrawn,
			        (int)Save_Data.detail_3d[DETAIL3D_HORIZONDIST], (unsigned long)view_dist),
			fflush(stderr); }
	g_lpLib3d->PopMatrix( MATRIX_OBJECT );
	g_lpLib3d->SetObjectLighting( lf );
#endif
	view_dist = old_view_dist;

}

inline void interceptBase( COORDS3D &below, const COORDS3D &above )
{
	if ( above.Y > 0 && below.Y < 0 )
	{
		float k = float(-above.Y)/float(below.Y-above.Y);
		below.X+=SLong( float( above.X-below.X ) * k );
		below.Y=0;
		below.Z+=SLong( float( above.Z-below.Z ) * k );
	}
}

void LandScape::UpdateHorizTextureIfMoved( const int x, const int z )
{
	if ( gridOffs.hasHorizMoved( x, z ) )
	{
		UpdateHorizTexture( x, z );
	}
}

void LandScape::UpdateHorizTexture( const int x, const int z )
{
	gridOffs.setColMapCoords( x, z );
	g_lpLib3d->UnloadTexture( horizonImg );

	Grid_Long* colD = (Grid_Long*) Grid_Base::gridfiles[Grid_Base::GF_COLOUR].getdata();

	UByte* t = horizonImg->body;
	for ( int sz = (z<<1)-128; sz < (z<<1)+128; sz++ )
		for ( int sx = (x<<1)-128; sx < (x<<1)+128; sx++ )
		{
			*t++ = colD->getModD( sx, sz );
		}

}

inline void LandScape::UpdateCloseHorizCornerPoints( const int x, const int z )
{
	ULong px,pz;
	px = (x-_halfAreaSizeMIN)<<Grid_Base::WORLDSPACEMOD;
	pz = (z-_halfAreaSizeMIN)<<Grid_Base::WORLDSPACEMOD;

	DoPointStruc* curPoint=horizPoint;

	Grid_Base* cornerAlt = (Grid_Base*) Grid_Base::gridfiles[Grid_Base::GF_CORNERALT].getdata();


	int imx,imz,rowStart;
	imz = (z+(64-_horizonDist) - gridOffs.hz )<<1;
	rowStart = (x+(64-_horizonDist) - gridOffs.hx)<<1;
	
	imz+=( (_horizonDist-_halfAreaSizeMIN)<<1 );
	rowStart+= ( (_horizonDist-_halfAreaSizeMIN)<<1 );

	for (int sz=0;sz<_cornerLengthMIN;sz++,pz+=_blockWidth,imz+=2)
	{
		ULong rowx = px;
		imx = rowStart;
		for ( int sx=0; sx<_cornerLengthMIN; sx++,rowx+=_blockWidth,curPoint++,imx+=2)
		{
			curPoint->setPosition( 
					rowx,
					(cornerAlt->getMod( x-_halfAreaSizeMIN+sx, z-_halfAreaSizeMIN+sz ) << _altitudeShift),
					pz
				);
			curPoint->setIMapCoords( imx, imz );
		}
	}
}

void LandScape::SetUpVisibleCones(	CLib3D *lib3d,
											ViewPoint* vp,
											ULong& wx, ULong& wy, ULong& wz,
											ANGLES heading, bool doMaxResTiles )
{	
	long fwdCells = 0, fwdVis = 0;
	g_lpLib3d=lib3d;
	viewer_hdg = heading;
 	viewer_x = wx;
	viewer_y = wy;
	viewer_z = wz;

	View_Point = vp;
	OverLay.DoPossibleLandscapeRefresh();

	maxResTiles = doMaxResTiles;

	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_HEADING,(Angles)(int)View_Point->hdg);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_PITCH,(Angles)-(int)View_Point->pitch);
	g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_ROLL,(Angles)-(int)View_Point->roll);
	g_lpLib3d->SetProjectionMatrix((Angles)(int)Save_Data.fieldOfView,10,view_dist,true);

	D3DVECTOR viewMods;
	viewMods.x=(D3DVALUE)-viewer_x;
	viewMods.y=(D3DVALUE)-viewer_y;
	viewMods.z=(D3DVALUE)-viewer_z;
	g_lpLib3d->Translate( MATRIX_OBJECT, viewMods );

	int x = viewer_x>>Grid_Base::WORLDSPACEMOD;
	int z = viewer_z>>Grid_Base::WORLDSPACEMOD;


	if ( Save_Data.detail_3d[DETAIL3D_HORIZONDIST] )
	{

		memset( gridCone, 0, _wholeAreaSizeMIN*_wholeAreaSizeMIN );

		if ( gridOffs.hasMoved( x, z ) )
		{
			ScrollTileGrid( x - gridOffs.jx, z - gridOffs.jz );
			gridOffs.set( x, z );

			if ( gridOffs.needColMapUpdate( x, z ) )
			{
				UpdateHorizTexture( x, z );
			}

			ULong px,pz;
			px = (x-_horizonDist)<<Grid_Base::WORLDSPACEMOD;
			pz = (z-_horizonDist)<<Grid_Base::WORLDSPACEMOD;

			DoPointStruc* curPoint=horizPoint;

			int imx,imz,rowStart;
			imz = (z+(64-_horizonDist) - gridOffs.hz )<<1;
			rowStart = (x+(64-_horizonDist) - gridOffs.hx)<<1;

			Grid_Base* cornerAlt = (Grid_Base*) Grid_Base::gridfiles[Grid_Base::GF_CORNERALT].getdata();

			for (int sz=0;sz<_horizonPoints;sz++,pz+=_blockWidth,imz+=2)
			{
				imx = rowStart;
				ULong rowx = px;
				for ( int sx=0; sx<_horizonPoints; sx++,rowx+=_blockWidth,curPoint++,imx+=2)
				{
					curPoint->setPosition( 
							rowx,
							(cornerAlt->getMod( x-_horizonDist+sx, z-_horizonDist+sz ) << _altitudeShift),
							pz
						);
					curPoint->setIMapCoords( imx, imz );
				}
			}

		}

		ULong flags[_horizonPoints*_horizonPoints];

		g_lpLib3d->VisibleCheck(horizPoint,_horizonPoints*_horizonPoints,flags);

		if (getenv("BOB_TRACE_RTT"))
		{
			static long nnF = 0;
			if ((nnF++ % 600) == 0)
			{
				const ULong kR=0x1, kL=0x2, kT=0x4, kBo=0x8, kBack=0x10, kFront=0x20;
				long in=0, cF=0, cB=0, cL=0, cR=0, cT=0, cBo=0;
				const ULong tot = _horizonPoints*_horizonPoints;
				for (ULong q = 0; q < tot; q++)
				{
					ULong f = flags[q];
					if (!f) { in++; continue; }
					if (f & kFront)  cF++;
					if (f & kBack)   cB++;
					if (f & kL)   cL++;
					if (f & kR)  cR++;
					if (f & kT)    cT++;
					if (f & kBo) cBo++;
				}
				fprintf(stderr, "[clip] FORWARD of %lu cells: inside=%ld  FRONT=%ld BACK=%ld LEFT=%ld RIGHT=%ld TOP=%ld BOTTOM=%ld\n",
				        (unsigned long)tot, in, cF, cB, cL, cR, cT, cBo), fflush(stderr);
			}
		}

		ULong *lowf=flags, *lowf2;

		bool *horizConePos = horizCone;

		int hirezGroundRadiusSq = viewer_y>>_blockShift;
		hirezGroundRadiusSq*=-hirezGroundRadiusSq;
		hirezGroundRadiusSq+=((_wholeAreaSizeMIN)*(_wholeAreaSizeMIN));

		int hirezGroundRadiusSqMin = viewer_y>>_blockShift;
		hirezGroundRadiusSqMin++;
		hirezGroundRadiusSqMin*=-hirezGroundRadiusSqMin;
		hirezGroundRadiusSqMin+=((_wholeAreaSizeMIN-1)*(_wholeAreaSizeMIN-1));
		
		for (int sz=0;sz<_horizonAreaSize;sz++)
		{
			lowf2=lowf;
			lowf+=_horizonPoints;
			for (int sx=0;sx<_horizonAreaSize;sx++,lowf2++,horizConePos++)
			{

				ULong flag=lowf2[0]&lowf2[1]&lowf2[_horizonPoints]&lowf2[_horizonPoints+1];
				fwdCells++;
				if ( !flag )
				{
					fwdVis++;

					SWord dx = (sx<<1) - (_horizonPoints-1);
					dx *= dx;
					SWord dz = (sz<<1) - (_horizonPoints-1);
					dz *= dz;
					UWord distSq = dx+dz;
					
					if ( distSq > hirezGroundRadiusSq )
					{
						*horizConePos = true;
					} else
					{

						const int FUDGE_VAL = 110;
						if ( distSq >= (hirezGroundRadiusSq)-FUDGE_VAL)
							*horizConePos = true;
						else
							*horizConePos = false;
						UWord ox = UWord( sx );
						UWord oz = UWord( sz );					
						ox -= ( (_horizonPoints-_wholeAreaSizeMIN) / 2 );
						oz -= ( (_horizonPoints-_wholeAreaSizeMIN) / 2 );
#ifndef NDEBUG
						static int minx = 100;
						static int minz = 100;
						static int maxx = 0;
						static int maxz = 0;
						if ( ox > maxx )
							maxx = ox;
						if ( ox < minx )
							minx = ox;
						if ( oz < minz )
							minz = oz;
						if ( oz > maxz )
							maxz = oz;
						int tmp = (oz*_wholeAreaSizeMIN) + ox;
						if ( (tmp<0) || (tmp >= _wholeAreaSizeMIN*_wholeAreaSizeMIN) )
							INT3;

						gridCone[ tmp ] = 1;
#else
						gridCone[ (oz*_wholeAreaSizeMIN) + ox ] = 1;
#endif
					}
				}
			}
		}
	} else
	{

		if ( gridOffs.hasMoved( x, z ) )
		{
			ScrollTileGrid( x - gridOffs.jx, z - gridOffs.jz );
			gridOffs.set( x, z );

			UpdateCloseHorizCornerPoints( x, z );

		}


		ULong flags[_cornerLengthMIN*_cornerLengthMIN];

		g_lpLib3d->VisibleCheck(horizPoint,_cornerLengthMIN*_cornerLengthMIN,flags);

		ULong *lowf=flags, *lowf2;

		bool *gridConePos = (bool*)gridCone;

		for (int sz=0;sz<_wholeAreaSizeMIN;sz++)
		{
			lowf2=lowf;
			lowf+=_cornerLengthMIN;
			for (int sx=0;sx<_wholeAreaSizeMIN;sx++,lowf2++,gridConePos++)
			{

				ULong flag=lowf2[0]&lowf2[1]&lowf2[_cornerLengthMIN]&lowf2[_cornerLengthMIN+1];
				if ( !flag )
				{
					*gridConePos = true;
				} else
				{
					*gridConePos = false;
				}
			}
		}

	}
	if (Land_Scape.UpdateTexturesWRTViewPos()==false &&
		Land_Scape.UpdateTexturesWRTViewPos()==false &&
		Land_Scape.UpdateTexturesWRTViewPos()==false)
	{
		RefreshLandscape();
		if ( !UpdateTexturesWRTViewPos() )
			assert(false&&"Unrecoverable landscape error");
	}

	if (getenv("BOB_TRACE_RTT")) { static long fn=0;
		if ((fn++ % 600) == 0)
			fprintf(stderr,"[rtt] FORWARD horizon: cells=%ld drawn=%ld\n", fwdCells, fwdVis),
			fflush(stderr); }

	lastMeshDataX = x;
	lastMeshDataZ = z;

}

void LandScape::DrawHorizon( void )
{
	if ( Save_Data.detail_3d[DETAIL3D_HORIZONDIST] )
	{
		Lib3DPoint* cornerVert;

#ifndef _NO_UNDERGROUND_FILL
		const int NUM_FILL_BANDS = 3;

		const ULong dist = _blockWidth*_horizonDist;

		ULong zLayer = FORCE_TO_BACK_Z;
		g_lpLib3d->SetGlobal( TOGGLE_TEXTURE_ZBIAS, &zLayer );
		
		for ( int i = 1; i<=NUM_FILL_BANDS; i++ )
		{
			g_lpLib3d->SetFarClipPlane( float(_hirezDrawDist)*float(i)/float(NUM_FILL_BANDS) );
			
			cornerVert = g_lpLib3d->BeginPoly( HMATERIAL(47), 4 );
			cornerVert[0].setPosition(
				viewer_x-(dist),
				0.0f,
				viewer_z+(dist)
			);

			cornerVert[1].setPosition(
				viewer_x+(dist),
				0.0f,
				viewer_z+(dist)
			);

			cornerVert[2].setPosition(
				viewer_x+(dist),
				0.0f,
				viewer_z-(dist)
			);

			cornerVert[3].setPosition(
				viewer_x-(dist),
				0.0f,
				viewer_z-(dist)
			);

			g_lpLib3d->EndPoly();
			g_lpLib3d->SetNearClipPlane( float(_hirezDrawDist)*float(i)/float(NUM_FILL_BANDS) );
		}

		g_lpLib3d->SetFarClipPlane( dist );
		
		cornerVert = g_lpLib3d->BeginPoly( HMATERIAL(47), 4 );
		cornerVert[0].setPosition(
			viewer_x-(dist),
			0.0f,
			viewer_z+(dist)
		);

		cornerVert[1].setPosition(
			viewer_x+(dist),
			0.0f,
			viewer_z+(dist)
		);

		cornerVert[2].setPosition(
			viewer_x+(dist),
			0.0f,
			viewer_z-(dist)
		);

		cornerVert[3].setPosition(
			viewer_x-(dist),
			0.0f,
			viewer_z-(dist)
		);

		g_lpLib3d->EndPoly();

		g_lpLib3d->SetGlobal( TOGGLE_TEXTURE_ZBIAS, zLayer );
		g_lpLib3d->FlushAsBackground();
#endif
		
		g_lpLib3d->SetProjectionMatrix((Angles)(int)Save_Data.fieldOfView,(_hirezDrawDist-(_blockWidth*4)),view_dist,true);

		bool *horizConePos = horizCone;
		DoPointStruc *offPos = horizPoint;
		Lib3DPoint::CountAndCopyReset();

		for (int sz=0;sz<_horizonAreaSize;sz++,offPos++)
		{
			for (int sx=0;sx<_horizonAreaSize;sx++,horizConePos++,offPos++)
			{
				if ( *horizConePos )
				{

					cornerVert = g_lpLib3d->BeginPoly(HMATERIAL(horizonImg),4);

					cornerVert[0].CountAndCopy( offPos[0] );
					cornerVert[1].CountAndCopy( offPos[_horizonPoints] );
					cornerVert[2].CountAndCopy( offPos[_horizonPoints+1] );
					cornerVert[3].CountAndCopy( offPos[1] );
				
					g_lpLib3d->EndPoly();

				} 
			}
		}
		g_lpLib3d->FlushAsBackground();
		g_lpLib3d->SetProjectionMatrix((Angles)(int)Save_Data.fieldOfView,10,view_dist,true);
	} else
	{
#ifndef _NO_UNDERGROUND_FILL
		const D3DVALUE baseY = 0.0f;
		Lib3DPoint* cornerVert;
		
		const ULong dist = _hirezDrawDist;

		const int NUM_FILL_BANDS = 3;

		ULong zLayer = FORCE_TO_BACK_Z;
		g_lpLib3d->SetGlobal( TOGGLE_TEXTURE_ZBIAS, &zLayer );
		
		for ( int i = 1; i<=NUM_FILL_BANDS; i++ )
		{
			g_lpLib3d->SetFarClipPlane( float(dist)*float(i)/float(NUM_FILL_BANDS) );

			cornerVert = g_lpLib3d->BeginPoly( HMATERIAL(47), 4 );
			cornerVert[0].setPosition(
				viewer_x-(dist),
				baseY,
				viewer_z+(dist)
			);

			cornerVert[1].setPosition(
				viewer_x+(dist),
				baseY,
				viewer_z+(dist)
			);

			cornerVert[2].setPosition(
				viewer_x+(dist),
				baseY,
				viewer_z-(dist)
			);

			cornerVert[3].setPosition(
				viewer_x-(dist),
				baseY,
				viewer_z-(dist)
			);

			g_lpLib3d->EndPoly();

			g_lpLib3d->SetNearClipPlane( float(dist)*float(i)/float(NUM_FILL_BANDS) );
		}

		g_lpLib3d->SetGlobal( TOGGLE_TEXTURE_ZBIAS, zLayer );

		g_lpLib3d->ResetClipDistances();
		g_lpLib3d->FlushAsBackground();
#endif

	}
}

inline void LandScape::DrawCloudLayer( const int hx, const int hz, D3DVECTOR* pos, const bool clockWise )
{
	const int x = gridOffs.jx;
	const int z = gridOffs.jz;

	ULong flags[_horizonPoints*_horizonPoints];
	
	g_lpLib3d->VisibleCheck(pos,_horizonPoints*_horizonPoints,flags);

	ULong *lowf=flags, *lowf2;
	D3DVECTOR *lowptr = pos, *lowptr2;

	int imx,imz,rowStart;

	imz = (((z-(_horizonDist))-hz)+64);
	rowStart = (((x-(_horizonDist))-hx)+64);


	for (int sz=_horizonAreaSize;sz!=0;sz--,imz++)
	{
		lowf2=lowf;
		lowf+=_horizonPoints;
		lowptr2=lowptr; 
		lowptr+=_horizonPoints;
		imx = rowStart; 
		for (int sx=_horizonAreaSize;sx!=0;sx--,lowf2++,lowptr2++,imx++)
		{
			ULong flag=lowf2[0]&lowf2[1]&lowf2[_horizonPoints]&lowf2[_horizonPoints+1];
			if ( !flag )
			{

				Lib3DPoint* cornerVert = g_lpLib3d->BeginFan(4);
				if ( clockWise )
				{
					cornerVert[0].setPosition(
							lowptr2[0].x,
		 					lowptr2[0].y,
							lowptr2[0].z
						);
					cornerVert[0].setIMapCoords( imx, imz );
					cornerVert[0].setIMapCoords1( 0, 0 );

					cornerVert[1].setPosition(
							lowptr2[_horizonPoints].x,
		 					lowptr2[_horizonPoints].y,
							lowptr2[_horizonPoints].z
						);
					cornerVert[1].setIMapCoords( imx, imz+1 );
					cornerVert[1].setIMapCoords1( 0, 255 );

					cornerVert[2].setPosition(
							lowptr2[_horizonPoints+1].x,
		 					lowptr2[_horizonPoints+1].y,
							lowptr2[_horizonPoints+1].z
						);
					cornerVert[2].setIMapCoords( imx+1, imz+1 );
					cornerVert[2].setIMapCoords1( 255, 255 );

					cornerVert[3].setPosition(
							lowptr2[1].x,
		 					lowptr2[1].y,
							lowptr2[1].z
						);
					cornerVert[3].setIMapCoords( imx+1, imz );
					cornerVert[3].setIMapCoords1( 255, 0 );
				} else
				{
					cornerVert[3].setPosition(
							lowptr2[0].x,
		 					lowptr2[0].y,
							lowptr2[0].z
						);
					cornerVert[3].setIMapCoords( imx, imz );
					cornerVert[3].setIMapCoords1( 0, 0 );

					cornerVert[2].setPosition(
							lowptr2[_horizonPoints].x,
		 					lowptr2[_horizonPoints].y,
							lowptr2[_horizonPoints].z
						);
					cornerVert[2].setIMapCoords( imx, imz+1 );
					cornerVert[2].setIMapCoords1( 0, 255 );

					cornerVert[1].setPosition(
							lowptr2[_horizonPoints+1].x,
		 					lowptr2[_horizonPoints+1].y,
							lowptr2[_horizonPoints+1].z
						);
					cornerVert[1].setIMapCoords( imx+1, imz+1 );
					cornerVert[1].setIMapCoords1( 255, 255 );

					cornerVert[0].setPosition(
							lowptr2[1].x,
		 					lowptr2[1].y,
							lowptr2[1].z
						);
					cornerVert[0].setIMapCoords( imx+1, imz );
					cornerVert[0].setIMapCoords1( 255, 0 );
				}
				g_lpLib3d->EndFan();				
			}
		}
	}
}

void LandScape::DistDrawClouds(SLong layerNumber )
{
	if (getenv("BOB_NO_STRATUS"))
		return;
	ImageMapDescPtr cloudImg;
	SLong layerAltitude, halfLayerWidth;
	SLong xoff,zoff;
	UByte side;

		cloudImg=cloudImg0;
		xoff=zoff=0;
		layerAltitude =	(MissManCampSky().Layer[0].AltBase + MissManCampSky().Layer[0].AltTop)>>1;
		halfLayerWidth = (MissManCampSky().Layer[0].AltTop - MissManCampSky().Layer[0].AltBase)>>1;

	if (layerAltitude <=0)
	{
		return;
	}

	int x = gridOffs.jx;
	int z = gridOffs.jz;

	static 	D3DVECTOR pos[_horizonPoints*_horizonPoints];

	if ( cloudOffs.hasMoved( x, z ) )
	{
		cloudOffs.set( x, z );

		if ( cloudOffs.needColMapUpdate( x, z ) )
		{
			g_lpLib3d->UnloadTexture( cloudImg );

			Grid_Byte* col = (Grid_Byte*) Grid_Base::gridfiles[Grid_Base::GF_CLOUDLAYER0].getdata();
			UByte* t = cloudImg->alpha;
			for ( int sz = z-64; sz < z+64; sz++ )
				for ( int sx = x-64; sx < x+64; sx++ )
				{
					*t++ = ((col->getMod( sx, sz )));
				}
			cloudOffs.setColMapCoords( x, z );
		}

		SLong px,pz;
		px = (x-_horizonDist)<<Grid_Base::WORLDSPACEMOD;
		pz = (z-_horizonDist)<<Grid_Base::WORLDSPACEMOD;

		D3DVECTOR lpos,mpos,*lowptr;
		SLong lx,lz,mx;
		lowptr=pos;
		lx=px;
		lz=pz;
		lpos.x=lx;
		lpos.z=lz;

		Grid_Base* minAlt = (Grid_Base*) Grid_Base::gridfiles[Grid_Base::GF_CLOUDLAYER0].getdata();

		for (int sz=0; sz<_horizonPoints;sz++)
		{
			mpos=lpos;
			mx=lx;	
			for (int sx=0;sx<_horizonPoints;sx++)
			{
				SLong min;
				min = (minAlt->getMod( x-_horizonDist+sx, z-_horizonDist+sz )<<4);
				*lowptr=mpos;
				lowptr->y=min;
				mpos.x+=_blockWidth;
				mx+=_blockWidth;
				lowptr++;
			}
			lpos.z+=_blockWidth;
			lz+=_blockWidth;
		}

	
	}

	const int DOUBLE_SIDED_LAYER_DISTANCE = 10000;

	g_lpLib3d->SetMaterial(HMATERIAL(cloudImg,Image_Map.GetImageMapPtr(CLOUDNO)));

	if (	viewer_y < layerAltitude+(halfLayerWidth+DOUBLE_SIDED_LAYER_DISTANCE) && 
			viewer_y > layerAltitude-(halfLayerWidth+DOUBLE_SIDED_LAYER_DISTANCE) )	
	{
		g_lpLib3d->PushMatrix( MATRIX_OBJECT );
		g_lpLib3d->LoadIdentity( MATRIX_OBJECT );


		D3DVECTOR viewMods;
		viewMods.x=D3DVALUE(1);
		viewMods.y=D3DVALUE(-1);
		viewMods.z=D3DVALUE(1);
		g_lpLib3d->Scale( MATRIX_OBJECT, viewMods );
		
		viewMods.x=(D3DVALUE)-viewer_x;
		viewMods.y=-(((D3DVALUE)viewer_y)-(D3DVALUE(layerAltitude-halfLayerWidth)));
		viewMods.z=(D3DVALUE)-viewer_z;
		g_lpLib3d->Translate( MATRIX_OBJECT, viewMods );

		DrawCloudLayer( cloudOffs.hx, cloudOffs.hz, pos, true );
		if ( viewer_y < layerAltitude )
			DrawCloudLayer( cloudOffs.hx, cloudOffs.hz, pos, false );

		g_lpLib3d->PopMatrix( MATRIX_OBJECT );

		g_lpLib3d->LoadIdentity( MATRIX_OBJECT );

		viewMods.x=(D3DVALUE)-viewer_x;
		viewMods.y=-(((D3DVALUE)viewer_y)-D3DVALUE(layerAltitude+halfLayerWidth));
		viewMods.z=(D3DVALUE)-viewer_z;
		g_lpLib3d->Translate( MATRIX_OBJECT, viewMods );

		DrawCloudLayer( cloudOffs.hx, cloudOffs.hz, pos, false );
		if ( viewer_y > layerAltitude )
			DrawCloudLayer( cloudOffs.hx, cloudOffs.hz, pos, true );

		g_lpLib3d->PopMatrix( MATRIX_OBJECT );
	} else if( viewer_y < layerAltitude )
	{
		g_lpLib3d->PushMatrix( MATRIX_OBJECT );
		g_lpLib3d->LoadIdentity( MATRIX_OBJECT );


		D3DVECTOR viewMods;
		viewMods.x=D3DVALUE(1);
		viewMods.y=D3DVALUE(-1);
		viewMods.z=D3DVALUE(1);
		g_lpLib3d->Scale( MATRIX_OBJECT, viewMods );
		
		viewMods.x=(D3DVALUE)-viewer_x;
		viewMods.y=-(((D3DVALUE)viewer_y)-(D3DVALUE(layerAltitude-halfLayerWidth)));
		viewMods.z=(D3DVALUE)-viewer_z;
		g_lpLib3d->Translate( MATRIX_OBJECT, viewMods );

		DrawCloudLayer( cloudOffs.hx, cloudOffs.hz, pos, false );
		g_lpLib3d->PopMatrix( MATRIX_OBJECT );
	} else
	{
		g_lpLib3d->PushMatrix( MATRIX_OBJECT );
		g_lpLib3d->LoadIdentity( MATRIX_OBJECT );


		D3DVECTOR viewMods;
		viewMods.x=(D3DVALUE)-viewer_x;
		viewMods.y=-(((D3DVALUE)viewer_y)-D3DVALUE(layerAltitude+halfLayerWidth));
		viewMods.z=(D3DVALUE)-viewer_z;
		g_lpLib3d->Translate( MATRIX_OBJECT, viewMods );

		DrawCloudLayer( cloudOffs.hx, cloudOffs.hz, pos, true );
		g_lpLib3d->PopMatrix( MATRIX_OBJECT );
	}

}

void LandScape::ScrollTileGrid(SLong dx,SLong dz)
{
	const SLong wholeAreaSize=_wholeAreaSizeMIN;
	const SLong GRID_SIZE=wholeAreaSize*wholeAreaSize;

	while (dx>0)
	{
		TileElement* ptmp=tileCacheGrid;
		for (SLong c=wholeAreaSize-1;c>=0;c--)
		{
			if (ptmp[0].textHandle!=HTEXTNULL)	
				g_lpLib3d->FreeLandscapeTexture( ptmp[0].textHandle.textureHandle );

			for (SLong r=wholeAreaSize-1;r;r--,ptmp++) 
				ptmp[0]=ptmp[1];

			ptmp->reset();
			ptmp++;
		}
		dx--;
	}

	while (dx<0)
	{
		TileElement* ptmp=tileCacheGrid+GRID_SIZE-1;
		for (SLong r=wholeAreaSize-1;r>=0;r--)
		{
			if (ptmp[0].textHandle!=HTEXTNULL)
				g_lpLib3d->FreeLandscapeTexture( ptmp[0].textHandle.textureHandle );

			for (SLong c=wholeAreaSize-1;c;c--,ptmp--)
				ptmp[0]=ptmp[-1];

			ptmp->reset();
			ptmp--;
		}
		dx++;
	}

	while (dz>0)
	{
		TileElement* ptmp=tileCacheGrid;
		TileElement* ptmp2=tileCacheGrid;

		int i;
		for ( i = wholeAreaSize;i;i--,ptmp2++ )
		{
			if ( ptmp2->textHandle!=HTEXTNULL )
				g_lpLib3d->FreeLandscapeTexture( ptmp2->textHandle.textureHandle );
		}

		for ( i = ((wholeAreaSize-1)*wholeAreaSize);i;i--,ptmp++,ptmp2++ )
			*ptmp=*ptmp2;

		for ( i = wholeAreaSize;i;i--,ptmp++ )
			ptmp->reset();
		dz--;
	}

	while (dz<0)
	{
		TileElement* ptmp=tileCacheGrid+GRID_SIZE-1,*ptmp2=ptmp-wholeAreaSize;
		SLong r;
		for (r=wholeAreaSize-1;r>=0;r--)
			if (ptmp[-r].textHandle!=HTEXTNULL)
				g_lpLib3d->FreeLandscapeTexture( ptmp[-r].textHandle.textureHandle );
		for (r=GRID_SIZE-wholeAreaSize;r--;)
			*ptmp--=*ptmp2--;
		for (r=wholeAreaSize;r--;ptmp--)
			ptmp->reset();
		dz++;
	}
}

inline void LandScape::MakeSpaceInList( TileResList* currResList, UWord& numDesired, UWord& listToFree, int& reducedRez )
{
	
	UWord remOffset = listToFree;
	while ( listToFree != NULLTILEOFFSET && 
		currResList->freeTiles < numDesired )
	{

		TileElement* cTile = tileCacheGrid+remOffset;
		remOffset = cTile->nextLink;

		TileResList* reducedResList = &tileResList[reducedRez];
		while ( reducedRez >= 0 && reducedResList->freeTiles <= numDesired )
		{
			reducedResList = &tileResList[--reducedRez];
		}
		if ( reducedRez >= 0 )
		{
			reducedResList->freeTiles--;
			HTEXT newTH;
			g_lpLib3d->AllocateLandscapeTexture( 7-reducedRez, newTH.textureHandle);

#ifndef _NO_TEXTURE_RENDER
			g_lpLib3d->ReduceLandQuality( cTile->textHandle.textureHandle, newTH.textureHandle );
#endif

			g_lpLib3d->FreeLandscapeTexture(cTile->textHandle.textureHandle);					
			cTile->textHandle=newTH;
			cTile->currentRes=reducedRez;
			cTile->nextLink = NULLTILEOFFSET;
		} else
		{
			g_lpLib3d->FreeLandscapeTexture(cTile->textHandle.textureHandle);
			cTile->reset();
		}

		currResList->freeTiles++;
		listToFree = remOffset;	
	}
}

bool LandScape::ManageHighLandTextures(SLong px,SLong pz)
{	
#pragma warnmsg ( "Optimise here as many frame invariants are re-calculated on a per frame basis" )
	bool allAtReqLevel = true;

	if ( landscapeDelay )
	{
		landscapeDelay--;
		return true;
	}

	const int WIDTH=_wholeAreaSizeMIN;

	const int MAX_WEIGHTED = 60;
	const int NEW_TILE_WEIGHT = 20;
	const int CHANGED_TILE_WEIGHT = 40;

	UWord bgList = NULLTILEOFFSET;
	int bgCount = 0;
	const int MAX_BACKGROUND = 2;
	const int DO_BACKGROUND_CUTOFF = 20;

#ifndef NDEBUG
#define DEBUG_GRID
#endif
#ifdef DEBUG_GRID
	const int dGS = 17*18;
	const int gS = 17*17;
	static UByte resGrid[dGS*3];
	for ( int i = 0; i< gS; i++ )
		resGrid[i] = tileCacheGrid[i].currentRes;

	for ( ; i< dGS; i++ )
		resGrid[i]=0xAA;

	int totalVis = 0;
	for ( i = 0; i< gS; i++ )
		if ( gridCone[i]==0 )
			resGrid[i+dGS] = 0xEE;
		else
		{
			resGrid[i+dGS] = tileCacheGrid[i].currentRes;
			totalVis++;
		}

	for ( ; i< dGS; i++ )
		resGrid[i+dGS] = 0xAA;

	for ( i = 0; i< gS; i++ )
		resGrid[ i+(dGS*2) ] = UByte( '?' );

	for ( ; i< dGS; i++ )
		resGrid[i+(dGS*2)] = 0xAA;

	for ( i = WIDTH*WIDTH; i ; i-- )
	{
		if ( tileCacheGrid[i].textHandle == HTEXTNULL )
		{
			continue;
		}
		for ( int j = WIDTH*WIDTH; j ; j-- )
		{
			if ( i !=j && tileCacheGrid[i].textHandle == tileCacheGrid[j].textHandle )
				NOP;
		}
	}
#endif

	g_lpLib3d->GetLandscapeTextureCount(
		tileResList[7].totalTiles,
		tileResList[6].totalTiles,
		tileResList[5].totalTiles,
		tileResList[4].totalTiles,
		tileResList[3].totalTiles,
		tileResList[2].totalTiles,
		tileResList[1].totalTiles,
		tileResList[0].totalTiles
	);

	if ( maxResTiles )
	{
		g_lpLib3d->GetLandscapeTextureCount(
				tileResList[7].onScreenMax,
				tileResList[6].onScreenMax,
				tileResList[5].onScreenMax,
				tileResList[4].onScreenMax,
				tileResList[3].onScreenMax,
				tileResList[2].onScreenMax,
				tileResList[1].onScreenMax,
				tileResList[0].onScreenMax
			);

	} else
	{
		g_lpLib3d->GetLandscapeTextureOnScreenMax(
			tileResList[7].onScreenMax,
			tileResList[6].onScreenMax,
			tileResList[5].onScreenMax,
			tileResList[4].onScreenMax,
			tileResList[3].onScreenMax,
			tileResList[2].onScreenMax,
			tileResList[1].onScreenMax,
			tileResList[0].onScreenMax
		);

	}

	for ( int j = 0; j < 8; tileResList[j++].reset() ) 
	{ }

	int currentRes;
	for ( currentRes = 7; tileResList[currentRes].totalTiles==0; currentRes-- )
	{  }
	
	int highestPossRes = currentRes;

	meshDetailLevel = meshDetailLookup[ Save_Data.contourDetail ];
	
	int		DX=1,DY=WIDTH;
	int		DDA=0;
	UWord	curr = ((WIDTH/2))*WIDTH+((WIDTH/2));
	int		counter=1;
	int		R=0;
	int		R2=0;
	enum	Phase {	PH_0,PH_1,PH_2,PH_3,PH_4,
		PH_A,PH_B,PH_C,PH_D,PH_E,PH_F,PH_G,PH_H,
		PH_I,PH_J,PH_K,PH_L,
		PH_M,PH_N,PH_O,PH_P,PH_Q,PH_R,PH_S,PH_T,
		PH_U,PH_V,PH_W,PH_X,
		PH_Y,PH_Z,PH_END
	};
	Phase	phase=PH_0;
	
	while(phase!=PH_END)
	{

		while ( tileResList[currentRes].desiredTiles == tileResList[currentRes].onScreenMax )
		{
			currentRes--;
#ifndef NDEBUG
			assert( currentRes>=0 && "run out of texture tiles." );
#endif
		}


		TileElement* cTile = tileCacheGrid+curr;

		cTile->meshRes=meshDetailLevel[R];
		cTile->viewRadius = R;
		
		if ( *(gridCone+curr) )
		{
			cTile->desiredRes = currentRes;
		
			tileResList[currentRes].desiredTiles++;
			if ( cTile->currentRes < cTile->desiredRes )
			{
				TileResList::add(
					tileResList[cTile->desiredRes].underResTile,
					curr );
				tileResList[cTile->currentRes].freeTiles--;
			} else if ( cTile->currentRes > cTile->desiredRes )
			{		
				if ( cTile->currentRes == OFFSCREENRES )
				{
					TileResList::add(
						tileResList[cTile->desiredRes].newTile,
						curr );
					tileResList[cTile->desiredRes].numNewTiles++;
				} else
				{
					TileResList::add(
						tileResList[cTile->desiredRes].overResTile,
						curr );
					tileResList[cTile->currentRes].freeTiles--;
				}
			} else
			{
				tileResList[currentRes].freeTiles--;
			}
		} else
		{
			if ( cTile->currentRes != OFFSCREENRES )
			{
				tileResList[cTile->currentRes].freeTiles--;

					TileResList::add(
						tileResList[cTile->currentRes].offScreen,
						curr );					

			} else
			{
				if ( bgCount++ < MAX_BACKGROUND )
				{
					TileResList::add( bgList, curr );
				}
			}
		}

		if (--counter!=0)
			curr+=DDA;
		else
		{
			switch(phase)
			{
			case PH_0:		
				phase=PH_1;
				DDA=+DX;		
				R+=1;
				R2+=0;
				counter=2;
				curr+=-DY;
				break;
			case PH_1:		
				phase=PH_2;
				DDA=+DY;		
				R+=0;
				R2+=0;
				counter=2;
				curr+=DDA;
				break;
			case PH_2:		
				phase=PH_3;
				DDA=-DX;		
				R+=0;
				R2+=0;
				counter=2;
				curr+=DDA;
				break;
			case PH_3:		
				phase=PH_4;
				DDA=-DY;		
				R+=0;
				R2+=0;
				counter=2;
				curr+=DDA;
				break;
			case PH_4:		
				phase=PH_A;
				DDA=+DX;		
				R+=1;
				R2+=1;
				counter=2;
				curr+=-DY+DX;
				break;
			case PH_A:
				phase=PH_B;
				DDA=+DX+DY;
				R+=0;
				R2+=0;
				counter=R2;
				curr+=DDA;
				break;
			case PH_B:		
				phase=PH_C;
				DDA=+DY;		
				R+=0;
				R2+=0;
				counter=R;
				curr+=DDA;
				break;
			case PH_C:
				phase=PH_D;
				DDA=-DX+DY;
				R+=0;
				R2+=0;
				counter=R2;
				curr+=DDA;
				break;
			case PH_D:
				phase=PH_E;
				DDA=-DX;				
				R+=0;
				R2+=0;
				counter=R;
				curr+=DDA;
				break;
			case PH_E:
				phase=PH_F;
				DDA=-DX-DY;
				R+=0;
				R2+=0;
				counter=R2;
				curr+=DDA;
				break;
			case PH_F:
				phase=PH_G;
				DDA=-DY;				
				R+=0;
				R2+=0;
				counter=R;
				curr+=DDA;
				break;
			case PH_G:
				phase=PH_H;
				DDA=+DX-DY;
				R+=0;
				R2+=0;
				counter=R2;
				curr+=DDA;
				break;
			case PH_H:
				if ( R<8 )
				{
					phase=PH_I;
					DDA=+DX+DY;
					R+=0;
					R2+=0;
					counter=R2;
					curr+=(R+1)*DX;
				} else
				{
					phase=PH_W;
					DDA=+DX+DY;
					R+=1;
					R2=13-R;
					counter=13-R;
					curr+=(2*R-9)*DX;
				}
				break;
			case PH_I:
				phase=PH_J;
				DDA=-DX+DY;
				R+=0;
				R2+=0;
				counter=R2;
				curr+=(R+2)*DY;
				break;
			case PH_J:
				phase=PH_K;
				DDA=-DX-DY;
				R+=0;
				R2+=0;
				counter=R2;
				curr+=-(R+2)*DX;
				break;
			case PH_K:
				phase=PH_L;
				DDA=+DX-DY;				
				R+=0;
				R2+=0;
				counter=R2;
				curr+=-(R+2)*DY;
				break;
			case PH_L:
				phase=PH_M;
				DDA=+DX;
				R+=1;
				R2+=0;
				counter=R+1;
				curr+=+DX-DY;
				break;

			case PH_M:
				phase=PH_N;
				DDA=+DX+DY;
				R+=0;
				R2+=0;
				counter=R2;
				curr+=DDA;
				break;
			case PH_N:
				phase=PH_O;
				DDA=+DY;
				R+=0;
				R2+=0;
				counter=R+1;
				curr+=DDA;
				break;
			case PH_O:
				phase=PH_P;
				DDA=-DX+DY;
				R+=0;
				R2+=0;
				counter=R2;
				curr+=DDA;
				break;
			case PH_P:
				phase=PH_Q;
				DDA=-DX;
				R+=0;
				R2+=0;
				counter=R+1;
				curr+=DDA;
				break;
			case PH_Q:
				phase=PH_R;
				DDA=-DX-DY;
				R+=0;
				R2+=0;
				counter=R2;
				curr+=DDA;
				break;
			case PH_R:
				phase=PH_S;
				DDA=-DY;
				R+=0;
				R2+=0;
				counter=R+1;
				curr+=DDA;
				break;
			case PH_S:
				phase=PH_T;
				DDA=+DX-DY;				
				R+=0;
				R2+=0;
				counter=R2;
				curr+=DDA;
				break;
			case PH_T:
				phase=PH_A;
				DDA=+DX;				
				R+=1;
				R2+=1;
				counter=R;
				curr+=+DX-DY;
				break;

			case PH_W:
				phase=PH_X;
				DDA=-DX+DY;
				R+=0;
				R2+=0;
				counter=13-R;
				curr+=(2*R-8)*DY;
				break;
			case PH_X:
				phase=PH_Y;
				DDA=-DX-DY;
				R+=0;
				R2+=0;
				counter=13-R;
				curr+=-(2*R-8)*DX;
				break;
			case PH_Y:
				phase=PH_Z;
				DDA=+DX-DY;
				R+=0;
				R2+=0;
				counter=13-R;
				curr+=-(2*R-8)*DY;
				break;
			case PH_Z:
				if ( R<12 )
				{
					phase=PH_W;
					DDA=+DX+DY;
					R+=1;
					R2+=1;
					counter=13-R;
					curr+=(2*R-9)*DX;
				} else 
				{
					phase=PH_END;
				}	
				break;
			NODEFAULT;
			}
		}
	}

	int cumWeight = 0;
	int rez;

	int offScreenRes;
	for ( offScreenRes = 0; tileResList[offScreenRes].freeTiles==0; offScreenRes++ )
	{  }
	if ( offScreenRes > 7 )
		offScreenRes = 0;
	else
	{
		offScreenRes = (highestPossRes + offScreenRes)>>1;
		if ( offScreenRes<3 )
			offScreenRes = 3;
	}

	for ( rez = 0; rez <7; rez++ )
	{
		TileResList* currResList = &tileResList[rez];
		UWord offset = currResList->overResTile;
		while ( offset != NULLTILEOFFSET )
		{
			while ( currResList->freeTiles <= currResList->numNewTiles )
			{

				UWord numReq = 1 + currResList->numNewTiles;
				MakeSpaceInList( currResList, numReq, currResList->offScreen, offScreenRes );
				if ( currResList->freeTiles < numReq )
					break;

			}

			TileElement* cTile = tileCacheGrid+offset;
			if ( currResList->freeTiles <= currResList->numNewTiles )
				break;

#ifndef NDEBUG
			if ( cTile->textHandle == HTEXTNULL )
				INT3;
#endif
			{
				tileResList[cTile->currentRes].freeTiles++;
				currResList->freeTiles--;
				HTEXT newTH;
				g_lpLib3d->AllocateLandscapeTexture( 7-rez, newTH.textureHandle);

#ifndef _NO_TEXTURE_RENDER
				g_lpLib3d->ReduceLandQuality( cTile->textHandle.textureHandle, newTH.textureHandle );
#endif
				g_lpLib3d->FreeLandscapeTexture(cTile->textHandle.textureHandle);					
				cTile->textHandle=newTH;
				cTile->currentRes=rez;

				currResList->overResTile = cTile->nextLink;
				offset = currResList->overResTile;
				cTile->nextLink = NULLTILEOFFSET;
			} 
		}
	}

	for ( rez = 7; rez >= 0; rez-- )
	{
		TileResList* currResList = &tileResList[rez];
		if ( currResList->newTile != NULLTILEOFFSET )
		{
			if ( currResList->freeTiles < currResList->numNewTiles )
			{
				MakeSpaceInList( currResList, currResList->numNewTiles, currResList->offScreen, offScreenRes );

				if ( currResList->freeTiles < currResList->numNewTiles )
				{
					currResList->offScreen = NULLTILEOFFSET;
					allAtReqLevel = false;
					if ( rez > 0 )
					{
						UWord offset = currResList->newTile;
						UWord tmp;
						if ( currResList->freeTiles > 0 )
						{
							for ( int i = currResList->freeTiles; i>0; i-- )
								offset = (tileCacheGrid+offset)->nextLink;
				
							tmp = offset;
							offset = (tileCacheGrid+offset)->nextLink;
							(tileCacheGrid+tmp)->nextLink = NULLTILEOFFSET;
						} else
						{
							currResList->newTile = NULLTILEOFFSET;
						}

						while( offset != NULLTILEOFFSET )
						{
							currResList->numNewTiles--;
							tileResList[rez-1].numNewTiles++;
							tmp = (tileCacheGrid+offset)->nextLink;

							TileResList::add( tileResList[rez-1].newTile, offset );
							offset = tmp;
						}
					} 
				}

			}
		}
		cumWeight += currResList->numNewTiles;
	}
	cumWeight*=NEW_TILE_WEIGHT;

	if ( cumWeight < MAX_WEIGHTED && bgCount > DO_BACKGROUND_CUTOFF )
	{
		
		for ( rez = 7; rez >0; rez-- )
		{
			TileResList* currResList = &tileResList[rez];
			UWord offset = currResList->underResTile;
			while ( offset != NULLTILEOFFSET && cumWeight < MAX_WEIGHTED )
			{
				if ( currResList->freeTiles == currResList->numNewTiles )
				{

					if ( currResList->offScreen != NULLTILEOFFSET )
					{
						TileElement* cTile = tileCacheGrid+currResList->offScreen;
						g_lpLib3d->FreeLandscapeTexture(cTile->textHandle.textureHandle);
						currResList->offScreen = cTile->nextLink;
						cTile->reset();
						currResList->freeTiles++;
					} else
					{
						break;
					}
				}

				TileElement* cTile = tileCacheGrid+offset;
				if ( cTile->textHandle != HTEXTNULL )
				{
					tileResList[cTile->currentRes].freeTiles++;
					g_lpLib3d->FreeLandscapeTexture(cTile->textHandle.textureHandle);					
					cTile->textHandle=HTEXTNULL;
				}
				currResList->underResTile = cTile->nextLink;
				TileResList::add( currResList->newTile, offset );
				offset = currResList->underResTile;
				currResList->numNewTiles++;
				cumWeight+=CHANGED_TILE_WEIGHT;
			}
			if ( offset != NULLTILEOFFSET )
				allAtReqLevel = false;
		}
	}

	if ( cumWeight == 0 && offScreenRes>=0 )
	{
		rez = offScreenRes;
		TileResList* currResList = &tileResList[rez];
		while ( currResList->freeTiles <= currResList->numNewTiles && rez > 0)
		{
			currResList = &tileResList[--rez];
		}
		while( currResList->freeTiles > currResList->numNewTiles && bgList != NULLTILEOFFSET )
		{
			currResList->numNewTiles++;
			TileElement* cTile = (tileCacheGrid+bgList);
			UWord tmp = cTile->nextLink;
			TileResList::add( currResList->newTile, bgList );
			bgList = tmp;
		}
	}

	for ( rez = 0; rez < 8; rez++ )
	{
		TileResList* currResList = &tileResList[rez];
		UWord offset = currResList->newTile;
		while( offset != NULLTILEOFFSET && currResList->freeTiles > 0)
		{
			TileElement* cTile = (tileCacheGrid+offset);
#ifndef NDEBUG
			if ( cTile->textHandle != HTEXTNULL )
				NOP;

#endif
			HTEXT newTH;
			g_lpLib3d->AllocateLandscapeTexture( 7-rez, newTH.textureHandle);
			cTile->textHandle = newTH;

#ifndef _NO_TEXTURE_RENDER
			if (newTH!=HTEXTNULL)
			{
#if BOB_LINUX
				if (bob_pg_wanted())
					bob_pg_set_block(
						int((px+((offset%_wholeAreaSizeMIN)*_blockWidth)+(_blockWidth>>1)) >> Grid_Base::WORLDSPACEMOD),
						int((pz+((offset/_wholeAreaSizeMIN)*_blockWidth)+(_blockWidth>>1)) >> Grid_Base::WORLDSPACEMOD));
#endif
				Three_Dee.pTMake->Render2Surface(newTH, 7-rez ,offset);
			}
#endif
			currResList->freeTiles--;
			cTile->currentRes = rez;
			offset = cTile->nextLink;
		}
	}

#if BOB_LINUX
	{
		static long s_tCall = 0, s_tEvery = -2;
		if (s_tEvery == -2) { const char* e = getenv("BOB_TRACE_TILES"); s_tEvery = e ? atol(e) : -1; }
		long call = s_tCall++;
		if (s_tEvery > 0 && (call % s_tEvery) == 0) {
			int made = 0, waiting = 0;
			char freebuf[128]; int fp = 0;
			for (int r = 0; r < 8; r++) {
				TileResList* rl = &tileResList[r];
				int w = 0;
				for (UWord o = rl->newTile; o != NULLTILEOFFSET && w < 4096; o = (tileCacheGrid+o)->nextLink) w++;
				waiting += w;
				fp += snprintf(freebuf + fp, sizeof(freebuf) - fp, "%s%d", r ? "," : "", (int)rl->freeTiles);
				if (fp >= (int)sizeof(freebuf) - 8) break;
			}
			(void)made;
			int noTex = 0, total = 0;
			const int gsz = _wholeAreaSizeMIN * _wholeAreaSizeMIN;
			for (int t = 0; t < gsz; t++) {
				total++;
				if (tileCacheGrid[t].textHandle == HTEXTNULL) noTex++;
			}
			extern long g_bobLandTexFail[8];
			char failbuf[128]; int qp = 0; long failTot = 0;
			for (int r = 0; r < 8; r++) {
				failTot += g_bobLandTexFail[r];
				qp += snprintf(failbuf + qp, sizeof(failbuf) - qp, "%s%ld", r ? "," : "", g_bobLandTexFail[r]);
				if (qp >= (int)sizeof(failbuf) - 8) break;
			}
			fprintf(stderr, "[tiles] call=%ld stillWaiting=%d noTexture=%d/%d freeTiles/rez=[%s] texAllocFail=%ld [%s]\n",
				call, waiting, noTex, total, freebuf, failTot, failbuf);
			(void)0;
			if (0) fprintf(stderr, "[tiles] call=%ld stillWaiting=%d freeTiles/rez=[%s]\n", call, waiting, freebuf);
			fflush(stderr);
		}
	}
#endif

#ifdef DEBUG_GRID
	for ( i = 0; i< gS; i++ )
		resGrid[i+(2*dGS)] = tileCacheGrid[i].currentRes;

	for ( i = WIDTH*WIDTH; i ; i-- )
	{
		if ( tileCacheGrid[i].textHandle == HTEXTNULL )
		{
			continue;
		}
		for ( int j = WIDTH*WIDTH; j ; j-- )
		{
			if ( i !=j && tileCacheGrid[i].textHandle == tileCacheGrid[j].textHandle )
				NOP;
		}
	}
#endif

	return allAtReqLevel;

}

bool LandScape::FillDataGrid(SLong ox,SLong oz)
{
	Three_Dee.pMigLand->ResetDecompCount();
	SLong ix;
	UByte* pConeData=gridCone;
	DataRecord* dataBlock=pDataBlocks;

	TileElement* cTile = tileCacheGrid;
	
	SLong wholeAreaSize=_wholeAreaSizeMIN;

	int row;
	for (row=0;row<wholeAreaSize;row++)
	{
		ix=ox;
	 	for (int col=0;col<wholeAreaSize;col++)
		{
			if (*pConeData)
			{

				DataRecord& dR=*dataBlock;
#ifdef _ALWAYS_FULL_REZ
				UByte gD=0;
#else
				UByte gD=cTile->meshRes;
#endif
				dR=Three_Dee.pTMake->GetBlock(ix,oz);
				dR=Three_Dee.pMigLand->GetData(ix,oz,gD,(  gD< TILE_REZ_LIMIT_ITEM ),dR);
			}
			else
			{
				DataRecord& dR=*dataBlock;
			 	dR.pData=NULL;
				dR.dataLen=0;
			}
			pConeData++;
			dataBlock++;
			cTile++;
			ix+=_blockWidth;
		}
		oz+=_blockWidth;
	}

	dataBlock=pDataBlocks;
	for (row=wholeAreaSize*wholeAreaSize;row>0;row--)
	{
		DataRecord& dR=*dataBlock;
		if (dR.pData)
		{
			AltPointsHdr *aph=(AltPointsHdr*)dR.pData;
			if (!aph->CheckChecksum())
				return false;
		}
		dataBlock++;
	}
	return true;
}

SLong ibase_x,ibase_z,iscale_factor,itexture;

bool LandScape::UpdateTexturesWRTViewPos()
{
#ifndef	_NOLANDSCAPE_

	SLong gx,gz;
	gx=View_Point->World.X;
	gz=View_Point->World.Z;
	Three_Dee.pMigLand->SetViewpoint(View_Point);
 	Three_Dee.pMigLand->ProcessSeekRequests();
 	Three_Dee.pTMake->ChkUpdate(gx,gz);

	SLong ox,oz;

	ox=(gx&~ULong(_blockWidth-1))-((_halfAreaSizeMIN)*_blockWidth);
	oz=(gz&~ULong(_blockWidth-1))-((_halfAreaSizeMIN)*_blockWidth);

	if (!Three_Dee.pTMake->CheckCache())
	{
		PossibleTeleport();

		return false;
	}

#ifndef _NOTILEMAKE
	ManageHighLandTextures(ox,oz);
#endif

	if (!FillDataGrid(ox,oz))
	{
		PossibleTeleport();
		return false;
	}
#endif
	return true;
}
void LandScape::GeneratePointData()
{
	SLong ox,oz;
	SLong halfAreaSize=_halfAreaSizeMIN;
	ox=(viewer_x&~ULong(_blockWidth-1))-halfAreaSize*_blockWidth;
	oz=(viewer_z&~ULong(_blockWidth-1))-halfAreaSize*_blockWidth;
	View_Point->isLightShaded=TRUE;
	LIGHTFLAG lf;
	
	if (Save_Data.detail_3d[DETAIL3D_GROUNDSHADING])	lf=	LF_LIGHTING;
	else												lf= LF_AMBIENT;
	LightVec& sunPos=Three_Dee.SunLightVector;
	g_lpLib3d->SetLightVector(R3DVALUE(sunPos.ni.i),
								R3DVALUE(sunPos.nj.i),
								R3DVALUE(sunPos.nk.i));
	g_lpLib3d->SetObjectLighting(lf);
	bAnyLandDrawn=FALSE;
	HighDetailTileRender(ox,oz);
	lf=LF_AMBIENT;
	g_lpLib3d->SetObjectLighting(lf); 
	View_Point->isLightShaded=FALSE;
}

inline void LandScape::HorizonTile( const int x, const int z )
{

	SLong ix = x/_blockWidth;
	SLong oz = z/_blockWidth;

	LIGHTFLAG lf = LF_AMBIENT;
	g_lpLib3d->SetObjectLighting( lf );
	const int offsetAmount = 64;
	float imx = ( ix + offsetAmount - gridOffs.hx ) << 1;
	float imz = ( oz + offsetAmount - gridOffs.hz ) << 1;

	Lib3DPoint* corners = g_lpLib3d->BeginFan( HMATERIAL(horizonImg), 4 );	

	Grid_Base* cornerAlt = (Grid_Base*) Grid_Base::gridfiles[Grid_Base::GF_CORNERALT].getdata();

	corners[0].setPosition( 
		x, 
		(cornerAlt->getMod( ix, oz ) << _altitudeShift),
		z );
	corners[0].setIMapCoords( imx, imz );

	corners[1].setPosition( 
		x, 
		(cornerAlt->getMod( ix, oz+1 ) << _altitudeShift),
		z+_blockWidth );
	corners[1].setIMapCoords( imx, imz+2 );

	corners[2].setPosition( 
		x+_blockWidth,
		(cornerAlt->getMod( ix+1, oz+1 ) << _altitudeShift),
		z+_blockWidth );
	corners[2].setIMapCoords( imx+2, imz+2 );

	corners[3].setPosition(
		x+_blockWidth,
		(cornerAlt->getMod( ix+1, oz ) << _altitudeShift),
		z );
	corners[3].setIMapCoords( imx+2, imz );

	g_lpLib3d->EndFan();
	g_lpLib3d->SetObjectLighting( lf );
}
void LandScape::HighDetailTileRender(SLong ox,SLong oz)
{
#if BOB_LINUX
	int dbg_doTrace = getenv("BOB_TRACE_LAND") ? 1 : 0;
	int dbg_cone=0, dbg_tex=0, dbg_draw=0, dbg_total=0;
#endif
	static SLong totTime=0;
	totTime += View_Point->RealDrawFrameTime();

	const UWord seaBase = FIL_SEA1_NUM;
	int framenum = (ULong(totTime/250)%6);
	if ( framenum > 3 )
		framenum = 6-framenum;
	FileNum	seaFile = FileNum(seaBase + framenum );
	LandMapNum seamap=LandMapNum(seaFile);
	ImageMapDescPtr	seaptr = seamap.GetLandMapPtr();

	SWord ddx= SWord( totTime>>6 );							
	ddx&=0xFF;


	const SLong wholeAreaSize=_wholeAreaSizeMIN;

	COORDS3D view;

	UByte* pConeData=gridCone;
	TileElement* currentGridElement = tileCacheGrid;
	DataRecord* dataBlock=pDataBlocks;

	view.Y=-viewer_y;

	raiseFlag = PreCalcRaise( viewer_y, hedgeHeight );
#if BOB_LINUX
	if ( raiseFlag != NORAISE )
	{
		raiseTable& rw = RaiseLookUp[AT_woods];
		if ( bob_scenery_hides_woods() )
			rw.rot0Alt = rw.rot1Alt = rw.rot2Alt = rw.rot3Alt = 0;
		else if ( rw.rot0Alt == 0 && RaiseLookUp[AT_woods+FULLHTOFFSET].rot0Alt != 0 )
			memcpy( &rw.rot0Alt, &RaiseLookUp[AT_woods+FULLHTOFFSET].rot0Alt, sizeof( SLong )*4 );
		const bool hideTowns = bob_scenery_hides_towns() != 0 || bob_sim_towns_flat() != 0;
		static const int townAt[3] = { AT_denseTown, AT_denseCity, AT_sparseCity };
		for ( int k = 0; k < 3; k++ )
		{
			raiseTable& rt = RaiseLookUp[townAt[k]];
			if ( hideTowns )
				rt.rot0Alt = rt.rot1Alt = rt.rot2Alt = rt.rot3Alt = 0;
			else if ( rt.rot0Alt == 0 && RaiseLookUp[townAt[k]+FULLHTOFFSET].rot0Alt != 0 )
				memcpy( &rt.rot0Alt, &RaiseLookUp[townAt[k]+FULLHTOFFSET].rot0Alt, sizeof( SLong )*4 );
		}
	}
#endif

	int x = ox>>Grid_Base::WORLDSPACEMOD;
	int z = oz>>Grid_Base::WORLDSPACEMOD;

	for (int row=0;row<wholeAreaSize;row++,oz+=_blockWidth)
	{
		view.Z=oz;
		SLong ix=ox;

		const  int tmpFudge = 7;
		const int tmpFudge2 = 64*8-8;
		if ( row+z > tmpFudge && row+z < tmpFudge2 )
		{
			for (int col=0;col<wholeAreaSize;col++,ix+=_blockWidth)
			{

				view.X=ix;
#if BOB_LINUX
				dbg_total++;
#endif

				if (*pConeData++)
				{
#if BOB_LINUX
					dbg_cone++;
					if (currentGridElement->textHandle!=HTEXT()) dbg_tex++;
#endif
					const HTEXT nullHandle;

					const int tmpFudge = 7;
					const int tmpFudge2 = 64*8-8;
	
#ifndef _NOTILEMAKE
	#ifndef _NO_TEXTURE_RENDER
					if (currentGridElement->textHandle!=nullHandle && ( col+x > tmpFudge && col+x < tmpFudge2 ))
	#else
					if (false)
	#endif
#else
					if ( true )
#endif
					{
				
#if BOB_LINUX
					dbg_draw++;
#endif
					HiRezTile((UByte*)dataBlock->pData,dataBlock->dataLen,view,*currentGridElement,seaptr,ddx);

					} else 
					{
						HorizonTile( ix, oz );
					}
				}
				currentGridElement++;
				dataBlock++;
			}
		} else
		{
			for (int col=0;col<wholeAreaSize;col++,ix+=_blockWidth)
			{
				if (*pConeData++)
					HorizonTile( ix, oz );
				currentGridElement++;
				dataBlock++;
			}
		}
	}
#if BOB_LINUX
	bob_cliffs_count( -1 );
	if (dbg_doTrace) { static int fr=0; if((fr++%30)==0)
		fprintf(stderr,"[land] tiles total=%d coneVisible=%d textured=%d drawn=%d  tileCacheGrid=%p gridCone=%p\n",
			dbg_total,dbg_cone,dbg_tex,dbg_draw,(void*)tileCacheGrid,(void*)gridCone); }
#endif
}

inline void LandScape::RenderSheep(const UByte* pDS,ULong sheepCount,const COORDS3D& view, const PointDef* inptDefs)
{

	item sheepItem;
	sheepItem.Anim=CloudAnimP;

	while (sheepCount--)
	{
		switch ( *pDS++ )
		{			
			case ITEM_TYPE_SHEEP:
				sheepItem.shape=SHEEP;
				break;
			case ITEM_TYPE_COW:
				sheepItem.shape=COW;
				break;
			case ITEM_TYPE_HAYSTACK:
				sheepItem.shape=HAYSTK;
				break;
			NODEFAULT;
		}

		UWord itemCount = *((UWord*)pDS);
		const COORDS3D* sheepPos = (COORDS3D*)(pDS+2);
		while ( itemCount-- )
		{
			sheepItem.World = *sheepPos;

			Three_Dee.do_object_dummy(&sheepItem,STATIC_OBJECT);
			sheepPos++;
		}
		pDS = (UByte*)sheepPos;
	}

	int treeCount = *pDS++;
	while ( treeCount-- )
	{
		float xT, yT, zT;
		SHAPE.newco[*pDS].getPosition(
			xT, yT, zT
		);

		sheepItem.World.X=view.X+SLong(F2UL_Round( xT ));
		sheepItem.World.Y=SLong(F2UL_Round( yT ));
		sheepItem.World.Z=view.Z+SLong(F2UL_Round( zT ));
		sheepItem.shape=ShapeNum(TREE1+((inptDefs[*pDS].alt+ inptDefs[*pDS].z )&1));

		Three_Dee.do_object_dummy(&sheepItem,STATIC_OBJECT);
		*pDS++;
	}

	sheepItem.Anim = ANIM_NULL;
}

class UByteA
{
	UByte* data;
#ifndef NDEBUG
	int size;
#endif
	public:
	UByteA( const int newSize )
	{
#ifndef NDEBUG
		if ( newSize < 0 )
			INT3;
		size = newSize;
#endif
		data = new UByte[ newSize ];
	}
	UByteA( const int newSize, const UByte startVal )
	{
#ifndef NDEBUG
		if ( newSize < 0 )
			INT3;
		size = newSize;
#endif
		data = new UByte[ newSize ];
		UByte* tmp = data;
		for ( int i = 0; i<newSize; i++ )
			*tmp++ = startVal;
	}

	~UByteA()
	{
		delete[]data;
	}

	UByte& operator[] (const int index) const
	{
#ifndef NDEBUG
		if ( index < 0 )
			INT3;
		if ( index >= size )
			INT3;
#endif
		return data[index];
	}

	operator UByte*() const
	{
		return data;
	}
};

class AltPointIndexer
{
private:
	enum { 
		NUM_POSS_OFFSETS = 14,
		MAX_TILE_POINTS = 256,
		CLIFF_OFFSET = 0,
		NUMBER_OF_NONE_SPLIT = 1,
		SIDE_TEXTURE_HEIGHT = 128,
		NULL_OUTLEVEL=255
	};
	UByteA outLevel;
	UByteA alreadyUsed;
public:
	AltPointIndexer( void )
	:	outLevel(NUM_POSS_OFFSETS*MAX_TILE_POINTS, NULL_OUTLEVEL)
	,	alreadyUsed(MAX_TILE_POINTS, 0 )
	{
	}
	int getPointIndex( const int origPoint, const UByte ptOffset, const float raiseHeight )
	{
		int pos = origPoint + ( MAX_TILE_POINTS * ptOffset );
		if ( outLevel[ pos ] != NULL_OUTLEVEL )
		{
			return origPoint+( outLevel[pos] * MAX_TILE_POINTS );
		} else
		{
#ifndef NDEBUG
#endif
			outLevel[ pos ] = ++alreadyUsed[ origPoint ];

			outLevel[pos]&=3;

			int newPos = origPoint+( outLevel[pos] * MAX_TILE_POINTS );
			SHAPE.newco[ newPos ] = SHAPE.newco[ origPoint ];
			SHAPE.newco[ newPos ].incPosY( raiseHeight );
			if (ptOffset <=NUMBER_OF_NONE_SPLIT)
			{
				SHAPE.newco[ newPos ].setIMapCoords( 0, 0 );
			} else
			{
				int t = ptOffset;
				t-=(NUMBER_OF_NONE_SPLIT+1);
				t&=3;
				t++;
				t*=SIDE_TEXTURE_HEIGHT;
				t>>=2;
				SHAPE.newco[ newPos ].setIMapCoords( 0, SIDE_TEXTURE_HEIGHT-t );
			}
			return newPos;
		}
	}

	int getPosCliffBaseIndex( const int origPoint, const bool* isPointCliff )
	{
		if ( !isPointCliff[origPoint] )
		{
			return origPoint;
		} else
		{
			if ( outLevel[ origPoint ] == 1 )
			{
				return origPoint+( MAX_TILE_POINTS );
			} else
			{
				outLevel[ origPoint ] = ++alreadyUsed[ origPoint ];
				int newPos = origPoint + MAX_TILE_POINTS;
				SHAPE.newco[ newPos ] = SHAPE.newco[ origPoint ];
				SHAPE.newco[ newPos ].setPosY( 0.f );
				return newPos;
			}
		}
	}

	
	int getSeaIndex( const int origPoint, SWord ddx )
	{
		if ( outLevel[ origPoint ] == 1 )
		{
			return origPoint+( MAX_TILE_POINTS );
		} else
		{
			outLevel[ origPoint ] = ++alreadyUsed[ origPoint ];
			int newPos = origPoint + MAX_TILE_POINTS;
			SHAPE.newco[ newPos ] = SHAPE.newco[ origPoint ];
			SHAPE.newco[ newPos ].setIMapCoords1(
					(SHAPE.newco[ newPos ].getIMapX()<<3)+ddx,
					(SHAPE.newco[ newPos ].getIMapY()<<3)
				);
			return newPos;
		}

	}

	int getPosSeaCliffBaseIndex( const int origPoint, const bool* isPointCliff, SWord ddx )
	{
		if ( outLevel[ origPoint ] == 1 )
		{
			return origPoint+( MAX_TILE_POINTS );
		} else
		{
			outLevel[ origPoint ] = ++alreadyUsed[ origPoint ];
			int newPos = origPoint + MAX_TILE_POINTS;
			SHAPE.newco[ newPos ] = SHAPE.newco[ origPoint ];
			SHAPE.newco[ newPos ].setIMapCoords1(
					(SHAPE.newco[ newPos ].getIMapX()<<3)+ddx,
					(SHAPE.newco[ newPos ].getIMapY()<<3)
				);


			if ( isPointCliff[origPoint] )
			{
				SHAPE.newco[ newPos ].setPosY( 0.f );
			}
			return newPos;
		}
	}

	int getCliffBaseIndexNoMake( const int origPoint ) const
	{
		return origPoint+MAX_TILE_POINTS;
	}

	int getPointIndexNoMake( const int origPoint, const UByte ptOffset ) const 
	{
		int pos = origPoint + ( MAX_TILE_POINTS * ptOffset );
		return origPoint+( outLevel[pos] * MAX_TILE_POINTS );
	}
	
};

inline void LandScape::DrawCliffFace( const int& startPoint, const int& endPoint, const AltPointIndexer& pointOffsets )
{

	DoPointStruc *pPoints = SHAPE.newco;
	Lib3DPoint *pRVerts;
	HMATERIAL CliffImg = HMATERIAL(Image_Map.GetImageMapPtr(CLIFFNO));
	float dx = pPoints[startPoint].getPosX() - pPoints[endPoint].getPosX();
	float dz = pPoints[startPoint].getPosZ() - pPoints[endPoint].getPosZ();
	short dist = short ( fastMath.FastSqrt( (dx*dx) + (dz*dz) ) * (1.0/80.0) );
	dist-=dist%CLIFFTWIDTH; 
	dist+=CLIFFTWIDTH;

	pRVerts = g_lpLib3d->BeginPoly(CliffImg,4);

	*pRVerts=pPoints[startPoint];
	pRVerts->setIMapCoords( 0, 0 );

	*(++pRVerts)=pPoints[endPoint];
	pRVerts->setIMapCoords( dist, 0 );

	*(++pRVerts)=pPoints[ pointOffsets.getCliffBaseIndexNoMake( endPoint ) ];
	pRVerts->setIMapCoords( dist, CLIFFTHEIGHT );

	*(++pRVerts)=pPoints[ pointOffsets.getCliffBaseIndexNoMake( startPoint ) ];
	pRVerts->setIMapCoords( 0, CLIFFTHEIGHT );
	
	g_lpLib3d->EndPoly();

}

void LandScape::LoRezTile(UByte* &pDS,ULong& dataLen,COORDS3D& view,const HTEXT& hTexture)
{
#ifdef _NOHIREZ
	return;
#endif
	Lib3DPoint *pRVerts;
	UWord thisMaterial;
	thisMaterial = hTexture.textureHandle;

	UWord flag;

	UByte* pDataStream=pDS;

	pDataStream+=sizeof(AltPointsHdr);
	PointDef* pPointDefs=(PointDef*)pDataStream;
	DoPointStruc* pPoints =SHAPE.newco;
	
	{
		for (int t=0;t<4;t++)
		{
			PointDef& apd=*pPointDefs++;
			DoPointStruc& dp=*pPoints++;

			dp.setPosition(
							((apd.x<<9)+view.X),
							(apd.alt*_altitudeScale),
							(((256-apd.z)<<9)+view.Z)
							);
			dp.setNormal( Three_Dee.normalDataPtr[apd.shadeVal] );
			dp.setIMapCoords( apd.x, apd.z );
		}

		pPoints = SHAPE.newco;

		g_lpLib3d->SetMaterial(thisMaterial);
		pRVerts=g_lpLib3d->BeginFan( 4 );
		pRVerts[0] = pPoints[0];
		pRVerts[1] = pPoints[1];
		pRVerts[2] = pPoints[2];
		pRVerts[3] = pPoints[3];
		g_lpLib3d->EndFan();

		return;
	}

} 

const Float sRaise = 5;
#if BOB_LINUX
extern "C" int bob_pg_hirez_off(void);
#endif
void LandScape::HiRezTile(
						  const UByte* pDS,
						  const ULong dataLen,
						  const COORDS3D& view,
						  const TileElement& gridElement,
						  const ImageMapDescPtr seaptr,
						  SWord seaAnimOffset
						  )
{
#ifdef _NOHIREZ
	return;
#endif
	const bool doSheep = ( gridElement.viewRadius < 2 && gridElement.meshRes < TILE_REZ_LIMIT_ITEM );

#if BOB_LINUX
	ULong flag = (ULong( doSheep)<<3) | (ULong(Save_Data.filtering==3)<<2) | (ULong (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS])<<1) | (ULong (Save_Data.textureQuality==4 && !bob_pg_hirez_off()) );
#else
	ULong flag = (ULong( doSheep)<<3) | (ULong(Save_Data.filtering==3)<<2) | (ULong (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS])<<1) | (ULong (Save_Data.textureQuality==4) );
#endif
	switch ( flag )
	{
	case 0:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			false, false, false,
			seaptr,seaAnimOffset, false );
		break;
	case 1:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			false, false, true,
			seaptr,seaAnimOffset, false );
		break;
	case 2:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			false, true, false,
			seaptr,seaAnimOffset, false );
		break;
	case 3:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			false, true, true,
			seaptr,seaAnimOffset, false );
		break;
	case 4:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			true, false, false,
			seaptr,seaAnimOffset, false );
		break;
	case 5:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			true, false, true,
			seaptr,seaAnimOffset, false );
		break;
	case 6:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			true, true, false,
			seaptr,seaAnimOffset, false );
		break;
	case 7:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			true, true, true,
			seaptr,seaAnimOffset, false );
		break;
	case 8:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			false, false, false,
			seaptr,seaAnimOffset, true );
		break;
	case 9:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			false, false, true,
			seaptr,seaAnimOffset, true );
		break;
	case 10:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			false, true, false,
			seaptr,seaAnimOffset, true );
		break;
	case 11:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			false, true, true,
			seaptr,seaAnimOffset, true );
		break;
	case 12:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			true, false, false,
			seaptr,seaAnimOffset, true );
		break;
	case 13:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			true, false, true,
			seaptr,seaAnimOffset, true );
		break;
	case 14:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			true, true, false,
			seaptr,seaAnimOffset, true );
		break;
	case 15:
		_HiRezTile( pDS, dataLen, view, gridElement.textHandle, 
			true, true, true,
			seaptr,seaAnimOffset, true );
		break;
		NODEFAULT;
	}

}

#if BOB_LINUX
#include "../compat/bob_cliffs.h"
static void BobCliffTile( CLib3D* g_lpLib3d, const COORDS3D& view, UWord thisMaterial, LIGHTFLAG& lf, double eyeDist )
{
	const float* T = NULL;
	const int lod = eyeDist < 150000.0 ? 0 : eyeDist < 400000.0 ? 1 : eyeDist < 1000000.0 ? 2 : 3;
	const int n = bob_cliffs_block_tris( int( view.X >> 17 ), int( view.Z >> 17 ), lod, &T );
	if ( n <= 0 )
		return;
	static ImageMapDesc* chalk = NULL;
	if ( !chalk )
	{
		chalk = ImageMap_Desc::init( CLIFF_IMG_W, CLIFF_IMG_H );
		chalk->palette = new UByte[ 3*256 ];
		bob_cliffs_chalk_image( chalk->body, chalk->palette );
	}
	{
		extern unsigned g_bob_land_session;
		static unsigned chalkSession = 0;
		static const int old = getenv( "BOB_REPLAYROADS_OLD" ) && *getenv( "BOB_REPLAYROADS_OLD" ) != '0';
		if ( chalkSession != g_bob_land_session && !old )
			chalk->hTextureMap = 0;
		chalkSession = g_bob_land_session;
	}
	DoPointStruc d = SHAPE.newco[ 0 ];
	for ( int pass = 0; pass < 2; pass++ )
	{
		if ( pass == 0 )
			g_lpLib3d->SetMaterial( thisMaterial );
		else
		{
			LIGHTFLAG lit = LF_LIGHTING;
			g_lpLib3d->SetObjectLighting( lit );
			g_lpLib3d->SetMaterial( HMATERIAL( chalk ) );
		}
		for ( int k = 0; k < n; k++ )
		{
			const float* t = T + k * CLIFF_TRI_FLOATS;
			if ( int( t[0] ) != pass )
				continue;
			const float* u = ( k + 1 < n ) ? t + CLIFF_TRI_FLOATS : NULL;
			const bool quad = u && int( u[0] ) == pass && !memcmp( u + 1, t + 1, 8 * sizeof( float ) ) && !memcmp( u + 9, t + 17, 8 * sizeof( float ) );
			Lib3DPoint* pR = g_lpLib3d->BeginPoly( quad ? 4 : 3 );
			for ( int q = 0; q < ( quad ? 4 : 3 ); q++ )
			{
				const float* v = q < 3 ? t + 1 + q * 8 : u + 17;
				d.setPosition( v[0], v[1], v[2] );
				d.setNormal( v[3], v[4], v[5] );
				d.setIMapCoords( SWord( v[6] ), SWord( v[7] ) );
				*pR++ = d;
			}
			g_lpLib3d->EndPoly();
			if ( quad )
				k++;
		}
	}
	g_lpLib3d->SetObjectLighting( lf );
	g_lpLib3d->SetMaterial( thisMaterial );
	bob_cliffs_count( n );
}
static bool BobCliffEndHidden( long x, long z, float y )
{
	long m;
	if ( bob_cliffs_height_cm( x, z, &m ) )
		return m >= long( y ) - 200;
	return bob_cliffs_face_near( x, z, 4000 ) != 0;
}
static bool BobCliffHidesGameCliff( const COORDS3D& view, const DoPointStruc& a, const DoPointStruc& b )
{
	if ( !bob_cliffs_block_has( int( view.X >> 17 ), int( view.Z >> 17 ) ) )
		return false;
	return BobCliffEndHidden( long( view.X ) + long( a.getPosX() ), long( view.Z ) + long( a.getPosZ() ), a.getPosY() ) &&
	       BobCliffEndHidden( long( view.X ) + long( b.getPosX() ), long( view.Z ) + long( b.getPosZ() ), b.getPosY() );
}
#endif

inline void LandScape::_HiRezTile(
								  const UByte* pDS,
								  const ULong dataLen,
								  const COORDS3D& view,
								  const HTEXT& hTexture,
								  const bool doDither,
								  const bool doRaises,
								  const bool doHirez,
								  const ImageMapDescPtr seaptr,
								  const SWord seaAnimOffset,
								  const bool doItems)
{
#ifdef _NO_TEXTURE_RENDER
	g_lpLib3d->SetMaterial( 12, Three_Dee.pTMake->GetImageFromArea(9) );
#endif
	LIGHTFLAG lf = LF_AMBIENT;

	Lib3DPoint *pRVerts;
	UWord thisMaterial;
	thisMaterial = hTexture.textureHandle;

	const UByte* pDataStream=pDS;

	AltPointsHdr& aph=*(AltPointsHdr*)pDataStream;
	int	vertexCount=aph.vertexCount;
	pDataStream+=sizeof(AltPointsHdr);
	PointDef* pPointDefs=(PointDef*)pDataStream;
	DoPointStruc* pPoints =SHAPE.newco;
	
	PointDef* inptDefs = pPointDefs;

#ifndef _TILE_POSITIONS_IN_MATRIX
	for (int t=0;t<vertexCount;t++)
	{
		PointDef& apd=*pPointDefs++;
		DoPointStruc& dp=*pPoints++;

		dp.setPosition(
						((apd.x<<9)+view.X),
						(apd.alt*_altitudeScale),
						(((256-apd.z)<<9)+view.Z)
						);
		dp.setNormal( Three_Dee.normalDataPtr[apd.shadeVal] );
		dp.setIMapCoords( apd.x, apd.z );
		if ( doDither )
		{
			dp.setIMapCoords1( apd.x<<5, apd.z<<5 );
		}
	}
#else
	g_lpLib3d->PushMatrix( MATRIX_OBJECT );
	g_lpLib3d->LoadIdentity( MATRIX_OBJECT );

	D3DVECTOR viewMods;
	viewMods.x=D3DVALUE(view.X-viewer_x);
	viewMods.y=D3DVALUE(-viewer_y);
	viewMods.z=D3DVALUE(view.Z-viewer_z);
	g_lpLib3d->Translate( MATRIX_OBJECT, viewMods );

	for (int t=0;t<vertexCount;t++)
	{
		PointDef& apd=*pPointDefs++;
		DoPointStruc& dp=*pPoints++;

		dp.setPosition(
						((apd.x<<9)),
						(apd.alt*_altitudeScale),
						(((256-apd.z)<<9))
						);
		dp.setNormal( Three_Dee.normalDataPtr[apd.shadeVal] );
		dp.setIMapCoords( apd.x, apd.z );
		if ( doDither )
		{
			dp.setIMapCoords1( apd.x<<5, apd.z<<5 );
		}
	}
#endif
	pPoints = SHAPE.newco;

	pDataStream=(UByte*)pPointDefs;

	DrawDataHdr& ddh=*(DrawDataHdr*)pDataStream;
	pDataStream+=sizeof(ddh);
 
	int	polyCount=ddh.noOfPolys;
	int lineCount=ddh.noOfLines; 

	AltPointIndexer pointOffsets;

	const UByte* isPointCliff = pDS+ddh.cliffOffset;
	const UByte* saveDS=pDataStream;


	if ( !doRaises || raiseFlag == NORAISE )
	{
		if ( !doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
			g_lpLib3d->SetMaterial(thisMaterial);
#else
			g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)) ) );
#endif

		if ( *isPointCliff++ )
		{
			while (polyCount--)
			{
				UByte at=*pDataStream++;
				int fanCount=*pDataStream++;

				if ( IsCliffBottom( at ) )
				{
					if ((at&AT_MASK)!=AT_sea)
					{
						if ( doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
							g_lpLib3d->SetMaterial(thisMaterial, GetDitherTexture( at ) );
#else
							g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), GetDitherTexture( at ) ) );
#endif

						while(fanCount--)
						{
							int triCount=(*pDataStream++)+2;
							pRVerts = g_lpLib3d->BeginFan(triCount);
							while (triCount--)
							{
								*pRVerts++=pPoints[ pointOffsets.getPosCliffBaseIndex(*pDataStream++, (bool*)isPointCliff)];
							}
							g_lpLib3d->EndFan();		
						}
					} else
					{
#ifndef _RENDER_SIMPLE_TEXTURE
						g_lpLib3d->SetMaterial(thisMaterial, seaptr );
#else
						g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), seaptr ) );
#endif

						while(fanCount--)
						{
							int triCount=(*pDataStream++)+2;
							pRVerts = g_lpLib3d->BeginFan(triCount);
							while (triCount--)
							{
								*pRVerts++=pPoints[ pointOffsets.getPosSeaCliffBaseIndex(*pDataStream++, (bool*)isPointCliff, seaAnimOffset ) ];
							}
							g_lpLib3d->EndFan();		
						}
						if ( !doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
							g_lpLib3d->SetMaterial(thisMaterial );
#else
							g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)) ) );
#endif
					}
				} else
				{
					if ( !doHirez || !IsHirez( at ) )
					{
						if ( doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
							g_lpLib3d->SetMaterial(thisMaterial, GetDitherTexture( at ) );
#else
							g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), GetDitherTexture( at ) ) );
#endif

						while(fanCount--)
						{
							int triCount=(*pDataStream++);
							pRVerts = g_lpLib3d->BeginFan(triCount+2);
							*pRVerts++=pPoints[*pDataStream++];
							*pRVerts++=pPoints[*pDataStream++];

							while (triCount--)
							{
								*pRVerts++=pPoints[*pDataStream++];
							}
							g_lpLib3d->EndFan();
						}
					} else
					{
						while(fanCount--)
						{
							int triCount=(*pDataStream++)+2;
							pDataStream+=triCount;
						}		
					}
				}
			}
		} else
		{
			while (polyCount--)
			{
				UByte at=*pDataStream++;
				int fanCount=*pDataStream++;

				if ( !doHirez || !IsHirez( at ) )
				{
					if ((at&AT_MASK)!=AT_sea)
					{
						if ( doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
							g_lpLib3d->SetMaterial(thisMaterial, GetDitherTexture( at ) );
#else
							g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), GetDitherTexture( at ) ) );
#endif

						while(fanCount--)
						{
							int triCount=(*pDataStream++);
							pRVerts = g_lpLib3d->BeginFan(triCount+2);
							*pRVerts++=pPoints[*pDataStream++];
							*pRVerts++=pPoints[*pDataStream++];

							while (triCount--)
							{
								*pRVerts++=pPoints[*pDataStream++];
							}
							g_lpLib3d->EndFan();


						}
					} else
					{
#ifndef _RENDER_SIMPLE_TEXTURE
						g_lpLib3d->SetMaterial(thisMaterial, seaptr );
#else
						g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), seaptr ) );
#endif

						while(fanCount--)
						{
							int triCount=(*pDataStream++)+2;
							pRVerts = g_lpLib3d->BeginFan(triCount);
							while (triCount--)
							{
								*pRVerts++=pPoints[ pointOffsets.getSeaIndex(*pDataStream++, seaAnimOffset ) ];
							}
							g_lpLib3d->EndFan();		

						}
						if ( !doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
							g_lpLib3d->SetMaterial(thisMaterial);
#else
							g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)) ) );
#endif
					}
				} else 
				{
					while(fanCount--)
					{
						int triCount=(*pDataStream++)+2;
						pDataStream+=triCount;
					}
				}
			}
		}

		if ( doHirez )
		{
			polyCount=ddh.noOfPolys;
			pDataStream=saveDS;
			while (polyCount--)
			{
				UByte at=*pDataStream++;
				int fanCount=*pDataStream++;

				if ( !IsHirez( at ) )
				{
					while(fanCount--)
					{
						int triCount=(*pDataStream++)+2;
						pDataStream+=triCount;
					}		
				} else 
				{
					HMATERIAL sM(Three_Dee.pTMake->GetImageFromArea(at));
					sM.isMasked = MSK_NONE;
					while(fanCount--)
					{

						int triCount=(*pDataStream++)+2;
						pRVerts = g_lpLib3d->BeginFan( sM, triCount);

						while (triCount--)
						{
							*pRVerts=pPoints[ *pDataStream ];
							pRVerts->setIMapCoords(
								SWord(inptDefs[ *pDataStream ].x)<<1,
								SWord(inptDefs[ *pDataStream ].z)<<1
								);
							pRVerts++;
							*pDataStream++;
						}
						g_lpLib3d->EndFan();
					}
				}
			}
		}

	} else
	{

		if ( doItems )
			RenderSheep( (pDS+ddh.sheepOffset), ddh.noOfSheep, view, inptDefs );

		if ( !doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
			g_lpLib3d->SetMaterial(thisMaterial);
#else
			g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)) ) );
#endif

		if ( *isPointCliff++ )
		{
			while (polyCount--)
			{
				UByte at=*pDataStream++;
				int fanCount=*pDataStream++;

				Float raiseHeight = Float(GetRaiseHeight(at));
				if ( raiseHeight <= sRaise ) 
				{
					if ( IsCliffBottom( at ) )
					{
						if ((at&AT_MASK)!=AT_sea)
						{
							if ( doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
								g_lpLib3d->SetMaterial(thisMaterial, GetDitherTexture( at ));
#else
								g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), GetDitherTexture( at ) ) );
#endif

							while(fanCount--)
							{
								int triCount=(*pDataStream++)+2;
								pRVerts = g_lpLib3d->BeginFan(triCount);
								while (triCount--)
								{
									*pRVerts++=pPoints[ pointOffsets.getPosCliffBaseIndex(*pDataStream++, (bool*)isPointCliff)];
								}
								g_lpLib3d->EndFan();		
							}
						} else
						{
#ifndef _RENDER_SIMPLE_TEXTURE
							g_lpLib3d->SetMaterial(thisMaterial, seaptr);
#else
							g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), seaptr ) );
#endif
							
							while(fanCount--)
							{
								int triCount=(*pDataStream++)+2;
								pRVerts = g_lpLib3d->BeginFan(triCount);
								while (triCount--)
								{
									*pRVerts++=pPoints[ pointOffsets.getPosSeaCliffBaseIndex(*pDataStream++, (bool*)isPointCliff, seaAnimOffset ) ];
								}
								g_lpLib3d->EndFan();		
							}
							if ( !doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
								g_lpLib3d->SetMaterial(thisMaterial);
#else
								g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)) ) );
#endif

						}
					} else
					{
						if ( !doHirez || !IsHirez( at ) )
						{
							if ( doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
								g_lpLib3d->SetMaterial(thisMaterial, GetDitherTexture( at ));
#else
								g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), GetDitherTexture( at ) ) );
#endif

							while(fanCount--)
							{
								int triCount=(*pDataStream++);
								pRVerts = g_lpLib3d->BeginFan(triCount+2);
								*pRVerts++=pPoints[*pDataStream++];
								*pRVerts++=pPoints[*pDataStream++];

								while (triCount--)
								{
									*pRVerts++=pPoints[*pDataStream++];
								}
								g_lpLib3d->EndFan();
							}
						} else
						{
							while(fanCount--)
							{
								int triCount=(*pDataStream++)+2;
								pDataStream+=triCount;
							}		
						}
					}
				} else 
				{
					while(fanCount--)
					{
						int triCount=(*pDataStream++)+2;
						pDataStream+=triCount;
					}		
				}
			}

		}  else
		{
			while (polyCount--)
			{
				UByte at=*pDataStream++;
				int fanCount=*pDataStream++;

				Float raiseHeight = Float(GetRaiseHeight(at));
				if ( raiseHeight <= sRaise ) 
				{
					if ( !doHirez || !IsHirez( at ) )
					{
						if ((at&AT_MASK)!=AT_sea)
						{
							if ( doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
								g_lpLib3d->SetMaterial(thisMaterial, GetDitherTexture( at ));
#else
								g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), GetDitherTexture( at ) ) );
#endif


							while(fanCount--)
							{
								int triCount=(*pDataStream++);
								pRVerts = g_lpLib3d->BeginFan(triCount+2);
								*pRVerts++=pPoints[*pDataStream++];
								*pRVerts++=pPoints[*pDataStream++];

								while (triCount--)
								{
									*pRVerts++=pPoints[*pDataStream++];
								}
								g_lpLib3d->EndFan();


							}
						} else
						{
#ifndef _RENDER_SIMPLE_TEXTURE
							g_lpLib3d->SetMaterial(thisMaterial, seaptr);
#else
							g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), seaptr ) );
#endif
							while(fanCount--)
							{
								int triCount=(*pDataStream++)+2;
								pRVerts = g_lpLib3d->BeginFan(triCount);
								while (triCount--)
								{
									*pRVerts++=pPoints[ pointOffsets.getSeaIndex(*pDataStream++, seaAnimOffset ) ];
								}
								g_lpLib3d->EndFan();		

							}
							if ( !doDither )
#ifndef _RENDER_SIMPLE_TEXTURE
								g_lpLib3d->SetMaterial(thisMaterial);
#else
								g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)) ) );
#endif
						}
					} else 
					{
						while(fanCount--)
						{
							int triCount=(*pDataStream++)+2;
							pDataStream+=triCount;
						}
					}
				} else 
				{
					while(fanCount--)
					{
						int triCount=(*pDataStream++)+2;
						pDataStream+=triCount;
					}		
				}
			}
		}

		g_lpLib3d->SetObjectLighting( lf );
		pDataStream=pDS+ddh.edgeOffset; 
		UByte rows=*pDataStream++;
		while (rows--)
		{
			UByte sideType=*pDataStream++;
#ifndef NDEBUG
					if ( sideType >= NUM_SIDE_TYPES )
						INT3;
#endif
			UByte lineC=*pDataStream++;
			UByte topAt = SideLookUp[sideType].higherAT;
			UByte botAt = SideLookUp[sideType].lowerAT;
			Float topHt = Float(GetRaiseHeight(topAt));

			if ( topHt > sRaise )
			{	
				float botHt;
				int botOffset;
				int topOffset = GetRaisePtOffset( topAt );
				if ( IsRaised( botAt ) )
				{
					GetRaiseInfo( botAt, botOffset );
					botHt = float( GetRaiseInfo( botAt, botOffset ) );
				}

				HMATERIAL sideIm( Image_Map.GetImageMapPtr( GetSideImage( topAt ) ) );
				sideIm.isMasked = MSK_NONE;
				short lastTileCoord = 0;

				DoPointStruc* bStartPtr;
				DoPointStruc* bEndPtr;
				DoPointStruc* tStartPtr;
				DoPointStruc* tEndPtr;
				
				UByte startP,endP;
				startP=endP=PT_NULL;
				while (lineC--)
				{
					startP=*pDataStream++;
#ifndef NDEBUG
					if ( startP >= vertexCount )
						INT3;
#endif

					endP=*pDataStream++;

					if ( IsRaised( botAt ) )
					{
						bStartPtr	= &pPoints[ pointOffsets.getPointIndex( startP, botOffset, botHt ) ]; 
						bEndPtr		= &pPoints[ pointOffsets.getPointIndex( endP, botOffset, botHt ) ]; 
					} else
					{
						bStartPtr	=	&pPoints[ startP ];
						bStartPtr->setIMapCoords( 0, 128 );
						bEndPtr		=	&pPoints[ endP ];
						bEndPtr->setIMapCoords( 0, 128 );
					}

					tStartPtr	= &pPoints[ pointOffsets.getPointIndex( startP, topOffset, topHt ) ]; 
					tEndPtr		= &pPoints[ pointOffsets.getPointIndex( endP, topOffset, topHt ) ]; 

					float dx = bStartPtr->getPosX() - bEndPtr->getPosX();
					float dz = bStartPtr->getPosZ() - bEndPtr->getPosZ();
					float dist = fastMath.FastSqrt( (dx*dx) + (dz*dz) );

					bEndPtr->setIMapCoords( lastTileCoord, bEndPtr->getIMapY() );
					tEndPtr->setIMapCoords( lastTileCoord, tEndPtr->getIMapY() );

					lastTileCoord +=short( dist*(1.0/40.0) );
					bStartPtr->setIMapCoords( lastTileCoord, bStartPtr->getIMapY() );
					tStartPtr->setIMapCoords( lastTileCoord, tStartPtr->getIMapY() );

					pRVerts = g_lpLib3d->BeginPoly(sideIm,4);
					*pRVerts++ = *tEndPtr;
					*pRVerts++ = *tStartPtr;
					*pRVerts++ = *bStartPtr;
					*pRVerts++ = *bEndPtr;
					g_lpLib3d->EndPoly();
				}
			} else
			{
				pDataStream+=(lineC<<1);
			}
		}

		g_lpLib3d->SetObjectLighting( lf );

		g_lpLib3d->DecGlobal( TOGGLE_TEXTURE_ZBIAS );
		polyCount=ddh.noOfPolys;
		pDataStream=saveDS;
		while (polyCount--)
		{
			UByte at=*pDataStream++;
			int fanCount=*pDataStream++;

			Float raiseHeight = Float(GetRaiseHeight(at));
			if ( raiseHeight <= sRaise ) 
			{
				if ( !doHirez || !IsHirez( at ) )
				{
					while(fanCount--)
					{
						int triCount=(*pDataStream++)+2;
						pDataStream+=triCount;
					}		
				} else 
				{
					HMATERIAL sM(Three_Dee.pTMake->GetImageFromArea(at));
					sM.isMasked = MSK_NONE;
					while(fanCount--)
					{

						int triCount=(*pDataStream++)+2;
						pRVerts = g_lpLib3d->BeginFan( sM, triCount);

						while (triCount--)
						{
							*pRVerts=pPoints[ *pDataStream ];
							pRVerts->setIMapCoords(
								SWord(inptDefs[ *pDataStream ].x)<<1,
								SWord(inptDefs[ *pDataStream ].z)<<1
								);
							pRVerts++;
							*pDataStream++;
						}
						g_lpLib3d->EndFan();
					}
				}
			} else
			{											
				int raiseOffset = GetRaisePtOffset( at ); 
				if ( !doHirez || !IsHirez( at ) )
				{
					if ( doDither )
					{
#ifndef _RENDER_SIMPLE_TEXTURE
						g_lpLib3d->SetMaterial(thisMaterial, GetDitherTexture( at ));
#else
						g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)), GetDitherTexture( at ) ) );
#endif
					} else
					{
#ifndef _RENDER_SIMPLE_TEXTURE
						g_lpLib3d->SetMaterial(thisMaterial);
#else
						g_lpLib3d->SetMaterial(HMATERIAL( (Three_Dee.pTMake->GetImageFromArea(12)) ) );
#endif
					}

					while(fanCount--)
					{
						int triCount=(*pDataStream++)+2;
						pRVerts = g_lpLib3d->BeginFan(triCount);

						while (triCount--)
						{
							*pRVerts=pPoints[ pointOffsets.getPointIndex( *pDataStream, raiseOffset, raiseHeight ) ];
							pRVerts->setIMapCoords(
								inptDefs[ *pDataStream ].x,
								inptDefs[ *pDataStream ].z
								);
							if ( doDither )
								pRVerts->setIMapCoords1( pRVerts->getIMapX()<<6, pRVerts->getIMapY()<<6 );
							pRVerts++;
							*pDataStream++;
						}
						g_lpLib3d->EndFan();
					}

				} else 
				{
					HMATERIAL sM(Three_Dee.pTMake->GetImageFromArea(at));
					sM.isMasked = MSK_NONE;

					while(fanCount--)
					{
						int triCount=(*pDataStream++)+2;

						pRVerts = g_lpLib3d->BeginFan( sM, triCount);

						while (triCount--)
						{
							*pRVerts=pPoints[ pointOffsets.getPointIndex( *pDataStream, raiseOffset, raiseHeight ) ];
							pRVerts->setIMapCoords(
								SWord(inptDefs[ *pDataStream ].x)<<1,
								SWord(inptDefs[ *pDataStream ].z)<<1
								);
							pRVerts++;
							*pDataStream++;
						}
						g_lpLib3d->EndFan();


					}
				}
			}
		}
		g_lpLib3d->IncGlobal( TOGGLE_TEXTURE_ZBIAS );
	}

	lf = LF_AMBIENT;
	g_lpLib3d->SetObjectLighting( lf );

	if ( doRaises && hedgeHeight > sRaise )
	{

		pDataStream = pDS+ddh.lineOffset;
		Float ddy;
		ddy=hedgeHeight;		
		lineCount=ddh.noOfLines; 
		short lastTileCoord = 0;

		while ( lineCount-- )
		{
			UByte rt =*pDataStream++;
			int secCount = (*pDataStream++)-1;
			switch( rt )
			{
			case RT_HedgerowThick: case RT_HedgerowThin:
#if BOB_LINUX
				if (bob_pg_no_hedges())
				{
					pDataStream+=(++secCount);
					break;
				}
#endif
				{
					g_lpLib3d->DecGlobal( TOGGLE_TEXTURE_ZBIAS );

					DoPointStruc bottom[2];
					DoPointStruc top[2];
					DoPointStruc* bStartPtr = &bottom[0];
					DoPointStruc* bEndPtr = &bottom[1];
					DoPointStruc* tStartPtr = &top[0];
					DoPointStruc* tEndPtr = &top[1];
					
					UByte startP,endP;
					endP = *pDataStream++;

					*tEndPtr = pPoints[endP];
					tEndPtr->incPosY( ddy );
					*bEndPtr = pPoints[endP];

					while (secCount--)
					{
						DoPointStruc *t = bStartPtr;
						bStartPtr = bEndPtr;
						bEndPtr = t;
						t = tStartPtr;
						tStartPtr = tEndPtr;
						tEndPtr = t;

						endP=*pDataStream++;
						*tEndPtr = pPoints[endP];
						tEndPtr->incPosY( ddy );

						*bEndPtr = pPoints[endP];

						float dx = bStartPtr->getPosX() - bEndPtr->getPosX();
						float dz = bStartPtr->getPosZ() - bEndPtr->getPosZ();
						float dist = fastMath.FastSqrt( (dx*dx) + (dz*dz) );

						bEndPtr->setIMapCoords( lastTileCoord, 129 );
						tEndPtr->setIMapCoords( lastTileCoord, 1 );

						lastTileCoord +=short( dist*(1.0/48.0) );

						bStartPtr->setIMapCoords( lastTileCoord, 129 );
						tStartPtr->setIMapCoords( lastTileCoord, 1 );

						pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(TREELINENO)),4);
						*pRVerts++ = *tEndPtr;
						*pRVerts++ = *tStartPtr;
						*pRVerts++ = *bStartPtr;
						*pRVerts++ = *bEndPtr;
						g_lpLib3d->EndPoly();

						pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(TREELINENO)),4);
						*pRVerts++ = *tStartPtr;
						*pRVerts++ = *tEndPtr;
						*pRVerts++ = *bEndPtr;
						*pRVerts++ = *bStartPtr;
						g_lpLib3d->EndPoly();

					}

					g_lpLib3d->IncGlobal( TOGGLE_TEXTURE_ZBIAS );

				} 
				break;
				case RT_Cliff:
				{
					int startP,endP;
					endP = *pDataStream++;

					while (secCount--)
					{
						startP=endP;
						endP=*pDataStream++;

							DrawCliffFace( startP, endP, pointOffsets );
#ifdef _DOUBLE_SIDED_CLIFFS_
						DrawCliffFace( endP, startP, pointOffsets );
#endif
					}
				}
				break;
				case RT_CliffRot:
				{
					int startP,endP;
					endP = *pDataStream++;

					while (secCount--)
					{
						startP=endP;
						endP=*pDataStream++;

#ifdef _DOUBLE_SIDED_CLIFFS_
							DrawCliffFace( startP, endP, pointOffsets );
#endif
						DrawCliffFace( endP, startP, pointOffsets );
				}
				}
				break;
				default:
				{
					pDataStream+=(++secCount);
				}
				break;
			}
		}
	} else 
	{
		pDataStream = pDS+ddh.lineOffset;
		lineCount=ddh.noOfLines; 

		while ( lineCount-- )
		{
			UByte rt =*pDataStream++;
			int secCount = (*pDataStream++)-1;
			switch( rt )
			{
				case RT_Cliff:
				{
					int startP,endP;
					endP = *pDataStream++;

					while (secCount--)
					{
						startP=endP;
						endP=*pDataStream++;
#if BOB_LINUX
						if ( BobCliffHidesGameCliff( view, pPoints[ startP ], pPoints[ endP ] ) )
							continue;
#endif

							DrawCliffFace( startP, endP, pointOffsets );
#ifdef _DOUBLE_SIDED_CLIFFS_
							DrawCliffFace( endP, startP, pointOffsets );
#endif
					}
				}
				break;
				case RT_CliffRot:
				{
					int startP,endP;
					endP = *pDataStream++;

					while (secCount--)
					{
						startP=endP;
						endP=*pDataStream++;
#if BOB_LINUX
						if ( BobCliffHidesGameCliff( view, pPoints[ startP ], pPoints[ endP ] ) )
							continue;
#endif

#ifdef _DOUBLE_SIDED_CLIFFS_
							DrawCliffFace( startP, endP, pointOffsets );
#endif
							DrawCliffFace( endP, startP, pointOffsets );

					}
				}
				break;
				default:
				{
					pDataStream+=(++secCount);
				}
				break;
			}
		}
	}

#if BOB_LINUX
	BobCliffTile( g_lpLib3d, view, thisMaterial, lf, sqrt( double( view.X + 65536 - viewer_x ) * double( view.X + 65536 - viewer_x ) + double( view.Z + 65536 - viewer_z ) * double( view.Z + 65536 - viewer_z ) ) );
#endif
	g_lpLib3d->SetObjectLighting( lf );

#ifdef _TILE_POSITIONS_IN_MATRIX
	g_lpLib3d->PopMatrix( MATRIX_OBJECT );
#endif
}

SLong LandScape::GetCloudLevel(COORDS3D& world)
{
	return _cloudLayerHeight;
}
SLong LandScape::GetGroundLevel(ItemBasePtr src,UByte* pAreaType,bool fReallyGetData)
{
	return(GetGroundLevel(src->World,pAreaType,fReallyGetData));
}

SLong LandScape::GetGroundLevel(COORDS3D& world,UByte* pAreaType,bool fReallyGetData)
{
	return _Collide.GroundAltitude(world,pAreaType,fReallyGetData);
}

LandScape::LandScape()
{
	{
		hedgeHeight = HEDGE_HEIGHT;
		for ( int i=0; i<FULLHTOFFSET; i++ )
			RaiseLookUp[i]=RaiseLookUp[i+FULLHTOFFSET];	
	}

	SideLookUp = new raiseSide[NUM_SIDE_TYPES+1];
	int t = 0;
	for ( UByte i = 0; i < 32*4; i++ )
	{
		for ( UByte j = 0; j < 32*4; j++ )
		{
			if ( GetUnscaledRaiseHt(i) < GetUnscaledRaiseHt(j) )
			{
				SideLookUp[t].lowerAT=i;
				SideLookUp[t].higherAT=j;
				int k;
				for ( k = 0; k< t; k++ )
					if ( SideLookUp[k] == SideLookUp[t] )
						break;
				if ( k == t )
					t++;
			}
		}
	}
	if ( t != NUM_SIDE_TYPES )
		INT3;
	
const LandMapNum coastMap(FIL_ROUTE2_NUM,DIR_LANDMAP2);
const LandMapNum woodMap(FIL_ROUTE1_NUM,DIR_LANDMAP2);
const LandMapNum lakeMap(FIL_ROUTE2_NUM,DIR_LANDMAP2);
const LandMapNum riverMap(FIL_ROUTE3_NUM,DIR_LANDMAP2);
const LandMapNum railMap(FIL_ROUTE1_NUM,DIR_LANDMAP2);
const LandMapNum roadMap(FIL_ROUTE1_NUM,DIR_LANDMAP2);

const LandMapNum coastMsk(FIL_ROUTE2_NUM,DIR_LANDMAP2);
const LandMapNum woodMsk(FIL_ROUTE1_NUM,DIR_LANDMAP2);
const LandMapNum lakeMsk(FIL_ROUTE2_NUM,DIR_LANDMAP2);
const LandMapNum riverMsk(FIL_ROUTE3_NUM,DIR_LANDMAP2);
const LandMapNum railMsk(FIL_ROUTE1_NUM,DIR_LANDMAP2);
const LandMapNum roadMsk(FIL_ROUTE1_NUM,DIR_LANDMAP2);

const RouteData coastRoute(_coast,1000,2000,ARTWORKMASK,coastMap,64,0,127,127,coastMsk,64,0,127,127);
const RouteData woodRoute(_wood,2000,2000,BLACK,woodMap,0,0,63,127,woodMsk,0,0,63,127);
const RouteData lakeRoute(_lake,800,800,ARTWORKMASK,lakeMap,0,0,63,127,lakeMsk,0,0,63,127);
const RouteData riverRoute(_river,4000,8000,Colour(196),riverMap,0,0,63,127,riverMsk,0,0,63,127);
const RouteData railRoute(_rail,3000,3000,Colour(179),railMap,0,0,63,127,railMsk,0,0,63,127);
const RouteData roadRoute(_road,3000,3000,Colour(181),roadMap,64,0,127,127,roadMsk,64,0,127,127);
const RouteData trackRoute(_track,1500,1500,Colour(181),roadMap,64,0,127,127,roadMsk,64,0,127,127);
const RouteData NULLRoute(0xFFFF,2000,2000,BLACK,roadMap,0,0,63,127,roadMsk,0,0,63,127);

	static RouteData routeData[]={
		 	riverRoute,
		railRoute,	roadRoute, NULLRoute
	};
	pRouteData=routeData;

	cloud_base=CloudsAt10000ft;
	cloudset.X = 0;
	cloudset.Y = 0;
	cloudset.Z = 0;

	gridCone=NULL;
	horizCone=NULL;
	tileCacheGrid=NULL;
	TileResList::theGrid = NULL;
	tileCoords=NULL;
	pDataBlocks=NULL;
	mistenabled=false;
	FilSkyStrip = FIL_NULL;
	pointList=NULL;
	polyList=NULL;
	meshCreated=false;
	topColor=HORIZON;
	midColor=HORIZON;
	botColor=HORIZON;
	topR=topG=topB=0;
	midR=midG=midB=0;
	imageVTile=1;
	theHorizonStrip=FileNum(NULL);

	CloudAnimP = new UByte[8];
	if (CloudAnimP != NULL)
	{
		CloudAnimP = (AnimSizeField)sizeof(MinAnimData);
		CloudAnimP = (AnimFlagField) (1<<MINANIM);

		MinAnimData*	mad = (MinAnimData*) CloudAnimP;
		mad->itemstate = ALIVE;
		mad->nolaunchers = 0;
	}

 	#define P(p1) ((( UWord(p1*(255.f/100.f)) )<<8)+0xFF)
	#define B(p1) (((p1)<<8)+0xFF)

	static SLightingRGB dawnLighting=
	{
		{P(30),		P(30),		P(30)},
		{P(60),		P(60),		P(60)},
		{P(50),		P(50),		P(40)},
		{P(45),		P(45),		P(45)},
		{B(244),	B(243),		B(190)},
		{B(213),	B(245),		B(245)},
		{P(80),		P(00),		P(00)},
		{P(60),		P(60),		P(60)},
		{P(90),		P(90),		P(90)},

		{B(101),	B(111),		B(135)},
		{B(164),	B(187),		B(196)},
		{B(198),	B(216),		B(237)},
		{B(245),	B(234),		B(159)},
		{B(228),	B(216),		B(166)},

		{B(109),	B(126),		B(165)},
		{B(147),	B(171),		B(195)},
		{B(148),	B(171),		B(194)},
		{B(114),	B(147),		B(184)},

		{B(244),	B(243),		B(194)},
		
		{B(253),	B(236),		B(189)}
	};

	static SLightingRGB dayLighting=
	{
		{P(50),		P(50),		P(50)},
		{P(100),	P(100),		P(100)},
		{P(90),		P(90),		P(90)},
		{P(45),		P(45),		P(45)},
		{B(255),	B(255),		B(255)},
		{B(213),	B(245),		B(245)},
		{P(80),		P(00),		P(00)},
		{P(100),	P(100),		P(100)},
		{P(90),		P(90),		P(90)},
		{B(1),		B(77),		B(215)},
		{B(144),	B(184),		B(232)},
		{B(198),	B(216),		B(237)},
		{B(162),	B(195),		B(236)},
		{B(144),	B(184),		B(232)},

		{B(112),	B(165),		B(224)},
		{B(198),	B(216),		B(237)},
		{B(162),	B(195),		B(236)},
		{B(144),	B(184),		B(232)},

		{B(255),	B(255),		B(255)},
		
		{B(255),	B(255),		B(255)}
	};

	static SLightingRGB duskLighting=
	{

		{P(50),		P(50),		P(50)},
		{B(255),	B(163),		B(43)},
		{P(90),		P(90),		P(90)},
		{B(134),	B(98),		B(0)},
		{B(255),	B(214),		B(115)},
		{B(213),	B(245),		B(245)},
		{P(80),		P(00),		P(00)},
		{B(255),	B(163),		B(43)},
		{P(50),		P(50),		P(50)},
		{B(243),	B(130),		B(69)},
		{B(214),	B(179),		B(94)},
		{B(228),	B(215),		B(156)},
		{B(255),	B(201),		B(15)},
		{B(255),	B(179),		B(15)},

		{B(147),	B(171),		B(195)},
		{B(214),	B(195),		B(219)},
		{B(173),	B(184),		B(197)},
		{B(207),	B(189),		B(149)},

		{B(255),	B(252),		B(183)},
		
		{B(251),	B(229),		B(139)}

	};

	static SLightingRGB niteLighting=
	{
		{P(5),		P(5),		P(5)},
		{P(15),		P(15),		P(15)},
		{P(10),		P(10),		P(10)},
		{P(5),		P(5),		P(5)},
		{P(15),		P(15),		P(15)},
		{P(10),		P(10),		P(10)},
		{P(5),		P(5),		P(5)},
		{P(15),		P(15),		P(15)},
		{P(10),		P(10),		P(10)},
		{B(0),		B(0),		B(0)},
		{B(5),		B(5),		B(5)},
		{B(10),		B(10),		B(10)},
		{B(0),		B(0),		B(0)},
		{B(0),		B(0),		B(5)},

		{B(5),		B(5),		B(5)},
		{B(10),		B(10),		B(10)},
		{B(0),		B(0),		B(0)},
		{B(0),		B(0),		B(5)},

		{B(0),		B(0),		B(0)},

		{B(87),		B(88),		B(143)}

	};

	pDawn=&dawnLighting;
	pDay=&dayLighting;
	pDusk=&duskLighting;
	pNite=&niteLighting;

	currentLighting=dayLighting;

	smkList = new SmkCloudDesc[MaxSmokeClouds];
}

void LandScape::DecDetailLevel()
{

	if (Save_Data.contourDetail==4)								Save_Data.contourDetail--;
	else if (Save_Data.contourDetail==3)						Save_Data.contourDetail--;
	else if (Save_Data.cockpit3Ddetail[COCK3D_SKYIMAGES])		Save_Data.cockpit3Ddetail%=COCK3D_SKYIMAGES;
	else if (Save_Data.detail_3d[DETAIL3D_HORIZONDIST])			{ Save_Data.detail_3d%=DETAIL3D_HORIZONDIST; UpdateCloseHorizCornerPoints( gridOffs.hx, gridOffs.hz ); }
	else if (Save_Data.detail_3d[DETAIL3D_ROUTES])				Save_Data.detail_3d%=DETAIL3D_ROUTES;
	else if (Save_Data.contourDetail==2)						Save_Data.contourDetail--;
	else if (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS])	Save_Data.detail_3d%=DETAIL3D_INCONSEQUENTIALS;
	else if (Save_Data.contourDetail==1)						Save_Data.contourDetail--;
	else if (Save_Data.detail_3d[DETAIL3D_AIRCRAFTSHADOWS])		Save_Data.detail_3d%=DETAIL3D_AIRCRAFTSHADOWS;
	else if (Save_Data.itemShading)								
	{
		Save_Data.itemShading--;
		LIGHTFLAG lf = LIGHTFLAG( LF_AMBIENT+Save_Data.itemShading );
		g_lpLib3d->SetMasterShading( lf );
	}
	else if (Save_Data.detail_3d[DETAIL3D_ITEMSHADOWS])			Save_Data.detail_3d%=DETAIL3D_ITEMSHADOWS;
	else if (Save_Data.detail_3d[DETAIL3D_GROUNDSHADING])		Save_Data.detail_3d%=DETAIL3D_GROUNDSHADING;

}

inline void LandScape::IncDetailLevel()
{

	if (Save_Data.detail_3d[DETAIL3D_GROUNDSHADING])			Save_Data.detail_3d|=DETAIL3D_GROUNDSHADING;
	else if (Save_Data.detail_3d[DETAIL3D_ITEMSHADOWS])			Save_Data.detail_3d|=DETAIL3D_ITEMSHADOWS;
	else if (Save_Data.itemShading<2)							
	{
		Save_Data.itemShading++;
		LIGHTFLAG lf = LIGHTFLAG( LF_AMBIENT+Save_Data.itemShading );
		g_lpLib3d->SetMasterShading( lf );
	}
	else if (Save_Data.detail_3d[DETAIL3D_AIRCRAFTSHADOWS])		Save_Data.detail_3d|=DETAIL3D_AIRCRAFTSHADOWS;
	else if (Save_Data.contourDetail==0)						Save_Data.contourDetail++;
	else if (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS])	Save_Data.detail_3d|=DETAIL3D_INCONSEQUENTIALS;
	else if (Save_Data.contourDetail==1)						Save_Data.contourDetail++;
	else if (Save_Data.detail_3d[DETAIL3D_ROUTES])				Save_Data.detail_3d|=DETAIL3D_ROUTES;
	else if (Save_Data.cockpit3Ddetail[COCK3D_SKYIMAGES])		Save_Data.cockpit3Ddetail|=COCK3D_SKYIMAGES;
	else if (Save_Data.contourDetail==2)						Save_Data.contourDetail++;
	else if (Save_Data.contourDetail==3)						Save_Data.contourDetail++;
	
}

LandScape::~LandScape()
{
	delete []SideLookUp;											
	delete []smkList;
	smkList = NULL;

	CloudAnimP.Delete();
}

static UByte scaledToCeil=0;
static int hStep;

#include "HDATA2.H"

inline void fpTan(ANGLES ang,Float& tanAng)
{
	int iang=ang;
#if defined(BOB_LINUX)
	double a = (double)(iang & 0x0000FFFF) * 3.14159265358979323846 / 32768.0;
	tanAng = (Float)(__builtin_sin(a) / __builtin_cos(a));
#else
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
#endif
}

void LandScape::InfiniteStrip( const ANGLES pitch, const ANGLES roll)
{

#ifdef _NO_INFI_STRIP
	return;
#endif
	if (getenv("BOB_NO_STRIP")) return;

	const SLong layerAltitudeTop = MissManCampSky().Layer[0].AltTop;
	const SLong layerAltitudeBottom = MissManCampSky().Layer[0].AltBase;

	const double cloud_height_top=double(layerAltitudeTop)/double(CEILING_ALT);
	const double cloud_height_bottom=double(layerAltitudeBottom)/double(CEILING_ALT);
	const double BELOW_GROUND=-1.0;

	double fvy=double(viewer_y)/double(CEILING_ALT);

	DoPointStruc* ptr=Shape::newco;

	double fvr=double(view_dist*0.999999);

	LIGHTFLAG lf = LF_VERTEX;
	g_lpLib3d->SetObjectLighting( lf );

	const D3DVALUE LAND_Z = 1.0f;
	const D3DVALUE SKY_Z = 1.0f;

	SLong over_sun_count;

	LightVec& sunPos=Three_Dee.SunLightVector;
	double viewx, viewy;
	viewx = Three_Dee.eye_x;
	viewy = Three_Dee.eye_z;
	
	double sunx, suny;
	suny = fastMath.FastInvSqrt( double(sunPos.ni.i)*double(sunPos.ni.i) + double(sunPos.nk.i)*double(sunPos.nk.i) );
	sunx = sunPos.ni.i * suny;
	suny *= sunPos.nk.i;

	double sunProportion = (1.0 - (sunx*viewx + suny*viewy) )*0.5;

	R3DCOLOUR skyBase;
	skyBase= (currentLighting.otherSkyColSun.red()<<16)+(currentLighting.otherSkyColSun.green()<<8)+currentLighting.otherSkyColSun.blue();
	R3DCOLOUR skyBaseShade;
	skyBaseShade= (currentLighting.otherSkyColShade.red()<<16)+(currentLighting.otherSkyColShade.green()<<8)+currentLighting.otherSkyColShade.blue();

	skyBase.interpRGB( skyBaseShade, sunProportion );

	R3DCOLOUR fogCol;
	fogCol = ( (currentLighting.fogColSun.red()<<16)+(currentLighting.fogColSun.green()<<8)+currentLighting.fogColSun.blue() );
	R3DCOLOUR fogColShade;
	fogColShade = ( (currentLighting.fogColShade.red()<<16)+(currentLighting.fogColShade.green()<<8)+currentLighting.fogColShade.blue() );
	fogCol.interpRGB( fogColShade, sunProportion );

	Three_Dee.fogCol=fogCol.all;


	g_lpLib3d->SetFogColour(fogCol.all );
	g_lpLib3d->Wipe( fogCol.all );

#if BOB_LINUX
	{
		static long s_hzCall = 0;
		static long s_hzWant = -2;
		if (s_hzWant == -2) { const char* e = getenv("BOB_TRACE_HORIZON"); s_hzWant = e ? atol(e) : -1; }
		long call = s_hzCall++;
		if (s_hzWant > 0 && (call % s_hzWant) == 0) {
			fprintf(stderr,
				"[horizon] call=%ld viewer_y=%ld fvy=%.9f view_dist=%ld CEILING_ALT=%ld\n"
				"[horizon]   layer0 AltBase=%ld AltTop=%ld cloud_h_bottom=%.9f cloud_h_top=%.9f\n"
				"[horizon]   sunProportion=%.9f sunx=%.9f suny=%.9f viewx=%.9f viewy=%.9f\n"
				"[horizon]   fogCol=%06lx skyBase=%06lx pitch=%ld roll=%ld\n",
				call, (long)viewer_y, fvy, (long)view_dist, (long)CEILING_ALT,
				(long)layerAltitudeBottom, (long)layerAltitudeTop, cloud_height_bottom, cloud_height_top,
				sunProportion, sunx, suny, viewx, viewy,
				(unsigned long)(fogCol.all & 0xffffff), (unsigned long)(skyBase.all & 0xffffff),
				(long)pitch, (long)roll);
			fflush(stderr);
		}
	}
#endif

	double toTopY;
	if ( layerAltitudeBottom <= 0  || viewer_y<layerAltitudeBottom )
	{

		R3DCOLOUR grHorizCol;
		grHorizCol = ( (currentLighting.horizonColSun.red()<<16)+(currentLighting.horizonColSun.green()<<8)+currentLighting.horizonColSun.blue() );
		R3DCOLOUR grHorizColShade;
		grHorizColShade = ( (currentLighting.horizonColShade.red()<<16)+(currentLighting.horizonColShade.green()<<8)+currentLighting.horizonColShade.blue() );

		grHorizCol.interpRGB( grHorizColShade, sunProportion );

		R3DCOLOUR midCol;

		midCol = grHorizCol;
		midCol.interpRGB( fogCol, 0.5 );

#if BOB_LINUX
		{
			static long s_bCall = 0, s_bWant = -2;
			if (s_bWant == -2) { const char* e = getenv("BOB_TRACE_HORIZON"); s_bWant = e ? atol(e) : -1; }
			long bc = s_bCall++;
			if (s_bWant > 0 && (bc % s_bWant) == 0) {
				fprintf(stderr, "[horizon]   bands: grHorizCol=%06lx midCol=%06lx fogCol=%06lx"
					" (horizonColSun=%02x%02x%02x horizonColShade=%02x%02x%02x)\n",
					(unsigned long)(grHorizCol.all & 0xffffff), (unsigned long)(midCol.all & 0xffffff),
					(unsigned long)(fogCol.all & 0xffffff),
					currentLighting.horizonColSun.red(), currentLighting.horizonColSun.green(),
					currentLighting.horizonColSun.blue(),
					currentLighting.horizonColShade.red(), currentLighting.horizonColShade.green(),
					currentLighting.horizonColShade.blue());
				fflush(stderr);
			}
		}
#endif


		R3DCOLOUR cloudCol;
		cloudCol= (currentLighting.cloudColSun.red()<<16)+(currentLighting.cloudColSun.green()<<8)+currentLighting.cloudColSun.blue();
		R3DCOLOUR cloudColShade;
		cloudColShade= (currentLighting.cloudColShade.red()<<16)+(currentLighting.cloudColShade.green()<<8)+currentLighting.cloudColShade.blue();

		cloudCol.interpRGB( cloudColShade, sunProportion );

		ptr->setPosition( -1.f, BELOW_GROUND , LAND_Z );
		ptr->setVertexCol( fogCol );
		ptr++;
		ptr->setPosition( 1.f, BELOW_GROUND , LAND_Z );
		ptr->setVertexCol( fogCol );
		ptr++;

		ptr->setPosition( -1.f, -0.f, LAND_Z );
		ptr->setVertexCol( fogCol );
		ptr++;

		ptr->setPosition( 1.f, -0.f, LAND_Z );
		ptr->setVertexCol( fogCol );
		ptr++;

		ptr->setPosition( -1.f, fvy*0.5f, LAND_Z );
		ptr->setVertexCol( midCol );
		ptr++;

		ptr->setPosition( 1.f, fvy*0.5f, LAND_Z );
		ptr->setVertexCol( midCol );
		ptr++;

		ptr->setPosition( -1.f, fvy*0.95f, LAND_Z );
		ptr->setVertexCol( grHorizCol );
		ptr++;

		ptr->setPosition( 1.f, fvy*0.95f, LAND_Z );
		ptr->setVertexCol( grHorizCol );
		ptr++;

		over_sun_count=(SLong(ptr-SHAPE.newco))>>1;

		if (layerAltitudeBottom > 0)
		{	
			ptr->setPosition( -1.f, cloud_height_bottom, SKY_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;
	
			ptr->setPosition( 1.f, cloud_height_bottom, SKY_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;

			ptr->setPosition( -1.f, cloud_height_top, SKY_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;
	
			ptr->setPosition( 1.f, cloud_height_top, SKY_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;
		
			ptr->setPosition( -1.f, cloud_height_top*1.05f, SKY_Z );
			ptr->setVertexCol( skyBase );
			ptr++;

			ptr->setPosition( 1.f, cloud_height_top*1.05f, SKY_Z );
			ptr->setVertexCol( skyBase );
			ptr++;

			toTopY = cloud_height_top*1.05;
		} else
		{
			ptr->setPosition( -1.f, fvy*1.05f, SKY_Z );
			ptr->setVertexCol( skyBase );
			ptr++;

			ptr->setPosition( 1.f, fvy*1.05f, SKY_Z );
			ptr->setVertexCol( skyBase );
			ptr++;

			toTopY = fvy*1.05;
		}

	} else 
	{

		R3DCOLOUR cloudCol;
		cloudCol= (currentLighting.cloudColSun.red()<<16)+(currentLighting.cloudColSun.green()<<8)+currentLighting.cloudColSun.blue();
		R3DCOLOUR cloudColShade;
		cloudColShade= (currentLighting.cloudColShade.red()<<16)+(currentLighting.cloudColShade.green()<<8)+currentLighting.cloudColShade.blue();

		cloudCol.interpRGB( cloudColShade, sunProportion );
				
		ptr->setPosition( -1.f, BELOW_GROUND, LAND_Z );
		ptr->setVertexCol( fogCol );
		ptr++;

		ptr->setPosition( 1.f, BELOW_GROUND, LAND_Z );
		ptr->setVertexCol( fogCol );
		ptr++;

		ptr->setPosition( -1.f, 0.f, LAND_Z );
		ptr->setVertexCol( fogCol );
		ptr++;

		ptr->setPosition( 1.f, 0.f, LAND_Z );
		ptr->setVertexCol( fogCol );
		ptr++;

		if ( viewer_y<layerAltitudeTop )
		{

			ptr->setPosition( -1.f, cloud_height_bottom, SKY_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;
	
			ptr->setPosition( 1.f, cloud_height_bottom, SKY_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;

			ptr->setPosition( -1.f, cloud_height_top, SKY_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;
	
			ptr->setPosition( 1.f, cloud_height_top, SKY_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;
		
			ptr->setPosition( -1.f, cloud_height_top*1.05f, SKY_Z );
			ptr->setVertexCol( skyBase );
			ptr++;

			ptr->setPosition( 1.f, cloud_height_top*1.05f, SKY_Z );
			ptr->setVertexCol( skyBase );
			ptr++;

			toTopY = cloud_height_top*1.05;

		} else
		{
		
			ptr->setPosition( -1.f, cloud_height_top, LAND_Z );
			ptr->setVertexCol( fogCol );
			ptr++;

			ptr->setPosition( 1.f, cloud_height_top, LAND_Z );
			ptr->setVertexCol( fogCol );
			ptr++;

			ptr->setPosition( -1.f, fvy*0.95f, LAND_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;

			ptr->setPosition( 1.f, fvy*0.95f, LAND_Z );
			ptr->setVertexCol( cloudCol );
			ptr++;

			ptr->setPosition( -1.f, fvy*1.05f, LAND_Z );
			ptr->setVertexCol( skyBase );
			ptr++;

			ptr->setPosition( 1.f, fvy*1.05f, LAND_Z );
			ptr->setVertexCol( skyBase );
			ptr++;

			toTopY = fvy*1.05;
		}

		over_sun_count=(SLong(ptr-SHAPE.newco))>>1;

	}
	int i;

	const double totop_z[]={1.0, .9, .8, .7, .6, .5, .4, .3, .2, .1 ,0};
	const SLong steps=sizeof(totop_z)/sizeof(double);

	const int gradientSteps = 7;

	SLong curR = SLong(skyBase.red)<<16;
	SLong curG = SLong(skyBase.green)<<16;
	SLong curB = SLong(skyBase.blue)<<16;


	R3DCOLOUR deepestSkyCol;
	deepestSkyCol.red = currentLighting.deepestSkyCol.red();
	deepestSkyCol.green = currentLighting.deepestSkyCol.green();
	deepestSkyCol.blue = currentLighting.deepestSkyCol.blue();
	deepestSkyCol.interpRGB( skyBase, 0.5 );

	SLong endR = SLong(deepestSkyCol.red)<<16;
	SLong endG = SLong(deepestSkyCol.green)<<16;
	SLong endB = SLong(deepestSkyCol.blue)<<16;

	SLong stepR = (endR-curR)/(gradientSteps+1);
	SLong stepG = (endG-curG)/(gradientSteps+1);
	SLong stepB = (endB-curB)/(gradientSteps+1);

	curR+=stepR;
	curG+=stepG;
	curB+=stepB;

	double topYinc = (1.0-toTopY)/steps;

	for (i=0;i<gradientSteps;i++)
	{
		double this_z=totop_z[i];
		ptr->setPosition( -1.f, toTopY, this_z );
		ptr->setVertexCol( RGBMake(UByte(curR>>16),UByte(curG>>16),UByte(curB>>16)) );
		ptr++;

		ptr->setPosition( 1.f, toTopY, this_z );
		ptr->setVertexCol( (ptr-1)->getVertexCol() );

		curR+=stepR;
		curG+=stepG;
		curB+=stepB;
		ptr++;

		toTopY+=topYinc;
	}

	for (;i<steps;i++)
	{
		double this_z=totop_z[i];
		ptr->setPosition( -1.f, toTopY, this_z );
		ptr->setVertexCol( deepestSkyCol );
		ptr++;

		ptr->setPosition( 1.f, toTopY, this_z );
		ptr->setVertexCol( deepestSkyCol );

		ptr++;

		toTopY+=topYinc;
	}

	ptr->setPosition( -1.f, 0.7f, -1.0f );
	ptr->setVertexCol( deepestSkyCol );
	ptr++;

	ptr->setPosition( 1.f, 0.7f, -1.0f );
	ptr->setVertexCol( deepestSkyCol );

	ptr++;

	const int fudge = 1;
	over_sun_count-= fudge;
	SLong behind_sun_count=((SLong(ptr-SHAPE.newco)-2)>>1) - over_sun_count;
	ptr=SHAPE.newco;

	{
		D3DVECTOR scaleVec={fvr,fvr,0.f};
		D3DVECTOR trnsVec={0,0,fvr};

		g_lpLib3d->PushMatrix(MATRIX_OBJECT);
		g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

		g_lpLib3d->PushMatrix(MATRIX_VIEWER);
		g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
		g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_PITCH,(Angles)-(int)pitch);
		g_lpLib3d->Rotate(MATRIX_VIEWER,AXIS_ROLL,(Angles)-(int)roll);
		g_lpLib3d->Scale(MATRIX_VIEWER,scaleVec);
		g_lpLib3d->Translate(MATRIX_VIEWER,trnsVec);
		g_lpLib3d->Scale(MATRIX_VIEWER, 0.05f );
		trnsVec.y=-fvy;
		trnsVec.z=0;
		g_lpLib3d->Translate(MATRIX_OBJECT,trnsVec);
		g_lpLib3d->EnableFogging( false );
	}
	
	for (i=0;i<over_sun_count;i++)
	{
		{
			Lib3DPoint* pRVerts = g_lpLib3d->BeginPoly(NULL_MATERIAL,4);
			*pRVerts++=ptr[1];
			*pRVerts++=ptr[0];
			*pRVerts++=ptr[2];
			*pRVerts++=ptr[3];
			g_lpLib3d->EndPoly();
		}
		ptr+=2;
	}

	g_lpLib3d->Scale(MATRIX_VIEWER, 20.0f );
#ifndef _NO_VERTEX_SHARING_HDR
	ptr[0].info.setInvalidWorld();
	ptr[1].info.setInvalidWorld();
#endif

	for (i=0;i<behind_sun_count;i++)
	{
		{
			Lib3DPoint* pRVerts = g_lpLib3d->BeginPoly(NULL_MATERIAL,4);
			*pRVerts++=ptr[1];
			*pRVerts++=ptr[0];
			*pRVerts++=ptr[2];
			*pRVerts++=ptr[3];
			g_lpLib3d->EndPoly();
		}
		ptr+=2;
	}

	g_lpLib3d->PopMatrix(MATRIX_VIEWER);

	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);

	DoPointStruc sunCenter;
	sunCenter.setPosition( sunPos.ni.i, sunPos.nj.i, sunPos.nk.i );

	const int SCALE_SUN_HT = 300000;
	D3DVALUE sunRad = 10667.f;
	if ( sunPos.nj.i < SCALE_SUN_HT )
	{
		sunRad*= 1.0f + D3DVALUE(SCALE_SUN_HT - sunPos.nj.i )/D3DVALUE(SCALE_SUN_HT*2.0);
	}
	g_lpLib3d->DrawSphere( 
		HMATERIAL(Image_Map.GetImageMapPtr(SUNMAPNO)),
		sunCenter, sunRad, ANGLES_0Deg, 0, 0, 63, 63 );
	
	g_lpLib3d->PopMatrix(MATRIX_OBJECT);

	g_lpLib3d->FlushAsBackground();
	SetFogBand();
	g_lpLib3d->SetObjectLighting( lf );
	g_lpLib3d->EnableFogging( true );

}

void LandScape::GenerateGroundPoints(	SLong range, SLong width,
										SLong& wx1, SLong& wz1, SLong& wx2, SLong& wz2)
{
	SWord	sin_theta,cos_theta;

	SWord	scale;
	SWord	wscale;
	SWord	rsign;

	ANGLES	heading = (ANGLES )(-viewer_hdg);

	if (range<0)
	{
		range= -range;
		rsign= -1;
	}
	else
	{
		rsign= 1;
	}

	for(scale=0;range>0x07FFF;range>>=1,scale++);

	if (rsign==-1)	range= -range;

	for(wscale=0;width>0x07FFF;width>>=1,wscale++);

	wscale++;

	Math_Lib.high_sin_cos(heading,sin_theta,cos_theta);

	SLong	wx_mid,wz_mid;

	wx_mid = (range * (SLong )sin_theta)/ANGLES_FRACT;
	
	wx_mid <<= scale;

	wz_mid = (range * (SLong )cos_theta)/ANGLES_FRACT;
	
	wz_mid <<= scale;

	SLong	wx_delta,wz_delta;

	wx_delta = (width * (SLong )cos_theta)/ANGLES_FRACT;
	
	wx_delta <<= wscale;

	wz_delta = (width * (SLong )sin_theta)/ANGLES_FRACT;
	
	wz_delta <<= wscale;

	wx1 = viewer_x + wx_mid - wx_delta;

	wz1 = viewer_z + wz_mid + wz_delta;

	wx2 = viewer_x + wx_mid + wx_delta;

	wz2 = viewer_z + wz_mid - wz_delta;
}

SWord LandScape::IntensFromRange(SLong range)
{
	SWord	retval;
	SLong	rangedelta,fadedelta;

	if (range>fade_band_end)	return(255);

	rangedelta = fade_band_end - fade_band_start;

	if (range<fade_band_start-rangedelta)
		return(-255);

	if (range>=fade_band_start)
	{
		fadedelta = range - fade_band_start;

		if (fadedelta<0x7FFFFF)
			retval = (fadedelta<<8)/rangedelta;
		else
			retval = (fadedelta/(rangedelta>>8));
	}
	else
	{
		fadedelta = fade_band_start - range;

		if (fadedelta<0x7FFFFF)
			retval = (fadedelta<<8)/rangedelta;
		else
			retval = (fadedelta/(rangedelta>>8));

		retval =- retval;
	}

	if (retval<-0xFF)	retval=-0xFF;
	if (retval>0xFF)	retval=0xFF;

	return(retval);
}

SLong LandScape::SetViewDetail()
{
	SLong height;
	height=viewer_y-GetGroundLevel(*View_Point);

	SLong viewer_range;
	
 	viewer_range=(0x1F1CDA>>1);

	gnd_band_start=0x160000;

	if (Key_Tests.KeyPress3d(DETAILUP)) IncDetailLevel();
	else if (Key_Tests.KeyPress3d(DETAILDN)) DecDetailLevel();

	shape_band_start=viewer_range-(viewer_range>>2);

	CalcVisibleRanges(view_dist,viewer_y);

	gnd_band_end 	= gvisrange;
	sky_band_end 	= cvisrange;
	fade_band_start = gnd_band_start;
	fade_band_end 	= gnd_band_end;

	gnd_band_end=sky_band_end=viewer_range;

	return(height);
}

void LandScape::CalcVisibleRanges(SLong flatd,SLong alt)
{

	SLong	dx = (flatd>=0)?flatd:-flatd;
	SLong	dy = (alt>=0)?alt:-alt;

	if (dy>dx)	{int tmp=dx;dx=dy;dy=tmp;}

	gvisrange = dx;
	dy >>= 2;
	gvisrange += dy;
	dy >>= 2;
	gvisrange += dy;
	dy >>= 1;
	gvisrange += dy;

	dx = (flatd>=0)?flatd:-flatd;

	dy = (Cloud_Layer_Height - alt);

	dy = (dy>=0)?dy:-dy;

	if (dy>dx)	{int tmp=dx;dx=dy;dy=tmp;}

	cvisrange = dx;
	dy >>= 2;
	cvisrange += dy;
	dy >>= 2;
	cvisrange += dy;
	dy >>= 1;
	cvisrange += dy;

	dx = gnd_band_start;
	dy = (alt<0)?-alt:alt;
	if (dy>dx) {int tmp=dx;dx=dy;dy=tmp;}
	dy>>=2;
	dx+= dy;
	dy>>=2;
	dx+=dy;
	dy>>=1;
	dx+=dy;

	if (dx<gnd_band_end)
		gnd_band_start=dx;
	else
		gnd_band_start=gnd_band_end;
}

Bool LandScape::BadVision()
{
	if (!Save_Data.hardwareconfig[HW_GEFFECTS] &&
		!Save_Data.hardwareconfig[HW_INJURYEFFECTS] &&
		!Save_Data.hardwareconfig[HW_WHITEOUT])
		return FALSE;

	TDFadeType	tdftFadeType;

	Bool retval;
	Bool	forceredfade=FALSE;

	const SLong	fademax = 255;

	AirStruc*	acptr = Manual_Pilot.ControlledAC2;
	if (acptr)
	{
		if(		_Replay.Playback
			||	(_DPlay.Implemented && !_DPlay.synched)
			|| (Manual_Pilot.controlmode==ManualPilot::PILOTDEAD)
			||	acptr->weap.Ejected									)
		{
			blackingout = 0;
			redingout   = 0;
		}
		else
		{
			if (Save_Data.hardwareconfig[HW_GEFFECTS])
			{
				FP Blood = acptr->fly.pModel->Blood;
				FP Blackout, Redout;
				for(;;)
				{
					if(Blood < 0.3333)
					{	Redout = 0;		Blackout = 1;				break;	}

					if(Blood < 0.6667)
					{	Redout = 0;		Blackout = 2 - 3 * Blood; 	break;	}

					if(Blood < 1.1667)
					{	Redout = 0;		Blackout = 0;				break;	}
					
					if(Blood < 1.3333)
					{	Blackout = 0;	Redout = 6 * Blood - 7;		break;	}

					Redout	 = 1;
					Blackout = 0;
					break;
				}

				blackingout = UWord(fademax * Blackout);
				redingout   = UWord(fademax * Redout);
				if((redingout) || (Blood == 1)) forceredfade = TRUE;
			}

			ULong injuryredout = 0;
			if(Save_Data.hardwareconfig[HW_INJURYEFFECTS])
			{
				if (gunnerDead)
				{
					redingout = 100;
					forceredfade = TRUE;
				}
				else
				{
					if (acptr->classtype->aerobaticfactor != AEROBATIC_LOW)
					{
						AircraftAnimData *adptr = (AircraftAnimData*)acptr->Anim;
						if(adptr->CANOPY != 255)
							injuryredout = adptr->CANOPY * 32;
						if(injuryredout > 127)
							injuryredout = 127;
						if((injuryredout > redingout) && (injuryredout > blackingout))
						{	
							redingout = injuryredout;
							forceredfade = TRUE;
						}
					}
				}
			}
		}

	}

	if ( forceredfade )
	{
		g_lpLib3d->DoFade( 0x952424, redingout );
	} else if ( blackingout )
	{
		g_lpLib3d->DoFade( 0, blackingout );
	}
 	if (!blackingout)
 	{
  		if (Save_Data.hardwareconfig[HW_WHITEOUT])
  		{
 			if (SHAPE.SunInVision)
 			{
 				whitingout++;
 				if (whitingout>fademax)
 					whitingout = fademax;
 			}
 			else
 			{
 				whitingout--;
 				if (whitingout<0)
 					whitingout = 0;
 			}

			g_lpLib3d->DoWhiteOut( 0xFFFFFF, whitingout, sun_screen_x, sun_screen_y, sun_glare );
  		}
 		else
		{
			if (whitingout)
				g_lpLib3d->DoWhiteOut( 0xFFFFFF, 0, 0, 0, 0 );

  			whitingout = 0;
		}
 	}
	return TRUE;

}

SLong LandScape::GetFadeStart()
{
	SLong	retval = shape_band_start;
	return(retval);
}

SLong LandScape::GetFadeEnd()
{
	SLong	retval = fade_band_end;
	return(retval);
}

void LandScape::CloudLayer(ViewPoint* vp)
{
#ifndef _NOCLOUDS_
#ifndef _NO_FLUFFY_CLOUDS_
	if (getenv("BOB_NO_FLUFFY"))
		return;

	if (Save_Data.hardwareconfig[HW_FLUFFYCLOUDS])

	if (Save_Data.hardwareconfig[HW_FLUFFYCLOUDS])
	{
  		SLong sectorshift=20;
		SLong sectorsize=1<<sectorshift;
		SLong	sectorstep;
  
  		static	ShapeNum	cloudshapes[8]=
  							{
  								CLOUD1,CLOUD2,
  								CLOUD3,CLOUD1,
  								CLOUD1,CLOUD4,
  								CLOUD2,CLOUD2
  							};
  
  		SLong	oldfaderange=fade_band_end;
		fade_band_end=0x7FFFFFFF;
  
  		item	dummyitem;
  
  		COORDS3D curpos;
  
		int		cloudindex;
  
  		COORDS3D corner = vp->World;

		UWord	sector_x, sector_z;
		SLong	newX, newZ, newY;
		SLong	wx,wy,wz;
		SLong	RootX;
		int	j,k;

		sector_x = corner.X >> sectorshift;
		sector_z = corner.Z >> sectorshift;

		corner.X = sector_x << sectorshift;
  		corner.Z = sector_z << sectorshift;
		corner.X -= sectorsize;
		corner.Z -= sectorsize;

		sectorstep = sectorsize / 2;

		dummyitem.Anim = CloudAnimP;
#if defined(BOB_LINUX)
		{
			static_assert(FT_8000 == 243840, "bob_pcu_field assumes FT_8000 = 243840 cm");
			extern int bob_pcu_game_field(SLong, SLong, int32_t*, int32_t*, int32_t*, int32_t*, int32_t*);
			int32_t cx[BOB_PCU_MAX], cy[BOB_PCU_MAX], cz[BOB_PCU_MAX], cs[BOB_PCU_MAX];
			const int n = bob_pcu_game_field(vp->World.X, vp->World.Z, cx, cy, cz, cs, NULL);
			for (int i = 0; i < n; i++)
			{
				dummyitem.World.X = cx[i];
				dummyitem.World.Z = cz[i];
				dummyitem.World.Y = cy[i];
				dummyitem.shape = cloudshapes[cs[i]];
				Three_Dee.do_object_dummy(&dummyitem,STATIC_OBJECT);
			}
			if (getenv("BOB_TEST_CUMULUS"))
			{	extern void bob_pcu_selftest(const int32_t*, const int32_t*, const int32_t*, const int32_t*, int, SLong, SLong);
				bob_pcu_selftest(cx, cy, cz, cs, n, vp->World.X, vp->World.Z); }
		}
		if (0)
#endif
		{
		RootX = corner.X;
#if defined(BOB_LINUX)
		extern float bob_wx_cumulus_share();
		extern int bob_wx_cumulus_keep(long x, long z, float keep);
		const float bobKeep = bob_wx_cumulus_share();
#endif

		for (sector_z = 0; sector_z < 3; sector_z++)
		{
			corner.X = RootX;
			for (sector_x = 0; sector_x < 3; sector_x++)
			{
				wy = 0;
				curpos=corner;
  				for (k=0;k<2;k++)
  				{
  					curpos.X = corner.X;
  					for (j=0;j<2;j++)
					{
						wx = corner.X;
						wz = corner.Z;

						newX = curpos.X + ((SHAPE.Noise(wx++,wy++,wz++)-128) << 10);
						newZ = curpos.Z + ((SHAPE.Noise(wx++,wy++,wz++)-128) << 10);
						newY = SHAPE.Noise(newX,wy++,newZ) << 10;

						cloudindex = (7*SHAPE.Noise(newX,newY,newZ))/255;
  
  						dummyitem.World.X = newX;
  						dummyitem.World.Z = newZ;
  						dummyitem.World.Y = FT_8000 + newY;
  						dummyitem.shape = cloudshapes[cloudindex];
#if defined(BOB_LINUX)
						if (bob_wx_cumulus_keep(long(newX), long(newZ), bobKeep))
#endif
	  						Three_Dee.do_object_dummy(&dummyitem,STATIC_OBJECT);
  
  						curpos.X += sectorstep;
  					}
  					curpos.Z += sectorstep;
  				}
				corner.X += sectorsize;
			}
			corner.Z += sectorsize;
		}
		}
  		fade_band_end=oldfaderange;

		dummyitem.Anim = ANIM_NULL;
	}

#endif
#endif
}

void LandScape::SetSkyMap(FileNum	theFile)
{
	FilSkyStrip = theFile;
}

void LandScape::ScaleInsideHorizon(COORDS3D& pos)
{
	pos.X=gvisrange+viewer_x;
	pos.Y=gvisrange;
	pos.Z=viewer_z;
}

void LandScape::SetLVector(COORDS3D& sunPos)
{
	Three_Dee.pMigLand->SetLVector(sunPos.X,sunPos.Y,sunPos.Z);
}

void LandScape::AutoScaleFrameRate()
{
	if (!Save_Data.detail_3d[DETAIL3D_AUTODETAIL])
		return;														

	static UByte testingtime=0;
	testingtime++;
	if (testingtime)
		return;

	const int RECORDED_FRAMES = 20;
	static int frameIndex=0;
	static int frameRecord[RECORDED_FRAMES]={
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps,
		1000/Save_Data.desiredfps };
	static int cumFrameRec = (1000*RECORDED_FRAMES)/Save_Data.desiredfps;

	if (View_Point && !View_Point->Accel())
	{
		int curFrameTime = View_Point->getFrameTimeMSecs();
		cumFrameRec-=frameRecord[frameIndex];
		cumFrameRec+=curFrameTime;
		frameRecord[frameIndex++]=curFrameTime;
		frameIndex%=RECORDED_FRAMES;
	}
	int averageFramesPerSec=(1000*RECORDED_FRAMES)/cumFrameRec;	

#ifdef SHOW_FRAMERATE
	UByte debStr[64];
	sprintf((char*)debStr,"FT: %04d",averageFramesPerSec);
	Mono_Text.PrintAt(0,0,debStr);
#endif

	if (averageFramesPerSec>(Save_Data.desiredfps+5))
	{
		IncDetailLevel();
	}
	else if (averageFramesPerSec<Save_Data.desiredfps)
	{
		DecDetailLevel();
	}

}

void LandScape::Init(CLib3D *lib3d)
{
	lastMeshDataX = -10000;
	lastMeshDataZ = -10000;

	g_lpLib3d=lib3d;
	land_min_detail=2;

	SLong wholeAreaSize=_wholeAreaSizeMIN;

	if (!gridCone) gridCone=new UByte[wholeAreaSize*wholeAreaSize];
	if (!horizCone) horizCone=new bool[_horizonAreaSize*_horizonAreaSize];

	if (!tileCoords) tileCoords=new COORDS3D[256];
	if (!pDataBlocks) pDataBlocks=new DataRecord[wholeAreaSize*wholeAreaSize];
	if (!tileCacheGrid) tileCacheGrid=new TileElement[_wholeAreaSizeMIN*_wholeAreaSizeMIN];
	TileResList::theGrid = tileCacheGrid;

	for ( int j = 0; j < _wholeAreaSizeMIN*_wholeAreaSizeMIN; j++ )
	{
		tileCacheGrid[j].reset();
	}
	
	blackingout=0;
	redingout=0;
	whitingout=0;
	lastPx=lastPz=-1;

	sun_screen_x = sun_screen_y = sun_glare = 0;

	SHAPE.newprobecnt= 0;

	InitialiseCloudTables();

	craterCnt = 0;
	stompMapCnt = 0;

	SetFogBand();

	gridOffs.reInit();
	cloudOffs.reInit();

	horizonImg = ImageMapDesc::init( 256, 256 );
	horizonImg->paletteindex = 2;

	cloudImg0 = ImageMapDesc::init( 128, 128 );
	cloudImg0->alpha = cloudImg0->body;
	cloudImg0->body = NULL;

	for (int smkindex=0; smkindex < MaxSmokeClouds; smkindex++)
	{
		smkList[smkindex].active = 0;
		smkList[smkindex].weight = -1;
	}
}

void LandScape::Exit()
{
	if (gridCone) 
	{
		delete[]gridCone;
		gridCone=NULL;
	}
	if (horizCone) 
	{
		delete[]horizCone;
		horizCone=NULL;
	}

	if (tileCoords) 
	{
		delete[]tileCoords;
		tileCoords=NULL;
	}
	if (pDataBlocks)
	{
		delete[]pDataBlocks;
		pDataBlocks=NULL;
	}
	if (polyList) 
	{
		delete[]polyList;
		polyList=NULL;
	}
	if (pointList)
	{
		delete[]pointList;
		pointList=NULL;
	}
	if (tileCacheGrid) 
	{
		delete[]tileCacheGrid;
		tileCacheGrid=NULL;
		TileResList::theGrid=NULL;
	}

	Three_Dee.nomorereallygetdata=false;

	delete [](UByteP)horizonImg;
	delete [](UByteP)cloudImg0;
	horizonImg = NULL;
	cloudImg0 = NULL;
}

void LandScape::SetFogBand()
{
	if ( Save_Data.detail_3d[DETAIL3D_HORIZONDIST] )
	{
		view_dist=_blockWidth*_horizonDist;
		g_lpLib3d->SetFogValues( 0.00002f, 0.9373f );
	} else
	{
		view_dist=_hirezDrawDist;
		g_lpLib3d->SetFogValues( 0.3f, 1.0f );
	}
}

void LandScape::PrintDebugs()
{ }

inline void fpSinCos(ANGLES ang,Float& sinAng,Float& cosAng)
{
	int iang=ang;
#if defined(BOB_LINUX)
	double a = (double)(iang & 0x0000FFFF) * 3.14159265358979323846 / 32768.0;
	cosAng = (Float)__builtin_cos(a);
	sinAng = (Float)__builtin_sin(a);
#else
	_asm
	{
	mov eax,iang;
	and eax,0x0000FFFF;
	fldpi;
	push eax;
	fild dword ptr ss:[esp];
	fmulp st(1),st;
	mov dword ptr ss:[esp],32768;
	fild dword ptr ss:[esp];
	fdivp st(1),st;
	fsincos;
	mov edx,cosAng;
	fstp qword ptr ds:[edx];
	mov edx,sinAng;
	fstp qword ptr ds:[edx];
	add esp,4;
	}
#endif
}

void LandScape::GetMinMaxAlt(AirStrucPtr ac,SLong& min,SLong& max)
{
	if (Three_Dee.pTMake==NULL) min=max=256000;
	else
	{
		ANGLES ac_hdg=ac->hdg;
		ac_hdg+=ANGLES_45Deg;
		ac_hdg=(Angles)((int)ac_hdg&0xC000);

		SWord dir;

		if (ac_hdg==ANGLES_0Deg)		dir=0;
		else if (ac_hdg==ANGLES_90Deg)	dir=1;
		else if (ac_hdg==ANGLES_180Deg)	dir=2;
		else							dir=3;

		Three_Dee.pTMake->GetMinMaxAlt(ac->World.X,ac->World.Z,dir,min,max);

		min*=_altitudeScale;
		max*=_altitudeScale;
	}
}

void LandScape::InterpSLightRGB(	SLayerRGB& lowRgb,
									SLayerRGB& hiRgb,
									SLayerRGB& outRgb,
									ULong scale)
{
	ULong val;
	Float fs,omfs;
	fs=scale/65536.;
	omfs=1.-fs;
	val=ULong(Float(lowRgb.r)*fs+Float(hiRgb.r)*omfs);
	outRgb.r=(val>0xFFFF)?0xFFFF:val;
	val=ULong(Float(lowRgb.g)*fs+Float(hiRgb.g)*omfs);
	outRgb.g=(val>0xFFFF)?0xFFFF:val;
	val=ULong(Float(lowRgb.b)*fs+Float(hiRgb.b)*omfs);
	outRgb.b=(val>0xFFFF)?0xFFFF:val;
}

#define InterpLight(p1)\
InterpSLightRGB(pLowLight->p1,pHighLight->p1,\
currentLighting.p1,scaleFactor);

void LandScape::PossibleTeleport()
{
	ULong x = View_Point->World.X >> Grid_Base::WORLDSPACEMOD;
	ULong z = View_Point->World.Z >> Grid_Base::WORLDSPACEMOD;
#ifndef NDEBUG
	char blockStr[7];
	blockStr[6] = char(0);
	blockStr[5] = '1'+char(z%8);
	blockStr[3] = '1'+char((z/8)%8);
	blockStr[1] = '1'+char((z/64)%8);
	blockStr[4] = '1'+char(x%8);
	blockStr[2] = '1'+char((x/8)%8);
	blockStr[0] = '1'+char((x/64)%8);
#endif

	if (
			( abs( (SLong)(lastMeshDataX - x) ) > 1 ) ||
			( abs( (SLong)(lastMeshDataZ - z) ) > 1 )
		)
	{
		Three_Dee.pMigLand->BigInit(View_Point);
		Three_Dee.pTMake->Reinit(View_Point->World.X,View_Point->World.Z,g_lpLib3d);
		doneUpdateLandscape = true;
	}

}
void LandScape::RefreshLandscape()
{
	
	if (tileCacheGrid)
	{

		for ( int j = 0; j < _wholeAreaSizeMIN*_wholeAreaSizeMIN; j++ )
		{
			g_lpLib3d->FreeLandscapeTexture( tileCacheGrid[j].textHandle.textureHandle );
			tileCacheGrid[j].reset();
		}

	}

	Three_Dee.pMigLand->BigInit(View_Point);

	Three_Dee.pTMake->Reinit(View_Point->World.X,View_Point->World.Z,g_lpLib3d);
 
	doneUpdateLandscape = true;		

}

Bool LandScape::SetLighting(SLong curTime)
{
	
	const SLong fadeTime=3600;

	SLightingRGB *pLowLight,
				 *pHighLight;

	SLightingRGB preBadW;

	ULong scaleFactor;
	Bool	lightson = FALSE;

	strongSun = false;
	haveSunGlare = false;

	if (View_Point && View_Point->viewnum.viewmode==VM_Map)
	{
		return FALSE;
	}

#if BOB_LINUX
	if (getenv("BOB_DAYLIGHT") || getenv("BOB_BOOT_FRONTEND"))
		curTime = (MissManDawnTime()+MissManDuskTime())/2;
	if (getenv("BOB_TRACE_LIGHT")) { static int lc=0; if(lc++<3)
		fprintf(stderr,"[light] curTime=%ld dawn=%d dusk=%d fade=%ld -> %s\n",
			(long)curTime, MissManDawnTime(), MissManDuskTime(), (long)fadeTime,
			(curTime<MissManDawnTime()-fadeTime)?"NIGHT":
			(curTime<MissManDuskTime()-fadeTime)?"day-ish":"dusk/night"); }
#endif
	if (curTime<MissManDawnTime()-fadeTime)
	{
		pLowLight=
		pHighLight=pNite;
		scaleFactor=0;
		lightson = TRUE;
	}
	else if (curTime<=MissManDawnTime())
	{
		pLowLight=pNite;
		pHighLight=pDawn;
		scaleFactor=((MissManDawnTime()-curTime)<<16)/fadeTime;
		lightson = TRUE;
	}
	else if (curTime<MissManDawnTime()+fadeTime)
	{
		pLowLight=pDawn;
		pHighLight=pDay;
		scaleFactor=(((MissManDawnTime()+fadeTime-curTime)<<16)/fadeTime);

		strongSun = true;
		if (scaleFactor < 16384)	haveSunGlare = true;
	}
	else if (curTime<MissManDuskTime()-fadeTime)
	{
	 	pLowLight=
		pHighLight=pDay;
		scaleFactor=0;

		strongSun = true;
		haveSunGlare = true;
	}
	else if (curTime<=MissManDuskTime())
	{
		pLowLight=pDay;
		pHighLight=pDusk;
		scaleFactor=((MissManDuskTime()-curTime)<<16)/fadeTime;

		strongSun = true;
		if (scaleFactor > 32768)	haveSunGlare = true;
	}
	else if (curTime<=MissManDuskTime()+fadeTime)
	{
		pLowLight=pDusk;
		pHighLight=pNite;
		scaleFactor=(((MissManDuskTime()+fadeTime-curTime)<<16)/fadeTime);
		lightson = TRUE;
	}
	else
	{
		pLowLight=
		pHighLight=pNite;
		scaleFactor=0;
		lightson = TRUE;
	}

	if (scaleFactor==0)
	{
		currentLighting=*pHighLight;
	}
	else
	{
		InterpLight(landAmbientCollo);		InterpLight(landAmbientColhi);		InterpLight(landAmbientColamb);
		InterpLight(shadedAmbientCollo);	InterpLight(shadedAmbientColhi);	InterpLight(shadedAmbientColamb);
		InterpLight(staticAmbientCollo);	InterpLight(staticAmbientColhi);	InterpLight(staticAmbientColamb);

		InterpLight(deepestSkyCol);
		InterpLight(otherSkyColSun);
		InterpLight(otherSkyColShade);
		InterpLight(cloudColSun);
		InterpLight(cloudColShade);
		InterpLight(horizonColSun);
		InterpLight(horizonColShade);
		InterpLight(fogColSun);
		InterpLight(fogColShade);

		InterpLight(sunCol);

		InterpLight(specularHighlight);

	}

	return lightson;
}

SLong LandScape::GroundHuggingAltitude(MobileItem* itemPtr)
{
	if (itemPtr->World.Y>HIGHESTGROUND) return 0;

	SLong x=(itemPtr->World.X&~ULong(_blockWidth-1))+(_blockWidth>>1);
	SLong y=itemPtr->World.Y;
	SLong z=(itemPtr->World.Z&~ULong(_blockWidth-1))+(_blockWidth>>1);

	SLong maxAlt,thisAlt;

	maxAlt=_Collide.RoughGroundAltitude(x,y,z);

	if (y+FT_2000>maxAlt) return 0;

	UWord heading=itemPtr->hdg;

	if (heading<=UWord(ANGLES_45Deg) ||
		heading>UWord(-ANGLES_45Deg))
	{
		thisAlt=_Collide.RoughGroundAltitude(x-_blockWidth,y,z+_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
		thisAlt=_Collide.RoughGroundAltitude(x,y,z+_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
		thisAlt=_Collide.RoughGroundAltitude(x+_blockWidth,y,z+_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
	}
	else if (heading>UWord(ANGLES_45Deg) &&
			heading<=UWord(ANGLES_90Deg)+UWord(ANGLES_45Deg))
	{
		thisAlt=_Collide.RoughGroundAltitude(x+_blockWidth,y,z+_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
		thisAlt=_Collide.RoughGroundAltitude(x+_blockWidth,y,z);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
		thisAlt=_Collide.RoughGroundAltitude(x+_blockWidth,y,z-_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
	}
	else if (heading>UWord(ANGLES_90Deg)+UWord(ANGLES_45Deg) &&
			heading<=UWord(ANGLES_180Deg)-UWord(ANGLES_45Deg))
	{
		thisAlt=_Collide.RoughGroundAltitude(x-_blockWidth,y,z-_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
		thisAlt=_Collide.RoughGroundAltitude(x,y,z-_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
		thisAlt=_Collide.RoughGroundAltitude(x+_blockWidth,y,z-_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
	}
	else
	{
		thisAlt=_Collide.RoughGroundAltitude(x-_blockWidth,y,z+_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
		thisAlt=_Collide.RoughGroundAltitude(x-_blockWidth,y,z);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
		thisAlt=_Collide.RoughGroundAltitude(x-_blockWidth,y,z-_blockWidth);
		if (thisAlt>maxAlt) maxAlt=thisAlt;
	}
	return maxAlt;
}

R3DVALUE LandScape::layer00table[512];
R3DVALUE LandScape::layer01table[512];
R3DVALUE LandScape::layer02table[512];
R3DVALUE LandScape::layer10table[512];
R3DVALUE LandScape::layer11table[512];
R3DVALUE LandScape::layer12table[512];
LandScape::LOCALVERT LandScape::vert[TILE_WH<<1];

inline UByte Noise2(UByte a,UByte b) {return shape::RandTable[0xFF&(shape::RandTable[a]+b)];}
inline UWord Noise1(UByte a) {return shape::RandTable[a];}
void LandScape::Zoom00(UWord *oriPts,UWord *newPts,UWord scale)
{
	UWord newVal;
	newPts[NEW_TL]=oriPts[OLD_TL];
	newPts[NEW_TR]=oriPts[OLD_TR];
	newPts[NEW_BL]=oriPts[OLD_BL];
	newPts[NEW_BR]=oriPts[OLD_BR];
	newVal=oriPts[OLD_TL]+oriPts[OLD_TR]+oriPts[OLD_BL]+oriPts[OLD_BR];
	newPts[NEW_MM]=(newVal>>2)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_TL]+oriPts[OLD_TR];
	newPts[NEW_TM]=(newVal>>1)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_BL]+oriPts[OLD_BR];
	newPts[NEW_BM]=(newVal>>1)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_TL]+oriPts[OLD_BL];
	newPts[NEW_ML]=(newVal>>1)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_TR]+oriPts[OLD_BR];
	newPts[NEW_MR]=(newVal>>1)+(Noise1(newVal)>>scale);
}
void LandScape::Zoom01(UWord *oriPts,UWord *newPts,UWord scale)
{
	UWord newVal;
	newPts[NEW_TR]=oriPts[OLD_TR];
	newPts[NEW_BR]=oriPts[OLD_BR];
	newVal=oriPts[OLD_TL]+oriPts[OLD_TR]+oriPts[OLD_BL]+oriPts[OLD_BR];
	newPts[NEW_MM]=(newVal>>2)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_TL]+oriPts[OLD_TR];
	newPts[NEW_TM]=(newVal>>1)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_BL]+oriPts[OLD_BR];
	newPts[NEW_BM]=(newVal>>1)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_TR]+oriPts[OLD_BR];
	newPts[NEW_MR]=(newVal>>1)+(Noise1(newVal)>>scale);
}
void LandScape::Zoom02(UWord *oriPts,UWord *newPts,UWord scale)
{
	UWord newVal;
	newPts[NEW_BL]=oriPts[OLD_BL];
	newPts[NEW_BR]=oriPts[OLD_BR];
	newVal=oriPts[OLD_TL]+oriPts[OLD_TR]+oriPts[OLD_BL]+oriPts[OLD_BR];
	newPts[NEW_MM]=(newVal>>2)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_BL]+oriPts[OLD_BR];
	newPts[NEW_BM]=(newVal>>1)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_TL]+oriPts[OLD_BL];
	newPts[NEW_ML]=(newVal>>1)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_TR]+oriPts[OLD_BR];
	newPts[NEW_MR]=(newVal>>1)+(Noise1(newVal)>>scale);
}
void LandScape::Zoom03(UWord *oriPts,UWord *newPts,UWord scale)
{
	UWord newVal;
	newPts[NEW_BR]=oriPts[OLD_BR];
	newVal=oriPts[OLD_TL]+oriPts[OLD_TR]+oriPts[OLD_BL]+oriPts[OLD_BR];
	newPts[NEW_MM]=(newVal>>2)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_BL]+oriPts[OLD_BR];
	newPts[NEW_BM]=(newVal>>1)+(Noise1(newVal)>>scale);
	newVal=oriPts[OLD_TR]+oriPts[OLD_BR];
	newPts[NEW_MR]=(newVal>>1)+(Noise1(newVal)>>scale);
}
void LandScape::DoubleRez(UWord *oriPts,UWord scale,UWord*& newPts)
{
	if (!newPts) newPts=new UWord[TILE_WH*TILE_WH];
	Zoom00(oriPts,newPts,scale);
	int i;
	for (i=2;i<TILE_WH-1;i+=2)
		Zoom01(oriPts+(i>>1),newPts+i,scale);
	for (i=2;i<TILE_WH-1;i+=2)
	{
		Zoom02(oriPts+(i>>1)*TILE_WH,newPts+i*TILE_WH,scale);
		for (int j=2;j<TILE_WH-1;j+=2)
			Zoom03(oriPts+(i>>1)*TILE_WH+(j>>1),newPts+i*TILE_WH+j,scale);
	}
}
void LandScape::MakeTopLevel(SLong wx,SLong wz,UWord*& newPts)
{
	UWord *ptr;
	wx>>=17;
	wz>>=17;
	if (!newPts) newPts=new UWord[TILE_WH*TILE_WH];
	ptr=newPts;
	for (SLong i=TILE_WH;i>0;i--,wz++)
		for (SLong j=TILE_WH,wx2=wx;j>0;j--,wx2++)
			*ptr++=Noise2(wz,wx2);
}
void LandScape::InitialiseCloudTables()
{
	for (SLong i=0;i<512;i++)
	{
		R3DVALUE v=R3DVALUE(i)*100;
		layer10table[i]=-(layer00table[i]=ALT_SCALE00*v);
		layer11table[i]=-(layer01table[i]=ALT_SCALE01*v);
		layer12table[i]=-(layer02table[i]=ALT_SCALE02*v);
	}
	pLevels[0]=
		pLevels[1]=
		pLevels[2]=
		pLevels[3]=
		pLevels[4]=
		pLevels[5]=
		pLevels[6]=
		pLevels[7]=NULL;
	scaleBase[0].X=
		scaleBase[1].X=
		scaleBase[2].X=
		scaleBase[3].X=
		scaleBase[4].X=
		scaleBase[5].X=
		scaleBase[6].X=
		scaleBase[7].X=0x7FFFFFFF;
}

void	LandScape::LogCrater(Coords3D&	worldcoord, SLong size)
{
	if (craterCnt >= MAX_CRATERS)
		craterCnt = 0;

	craterLog[craterCnt].pos = worldcoord;
	craterLog[craterCnt++].size = size;
}

void	LandScape::StompImageMap(SWord	mapnumber, SWord splodge)
{
	if (stompMapCnt < MAX_STOMPERS)
	{
		stompMap[stompMapCnt].imagemap = mapnumber;
		stompMap[stompMapCnt].splodge = splodge;
		stompMapCnt++;
	}
}

SmkCloudDesc::SmkCloudDesc()
{
	animdata = new UByte[SmokeAnimSize];
	animdata = AnimSizeField(SmokeAnimSize);
	animdata = AnimFlagField(1<<MINANIM);

	Refresh();
}

SmkCloudDesc::~SmkCloudDesc()
{
	animdata.Delete();
	animdata = ANIM_NULL;
}

void	SmkCloudDesc::Refresh()
{
	UByteP	tmpptr = &animdata;

	for (int i=0; i < SmokeAnimSize; i++)	tmpptr[i] = 0;

	active = false;
	weight = -1;
	timealive = 0;
	hdg = 0;
}

void	LandScape::AddSmokeCloud(Coords3D&	pos, const SWord& initialWeight)
{
	const	float	smkRadSqrd = 100*100;
	const	SLong	NoHitsInNSecs = 500 / Timer_Code.FRAMETIME;

	SLong			index,emptyindex;
	float			xsqrd,zsqrd,rsqrd;
	SmkCloudDesc*	smkptr = smkList;
	SLong			oldest = 600;
	SLong			oldIndex = -1;

	emptyindex = MaxSmokeClouds;

	for (index=0; index < MaxSmokeClouds; index++)
	{
		if (smkptr->weight > -1)
		{
			xsqrd = pos.X - smkptr->pos.X;
			xsqrd *= xsqrd;

			zsqrd = pos.Z - smkptr->pos.Z;
			zsqrd *= zsqrd;

			rsqrd = xsqrd+zsqrd;
			if (rsqrd <= smkRadSqrd)
			{
				smkptr->weight += initialWeight;
				if (smkptr->weight >= NoHitsInNSecs)		
				{
					if (!smkptr->active)
						smkptr->active = true;
					else
					{
						if (smkptr->weight > 16384)
							smkptr->weight = 16384;
					}
				}
				else
				{
					smkptr->pos.X = (pos.X + smkptr->pos.X)>>1;
					smkptr->pos.Y = (pos.Y + smkptr->pos.Y)>>1;
					smkptr->pos.Z = (pos.Z + smkptr->pos.Z)>>1;
				}

				break;
			}
			else
			{
				if (smkptr->timealive > oldest)
				{
					oldest = smkptr->timealive;
					oldIndex = index;
				}
			}
		}
		else
		 	emptyindex = index;

		smkptr++;
	}

	if (index == MaxSmokeClouds)
	{
		if (emptyindex != MaxSmokeClouds)
		{
			smkptr = &smkList[emptyindex];
			smkptr->Refresh();
			smkptr->pos = pos;
			smkptr->weight = initialWeight;
		}
		else
		{
			if (oldIndex > -1)
			{
				smkptr = &smkList[oldIndex];
				smkptr->Refresh();
				smkptr->pos = pos;
				smkptr->weight = initialWeight;
			}
		}
	}
}

void	LandScape::DrawSmokeClouds()
{
	if (Save_Data.detail_3d[DETAIL3D_TRANSSMOKE] != 0)
	{
		SLong			index;
		SmkCloudDesc*	smkptr = smkList;
		hdgitem			smokeitem;

		for (index=0; index < MaxSmokeClouds; index++)
		{
			if (smkptr->active)
			{
				smokeitem.World = smkptr->pos;
  				smokeitem.shape = SBANKM;
				smokeitem.Anim = smkptr->animdata;
				smokeitem.hdg = Angles(smkptr->hdg);
  						
  				Three_Dee.do_object_dummy(&smokeitem,MOBILE_OBJECT);
			}
			smkptr++;
		}

		smokeitem.Anim = ANIM_NULL;
	}
}

void	LandScape::ManageSmokeClouds()
{
	SmkCloudDesc*	smkptr = smkList;

	for (SLong index=0; index < MaxSmokeClouds; index++)
	{
		if (smkptr->weight > -1)
		{
			smkptr->hdg += ANGLES_ThirdDeg;
			smkptr->timealive += Timer_Code.FRAMETIME;
			if (	(smkptr->timealive > MaxTimeSmokeAlive)
				|| 	(	!smkptr->active
					 &&	(smkptr->timealive > 600)	)	)
			{
				smkptr->weight = -1;
				smkptr->active = false;
			}
		}

		smkptr++;
	}
}

bool	LandScape::SaveSmokeClouds()
{
	SmkCloudDesc*	smkptr = smkList;
	SLong num=0,index;

	for (index=0; index < MaxSmokeClouds; index++)
	{
		if (smkptr->active)
		{
			num++;
		}
		smkptr++;
	}

	if (!_Replay.ReplayWrite((UByte*)&num,sizeof(SLong)))
		return false;

	smkptr = smkList;

	for (index=0; index < MaxSmokeClouds; index++)
	{
		if (smkptr->active)
		{

			REPLAYSMOKECLOUD rsc;

			rsc.index=index;
			rsc.timealive=smkptr->timealive;
			rsc.pos=smkptr->pos;

			if (!_Replay.ReplayWrite((UByte*)&rsc,sizeof(REPLAYSMOKECLOUD)))
				return false;


		}
		smkptr++;
	}

	return true;
}

bool	LandScape::LoadSmokeClouds(bool dummy)
{
	SmkCloudDesc*	smkptr = smkList;
	SLong num=0,i;

	if (!_Replay.CloudRead((UByte*)&num,sizeof(SLong)))
		return false;

	for (i=0;i<num;i++)
	{

		REPLAYSMOKECLOUD rsc;

		if (!_Replay.CloudRead((UByte*)&rsc,sizeof(REPLAYSMOKECLOUD)))
			return false;

		if (!dummy)
		{
			smkptr[rsc.index].pos=rsc.pos;
			smkptr[rsc.index].weight=16384;
			smkptr[rsc.index].timealive=rsc.timealive;
			smkptr[rsc.index].active=true;
		}
	}
	return true;
}

void	LandScape::WipeSmokeClouds()
{
	SmkCloudDesc*	smkptr = smkList;

	for (SLong index=0; index < MaxSmokeClouds; index++)
	{
		smkptr->Refresh();
		smkptr++;
	}
}

void	LandScape::InitTextures( CLib3D *lib3d )
{
	g_lpLib3d = lib3d;

	landscapeDelay = 1;

	g_lpLib3d->UnloadTexture( horizonImg );
	g_lpLib3d->UnloadTexture( cloudImg0 );

	gridOffs.reInit();
	cloudOffs.reInit();

	{
		g_lpLib3d->GiveHint( HINT_BILINEAR );
		g_lpLib3d->SetMaterial( HMATERIAL(Image_Map.GetImageMapPtr(MAPCHAPNO)) );
		g_lpLib3d->GiveHint( HINT_TRILINEAR );
	}
	if ( Save_Data.filtering>=2 )
	{
		FileNum	theFile;
		LandMapNum theMap;
		ImageMapDescPtr	topPtr;
		ImageMapDescPtr theMip;

	#define LOAD_MIPS( baseName )								\
		theFile= FileNum( FIL_##baseName##_NUM );				\
		theMap=LandMapNum(theFile);								\
		topPtr = theMap.GetLandMapPtr();						\
		g_lpLib3d->UploadAsDitherTexture( topPtr );				\
																\
		theFile = FileNum( FIL_##baseName##_1_NUM );			\
		theMap=LandMapNum(theFile);								\
		theMip = theMap.GetLandMapPtr();						\
		g_lpLib3d->UploadAsMipMapLevel( topPtr, theMip, 1 );	\
																\
		theFile = FileNum( FIL_##baseName##_2_NUM );			\
		theMap=LandMapNum(theFile);								\
		theMip = theMap.GetLandMapPtr();						\
		g_lpLib3d->UploadAsMipMapLevel( topPtr, theMip, 2 );	\
																\
		theFile = FileNum( FIL_##baseName##_3_NUM );			\
		theMap=LandMapNum(theFile);								\
		theMip = theMap.GetLandMapPtr();						\
		g_lpLib3d->UploadAsMipMapLevel( topPtr, theMip, 3 );	\
																\
		theFile = FileNum( FIL_##baseName##_4_NUM );			\
		theMap=LandMapNum(theFile);								\
		theMip = theMap.GetLandMapPtr();						\
		g_lpLib3d->UploadAsMipMapLevel( topPtr, theMip, 4 )	

		LOAD_MIPS( SEA1 );
		LOAD_MIPS( SEA2 );
		LOAD_MIPS( SEA3 );
		LOAD_MIPS( SEA4 );
		LOAD_MIPS( DITHER2 );
		int dim = theMip->w;
		theFile = FileNum( FIL_DITHER1_4_NUM );	
		theMap=LandMapNum(theFile);				
		theMip = theMap.GetLandMapPtr();
		theMip->w=theMip->h = dim;

		LOAD_MIPS( DITHER1 );
		LOAD_MIPS( DITHER3 );
		LOAD_MIPS( DITHER4 );
		LOAD_MIPS( DITHER5 );
		LOAD_MIPS( DITHER6 );

		theFile = FileNum( FIL_DITHER1_4_NUM );	
		theMap=LandMapNum(theFile);				
		theMip = theMap.GetLandMapPtr();
		g_lpLib3d->SetMaterial( HMATERIAL( theMip ) );

		theMip->w=theMip->h = dim<<4;
	}
}

inline ImageMapDescPtr LandScape::GetDitherTexture( int areatype )
{
	FileNum	theFile;
	LandMapNum theMap;
	ImageMapDescPtr theText;

	int offset;
	if ( IsWidened( areatype ) )
		offset = 3;
	else
		offset = DitherLookUp[areatype&31];

	if ( offset==-1 )
	{
		theFile = FileNum( FIL_DITHER1_4_NUM );
	} else
	{
		theFile = FileNum( FIL_DITHER1_NUM+offset );
	}
	theMap=LandMapNum(theFile);	
	theText = theMap.GetLandMapPtr();
	return theText;
}

void LandScape::DrawWayPointIcon( const COORDS3D& pos, const ULong viewerx, const ULong viewery, const ULong viewerz, const int type )
{
	const HMATERIAL texture(Image_Map.GetImageMapPtr(MAPCHAPNO));
	const float depth = -float(viewery);
	const float tokensize = (float(viewery))/50.f;

	SWord tlx, tly;
	switch( type )
	{
		case 4:
			tlx = 32;
			tly = 32;
		break;
		case 3:
			tlx = 48;
			tly = 16;
		break;
		case 2:
			tlx = 32;
			tly = 16;
		break;
		case 1:
			tlx = 48;
			tly = 0;
		break;
		case 0:
			tlx = 32;
			tly = 0;
		break;
		NODEFAULT;
	}

	g_lpLib3d->PushMatrix( MATRIX_OBJECT );
	g_lpLib3d->LoadIdentity( MATRIX_OBJECT );
	g_lpLib3d->Scale( MATRIX_OBJECT, 1.f/25.f );
	Lib3DPoint* vert = g_lpLib3d->BeginPoly( texture, 4 );
	vert[0].setPosition(
		float(SLong(pos.X-viewerx))-tokensize,
		depth,
		float(SLong(pos.Z-viewerz))+tokensize
	);		
	vert[0].setIMapCoords( tlx, tly );

	vert[1].setPosition(
		float(SLong(pos.X-viewerx))+tokensize,
		depth,
		float(SLong(pos.Z-viewerz))+tokensize
	);		
	vert[1].setIMapCoords( tlx+16, tly );

	vert[2].setPosition(
		float(SLong(pos.X-viewerx))+tokensize,
		depth,
		float(SLong(pos.Z-viewerz))-tokensize
	);		
	vert[2].setIMapCoords( tlx+16, tly+16 );

	vert[3].setPosition(
		float(SLong(pos.X-viewerx))-tokensize,
		depth,
		float(SLong(pos.Z-viewerz))-tokensize
	);		
	vert[3].setIMapCoords( tlx, tly+16 );
	g_lpLib3d->EndPoly();
	g_lpLib3d->PopMatrix(MATRIX_OBJECT);
}
