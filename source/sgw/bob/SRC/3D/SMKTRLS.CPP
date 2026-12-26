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
	#include 	"MYERROR.H"
	#include 	"PALETTE.H"
	#include	"MYANGLES.H"
	#include	"WORLDINC.H"

	#include	"3DDEFS.H"
	#include	"3DCOM.H"	 
#define MATRIX_CODE_REQ
	#include	"MATRIX.H"
	#include	"POLYGON.H"
	#include "FASTMATH.H"

	#include	"MYMATH.H"
	#include	"VIEWSEL.H"
	#include "RANGES.H"
	#include	"SPEED.H"
	#include	"SHPINSTR.H"
	#include	"MODINST.H"
	#include	"IMAGEMAP.G"
	#include	"IMAGEMAP.H"
	#include	"VIEWSEL.H"
	#include	"SMKTRLS.H"

TrailInfo	Smoke_Trails;

void	TrailInfo::SetViewPoint(ViewPoint*	vpnt)
{
	vp = vpnt;
}

void	TrailInfo::SetVisibility(float	fdx, float fdy, float fdz, float linelen)
{
}

void	TrailInfo::CalcCylinder()
{
	flipped = false;

	if (wasLine)
	{
		g_lpLib3d->CylinderOffsets(newco[0],newco[0],radius,xoff1,yoff1,dpbacktrans);

		xoff1 = yoff1 = 0;
		wasLine = false;
	}

	xoff0 = xoff1;
	yoff0 = yoff1;

	dpfronttrans = dpbacktrans;

	g_lpLib3d->CylinderOffsets(dpfronttrans,newco[1],radius,xoff1,yoff1,dpbacktrans);

	if (traillength)
	{
		float	fscr_z = 1./dpfronttrans.getPosZ();
		float	bscr_z = 1./dpbacktrans.getPosZ();
		float	fscr_x = dpfronttrans.getPosX()*fscr_z;
		float	fscr_y = dpfronttrans.getPosY()*fscr_z;
		float	bscr_x = dpbacktrans.getPosX()*bscr_z;
		float	bscr_y = dpbacktrans.getPosY()*bscr_z;
		float	av_z = (fscr_z + bscr_z)*.5;
		float	scaletrail = float(traillength)*av_z;
		float	dsx = fscr_x-bscr_x;
		float	dsy = fscr_y-bscr_y;
 		float	linescale;
 
		linescale = (fastMath.FastSqrt(dsx*dsx+dsy*dsy)*100.0) / scaletrail;

		fastMath.FloatToInt(&visibility,linescale);
		
	}
}

void	TrailInfo::DuffButNecessary()
{
	wasLine = true;
}	

void	TrailInfo::Init()
{
	g_lpLib3d->CylinderOffsets(newco[0],newco[0],radius,xoff1,yoff1,dpbacktrans);
	g_lpLib3d->CylinderOffsets(dpbacktrans,newco[1],radius,xoff1,yoff1,dpfronttrans);

	wasLine = false;
}

void	TrailInfo::CheckNearest()
{
#ifndef _REDO_ME2_
	if (dpbacktrans.getPosZ() > dpfronttrans.getPosZ())
	{						
		flipped = true;
		
		bak_vertex0 = vertex0;
		bak_vertex1 = vertex1;

		bak_WCylStartP=WCylStartP;
		bak_WCylEndP=WCylEndP;

		bak_xoff0=xoff0;
		bak_yoff0=yoff0;

		bak_xoff1=xoff1;
		bak_yoff1=yoff1;

		bak_oldradius=oldradius;
		bak_radius=radius;

		bak_dpfronttrans = dpfronttrans;
		bak_dpbacktrans = dpbacktrans;

		dpfronttrans = dpbacktrans;
		dpbacktrans = bak_dpfronttrans;

		vertex0 = vertex1;								
		vertex1 = bak_vertex0;								

		WCylStartP = WCylEndP;
		WCylEndP = bak_WCylStartP;

		xoff0 = xoff1;
		yoff0 = yoff1;

		xoff1 = bak_xoff0;
		yoff1 = bak_yoff0;

		oldradius = radius;
		radius = bak_oldradius;
	}
#endif
}

void	TrailInfo::Restore()
{
	if (flipped)
	{
		vertex0 = bak_vertex0;
		vertex1 = bak_vertex1;

		WCylStartP = bak_WCylStartP;
		WCylEndP = bak_WCylEndP;

		xoff0 = bak_xoff0;
		yoff0 = bak_yoff0;

		xoff1 = bak_xoff1;
		yoff1 = bak_yoff1;

		oldradius = bak_oldradius;
		radius = bak_radius;

		dpfronttrans = bak_dpfronttrans;
		dpbacktrans = bak_dpbacktrans;
	}
}

