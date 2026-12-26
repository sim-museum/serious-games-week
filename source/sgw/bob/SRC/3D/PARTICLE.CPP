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
#define F_GRAFIX
#define F_BATTLE
	#include	"FILES.G"
	#include 	"MYERROR.H"
	#include	"FILEMAN.H"
	#include 	"PALETTE.H"
	#include	"Fonts.h"
	#include	"MYANGLES.H"
	#include	"WORLDINC.H"
	#include	"ANIMDATA.H"

	#include	"3DDEFS.H"
 	#include	"WORLD.H"
	#include	"SHAPES.H"
	#include	"3DCOM.H"	 
#define MATRIX_CODE_REQ
	#include	"MATRIX.H"
	#include	"POLYGON.H"
	#include	"3DCODE.H"
	#include	"SHPBLD.H"
	#include	"LANDSCAP.H"
	#include "FASTMATH.H"

	#include	"MYTIME.H"

	#include	"KEYTEST.H"

	#include	"FLYMODEL.H"
	#include	"TRANSITE.H"
	#include	"MYMATH.H"
	#include	"SAVEGAME.H"
	#include	"VIEWSEL.H"
	#include	"SPEED.H"

	#include	"SHPINSTR.H"
	#include	"MODINST.H"
#include	"IMAGEMAP.G"

void	shape::ParticleStreamImapd(	UWord	vertex0,
							 		UWord	vertex1,
							 		SWord	xoff0, SWord yoff0,
							 		SWord	xoff1, SWord yoff1,
							 		UWord	depthscale,
									SWord	StartRadius,
									SWord	EndRadius,
							 		MyGroundVectorPtr	WCylStartP,
							 		MyGroundVectorPtr	WCylEndP,
							 		SWord	Imap,
									SWord	minx, SWord  miny,
							 		SWord	iW, SWord	iH,
							 		SWord	transdepth)
{
	DoPointStruc dopoint0,dopoint1,dopoint2,dopoint3,dopointRoot,dptmp1,dptmp2;
 	Bool	oldcross;
	Float	RelX, RelY, RelZ;
	UWord	counter;
	SLong	xDelta,yDelta;
	SLong	RandxDelta,RandyDelta;
	SLong	xDeltCap,yDeltCap;
	SWord	RSeed;
	SLong	XoffGap;
	SLong	YoffGap;
	SLong	Radius;
	ImageMapNumber imapno = (ImageMapNumber) Imap;				
	SWord	maxx, maxy;
	SLong	MaxRadius;
	SLong	wXStep, wYStep, wZStep;								
	SLong	wXStart, wYStart, wZStart;							
	SLong	MaxDist, Dist;
	SLong	RadStep;
	ULong	thetime = 0;
	ULong	depth;

	maxx = minx + iW;													
	maxy = miny + iH;													

	if (newco[vertex1].bodyz.f > newco[vertex0].bodyz.f)
	{
		SLong	vswap = vertex0;
		vertex0 = vertex1;
		vertex1 = vswap;

		MyGroundVectorPtr	pSwap = WCylStartP;
		WCylStartP = WCylEndP;
		WCylEndP = pSwap;

		SWord	offswapx, offswapy;
		offswapx = xoff0;
		offswapy = yoff0;

		xoff0 = xoff1;
		yoff0 = yoff1;

		xoff1 = offswapx;
		yoff1 = offswapy;

		SLong	radiusswap = StartRadius;
		StartRadius = EndRadius;
		EndRadius = radiusswap;
	}

	MaxRadius = StartRadius<<16;

	wXStart = WCylStartP->gx;
	wYStart = WCylStartP->gy;									
	wZStart = WCylStartP->gz;

	dopointRoot = newco[vertex0];								
   	dopoint2 = newco[vertex1];

	RelX = dopoint2.bodyx.f - dopointRoot.bodyx.f;
	RelY = dopoint2.bodyy.f - dopointRoot.bodyy.f;
	RelZ = dopoint2.bodyz.f - dopointRoot.bodyz.f;

	if (RelX || RelY || RelZ)
	{
		SLong	traillength = Math_Lib.distance3d(SLong(RelX),SLong(RelY),SLong(RelZ));
		SLong	avradius = (StartRadius + EndRadius)>>1;

		avradius++;

		depth = traillength / avradius;
		depth <<= 7;
		depth /= depthscale;
		if (depth <= 0)	depth = 1;

		RadStep = ((EndRadius - StartRadius)<<16)/depth;

		wXStep = (WCylEndP->gx - wXStart) / depth;					
		wYStep = (WCylEndP->gy - wYStart) / depth;					
		wZStep = (WCylEndP->gz - wZStart) / depth;					

		if (View_Point)
			thetime = View_Point->TimeOfDay();

		wXStart += thetime;									
		wYStart += thetime;									
		wZStart += thetime;

		XoffGap = (xoff1 - xoff0)/depth;
		YoffGap = (yoff1 - yoff0)/depth;

		RelX /= depth;
		RelY /= depth;
		RelZ /= depth;

		xDelta = xoff0;
		yDelta = yoff0;

		for (counter = 0; counter < depth; counter++)
		{
			RSeed = Noise(wXStart,wYStart,wZStart);

			RandxDelta = RSeed*xDelta;
			RandxDelta >>= 7;
			RandxDelta -= xDelta;
			RandxDelta >>= 2;

			RandyDelta = RSeed*yDelta;
			RandyDelta >>= 7;
			RandyDelta -= yDelta;
			RandyDelta >>= 2;

			dopoint0 = dopointRoot;
			dopoint0.bodyx.f += RandxDelta;
			dopoint0.bodyy.f += RandyDelta;

			if (dopoint0.bodyz.f > 10.0)								
			{
				dopoint1 = dopoint2 = dopoint3 = dopoint0;
				RSeed -= 128;
				RSeed = (RSeed<0)?-RSeed:RSeed;
				RSeed = 128 - RSeed;

				Radius = MaxRadius * RSeed;
				Radius >>= 8;
				Radius += (MaxRadius >> 1);
				Radius >>= 16;

				if (ClipSphere(dopoint0,dopoint1,dopoint2,dopoint3,Radius)==FALSE)
				{
					R3DVERTEX *pRVert;
					g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),4,pRVert);
					*pRVert++=dopoint0;
					*pRVert++=dopoint1;
					*pRVert++=dopoint2;
					*pRVert++=dopoint3;
					g_lpLib3d->EndPoly();
				}
			}

			dopointRoot.bodyx.f += RelX;
			dopointRoot.bodyy.f += RelY;
  			dopointRoot.bodyz.f += RelZ;

			xDelta += XoffGap;
			yDelta += YoffGap;

			wXStart += wXStep;
			wYStart += wYStep;
			wZStart += wZStep;

			MaxRadius += RadStep;
		}

		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);
                                                                                                              
	}
}

void	shape::ParticleStreamStaggeredImapd(UWord	vertex0,
							 				UWord	vertex1,
							 				SWord	xoff0, SWord yoff0,
							 				SWord	xoff1, SWord yoff1,
							 				SLong	distance3d,
											SLong	fadedist,
											SWord	StartRadius,
											SWord	EndRadius,
							 				MyGroundVectorPtr	WCylStartP,
							 				MyGroundVectorPtr	WCylEndP,
							 				SWord	Imap,
											SWord	minx, SWord  miny,
							 				SWord	iW, SWord	iH,
							 				SWord	transdepth,
											SWord	MaxDepth)
{
	DoPointStruc dopoint0,dopoint1,dopoint2,dopoint3,dopointRoot,dptmp1,dptmp2;
 	Bool	oldcross;
	Float	RelX, RelY, RelZ;
	UWord	counter;
	SLong	xDelta,yDelta,zDelta;
	SLong	RandxDelta,RandyDelta,RandzDelta;
	SWord	RSeed;
	SLong	XoffGap;
	SLong	YoffGap;
	SLong	Radius;
	ImageMapNumber imapno = (ImageMapNumber) Imap;				
	SWord	maxx, maxy;
	SWord	MaxRadius;
	SLong	wXStep, wYStep, wZStep;								
	SLong	wXStart, wYStart, wZStart;							
	SLong	MaxDist, Dist;
	SWord	RadStep;
	SWord	avrad = (StartRadius + EndRadius)>>1;
	SLong	depth;

	if (newco[vertex1].bodyz.f > newco[vertex0].bodyz.f)
	{
		SLong	vswap = vertex0;
		vertex0 = vertex1;
		vertex1 = vswap;

		MyGroundVectorPtr	pSwap = WCylStartP;
		WCylStartP = WCylEndP;
		WCylEndP = pSwap;

		SWord	offswapx, offswapy;
		offswapx = xoff0;
		offswapy = yoff0;

		xoff0 = xoff1;
		yoff0 = yoff1;

		xoff1 = offswapx;
		yoff1 = offswapy;

		SLong	radswap = StartRadius;
		StartRadius = EndRadius;
		EndRadius = radswap;
	}

	MaxRadius = StartRadius;

	dopointRoot = newco[vertex0];								
   	dopoint2 = newco[vertex1];

	RelX = dopoint2.bodyx.f - dopointRoot.bodyx.f;
	RelY = dopoint2.bodyy.f - dopointRoot.bodyy.f;
	RelZ = dopoint2.bodyz.f - dopointRoot.bodyz.f;

	avrad *= fadedist;
	depth = Math_Lib.distance3d(RelX,RelY,RelZ) * distance3d;
	depth /= avrad;
	depth = (depth*3)>>2;
	if (depth <= 0)	depth = 1;

	if (depth > MaxDepth)
		depth = MaxDepth;

	RadStep = (EndRadius - StartRadius)/depth;

	wXStart = WCylStartP->gx;									
	wYStart = WCylStartP->gy;									
	wZStart = WCylStartP->gz;									

	maxx = minx + iW;													
	maxy = miny + iH;													

	wXStep = (WCylEndP->gx - wXStart) / depth;					
	wYStep = (WCylEndP->gy - wYStart) / depth;					
	wZStep = (WCylEndP->gz - wZStart) / depth;					

	XoffGap = (xoff1 - xoff0)/depth;
	YoffGap = (yoff1 - yoff0)/depth;

	RelX /= depth;
	RelY /= depth;
	RelZ /= depth;

	xDelta = xoff0;
	yDelta = yoff0;
	zDelta = RelZ;
	zDelta >>= 1;

	for (counter = 0; counter < depth; counter++)
	{
		RSeed = Noise(wXStart,wYStart,wZStart);

		RandxDelta = RSeed*xDelta;
		RandxDelta >>= 7;
		RandxDelta -= xDelta;
		RandxDelta >>= 2;

		RandyDelta = RSeed*yDelta;
		RandyDelta >>= 7;
		RandyDelta -= yDelta;
		RandyDelta >>= 2;

		RandzDelta = RSeed*zDelta;
		RandzDelta >>= 7;
		RandzDelta -= zDelta;
		RandzDelta >>= 2;

		dopoint0 = dopointRoot;
		dopoint0.bodyx.f += RandxDelta;
		dopoint0.bodyy.f += RandyDelta;
		dopoint0.bodyz.f += RandzDelta;

		if (dopoint0.bodyz.f > 10.0)								
		{
			dopoint1 = dopoint2 = dopoint3 = dopoint0;
			RSeed -= 128;
			RSeed = (RSeed<0)?-RSeed:RSeed;
			RSeed = 128 - RSeed;

			Radius = (MaxRadius * RSeed)>>8;
			Radius += (MaxRadius>>1);

			if (ClipSphere(dopoint0,dopoint1,dopoint2,dopoint3,Radius)==FALSE)
			{
				R3DVERTEX *pRVert;
				g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),4,pRVert);
				*pRVert++=dopoint0;
				*pRVert++=dopoint1;
				*pRVert++=dopoint2;
				*pRVert++=dopoint3;
				g_lpLib3d->EndPoly();
			}
		}

		dopointRoot.bodyx.f += RelX;
		dopointRoot.bodyy.f += RelY;
  		dopointRoot.bodyz.f += RelZ;

		xDelta += XoffGap;
		yDelta += YoffGap;

		wXStart += wXStep;
		wYStart += wYStep;
		wZStart += wZStep;

		MaxRadius += RadStep;
	}

	g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);

}