void	TrailInfo::ParticleStreamImapd()
{
#ifndef _REDO_ME2_
	DoPointStruc dopointRoot;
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
	ImageMapNumber imapno = (ImageMapNumber) imagemap0;				
	SWord	maxx, maxy;
	SLong	MaxRadius;											
	SLong	wXStep, wYStep, wZStep;								
	SLong	wXStart, wYStart, wZStart;							
	SLong	MaxDist, Dist;
	SLong	RadStep;
	ULong	thetime = 0;
	SLong	depth;
	SLong	StartRadius = oldradius;
	SLong	EndRadius = radius;
	DoPointStruc sphco;
const	int	shiftFactor = 8;
	
	MaxRadius = StartRadius<<shiftFactor;

	wXStart = WCylStartP->gx;									
	wYStart = WCylStartP->gy;									
	wZStart = WCylStartP->gz;

	dopointRoot = dpfronttrans;								

	RelX = dpbacktrans.getPosX() - dpfronttrans.getPosX();
	RelY = dpbacktrans.getPosY() - dpfronttrans.getPosY();
	RelZ = dpbacktrans.getPosZ() - dpfronttrans.getPosZ();

	if (traillength)
	{
		SLong	avradius = (StartRadius + EndRadius)>>1;

		avradius++;												

		depth = traillength / avradius;							
		depth <<= 7;											
		depth /= distance;									
		if (depth <= 0)	depth = 1;								

		RadStep = ((EndRadius - StartRadius)<<shiftFactor)/depth;

		wXStep = (WCylEndP->gx - wXStart) / depth;					
		wYStep = (WCylEndP->gy - wYStart) / depth;					
		wZStep = (WCylEndP->gz - wZStart) / depth;					

		if (vp)		thetime = vp->TimeOfDay();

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
			RSeed = SHAPE.Noise(wXStart,wYStart,wZStart);

			RandxDelta = RSeed*xDelta;
			RandxDelta >>= 7;
			RandxDelta -= xDelta;
			RandxDelta >>= 2;

			RandyDelta = RSeed*yDelta;
			RandyDelta >>= 7;
			RandyDelta -= yDelta;
			RandyDelta >>= 2;

			sphco = dopointRoot;
			sphco.incPos( RandxDelta, RandyDelta, 0.0 );

			RSeed -= 128;
			RSeed = (RSeed<0)?-RSeed:RSeed;
			RSeed = 128 - RSeed;

			Radius = MaxRadius * RSeed;
			Radius >>= 8;
			Radius += (MaxRadius >> 1);
			Radius >>= shiftFactor;

			g_lpLib3d->DrawTransformedSphere(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),sphco,Radius,ANGLES_0Deg,minix0,miniy0,maxix0,maxiy0);

			dopointRoot.incPos( RelX, RelY, RelZ );

			xDelta += XoffGap;
			yDelta += YoffGap;

			wXStart += wXStep;
			wYStart += wYStep;
			wZStart += wZStep;

			MaxRadius += RadStep;
		}

		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);
	}
#endif
}

void	TrailInfo::ParticleCylinderImapd()
{
#ifndef _REDO_ME2_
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
	ImageMapNumber imapno = (ImageMapNumber) imagemap0;				
	SWord	maxx, maxy;
	SLong	MaxRadius = maxradius;
	SWord	HalfRadius = MaxRadius>>1;							
	SLong	wXStep, wYStep, wZStep;								
	SLong	wXStart, wYStart, wZStart;							
	SLong	MaxDist, Dist;										
	SLong	depth;												
	DoPointStruc	sphco;

	wXStart = WCylStartP->gx;									
	wYStart = WCylStartP->gy;									
	wZStart = WCylStartP->gz;									

	dopointRoot = dpfronttrans;
	dopoint2 = dpbacktrans;

	RelX = dopoint2.getPosX() - dopointRoot.getPosX();
	RelY = dopoint2.getPosY() - dopointRoot.getPosY();
	RelZ = dopoint2.getPosZ() - dopointRoot.getPosZ();

	if (traillength)
	{
		Float	fDepth;

		depth = (traillength*pixpercyl) / HalfRadius;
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

			RSeed = SHAPE.Noise(wXStart,wYStart,wZStart);

			RandxDelta = RSeed * xDeltCap;
			RandxDelta >>= 8;
			RandxDelta -= xDelta;

			RandyDelta = RSeed * yDeltCap;
			RandyDelta >>= 8;
			RandyDelta -= yDelta;

			sphco = dopointRoot;
			sphco.incPos( RandxDelta, RandyDelta, 0.0 );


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
	
				g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,(Radius*255)/MaxRadius);
				g_lpLib3d->DrawTransformedSphere(HMATERIAL(Image_Map.GetImageMapPtr(imapno)),sphco,Radius,ANGLES_0Deg,minix0,miniy0,maxix0,maxiy0);
			}

			dopointRoot.incPos( RelX, RelY, RelZ );


			xDelta += XoffGap;
			yDelta += YoffGap;

			wXStart += wXStep;
			wYStart += wYStep;
			wZStart += wZStep;
		}

		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);
	}