void	shape::ParticleCylinderPlain(UWord	vertex0,
									UWord	vertex1,
									SWord	xoff0, SWord yoff0,
									SWord	xoff1, SWord yoff1,
									UWord	depth,
									SWord	MaxRadius,
									MyGroundVectorPtr	WCylStartP,
									MyGroundVectorPtr	WCylEndP,
									SWord	col,
									SWord	transdepth)
{
	DoPointStruc dopoint0,dopoint1,dopoint2,dopoint3,dopointRoot,dptmp1,dptmp2;
 	Bool	oldcross;
	Float	RelX, RelY, RelZ;
	UWord	counter;
	SLong	xDelta,yDelta;
	SLong	RandxDelta,RandyDelta;
	SLong	xDeltCap,yDeltCap;
	UWord	RSeed;
	SLong	XoffGap;
	SLong	YoffGap;
	SLong	Radius, Radius3d;
	SWord	HalfRadius = MaxRadius>>1;
	SLong	wXStep, wYStep, wZStep;
	SLong	wXStart, wYStart, wZStart;
	Colour	thecol = (Colour) col;
	SLong	MaxDist, Dist;

	if (depth <= 0)	depth = 1;

	wXStart = WCylStartP->gx;
	wYStart = WCylStartP->gy;
	wZStart = WCylStartP->gz;

	dopointRoot = newco[vertex0];										
   	dopoint2 = newco[vertex1];

	RelX = dopoint2.bodyx.f - dopointRoot.bodyx.f;
	RelY = dopoint2.bodyy.f - dopointRoot.bodyy.f;
	RelZ = dopoint2.bodyz.f - dopointRoot.bodyz.f;

	wXStep = (WCylEndP->gx - wXStart) / depth;
	wYStep = (WCylEndP->gy - wYStart) / depth;
	wZStep = (WCylEndP->gz - wZStart) / depth;

	XoffGap = (xoff1 - xoff0)/depth;
	YoffGap = (yoff1 - yoff0)/depth;

	RelX /= depth;
	RelY /= depth;
	RelZ /= depth;

	xDelta = xoff0;
	yDelta = yoff0;

	for (counter = 0; counter < depth; counter++)
	{
		xDeltCap = xDelta << 1;
		yDeltCap = yDelta << 1;

		RSeed = Noise(wXStart,wYStart,wZStart);

		RandxDelta = ((RSeed*xDeltCap)>>8) - xDelta;
		RandyDelta = ((RSeed*yDeltCap)>>8) - yDelta;

		dopoint0 = dopointRoot;
		dopoint0.bodyx.f += RandxDelta;
		dopoint0.bodyy.f += RandyDelta;

		if (dopoint0.bodyz.f > 100)
		{
			dopoint1 = dopoint2 = dopoint3 = dopoint0;

			xDeltCap >>= 1;
			yDeltCap >>= 1;
			xDeltCap = (xDeltCap<0)?-xDeltCap:xDeltCap;
			yDeltCap = (yDeltCap<0)?-yDeltCap:yDeltCap;

			if (xDeltCap || yDeltCap)
			{
				if (xDeltCap > yDeltCap)
				{
					MaxDist = xDeltCap;
					Dist = (RandxDelta<0)?-RandxDelta:RandxDelta;
				}
				else
				{
					MaxDist = yDeltCap;
					Dist = (RandyDelta<0)?-RandyDelta:RandyDelta;
				}

				Dist = MaxDist - Dist;

				Radius = 2 + ((Dist*MaxRadius)/MaxDist);

				dopoint1.bodyx.f += Radius;

				R3DVALUE screenx0,screeny0,screenz0,screenx1,screeny1,screenz1;
				g_lpLib3d->BodyToScreen(dopoint0,screenx0,screeny0,screenz0);
				g_lpLib3d->BodyToScreen(dopoint1,screenx1,screeny1,screenz1);
				Radius3d = screenx1 - screenx0;
				if ((Radius < HalfRadius) && (Radius3d == 0))
					Radius3d = -1;

				g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,transdepth);
				g_lpLib3d->DrawSphere(HMATERIAL(thecol),dopoint0,Radius3d,ANGLES_0Deg,0,0,0,0);
			}
		}

		dopointRoot.bodyx.f += RelX;
		dopointRoot.bodyy.f += RelY;
  		dopointRoot.bodyz.f += RelZ;

		xDelta += XoffGap;
		yDelta += YoffGap;

		wXStart += wXStep;
		wYStart += wYStep;
		wZStart += wZStep;
	}

	g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);

}

void	shape::ParticleCylinderImapd(UWord	vertex0,
									UWord	vertex1,
									SWord	xoff0, SWord yoff0,
									SWord	xoff1, SWord yoff1,
									UWord	density,
									SWord	MaxRadius,
									MyGroundVectorPtr	WCylStartP,
									MyGroundVectorPtr	WCylEndP,
									SWord	Imap,
									SWord	minx, SWord  miny,
									SWord	iW, SWord iH,
									SWord	transdepth)
{
	DoPointStruc dopoint0,dopoint1,dopoint2,dopoint3,dopointRoot,dptmp1,dptmp2;
 	Bool	oldcross;
	Float	RelX, RelY, RelZ;
	UWord	counter;
	SLong	xDelta,yDelta;
	SLong	RandxDelta,RandyDelta;
	SLong	xDeltCap,yDeltCap;
	UWord	RSeed;
	SLong	XoffGap;
	SLong	YoffGap;
	SLong	Radius, Radius3d;
	ImageMapNumber imapno = (ImageMapNumber) Imap;
	SWord	maxx, maxy;
	SWord	HalfRadius = MaxRadius>>1;
	SLong	wXStep, wYStep, wZStep;
	SLong	wXStart, wYStart, wZStart;
	SLong	MaxDist, Dist;
	SLong	depth;

	maxx = minx + iW;
	maxy = miny + iH;

	if (newco[vertex1].bodyz.f > newco[vertex0].bodyz.f)
	{
		SLong	vswap = vertex0;
		vertex0 = vertex1;
		vertex1 = vswap;
		
		MyGroundVectorPtr	pSwap = WCylStartP;
		WCylStartP = WCylEndP;
		WCylEndP = pSwap;

		SWord	offswapx, offswapy;
		offswapx = xoff0;
		offswapy = yoff0;

		xoff0 = xoff1;
		yoff0 = yoff1;

		xoff1 = offswapx;
		yoff1 = offswapy;
	}

	wXStart = WCylStartP->gx;
	wYStart = WCylStartP->gy;
	wZStart = WCylStartP->gz;

	dopointRoot = newco[vertex0];										
   	dopoint2 = newco[vertex1];

	RelX = dopoint2.bodyx.f - dopointRoot.bodyx.f;
	RelY = dopoint2.bodyy.f - dopointRoot.bodyy.f;
	RelZ = dopoint2.bodyz.f - dopointRoot.bodyz.f;

	double hypdist=RelX*RelX+RelY*RelY+RelZ*RelZ;
	if (hypdist)
	{
		_asm {	fld hypdist;
				fsqrt;
				fstp hypdist;
		}

		SLong	traillength = SLong(hypdist);
		Float	fDepth;

		depth = (traillength*density) / HalfRadius;
		depth >>= 15;
		if (depth <= 0)	depth = 1;

		fDepth = 1. / Float(depth);

		wXStep = (WCylEndP->gx - wXStart) / depth;
		wYStep = (WCylEndP->gy - wYStart) / depth;
		wZStep = (WCylEndP->gz - wZStart) / depth;

		XoffGap = (xoff1 - xoff0)/depth;
		YoffGap = (yoff1 - yoff0)/depth;

		RelX *= fDepth;
		RelY *= fDepth;
		RelZ *= fDepth;

		xDelta = xoff0;
		yDelta = yoff0;

		for (counter = 0; counter < depth; counter++)
		{
			xDeltCap = xDelta << 1;
			yDeltCap = yDelta << 1;

			RSeed = Noise(wXStart,wYStart,wZStart);

			RandxDelta = RSeed * xDeltCap;
			RandxDelta >>= 8;
			RandxDelta -= xDelta;

			RandyDelta = RSeed * yDeltCap;
			RandyDelta >>= 8;
			RandyDelta -= yDelta;

			dopoint0 = dopointRoot;
			dopoint0.bodyx.f += RandxDelta;
			dopoint0.bodyy.f += RandyDelta;

			if (dopoint0.bodyz.f > 100)
			{
				dopoint1 = dopoint2 = dopoint3 = dopoint0;

				xDeltCap >>= 1;
				yDeltCap >>= 1;
				xDeltCap = (xDeltCap<0)?-xDeltCap:xDeltCap;
				yDeltCap = (yDeltCap<0)?-yDeltCap:yDeltCap;

				if (xDeltCap || yDeltCap)
				{
					if (xDeltCap > yDeltCap)
					{
						MaxDist = xDeltCap;
						Dist = (RandxDelta<0)?-RandxDelta:RandxDelta;
					}
					else
					{
						MaxDist = yDeltCap;
						Dist = (RandyDelta<0)?-RandyDelta:RandyDelta;
					}

					Dist = MaxDist - Dist;

					Radius = 2 + ((Dist*MaxRadius)/MaxDist);
		
					if (ClipSphere(dopoint0,dopoint1,dopoint2,dopoint3,Radius)==FALSE)
					{
						R3DVERTEX *pRVert;
						g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,(Radius*255)/MaxRadius);
						g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),4,pRVert);
						dopoint0.ix=minx;
						dopoint0.iy=miny;
						dopoint1.ix=maxx;
						dopoint1.iy=miny;
						dopoint2.ix=maxx;
						dopoint2.iy=maxy;
						dopoint3.ix=minx;
						dopoint3.iy=maxy;
						*pRVert++=dopoint0;
						*pRVert++=dopoint1;
						*pRVert++=dopoint2;
						*pRVert++=dopoint3;
						g_lpLib3d->EndPoly();
					}
				}
			}

			dopointRoot.bodyx.f += RelX;
			dopointRoot.bodyy.f += RelY;
  			dopointRoot.bodyz.f += RelZ;

			xDelta += XoffGap;
			yDelta += YoffGap;

			wXStart += wXStep;
			wYStart += wYStep;
			wZStart += wZStep;
		}

		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);

	}
}

Bool	shape::ClipSphere(DoPointStruc	&dp0,
						  DoPointStruc	&dp1,
						  DoPointStruc	&dp2,
						  DoPointStruc	&dp3,
						  SLong			Radius)
{
	return FALSE;
}