#endif
}

void TrailInfo::imaptrailcylWrapped()
{
#ifndef _REDO_ME2_
	ULong	thewidth, theheight;
	DoPointStruc dopoint0,dopoint1,dopoint2,dopoint3,oldpoint,sphco;
 	Bool	oldcross;
	SLong	nopixels;
	SLong	dx,dy,dz;
	Bool	dosphere = FALSE;
	Bool	nocyl = FALSE;

  	ImageMapDescPtr imptr = Image_Map.GetImageMapPtr((ImageMapNumber)imagemap0);
	minix0 = 0;
	maxix0 = imptr->w;
 
   	dopoint0 = dopoint1 = dpfronttrans;
   	oldpoint = dopoint2 = dopoint3 = dpbacktrans;

	if (traillength)
	{
		dx = dopoint0.getPosX() - dopoint2.getPosX();
		dy = dopoint0.getPosY() - dopoint2.getPosY();
		dz = dopoint0.getPosZ() - dopoint2.getPosZ();

		nopixels = traillength >> 3;
		nopixels = nopixels / maxix0;
		if (nopixels)
			maxix0 = maxix0 * nopixels;

		if (visibility > 4)
		{
			if (visibility < 75)
				dosphere = TRUE;
		}
		else
		{
			nocyl = TRUE;
			dosphere = TRUE;
		}

		if (!nocyl)
			g_lpLib3d->DrawTransformedCylinder(HMATERIAL(imptr),dpfronttrans,dpbacktrans,xoff0,yoff0,xoff1,yoff1,minix0,miniy0,maxix0,maxiy0);

		if (dosphere && imagemap1)
		{

			g_lpLib3d->DrawTransformedSphere(HMATERIAL(Image_Map.GetImageMapPtr((ImageMapNumber)imagemap1)),dpbacktrans,radius,ANGLES_0Deg,minix1,miniy1,maxix1,maxiy1);
		}
	}
	else
	{
		if (imagemap1)
		{
			sphco = oldpoint;

			sphco.setPosition( 
				( dopoint0.getPosX() + dopoint2.getPosX() )/2,
				( dopoint0.getPosY() + dopoint2.getPosY() )/2,
				( dopoint0.getPosZ() + dopoint2.getPosZ() )/2
				);

			g_lpLib3d->DrawTransformedSphere(HMATERIAL(Image_Map.GetImageMapPtr((ImageMapNumber)imagemap1)),sphco,radius,ANGLES_0Deg,minix1,miniy1,maxix1,maxiy1);
		}
	}
#endif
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

void	TrailInfo::DblParticleCylinderImapd()
{
#ifndef _REDO_ME2_
	DoPointStruc dopoint2,dopointRoot;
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
	ImageMapNumber imapdefaultno = (ImageMapNumber) imagemap0;
	ImageMapNumber imap2no = FIREFAD1NO;
	ImageMapNumber imapno;
	SWord	maxx, maxy;
	SWord	HalfRadius = maxradius*.5;
	SLong	wXStep, wYStep, wZStep;	  
	SLong	wXStart, wYStart, wZStart;
	SLong	MaxDist, Dist;			  
	SLong	depth;					  
	SWord	minx = minix0;
	SWord	miny = miniy0;
	DoPointStruc	sphco;

	maxx = maxix0;
	maxy = maxiy0;

	wXStart = WCylStartP->gx;
	wYStart = WCylStartP->gy;
	wZStart = WCylStartP->gz;

	dopointRoot = dpfronttrans;										
   	dopoint2 = dpbacktrans;

	SLong	subcounter;
	SLong	subincrement;
	SLong	subframe;

	RelX = dopoint2.getPosX() - dopointRoot.getPosX();
	RelY = dopoint2.getPosY() - dopointRoot.getPosY();
	RelZ = dopoint2.getPosZ() - dopointRoot.getPosZ();

	if (traillength)
	{
		SLong	subdepth;
		ImageMapDescPtr	imptr = Image_Map.GetImageMapPtr(imap2no);
		SLong	nofx = imptr->w / maxix1;
		SLong	stepy,stepx;
		SWord	text_minx[17];
		SWord	text_miny[17];
		SWord	text_maxx[17];
		SWord	text_maxy[17];

		for (int tmpframe=0; tmpframe < 16; tmpframe++)
		{
			stepy = tmpframe / nofx;
			stepx = tmpframe - (stepy*nofx);

			text_minx[tmpframe] = minix1 + (stepx*maxix1);
			text_miny[tmpframe] = miniy1 + (stepy*maxiy1);
			text_maxx[tmpframe] = text_minx[tmpframe] + maxix1;
			text_maxy[tmpframe] = text_miny[tmpframe] + maxiy1;
		}

		text_minx[16] = minx;
		text_miny[16] = miny;
		text_maxx[16] = maxx;
		text_maxy[16] = maxy;

		depth = (traillength*pixpercyl) / HalfRadius;
		depth >>= 15;							   
		if (depth <= 0)	depth = 1;				   

		subdepth = depth/3;
		if (flipped)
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

			RSeed = SHAPE.Noise(wXStart,wYStart,wZStart);
			
			RandxDelta = RSeed * xDeltCap;
			RandxDelta >>= 8;
			RandxDelta -= xDelta;

			RandyDelta = RSeed * yDeltCap;
			RandyDelta >>= 8;
			RandyDelta -= yDelta;

			sphco = dopointRoot;
			sphco.incPos( RandxDelta, RandyDelta, 0.0 );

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

				Radius = 2 + ((Dist*maxradius)/MaxDist);
	
				imapno = imapdefaultno;
				subframe = 16;
				g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,(Radius*255)/maxradius);
				if (subcounter < subdepth)
				{
					RSeed = 255 - RSeed;
					RSeed *= subcounter;
					RSeed /= subdepth;

					if (RSeed < 32)
					{
						RSeed = SHAPE.Noise(wXStart+subcounter,wYStart+subcounter,wZStart+subcounter);
						RSeed = (RSeed*2)>>8;

						subframe = (12*subcounter)/subdepth;
						subframe += RSeed;
						imapno = imap2no;
					}
				}

				g_lpLib3d->DrawTransformedSphere(	HMATERIAL(Image_Map.GetImageMapPtr(imapno)),
										sphco,
										Radius,
										ANGLES_0Deg,
										text_minx[subframe],
										text_miny[subframe],
										text_maxx[subframe],
										text_maxy[subframe]	);
			}

			dopointRoot.incPos( RelX, RelY, RelZ );


			xDelta += XoffGap;
			yDelta += YoffGap;

			wXStart += wXStep;
			wYStart += wYStep;
			wZStart += wZStep;

			subcounter += subincrement;
		}

		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);
	}