Bool	shape::ClipCylinder(DoPointStruc	&dp0,
							DoPointStruc	&dp1,
							DoPointStruc	&dp2,
							DoPointStruc	&dp3,
							SLong			xRadius,
							SLong			yRadius	)
{

	Bool	Clipped = TRUE;
	Float	xRad = Float(xRadius);
	Float	yRad = Float(yRadius);

	xRad *= SphereXScale;
	yRad *= SphereYScale;

	dp0.bodyx.f += xRad;						
	dp0.bodyy.f += yRad;						
																
	dp1.bodyx.f -= xRad;						
	dp1.bodyy.f -= yRad;						
																
	dp2.bodyx.f -= xRad;						
	dp2.bodyy.f -= yRad;						
																
	dp3.bodyx.f += xRad;						
	dp3.bodyy.f += yRad;						
																
	return(Clipped);
}

void shape::imaptrailcylWrapped(UWord   vertex1, UWord vertex2,
								ImageMapNumber imapno,
								SWord	radius,
								ImageMapNumber imapno2,
								SWord	miniy, SWord maxiy,
								SWord	xoff0, SWord yoff0,
								SWord	xoff1, SWord yoff1,
								SWord	minix2,SWord miniy2,
								SWord	maxix2,SWord maxiy2,
								Bool	nocylinder	)
{
	ULong	thewidth, theheight;
	DoPointStruc dopoint0,dopoint1,dopoint2,dopoint3,oldpoint;
 	Float	xdelt1 = (Float) xoff0;
 	Float	ydelt1 = (Float) yoff0;
 	Float	xdelt2 = (Float) xoff1;
 	Float	ydelt2 = (Float) yoff1;
 	Bool	oldcross;
	SLong	traillength,nopixels;
	SLong	dx,dy,dz;
	SWord	maxix,minix;
	Bool	dosphere = FALSE;
	Bool	nocyl = FALSE;

  	ImageMapDescPtr imptr = Image_Map.GetImageMapPtr(imapno);
	maxix = imptr->w;
	minix = 0;
 
   	dopoint0 = dopoint1 = newco[vertex1];				
   	oldpoint = dopoint2 = dopoint3 = newco[vertex2];

	if (xoff0 || xoff1 || yoff0 || yoff1)
	{
		dx = dopoint0.bodyx.f - dopoint2.bodyx.f;
		dy = dopoint0.bodyy.f - dopoint2.bodyy.f;
		dz = dopoint0.bodyz.f - dopoint2.bodyz.f;

		R3DVALUE hypdist=dx*dx+dy*dy+dz*dz;
		hypdist=fastMath.FastSqrt(hypdist);

		traillength = SLong(hypdist);

		nopixels = traillength >> 3;
		nopixels = nopixels / maxix;
		if (nopixels)
			maxix = maxix * nopixels;

		SLong	vislength = Math_Lib.distance3d(dx,dy,0);
		if (vislength)
		{
			vislength = traillength / vislength;
			if (vislength > 3)
			{
				dosphere = TRUE;
				if (vislength > 7)
					nocyl = TRUE;
			}
		}
		else
		{
			nocyl = TRUE;
			dosphere = TRUE;
		}

		if (!nocyl || !nocylinder)
		{
			dopoint0.bodyx.f += xdelt1;								
  			dopoint0.bodyy.f += ydelt1;

  			dopoint1.bodyx.f += -xdelt1;								
 			dopoint1.bodyy.f += -ydelt1;								

   			dopoint2.bodyx.f += -xdelt2;								
   			dopoint2.bodyy.f += -ydelt2;								

   			dopoint3.bodyx.f += xdelt2;								
   			dopoint3.bodyy.f += ydelt2;								

			{
				R3DVERTEX *pRVert;
				g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),4,pRVert);
				maxiy--;
				miniy++;
				dopoint3.ix=maxix;
				dopoint3.iy=miniy;					
				dopoint2.ix=maxix;
				dopoint2.iy=maxiy;					
				dopoint1.ix=minix;
				dopoint1.iy=maxiy;					
				dopoint0.ix=minix;
				dopoint0.iy=miniy;
				*pRVert++=dopoint3;
				*pRVert++=dopoint2;
				*pRVert++=dopoint1;
				*pRVert++=dopoint0;
				g_lpLib3d->EndPoly();

			}
		}

		if (dosphere && imapno2)
		{
			SLong	pooradius = (3*radius)>>2;
			if (pooradius)
			{
				int	nospheres = 1 + (vislength / pooradius);
				int	i;
				Float	dxpoo,dypoo,dzpoo;

				dxpoo = Float(dx);
				dypoo = Float(dy);
				dzpoo = Float(dz);

				if (nospheres > 8)
					nospheres = 8;
				
				dxpoo /= nospheres;
				dypoo /= nospheres;
				dzpoo /= nospheres;

				newco[3] = oldpoint;

				for (i=0; i < nospheres; i++)
				{
					imapsphere(3,radius,imapno2,minix2,miniy2,maxix2,maxiy2);
					newco[3].bodyx.f += dxpoo;
					newco[3].bodyy.f += dypoo;
					newco[3].bodyz.f += dzpoo;
				}
			}
		}
	}
	else
	{
		if (imapno2)
		{
			newco[3] = oldpoint;
			newco[3].bodyx.f = (dopoint0.bodyx.f + dopoint2.bodyx.f)/2;
			newco[3].bodyy.f = (dopoint0.bodyy.f + dopoint2.bodyy.f)/2;
			newco[3].bodyz.f = (dopoint0.bodyz.f + dopoint2.bodyz.f)/2;

			imapsphere(3,radius,imapno2,minix2,miniy2,maxix2,maxiy2);
		}
	}

}

Bool	shape::ClipSphereSpin(	DoPointStruc	&dp0,
						  		DoPointStruc	&dp1,
						  		DoPointStruc	&dp2,
						  		DoPointStruc	&dp3,
						  		SLong			Radius,
								SWord			angle	)
{
	return FALSE;
}

Bool	shape::ClipSphereRatio(	DoPointStruc	&dp0,
								DoPointStruc	&dp1,
								DoPointStruc	&dp2,
								DoPointStruc	&dp3,
								SLong			Radius,
								SWord			wx,
								SWord			wy,
								bool			ispivoted	)
{
	return FALSE;
}

void shape::FixedPolyOnFloor(Coords3DList*	adptr,
							 Coords3DList*	lastadptr,
							 SWord			    xoff0,
							 SWord				yoff0,
							 SWord			    xoff1,
							 SWord				yoff1,
							 ImageMapNumber	    imapno, 
							 SWord				minx,
							 SWord				miny,
							 SWord				maxx,
							 SWord				maxy	)

{
	if (xoff0 || xoff1 || yoff0 || yoff1)
	{
		DoPointStruc dp0,dp1,dp2,dp3;

		dp0.bodyx.i = -xoff0;
		dp0.bodyy.i = 0;
		dp0.bodyz.i = -yoff0;

		_matrix.transformNC(fpobject_matrix,&dp0);

		dp0.bodyx.f += newco[1].bodyx.f;
		dp0.bodyy.f += newco[1].bodyy.f;
		dp0.bodyz.f += newco[1].bodyz.f;

		dp1.bodyx.i = xoff0;
		dp1.bodyy.i = 0;
		dp1.bodyz.i = yoff0;

		_matrix.transformNC(fpobject_matrix,&dp1);

		dp1.bodyx.f += newco[1].bodyx.f;
		dp1.bodyy.f += newco[1].bodyy.f;
		dp1.bodyz.f += newco[1].bodyz.f;

		dp2.bodyx.i = -xoff1;
		dp2.bodyy.i = 0;
		dp2.bodyz.i = -yoff1;

		_matrix.transformNC(fpobject_matrix,&dp2);

		dp2.bodyx.f += newco[0].bodyx.f;
		dp2.bodyy.f += newco[0].bodyy.f;
		dp2.bodyz.f += newco[0].bodyz.f;

		dp3.bodyx.i = xoff1;
		dp3.bodyy.i = 0;
		dp3.bodyz.i = yoff1;

		_matrix.transformNC(fpobject_matrix,&dp3);

		dp3.bodyx.f += newco[0].bodyx.f;
		dp3.bodyy.f += newco[0].bodyy.f;
		dp3.bodyz.f += newco[0].bodyz.f;

		SLong	dx = SLong(newco[0].bodyx.f - newco[1].bodyx.f);
		SLong	dy = SLong(newco[0].bodyy.f - newco[1].bodyy.f);
		SLong	dz = SLong(newco[0].bodyz.f - newco[1].bodyz.f);
		SLong	traillength = Math_Lib.distance3d(dx,dy,dz);
		SLong	nopixels;

		nopixels = traillength >> 3;
		nopixels = nopixels / maxx;
		if (nopixels)
			maxx = maxx * nopixels;

		R3DVERTEX *pRVert;
		g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),4,pRVert);
		dp0.ix=minx;
		dp0.iy=miny;
		dp1.ix=maxx;
		dp1.iy=miny;
		dp2.ix=maxx;
		dp2.iy=maxy;
		dp3.ix=minx;
		dp3.iy=maxy;
		*pRVert++=dp0;
		*pRVert++=dp1;
		*pRVert++=dp2;
		*pRVert++=dp3;
		g_lpLib3d->EndPoly();
	}
}