#endif
}

void	TrailInfo::FadeParticleCylinderImapd()
{
#ifndef _REDO_ME2_
	DoPointStruc sphco,dopoint2,dopointRoot;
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
	ImageMapNumber imapno = (ImageMapNumber)imagemap0;
	SWord	maxx, maxy;
	SWord	HalfRadius = maxradius*.5;
	SLong	wXStep, wYStep, wZStep;	  
	SLong	wXStart, wYStart, wZStart;
	SLong	MaxDist, Dist;			  
	SLong	depth;					  

	wXStart = WCylStartP->gx;
	wYStart = WCylStartP->gy;
	wZStart = WCylStartP->gz;

	dopointRoot = dpfronttrans;										
   	dopoint2 = dpbacktrans;

	SLong	subcounter;
	SLong	subincrement;

	RelX = dopoint2.getPosX() - dopointRoot.getPosX();
	RelY = dopoint2.getPosY() - dopointRoot.getPosY();
	RelZ = dopoint2.getPosZ() - dopointRoot.getPosZ();


	if (traillength)
	{
		SLong	realFade;

		depth = (traillength*pixpercyl) / HalfRadius;
		depth >>= 15;							   
		if (depth <= 0)	depth = 1;				   

		if (flipped)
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

			RSeed = SHAPE.Noise(wXStart,wYStart,wZStart);
			
			RandxDelta = RSeed * xDeltCap;
			RandxDelta >>= 8;
			RandxDelta -= xDelta;

			RandyDelta = RSeed * yDeltCap;
			RandyDelta >>= 8;
			RandyDelta -= yDelta;

			sphco = dopointRoot;
			sphco.incPos( RandxDelta, RandyDelta, 0.0 );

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

				Radius = 2 + ((Dist*maxradius)/MaxDist);
	
				realFade = (Radius*255)/maxradius;
				realFade = (realFade*subcounter)/depth;

				g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,realFade);
				g_lpLib3d->DrawTransformedSphere(	HMATERIAL(Image_Map.GetImageMapPtr(imapno)),
										sphco,
										Radius,
										ANGLES_0Deg,
										minix0,
										miniy0,
										maxix0,
										maxiy0	);
			}

			dopointRoot.incPos( RelX, RelY, RelZ );

			xDelta += XoffGap;
			yDelta += YoffGap;

			wXStart += wXStep;
			wYStart += wYStep;
			wZStart += wZStep;

			subcounter += subincrement;
		}

		g_lpLib3d->SetGlobal(TOGGLE_GLOBALALPHA,SMOKED_OFF);
	}
#endif
}