void	shape::DblParticleCylinderImapd(UWord	vertex0,
									UWord	vertex1,
									SWord	xoff0, SWord yoff0,
									SWord	xoff1, SWord yoff1,
									UWord	density,
									SWord	MaxRadius,
									MyGroundVectorPtr	WCylStartP,
									MyGroundVectorPtr	WCylEndP,
									SWord	Imap,
									SWord	minx, SWord  miny,
									SWord	iW, SWord iH,
									SWord	minx2, SWord miny2,
									SWord	width2, SWord height2,
									SWord	transdepth)
{
	DoPointStruc dopoint0,dopoint1,dopoint2,dopoint3,dopointRoot,dptmp1,dptmp2;
 	Bool	oldcross;
	Float	RelX, RelY, RelZ;
	UWord	counter;
	SLong	xDelta,yDelta;
	SLong	RandxDelta,RandyDelta;
	SLong	xDeltCap,yDeltCap;
	UWord	RSeed;
	SLong	XoffGap;
	SLong	YoffGap;
	SLong	Radius, Radius3d;
	ImageMapNumber imapdefaultno = (ImageMapNumber) Imap;
	ImageMapNumber imap2no = FIREFAD1NO;
	ImageMapNumber imapno;
	SWord	maxx, maxy;
	SWord	HalfRadius = MaxRadius>>1;
	SLong	wXStep, wYStep, wZStep;	  
	SLong	wXStart, wYStart, wZStart;
	SLong	MaxDist, Dist;			  
	SLong	depth;					  

	maxx = minx + iW;
	maxy = miny + iH;

	bool	isFlipped;
	if (newco[vertex1].bodyz.f > newco[vertex0].bodyz.f)
	{													
		SLong	vswap = vertex0;						
		vertex0 = vertex1;								
		vertex1 = vswap;								

		isFlipped = true;

		MyGroundVectorPtr	pSwap = WCylStartP;
		WCylStartP = WCylEndP;
		WCylEndP = pSwap;

		SWord	offswapx, offswapy;
		offswapx = xoff0;
		offswapy = yoff0;

		xoff0 = xoff1;
		yoff0 = yoff1;

		xoff1 = offswapx;
		yoff1 = offswapy;

	}  
	else
		isFlipped = false;

	wXStart = WCylStartP->gx;
	wYStart = WCylStartP->gy;
	wZStart = WCylStartP->gz;

	dopointRoot = newco[vertex0];										
   	dopoint2 = newco[vertex1];

	SLong	subcounter;
	SLong	subincrement;
	SLong	subframe;

	RelX = dopoint2.bodyx.f - dopointRoot.bodyx.f;
	RelY = dopoint2.bodyy.f - dopointRoot.bodyy.f;
	RelZ = dopoint2.bodyz.f - dopointRoot.bodyz.f;

	R3DVALUE hypdist=RelX*RelX+RelY*RelY+RelZ*RelZ;
	if (hypdist)
	{
		hypdist=fastMath.FastSqrt(hypdist);

		SLong	traillength = SLong(hypdist);
		SLong	subdepth;
		ImageMapDescPtr	imptr = Image_Map.GetImageMapPtr(imap2no);
		SLong	nofx = imptr->w / width2;
		SLong	stepy,stepx;
		SWord	text_minx[17];
		SWord	text_miny[17];
		SWord	text_maxx[17];
		SWord	text_maxy[17];

		for (int tmpframe=0; tmpframe < 16; tmpframe++)
		{
			stepy = tmpframe / nofx;
			stepx = tmpframe - (stepy*nofx);

			text_minx[tmpframe] = minx2 + (stepx*width2);
			text_miny[tmpframe] = miny2 + (stepy*height2);
			text_maxx[tmpframe] = text_minx[tmpframe] + width2;
			text_maxy[tmpframe] = text_miny[tmpframe] + height2;
		}

		text_minx[16] = minx;
		text_miny[16] = miny;
		text_maxx[16] = maxx;
		text_maxy[16] = maxy;

		depth = (traillength*density) / HalfRadius;
		depth >>= 15;							   
		if (depth <= 0)	depth = 1;				   

		subdepth = depth/3;
		if (isFlipped)
		{
			subcounter = depth;
			subincrement = -1;
		}
		else
		{
			subcounter = 0;
			subincrement = 1;
		}

		wXStep = (WCylEndP->gx - wXStart) / depth;
		wYStep = (WCylEndP->gy - wYStart) / depth;
		wZStep = (WCylEndP->gz - wZStart) / depth;

		XoffGap = (xoff1 - xoff0)/depth;
		YoffGap = (yoff1 - yoff0)/depth;

		Float	tmpdepth = 1. / Float(depth);
		RelX *= tmpdepth;
		RelY *= tmpdepth;
		RelZ *= tmpdepth;

		xDelta = xoff0;
		yDelta = yoff0;

		for (counter = 0; counter < depth; counter++)
		{
			xDeltCap = xDelta << 1;
			yDeltCap = yDelta << 1;

			RSeed = Noise(wXStart,wYStart,wZStart);
			
			RandxDelta = RSeed * xDeltCap;
			RandxDelta >>= 8;
			RandxDelta -= xDelta;

			RandyDelta = RSeed * yDeltCap;
			RandyDelta >>= 8;
			RandyDelta -= yDelta;

			dopoint0 = dopointRoot;
			dopoint0.bodyx.f += RandxDelta;
			dopoint0.bodyy.f += RandyDelta;

			if (dopoint0.bodyz.f > 100)	
			{
				dopoint1 = dopoint2 = dopoint3 = dopoint0;

				xDeltCap >>= 1;
				yDeltCap >>= 1;
				xDeltCap = (xDeltCap<0)?-xDeltCap:xDeltCap;
				yDeltCap = (yDeltCap<0)?-yDeltCap:yDeltCap;

				if (xDeltCap || yDeltCap)
				{
					if (xDeltCap > yDeltCap)
					{
						MaxDist = xDeltCap;
						Dist = (RandxDelta<0)?-RandxDelta:RandxDelta;
					}
					else
					{
						MaxDist = yDeltCap;
						Dist = (RandyDelta<0)?-RandyDelta:RandyDelta;
					}

					Dist = MaxDist - Dist;

					Radius = 2 + ((Dist*MaxRadius)/MaxDist);
		
					if (ClipSphere(dopoint0,dopoint1,dopoint2,dopoint3,Radius)==FALSE)
					{
						imapno = imapdefaultno;
						subframe = 16;
						g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,(Radius*255)/MaxRadius);
						if (subcounter < subdepth)
						{
							RSeed = 255 - RSeed;
							RSeed *= subcounter;
							RSeed /= subdepth;

							if (RSeed < 32)
							{
								RSeed = Noise(wXStart+subcounter,wYStart+subcounter,wZStart+subcounter);
								RSeed = (RSeed*2)>>8;

								subframe = (12*subcounter)/subdepth;
								subframe += RSeed;
								imapno = imap2no;
							}
						}

						R3DVERTEX *pRVert;
						g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),4,pRVert);
						dopoint0.ix=text_minx[subframe];
						dopoint0.iy=text_miny[subframe];
						dopoint1.ix=text_maxx[subframe];
						dopoint1.iy=text_miny[subframe];
						dopoint2.ix=text_maxx[subframe];
						dopoint2.iy=text_maxy[subframe];
						dopoint3.ix=text_minx[subframe];
						dopoint3.iy=text_maxy[subframe];
						*pRVert++=dopoint0;
						*pRVert++=dopoint1;
						*pRVert++=dopoint2;
						*pRVert++=dopoint3;
						g_lpLib3d->EndPoly();

					}
				}
			}

			dopointRoot.bodyx.f += RelX;
			dopointRoot.bodyy.f += RelY;
  			dopointRoot.bodyz.f += RelZ;

			xDelta += XoffGap;
			yDelta += YoffGap;

			wXStart += wXStep;
			wYStart += wYStep;
			wZStart += wZStep;

			subcounter += subincrement;
		}

		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);
	}
}

void	shape::FadeParticleCylinderImapd(UWord	vertex0,
									UWord	vertex1,
									SWord	xoff0, SWord yoff0,
									SWord	xoff1, SWord yoff1,
									UWord	density,
									SWord	MaxRadius,
									MyGroundVectorPtr	WCylStartP,
									MyGroundVectorPtr	WCylEndP,
									SWord	Imap,
									SWord	minx, SWord  miny,
									SWord	iW, SWord iH,
									SWord	transdepth)
{
	DoPointStruc dopoint0,dopoint1,dopoint2,dopoint3,dopointRoot,dptmp1,dptmp2;
 	Bool	oldcross;
	Float	RelX, RelY, RelZ;
	UWord	counter;
	SLong	xDelta,yDelta;
	SLong	RandxDelta,RandyDelta;
	SLong	xDeltCap,yDeltCap;
	UWord	RSeed;
	SLong	XoffGap;
	SLong	YoffGap;
	SLong	Radius, Radius3d;
	ImageMapNumber imapno = (ImageMapNumber)Imap;
	SWord	maxx, maxy;
	SWord	HalfRadius = MaxRadius>>1;
	SLong	wXStep, wYStep, wZStep;	  
	SLong	wXStart, wYStart, wZStart;
	SLong	MaxDist, Dist;			  
	SLong	depth;					  

	maxx = minx + iW;
	maxy = miny + iH;

	bool	isFlipped;
	if (newco[vertex1].bodyz.f > newco[vertex0].bodyz.f)
	{													
		SLong	vswap = vertex0;						
		vertex0 = vertex1;								
		vertex1 = vswap;								

		isFlipped = true;

		MyGroundVectorPtr	pSwap = WCylStartP;
		WCylStartP = WCylEndP;
		WCylEndP = pSwap;

		SWord	offswapx, offswapy;
		offswapx = xoff0;
		offswapy = yoff0;

		xoff0 = xoff1;
		yoff0 = yoff1;

		xoff1 = offswapx;
		yoff1 = offswapy;

	}  
	else
		isFlipped = false;

	wXStart = WCylStartP->gx;
	wYStart = WCylStartP->gy;
	wZStart = WCylStartP->gz;

	dopointRoot = newco[vertex0];										
   	dopoint2 = newco[vertex1];

	SLong	subcounter;
	SLong	subincrement;

	RelX = dopoint2.bodyx.f - dopointRoot.bodyx.f;
	RelY = dopoint2.bodyy.f - dopointRoot.bodyy.f;
	RelZ = dopoint2.bodyz.f - dopointRoot.bodyz.f;

	D3DVALUE hypdist=RelX*RelX+RelY*RelY+RelZ*RelZ;

	if (hypdist)
	{
		_asm {	fld hypdist;
				fsqrt;
				fstp hypdist;
		}

		SLong	traillength = SLong(hypdist);
		SLong	realFade;

		depth = (traillength*density) / HalfRadius;
		depth >>= 15;							   
		if (depth <= 0)	depth = 1;				   

		if (isFlipped)
		{
			subcounter = depth;
			subincrement = -1;
		}
		else
		{
			subcounter = 0;
			subincrement = 1;
		}

		wXStep = (WCylEndP->gx - wXStart) / depth;
		wYStep = (WCylEndP->gy - wYStart) / depth;
		wZStep = (WCylEndP->gz - wZStart) / depth;

		XoffGap = (xoff1 - xoff0)/depth;
		YoffGap = (yoff1 - yoff0)/depth;

		Float	tmpdepth = 1. / Float(depth);
		RelX *= tmpdepth;
		RelY *= tmpdepth;
		RelZ *= tmpdepth;

		xDelta = xoff0;
		yDelta = yoff0;

		for (counter = 0; counter < depth; counter++)
		{
			xDeltCap = xDelta << 1;
			yDeltCap = yDelta << 1;

			RSeed = Noise(wXStart,wYStart,wZStart);
			
			RandxDelta = RSeed * xDeltCap;
			RandxDelta >>= 8;
			RandxDelta -= xDelta;

			RandyDelta = RSeed * yDeltCap;
			RandyDelta >>= 8;
			RandyDelta -= yDelta;

			dopoint0 = dopointRoot;
			dopoint0.bodyx.f += RandxDelta;
			dopoint0.bodyy.f += RandyDelta;

			if (dopoint0.bodyz.f > 100)	
			{
				dopoint1 = dopoint2 = dopoint3 = dopoint0;

				xDeltCap >>= 1;
				yDeltCap >>= 1;
				xDeltCap = (xDeltCap<0)?-xDeltCap:xDeltCap;
				yDeltCap = (yDeltCap<0)?-yDeltCap:yDeltCap;

				if (xDeltCap || yDeltCap)
				{
					if (xDeltCap > yDeltCap)
					{
						MaxDist = xDeltCap;
						Dist = (RandxDelta<0)?-RandxDelta:RandxDelta;
					}
					else
					{
						MaxDist = yDeltCap;
						Dist = (RandyDelta<0)?-RandyDelta:RandyDelta;
					}

					Dist = MaxDist - Dist;

					Radius = 2 + ((Dist*MaxRadius)/MaxDist);
		
					if (ClipSphere(dopoint0,dopoint1,dopoint2,dopoint3,Radius)==FALSE)
					{
						realFade = (Radius*255)/MaxRadius;
						realFade = (realFade*subcounter)/depth;

						R3DVERTEX *pRVert;
						g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,realFade);
						g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),4,pRVert);
						*pRVert++=dopoint0;
						*pRVert++=dopoint1;
						*pRVert++=dopoint2;
						*pRVert++=dopoint3;
						g_lpLib3d->EndPoly();

					}
				}
			}

			dopointRoot.bodyx.f += RelX;
			dopointRoot.bodyy.f += RelY;
  			dopointRoot.bodyz.f += RelZ;

			xDelta += XoffGap;
			yDelta += YoffGap;

			wXStart += wXStep;
			wYStart += wYStep;
			wZStart += wZStep;

			subcounter += subincrement;
		}

		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);
	}
}

