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

#define WIN32_LEAN_AND_MEAN

#include	<stdio.h>
#include	<stdlib.h>

#include	"DOSDEFS.H"

#include 	<windows.h>
#include 	<windowsx.h>
#include 	<mmsystem.h>

#include	<ddraw.h>

#include	"MYERROR.H"

#include	"DISPLAY.H"

#include "MATHASM.H"

#include	"WIN3D.H"

#include "MATHASM.H"

#define DDSCAPS_LOCALVIDMEM 0x00000000l

#define		WINDOWED_PALETTE

inline void directdraw_ClearSurface(LPDIRECTDRAWSURFACE pDDS)
{
	LPDIRECTDRAWSURFACE lpDDS=pDDS;
	if (!lpDDS->IsLost())
		while (lpDDS!=NULL)
		{
			HRESULT hr;
			DDSURFACEDESC sd;
			DDSCAPS sc;
			sc.dwCaps=DDSCAPS_BACKBUFFER;
			memset(&sd,0,sizeof(sd));
			sd.dwSize=sizeof(sd);
			do{hr=lpDDS->Lock(NULL,&sd,DDLOCK_SURFACEMEMORYPTR|DDLOCK_WAIT,NULL);}
			while (hr!=DD_OK);
			ULong sw=sd.dwWidth>>1;

			if (sd.lPitch!=0){
				UByte* pDst=(UByte*)sd.lpSurface;
				for (SLong i=sd.dwHeight;i>0;i--){
					ULong* pDst2=(ULong*)pDst;
					for (SLong j=sw;j>0;j--) *pDst2++=ULong(0);
					pDst+=sd.lPitch;
				}
			}
			else{
				ULong* pDst=(ULong*)sd.lpSurface;
				for (SLong i=sw*sd.dwHeight;i>0;i--) *pDst++=ULong(0);
			}
			lpDDS->Unlock(sd.lpSurface);
			hr=lpDDS->GetAttachedSurface(&sc,&lpDDS);
		}
}

static LogicalPtr
bupLogicalScreenPtr=NULL;

extern UWord polyRedBits,polyRedShift,polyGreenBits,polyGreenShift,polyBlueBits,polyBlueShift;

void	Display::XX_SetGraphicsMode()
{
	LogicalPtr	oldscreenaddr;
	int			oldbytesperscanline;
	int			oldbytesperpixel;
	int			oldscalex;
	int			oldscaley;

	if (bupLogicalScreenPtr!=NULL)
	{
		oldscreenaddr=logicalscreenptr;
		oldbytesperscanline=BytesPerScanLine;
		oldbytesperpixel=BytesPerPixel;
		oldscalex=virtualXscale;
		oldscaley=virtualYscale;

	}

	prevmodeAX = 0;

	VirtualMinX = 0;
	VirtualWidth  = FULLW;
	VirtualMinY = 0;
	VirtualHeight = FULLH;

	DD.pScreenB = (UByteP)NULL;

	ULong res;

	res = SetDirectDrawMode (DD.DDModes[DD.DDCurrMode]);

	if (res == 0)
	{
	}
	else
	{
		logicalscreenptr = (LogicalPtr)FALSE;
	}

	BytesPerPixel = DD.DDModes[DD.DDCurrMode].colourdepth/8;

	if (BytesPerPixel!=1)
	{
		DWORD	bits,shift,mask;

		for (	shift=0,
				mask =DD.lpddsd->ddpfPixelFormat.dwRBitMask;
				!(mask & 1);
				shift++,
				mask>>=1);

		for (	bits=0; mask & 1; bits++, mask>>=1);
			
		polyRedBits = RedBits = bits;		polyRedShift = RedShift = shift;

		for (	shift=0,
				mask =DD.lpddsd->ddpfPixelFormat.dwGBitMask;
				!(mask & 1);
				shift++,
				mask>>=1);

		for (	bits=0; mask & 1; bits++, mask>>=1);

		polyGreenBits = GreenBits = bits;	polyGreenShift = GreenShift = shift;

		for (	shift=0,
				mask =DD.lpddsd->ddpfPixelFormat.dwBBitMask;
				!(mask & 1);
				shift++,
				mask>>=1);

		for (	bits=0; mask & 1; bits++, mask>>=1);

		polyBlueBits = BlueBits = bits;	polyBlueShift = BlueShift = shift;
	}

	ChangeBytesPerScanLine ();

	RECT	rect;
	if (!DD.lpDirectDD->isFullScreen()){
		::GetWindowRect(DD.hWnd,&rect);
	}
	else{
	 	rect.top=rect.left=0;
		rect.bottom=DD.DDModes[DD.DDCurrMode].height;
		rect.right=DD.DDModes[DD.DDCurrMode].width;
	}

	int	window_width = rect.right - rect.left;
	int	window_height = rect.bottom - rect.top;

	PhysicalMinX = 0;
	PhysicalWidth = window_width;
	PhysicalMinY = 0;
	PhysicalHeight = window_height;

	virtualXscale = (FULLW+window_width-1) / window_width;
	virtualYscale = (FULLH+window_height-1) / window_height;

	if (DD.PaletteBuffer==NULL)
		DD.PaletteBuffer = new MYPALETTEENTRY [256];

	if (bupLogicalScreenPtr!=NULL && (int)oldscreenaddr!=-1)
	{
		Window* window;

		window=(Window*)windowlink;

		while (window)
		{
			if (window->logicalscreenptr!=oldscreenaddr)
			{
				int	oldx=window->logicalscreenptr-oldscreenaddr;
				int	oldy=oldx/oldbytesperscanline;
				oldx=oldx%oldbytesperscanline;
				oldx=oldx/oldbytesperpixel;

				oldx*=oldscalex;
				oldy*=oldscaley;
				oldx/=virtualXscale;
				oldy/=virtualYscale;

				oldx =	oldx*BytesPerPixel+
						oldy*BytesPerScanLine;

				window->logicalscreenptr=logicalscreenptr + oldx;
			}
			else
				window->logicalscreenptr=logicalscreenptr;

			window->NumberOfScreens=NumberOfScreens;
			window->virtualXscale*=virtualXscale;
			window->virtualXscale/=oldscalex;
			window->virtualYscale*=virtualYscale;
			window->virtualYscale/=oldscaley;

			window->BytesPerScanLine=BytesPerScanLine;
			window->BytesPerPixel   =BytesPerPixel;
			window->NumberOfScreens	=NumberOfScreens;
			window->PhysicalWidth=	window->VirtualWidth	/window->virtualXscale;
			window->PhysicalHeight=	window->VirtualHeight	/window->virtualYscale;
			window->PhysicalMinX=	window->VirtualMinX		/window->virtualXscale;
			window->PhysicalMinY=	window->VirtualMinY		/window->virtualYscale;
			window->PhysicalMaxX=window->PhysicalMinX+window->PhysicalWidth-1;
			window->PhysicalMaxY=window->PhysicalMinY+window->PhysicalHeight-1;
			window->VirtualWidth	=window->PhysicalWidth		*window->virtualXscale;
			window->VirtualHeight	=window->PhysicalHeight		*window->virtualYscale;
			window->VirtualMinX		=window->PhysicalMinX		*window->virtualXscale;
			window->VirtualMinY		=window->PhysicalMinY		*window->virtualYscale;


			window->RedBits			=RedBits;
			window->GreenBits		=GreenBits;
			window->BlueBits 		=BlueBits;
			window->RedShift		=RedShift;
			window->GreenShift		=GreenShift;
			window->BlueShift 		=BlueShift;

			window=(Window*)window->windowlink;
		}

	}
}

void	Display::XX_ScreenFlip()
{
	RECT 	rect;
	DDBLTFX	ddbltfx;
	HRESULT ddrval;

	if (DD.ModeX)	return;

	switch (NumberOfScreens)
	{
	case 0:
	break;
	case 1:

		::GetWindowRect(DD.hWnd,&rect);

		ddbltfx.dwSize = sizeof (DDBLTFX);

		ddrval = DD.lpDDSPrimary->Blt(	&rect,
										DD.lpDDSBack,
										NULL,
										DDBLT_WAIT,
										&ddbltfx);
		if (ddrval != DD_OK)
		{
		}

	break;

	case 2:
		if (DD.lpDDSPrimary)
		    ddrval=DD.lpDDSPrimary->Flip ( NULL, DDFLIP_WAIT );
	break;

	case 3:
		if (DD.lpDDSPrimary)
		    DD.lpDDSPrimary->Flip ( DD.Screens[DD.DDSpareScreen],
									DDFLIP_WAIT );
		if (++DD.DDOnScreen == 4) 		DD.DDOnScreen = 1;
		if (++DD.DDSpareScreen == 4) 	DD.DDSpareScreen = 1;
		if (++DD.DDLogicalScreen == 4) 	DD.DDLogicalScreen = 1;

	break;

	}
}

void Display::EnableGUI (Bool Ctrl)
{
	if (DD.ModeX)	return;

	HRESULT res;

	res = DD.lpDD2->FlipToGDISurface ();
}

void	Display::XX_PalChange()
{
	if (Palette)
	{
		ULong n;

		LPPALETTEENTRY pDDPal;
		char * pMyPal;

		pDDPal = (LPPALETTEENTRY)DD.PaletteBuffer;
		pMyPal = (char *)Palette;

		for (int index = 0 ; index < 256 ; index ++)
		{ 
 			pDDPal[index].peFlags = PC_NOCOLLAPSE|PC_RESERVED; 
			pDDPal[index].peRed = *pMyPal++; 
			pDDPal[index].peGreen = *pMyPal++; 
			pDDPal[index].peBlue = *pMyPal++; 
		} 

		if (DD.lpDirect3D!=NULL)	DD.lpDirect3D->SetPalette(&DD,(UByte*)Palette);
		else
		{
			UWord* plup=(UWord*)GetPaletteTable();
			UByte* palp=(UByte*)Palette;

			UWord redMask,greenMask,blueMask;
			SWord redShift1,greenShift1,blueShift1;
			SWord redShift2,greenShift2,blueShift2;

			GetColourInfo(	redMask,redShift1,redShift2,
							greenMask,greenShift1,greenShift2,
							blueMask,blueShift1,blueShift2);

			for (int j=0;j<direct_3d::MAX_PALS;j++)
				for (int i=255;i>=0;i--)
				{
					UWord red,green,blue;
					red=UWord(*palp++)&0xFF;
					green=UWord(*palp++)&0xFF;
					blue=UWord(*palp++)&0xFF;
					red=((red>>redShift2)&redMask);
					green=((green>>greenShift2)&greenMask);
					blue=((blue>>blueShift2)&blueMask);
					*plup++=(red<<redShift1)+(green<<greenShift1)+(blue<<blueShift1);
				}
		}
	}
}

Bool	Display::XX_CopyP2L(LogicalPtr	T, int W,int H)
{
	if (DD.ModeX)	return FALSE;

	RECT rect;
	DDBLTFX	ddbltfx;

	LogicalPtr	S;

	HRESULT ddrval;

	rect.top = (T - logicalscreenptr) / BytesPerScanLine;
	rect.left = ((T - logicalscreenptr) - (rect.top * BytesPerScanLine)) / BytesPerPixel;
	rect.right = rect.left + W;
	rect.bottom = rect.top + H;

	ddbltfx.dwSize = sizeof (DDBLTFX);

	if (NumberOfScreens == 2)
	{

		if (ScreenNumOnLogical)
			ddrval = DD.lpDDSPrimary->Blt(	&rect,
											DD.lpDDSBack,
											&rect,
											DDBLT_WAIT |
											DDBLT_KEYSRC,
											&ddbltfx);
		else
			ddrval = DD.lpDDSBack->Blt(	&rect,
										DD.lpDDSPrimary,
										&rect,
										DDBLT_WAIT |
										DDBLT_KEYSRC,
										&ddbltfx);

		if (ddrval == DD_OK)	return TRUE;

		if (ScreenNumOnLogical)
		{
			while (DD.lpDDSBack->Lock(	NULL,
										DD.lpddsd,
										DDLOCK_SURFACEMEMORYPTR |
										DDLOCK_WAIT,
										NULL) != DD_OK) {};

			S = (LogicalPtr)DD.lpddsd->lpSurface;

			DD.lpDDSBack->Unlock (DD.lpddsd->lpSurface );
		}	
		else
		{
			while (DD.lpDDSPrimary->Lock(	NULL,
											DD.lpddsd,
											DDLOCK_SURFACEMEMORYPTR |
											DDLOCK_WAIT,
											NULL) != DD_OK) {};

			S = (LogicalPtr)DD.lpddsd->lpSurface;

			DD.lpDDSPrimary->Unlock (DD.lpddsd->lpSurface );
		}

		S+=(T-logicalscreenptr);

		ULong	wd=1+(W+3)/4;
		ULong	bps=BytesPerScanLine;

		H++;
		while (--H!=0)
		{

			repmovsd(S,T,wd);
			S+=bps;
			T+=bps;
		}

	}
	else if (NumberOfScreens == 3)
	{

		if (ScreenNumOnLogical)
			ddrval = DD.lpDDSPrimary->Blt(	&rect,
											DD.lpDDSBack,
											&rect,
											DDBLT_WAIT |
											DDBLT_KEYSRC,
											&ddbltfx);
		else
			ddrval = DD.lpDDSBack2->Blt(	&rect,
											DD.lpDDSPrimary,
											&rect,
											DDBLT_WAIT |
											DDBLT_KEYSRC,
											&ddbltfx);

		if (ddrval == DD_OK)	return TRUE;

		if (ScreenNumOnLogical)
		{
			while (DD.lpDDSBack2->Lock(	NULL,
										DD.lpddsd,
										DDLOCK_SURFACEMEMORYPTR |
										DDLOCK_WAIT,
										NULL) != DD_OK) {};

			S = (LogicalPtr)DD.lpddsd->lpSurface;

			DD.lpDDSBack2->Unlock (DD.lpddsd->lpSurface );
		}	
		else
		{
			while (DD.lpDDSPrimary->Lock(	NULL,
											DD.lpddsd,
											DDLOCK_SURFACEMEMORYPTR |
											DDLOCK_WAIT,
											NULL) != DD_OK) {};

			S = (LogicalPtr)DD.lpddsd->lpSurface;

			DD.lpDDSPrimary->Unlock (DD.lpddsd->lpSurface );
		}

		S+=(T-logicalscreenptr);

		ULong	wd=1+(W+3)/4;
		ULong	bps=BytesPerScanLine;

		H++;
		while (--H!=0)
		{
			ULong*	S1=(ULong*) S;
			ULong*	T1=(ULong*) T;
		 	for (ULong W1=wd;--W1!=0;)
	 			*T1++=*S1++;
			S+=bps;
			T+=bps;
		}
	}
	return(TRUE);
}

ULong	Display::XX_PlotPixelNoClip(UWord	x, UWord	y, ULong	thecol)
{
	if (DD.ModeX)	return FALSE;

	ULong		old_col;
	LogicalPtr	screenaddr;
	SLong		yoffset, xoffset;

	switch (NumberOfScreens)
	{
	case 0:
		while (DD.lpDDSPrimary->Lock(	NULL,
										DD.lpddsd,
										DDLOCK_SURFACEMEMORYPTR |
										DDLOCK_WAIT,
										NULL) != DD_OK) {};

		screenaddr = (LogicalPtr)DD.lpddsd->lpSurface;

		yoffset = BytesPerScanLine * y;
		xoffset = BytesPerPixel * x;

		screenaddr += xoffset + yoffset;
	
		old_col = (ULong)	(*screenaddr);
		*screenaddr = thecol;

		DD.lpDDSPrimary->Unlock (DD.lpddsd->lpSurface );

		return(old_col);

	case 1:
		while (DD.lpDDSPrimary->Lock(	NULL,
										DD.lpddsd,
										DDLOCK_SURFACEMEMORYPTR |
										DDLOCK_WAIT,
										NULL) != DD_OK) {};

		screenaddr = (LogicalPtr)DD.lpddsd->lpSurface;

		yoffset = BytesPerScanLine * y;
		xoffset = BytesPerPixel * x;

		screenaddr += xoffset + yoffset;
	
		old_col = (ULong)	(*screenaddr);

		*screenaddr = thecol;

		DD.lpDDSPrimary->Unlock (DD.lpddsd->lpSurface );

		return(old_col);

	case 2:
	{
		while (DD.lpDDSPrimary->Lock(	NULL,
										DD.lpddsd,
										DDLOCK_SURFACEMEMORYPTR |
										DDLOCK_WAIT,
										NULL) != DD_OK) {};

		screenaddr = (LogicalPtr)DD.lpddsd->lpSurface;

		yoffset = BytesPerScanLine * y;
		xoffset = BytesPerPixel * x;

		screenaddr += xoffset + yoffset;
	
		if (BytesPerPixel==1)
		{
			old_col = (ULong)	(*screenaddr);
			*screenaddr = thecol;
		}
		else
		if (BytesPerPixel==2)
		{
			UWord	tempy=*(UWord*)screenaddr;
			old_col=(ULong)tempy>>8;

			tempy = (tempy&0x00FF)+(thecol<<8);

			*(UWord*)screenaddr = tempy;
		}
		else
		{
			ULong	tempy=*(ULong*)screenaddr;
			old_col=((ULong)tempy&0x00ff00)>>8;

			tempy = (tempy&0xffff00FF)+(thecol<<8);

			*(ULong*)screenaddr = tempy;
		}



		DD.lpDDSPrimary->Unlock (DD.lpddsd->lpSurface );

		return(old_col);
	}
	case 3:
		while (DD.Screens[DD.DDOnScreen]->Lock(	NULL,
												DD.lpddsd,
												DDLOCK_SURFACEMEMORYPTR |
												DDLOCK_WAIT,
												NULL) != DD_OK) {};

		screenaddr = (LogicalPtr)DD.lpddsd->lpSurface;

		yoffset = BytesPerScanLine * y;
		xoffset = BytesPerPixel * x;

		screenaddr += xoffset + yoffset;
	
		old_col = (ULong)	(*screenaddr);

		*screenaddr = thecol;

		DD.Screens[DD.DDOnScreen]->Unlock (DD.lpddsd->lpSurface );

		return(old_col);
	}
	return 0;
}


extern void DDErrorCodes(char*,int,HRESULT);

ULong Display::SetDirectDrawMode (InitDisplayDef& Mode)
{
    HRESULT         ddrval;
    DDSCAPS         ddscaps;

	bool fullScreen=DD.lpDirectDD->isFullScreen();
	int	curmode=DD.DDCurrMode;

	RECT rect;
	if (!fullScreen)	::GetWindowRect(DD.hWnd,&rect);
	else{
		rect.top=0;rect.left=0;
		rect.bottom=DD.DDModes[curmode].height;
		rect.right=DD.DDModes[curmode].width;
	}
	int	window_width=rect.right-rect.left;
	int window_height=rect.bottom-rect.top;

	if ((DD.lpDDDriverCaps->dwCaps & DDCAPS_BANKSWITCHED)||!fullScreen)	
			NumberOfScreens=1;
	else	NumberOfScreens=2;

	if (fullScreen){
    	ddrval=DD.lpDD2->SetCooperativeLevel(DD.hWndApp,DDSCL_EXCLUSIVE|DDSCL_FULLSCREEN);
    	ddrval=DD.lpDD2->SetCooperativeLevel(DD.hWndApp,DDSCL_EXCLUSIVE|DDSCL_FULLSCREEN);
	    ddrval=DD.lpDD2->SetDisplayMode(DD.DDModes[curmode].width,DD.DDModes[curmode].height,
										DD.DDModes[curmode].colourdepth,0,0);
	}
	else{
		NumberOfScreens=1;
    	ddrval=DD.lpDD2->SetCooperativeLevel(DD.hWndApp,DDSCL_NORMAL);
    	ddrval=DD.lpDD2->SetCooperativeLevel(DD.hWndApp,DDSCL_NORMAL);
	}

	DD.ModeX = FALSE;

	if (DD.ModeX)	NumberOfScreens = 1;

	DD.lpddsd->dwSize = sizeof(DDSURFACEDESC);

	int d3dcapsrequired = (DD.lpDirect3D==NULL) ? 0 : DDSCAPS_3DDEVICE;

	switch (NumberOfScreens)
	{
	case 0:

		DD.lpddsd->dwFlags = DDSD_CAPS;

		DD.lpddsd->ddsCaps.dwCaps = DDSCAPS_PRIMARYSURFACE|
									DDSCAPS_VIDEOMEMORY|
									DDSCAPS_LOCALVIDMEM|
									d3dcapsrequired;
	    ddrval =
		DD.lpDD2->CreateSurface(DD.lpddsd,&DD.lpDDSPrimary,NULL);

	    if (ddrval!=DD_OK)	return 3;

		break;

	case 1:

	    DD.lpddsd->dwFlags = DDSD_CAPS;

	    DD.lpddsd->ddsCaps.dwCaps = DDSCAPS_PRIMARYSURFACE|
									DDSCAPS_VIDEOMEMORY|
									DDSCAPS_LOCALVIDMEM;
	    ddrval =
		DD.lpDD2->CreateSurface(DD.lpddsd,&DD.lpDDSPrimary,NULL);

		DDErrorCodes(__FILE__,__LINE__,ddrval);

		if (d3dcapsrequired)
		{

	    	DD.lpddsd->dwFlags = DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH;

			DD.lpddsd->ddsCaps.dwCaps = DDSCAPS_OFFSCREENPLAIN|
										DDSCAPS_3DDEVICE|
										DDSCAPS_VIDEOMEMORY|
										DDSCAPS_LOCALVIDMEM;
		}else
		{

	    	DD.lpddsd->dwFlags = DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH;

			DD.lpddsd->ddsCaps.dwCaps = DDSCAPS_OFFSCREENPLAIN |
										DDSCAPS_SYSTEMMEMORY;
		}

		DD.lpddsd->dwHeight =	window_height;
		DD.lpddsd->dwWidth = 	window_width;

	   	ddrval =
		DD.lpDD2->CreateSurface(DD.lpddsd,&DD.lpDDSBack,NULL);

		if (ddrval!=DD_OK)	return 4;

		break;

	case 2:

	    DD.lpddsd->dwFlags = DDSD_CAPS | DDSD_BACKBUFFERCOUNT;
		if (d3dcapsrequired)
		{
	    	DD.lpddsd->ddsCaps.dwCaps = DDSCAPS_PRIMARYSURFACE|
										DDSCAPS_FLIP|
										DDSCAPS_COMPLEX|
										DDSCAPS_3DDEVICE| 
										DDSCAPS_VIDEOMEMORY|
										DDSCAPS_LOCALVIDMEM;
		}else
		{
	    	DD.lpddsd->ddsCaps.dwCaps = DDSCAPS_PRIMARYSURFACE|
										DDSCAPS_FLIP|
										DDSCAPS_COMPLEX| 
										DDSCAPS_VIDEOMEMORY|
										DDSCAPS_LOCALVIDMEM;
		}

	    DD.lpddsd->dwBackBufferCount = 1;

    	ddrval =
		DD.lpDD2->CreateSurface(DD.lpddsd,&DD.lpDDSPrimary,NULL);

		if (ddrval!=DD_OK)	return 3;

		directdraw_ClearSurface(DD.lpDDSPrimary);

		if (d3dcapsrequired)
		{
	    	DD.lpddsd->ddsCaps.dwCaps = DDSCAPS_BACKBUFFER|
							  			DDSCAPS_3DDEVICE| 
										DDSCAPS_VIDEOMEMORY|
										DDSCAPS_LOCALVIDMEM;

		}else
		{
	    	DD.lpddsd->ddsCaps.dwCaps = DDSCAPS_BACKBUFFER;
		}

	    ddrval =
		DD.lpDDSPrimary->GetAttachedSurface(&DD.lpddsd->ddsCaps,&DD.lpDDSBack);

    	if (ddrval!=DD_OK)	return 4;

		break;

	case 3:

	    DD.lpddsd->dwSize			= sizeof (DDSURFACEDESC);
	    DD.lpddsd->dwFlags 			= DDSD_CAPS;
	    DD.lpddsd->ddsCaps.dwCaps 	= DDSCAPS_PRIMARYSURFACE;
	    DD.lpddsd->dwBackBufferCount= 0;

    	ddrval =
		DD.lpDD2->CreateSurface(DD.lpddsd,&DD.lpDDSPrimary,NULL);

		if (ddrval!=DD_OK)	return 3;

		directdraw_ClearSurface(DD.lpDDSPrimary);

	    DD.lpddsd->dwFlags 			= DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH;
		DD.lpddsd->ddsCaps.dwCaps 	= DDSCAPS_OFFSCREENPLAIN;
		DD.lpddsd->dwHeight 		= DD.DDModes[DD.DDCurrMode].height;
		DD.lpddsd->dwWidth 			= DD.DDModes[DD.DDCurrMode].width;

	    ddrval =
		DD.lpDD2->CreateSurface(DD.lpddsd,&DD.lpDDSBack,NULL);

		if (ddrval!=DD_OK)	return 4;

	    DD.lpddsd->dwFlags 			= DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH;
		DD.lpddsd->ddsCaps.dwCaps 	= DDSCAPS_OFFSCREENPLAIN;
		DD.lpddsd->dwHeight 		= DD.DDModes[DD.DDCurrMode].height;
		DD.lpddsd->dwWidth 			= DD.DDModes[DD.DDCurrMode].width;
	    
		ddrval =
		DD.lpDD2->CreateSurface(DD.lpddsd,&DD.lpDDSBack2,NULL);

		if (ddrval!=DD_OK)	return 5;

		DD.Screens[1] = DD.lpDDSPrimary;
		DD.Screens[2] = DD.lpDDSBack;
		DD.Screens[3] = DD.lpDDSBack2;

		DD.DDOnScreen 		= 1;
		DD.DDSpareScreen 	= 2;
		DD.DDLogicalScreen 	= 3;

		break;
	}

	do
	{
		ddrval=
		DD.lpDDSBack->Lock(NULL,DD.lpddsd,DDLOCK_SURFACEMEMORYPTR|DDLOCK_WAIT,NULL);
	}
	while (ddrval!=DD_OK);
	ddrval=DD.lpDDSBack->Unlock(DD.lpddsd->lpSurface);

	if (DD.PaletteBuffer==NULL)	DD.PaletteBuffer = new MYPALETTEENTRY [256];

	memset(DD.PaletteBuffer,0,256*sizeof(MYPALETTEENTRY));

	if (DD.lpDirect3D==NULL)
	{

	}
	else DD.lpDirect3D->SelectDriver(&DD);

    return 0;
}

Bool Display::KillSurfaces ()
{
	HRESULT	dderrval;

	if (DD.lpDirect3D!=NULL)
	{
		delete (DD.lpDirect3D);
		DD.lpDirect3D=NULL;
	}

	switch (NumberOfScreens)
	{
		case 1:
		RELEASE(DD.lpDDSPrimary,dderrval);
		RELEASE(DD.lpDDSBack,dderrval);
		RELEASE(DD.lpDDSBack2,dderrval);
		break;

		case 2:
		directdraw_ClearSurface(DD.lpDDSPrimary);
		RELEASE(DD.lpDDSPrimary,dderrval);
		DD.lpDDSBack=NULL;
		DD.lpDDSBack2=NULL;
		break;

		default:
		OutputDebugString("Divide by cucumber error\n");
		break;
	}

	if (DD.lpDDPal!=NULL)	{RELEASE(DD.lpDDPal,dderrval);}

	return TRUE;
}

void Display::DirectDraw_MemScreen (ScreenPages dpg)
{
	switch (dpg)
	{
	case SCREEN_LOGICAL:
		while (DD.Screens[DD.DDLogicalScreen]->Lock(NULL,
					   								DD.lpddsd,
					   								00000001L,
					   								NULL) != DD_OK) {};

		logicalscreenptr = (LogicalPtr)DD.lpddsd->lpSurface;

		DD.Screens[DD.DDLogicalScreen]->Unlock (DD.lpddsd->lpSurface );
	break;
	case SCREEN_SPARE:
		while (DD.Screens[DD.DDSpareScreen]->Lock(	NULL,
					   								DD.lpddsd,
					   								00000001L,
					   								NULL) != DD_OK) {};

		logicalscreenptr = (LogicalPtr)DD.lpddsd->lpSurface;

		DD.Screens[DD.DDSpareScreen]->Unlock (DD.lpddsd->lpSurface );
	break;
	}
}

void	Display::XX_ResetGraphicsMode()
{
	if (NumberOfScreens>1)
		logicalscreenptr=NULL;

}

void	Display::ChangeBytesPerScanLine ()
{
	BytesPerScanLine = DD.lpddsd->lPitch;
}

void Display::Body2Screen(DoPointStruc& a)
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->Body2Screen(a);}

void	Display::BackupLogicalPtr()
{
	bupLogicalScreenPtr=logicalscreenptr;	
}

void	Display::ResetLogicalPtr()
{
	WindowMoved (bupLogicalScreenPtr, logicalscreenptr);
}

void Display::SmokedGlassBox(SWord a,SWord b,SWord c,SWord d,ULong e)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->SmokedGlassBox(&DD,a,b,c,d,e);
}

void Display::HWRegisterPal(UByte* src,ULong length)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->RegisterPalette(&DD,src,length);
}

SWord Display::ForceTQ(SWord a)
{
 	if (DD.lpDirect3D!=NULL) return DD.lpDirect3D->ForceTQ(a);
	return a;
}

void	Display::FreeTexture(const HTEXT& a)
{if (DD.lpDirect3D) DD.lpDirect3D->FreeTexture(a);}

void	Display::FreeTextures()
{if (DD.lpDirect3D) DD.lpDirect3D->FreeTextures();}

HTEXT	Display::AllocateTexture(UByte a)
{if (DD.lpDirect3D) return DD.lpDirect3D->AllocateTexture(a);return HTEXTNULL;}

void Display::GetTextureScales(SLong& a,SLong& b,SLong& c,SLong& d,SLong& e,SLong& f)
{
	if (DD.lpDirect3D) 	DD.lpDirect3D->GetTextureScales(a,b,c,d,e,f);
	else				a=b=c=d=e=f=0;
}

void Display::RenderTileToDDSurface(UByte* a,const HTEXT& b)
{if (DD.lpDirect3D) DD.lpDirect3D->RenderTileToDDSurface(&DD,a,b);}

void Display::GetSurfaceDimensions(SLong& a,SLong& b)
{if (DD.lpDirectDD!=NULL) DD.lpDirectDD->GetSurfaceDimensions(&DD,a,b);}

void Display::PutC(ImageMapDesc* a,DoPointStruc* b,bool fRefresh)
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->PutC(&DD,a,b,fRefresh);}

void Display::PutA(ImageMapDesc* a,DoPointStruc* b)
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->PutA(&DD,a,b);}

void Display::D2DLine(UWord a,UWord b,UWord c,UWord d)
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->D2DLine(&DD,a,b,c,d);}

void Display::SetFontColour(ULong a)
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->SetFontColour(a);}

void Display::PeripheralBlob(Float* a,Float* b,Float* c,UByte d,SLong e)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->PeripheralBlob(a,b,c,d,e);
}

bool Display::SetMipMap(bool a)
{
	if (DD.lpDirect3D!=NULL) return DD.lpDirect3D->SetMipMap(a);
	return a;
}

void Display::SetSunPos(DoPointStruc& a){if (DD.lpDirect3D!=NULL) DD.lpDirect3D->SetSunPos(a);}

bool Display::SetEdgeTest(bool a)
{
	if (DD.lpDirect3D!=NULL)
		return DD.lpDirect3D->SetEdgeTest(a);

	return a;
}

void Display::GammaCorr(UByte& r,UByte& g,UByte& b)
{
	if (DD.lpDirect3D!=NULL)
		DD.lpDirect3D->GammaCorr(r,g,b);
}

void Display::CaptureScreen() {if (DD.lpDirect3D) DD.lpDirect3D->CaptureScreen(&DD);}
void Display::SaveVideoBuffer() {if (DD.lpDirect3D) DD.lpDirect3D->SaveVideoBuffer(&DD);}

Bool	Display::HardPoly(LPPOLYTYPE lpPolyType)
{
	if (DD.lpDirect3D==NULL)	return (FALSE);

	switch (lpPolyType->ptType)
	{
		default:
		return (FALSE);

		case POLYTYPE::PT_PlainColour:
		case POLYTYPE::PT_MaskedImagem:
		case POLYTYPE::PT_PlainImagem:
		case POLYTYPE::PT_GColour:
		case POLYTYPE::PT_HighLand:
		case POLYTYPE::PT_FakeFog:
		DD.lpDirect3D->AddPoly(&DD,lpPolyType);
		break;
	}
	return (TRUE);
}
bool Display::ScanForBottomPixelsOfText(SWord a,SWord b,SWord c)
{
 	if (DD.lpDirect3D)
		return DD.lpDirect3D->ScanForBottomPixelsOfText(&DD,a,b,c);
	return true;
}
void Display::CloudTest(ROWANSURFACEDESC *ps)
{
 	if (DD.lpDirect3D) DD.lpDirect3D->CloudTest(&DD,ps);
}
void Display::PushPull(UByte a)
{if (DD.lpDirect3D) DD.lpDirect3D->PushPull(a);}

void	Display::MakePaletteFadeTable(UByte* a,UWord* b,UByte c,UByte d,UByte e)
{
 	if (DD.lpDirectDD)	DD.lpDirectDD->MakePaletteFadeTable(&DD,a,b,c,d,e);
}

void Display::MakeColourRangeFadeTable(UWord* a,UByte b,UByte c,UByte d,UByte e,UByte f,UByte g)
{
	if (DD.lpDirectDD)
		DD.lpDirectDD->MakeColourRangeFadeTable(&DD,a,b,c,d,e,f,g);
}

void Display::LockScr(ROWANSURFACEDESC* a)
{
	if (DD.lpDirectDD) DD.lpDirectDD->LockScr(&DD,a);
}
void Display::UnlockScr(ROWANSURFACEDESC* a)
{
	if (DD.lpDirectDD) DD.lpDirectDD->UnlockScr(&DD,a);
}

void Display::GetColourInfo(UWord& redMask,SWord& redShift1,SWord& redShift2,
							UWord& greenMask,SWord& greenShift1,SWord& greenShift2,
							UWord& blueMask,SWord& blueShift1,SWord& blueShift2)
{
	if (DD.lpDirectDD) DD.lpDirectDD->GetColourInfo(&DD,
										redMask,redShift1,redShift2,
										greenMask,greenShift1,greenShift2,
										blueMask,blueShift1,blueShift2);
}

void Display::PutLine(SWord a,SWord b,SWord c,SWord d,Colour e)
{
 	if (DD.lpDirect3D==NULL)
		return;
	DD.lpDirect3D->PutLine(&DD,a,b,c,d,e);
}

void Display::FlushAll(Bool f)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->FlushAll(&DD,f);
}

void Display::CalcItemFog(bool a,Float& b,Float& c,Float& d)
{
	if (DD.lpDirect3D!=NULL)
		DD.lpDirect3D->CalcItemFog(a,b,c,d);
}

bool  Display::SetTranspFade(bool a)
{
	if (DD.lpDirect3D!=NULL) 
	{
		return DD.lpDirect3D->SetTranspFade(a);
	}
	return a;
}

void Display::NewTile(SLong z,DoPointStruc* a,SLong b,UByte* c,SLong d)
{
	if (DD.lpDirect3D) DD.lpDirect3D->NewTile(&DD,z,a,b,c,d);
}
void Display::CNewTile(SLong z,DoPointStruc* a,SLong b,UByte* c,SLong d)
{
 	if (DD.lpDirect3D) DD.lpDirect3D->CNewTile(&DD,z,a,b,c,d);
}

bool	Display::TestAsyncBlt()
{
	if (DD.lpDirect3D) return DD.lpDirect3D->TestAsyncBlt();
	return false;
}

void Display::BeginTextureScroll(const SWord a,void* b,void* c)
{
	if (DD.lpDirect3D) DD.lpDirect3D->BeginTextureScroll(&DD,a,b,c);
}

void Display::WaitTextureScrollComplete(const SWord a)
{
	if (DD.lpDirect3D) DD.lpDirect3D->WaitTextureScrollComplete(&DD,a);
}

void Display::PartialTextureUpload(const SWord a,void* b,void* c)
{
 	if (DD.lpDirect3D) DD.lpDirect3D->PartialTextureUpload(&DD,a,b,c);
}
void Display::ShowLoaderArt(void* pArt)
{
	if (DD.lpDirect3D) DD.lpDirect3D->ShowLoaderArt(&DD,pArt);
}

void Display::CreateLandTBuffers()
{
	if (DD.lpDirect3D)	DD.lpDirect3D->CreateLandTBuffers(&DD);
}

void*	Display::GetLandBufferPtr(SWord a)
{
	if (!DD.lpDirect3D)
		return NULL;
	return DD.lpDirect3D->GetLandBufferPtr(&DD,a);
}
void*	Display::GetLandPalLookup()
{
	if (!DD.lpDirect3D)
		return NULL;

	return DD.lpDirect3D->GetLandPalLookup(&DD);
}
void	Display::SetLandPalLookup(UByte* a)
{
	if (!DD.lpDirect3D)
		return;

	DD.lpDirect3D->SetLandPalLookup(&DD,a);
}
SWord	Display::GetLandBpp()
{
	if (!DD.lpDirect3D)
		return NULL;

	return DD.lpDirect3D->GetLandBpp(&DD);
}

void Display::SetAspectRatio(Float ar,Float fov)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->SetAspectRatio(ar,fov);
}

void Display::FlushLandDraw()
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->FlushLandscapeBuffers(&DD);
}
void Display::CLEB()
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->CreateLandExecuteBuffer();
}
void Display::AddTile(ULong a,ULong aa,DoPointStruc* b,ULong c,UByte*& d)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->AddTileVertices(&DD,a,aa,b,c,d);
}
void Display::CAddTile(ULong a,ULong aa,DoPointStruc* b,ULong c,UByte*& d)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->CAddTileVertices(&DD,a,aa,b,c,d);
}
void Display::NearAddTile(ULong a,ULong aa,DoPointStruc* b,ULong c,UByte*& d,ULong e)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->NearAddTileVertices(&DD,a,aa,b,c,d,e);
}
void Display::CNearAddTile(ULong a,ULong aa,DoPointStruc* b,ULong c,UByte*& d,ULong e)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->CNearAddTileVertices(&DD,a,aa,b,c,d,e);
}

void	Display::CNearAddTileX(ULong a,ULong b,DoPointStruc* c,ULong d,UByte*& e,const HTEXT& f,UWord flag)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->CNearAddTileVerticesX(&DD,a,b,c,d,e,f,flag);
}

void	Display::NearAddTileX(ULong a,ULong b,DoPointStruc* c,ULong d,UByte*& e,const HTEXT& f,UWord flag)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->NearAddTileVerticesX(&DD,a,b,c,d,e,f,flag);
}

void	Display::NearAddDitherX(ULong a,ULong b,DoPointStruc* c,ULong d,UByte*& e)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->NearAddTileDitherX(&DD,a,b,c,d,e);
}

void Display::BeginFan(ULong hTexture)
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->BeginFan(hTexture);}
void Display::BeginFan(ImageMapDesc* pImage)
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->BeginFan(&DD,pImage);}
void Display::AddFanPoint(DoPointStruc* pdp,SLong vCnt,UByte*& pData)
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->AddFanPoint(&DD,pdp,vCnt,pData);}
void Display::UploadLandTexture(ULong hTexture,ImageMapDesc* lpImage)
{
 	if (DD.lpDirect3D!=NULL)
		DD.lpDirect3D->UploadLandTexture(&DD,hTexture,lpImage);
}
bool Display::SetClipState(bool newState)
{if (DD.lpDirect3D!=NULL) return DD.lpDirect3D->SetClipState(newState);
return newState;}
void Display::ReleaseTextures()
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->ReleaseTextures();}
void Display::SetTextureQuality(bool b)
{if (DD.lpDirect3D!=NULL) DD.lpDirect3D->SetTextureQuality(&DD,b);}
bool Display::SetRangeFog(bool b)
{
	if (DD.lpDirect3D!=NULL) return DD.lpDirect3D->SetRangeFog(b);
	return b;
}
void Display::GetHorizonColour(UByte& a,UByte& b,UByte& c)
{
	a=DD.hcRed;
	b=DD.hcGreen;
	c=DD.hcBlue;
}
void Display::SetHorizonColour(UByte a,UByte b,UByte c)
{
	DD.hcRed=a;
	DD.hcGreen=b;
	DD.hcBlue=c;
}
void Display::SetShadeVals(SLong nr,SLong ng,SLong nb,SLong er,SLong eg,SLong eb)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->SetShadeVals(nr,ng,nb,er,eg,eb);
}

bool Display::SetLShade(bool b)
{
	if (DD.lpDirect3D!=NULL) return DD.lpDirect3D->SetLShade(b);
	return b;
}

UByte Display::SetGlobalAlpha(UByte a)
{
	if (DD.lpDirect3D!=NULL) return DD.lpDirect3D->SetGlobalAlpha(a);
	return a;
}

void Display::ForceRender()
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->ForceRender(&DD);
}

void Display::DomeHorizon(void* lpData,void* lpPolys)
{
}

void Display::SetFogState(Bool bFogState)
{
	if (DD.lpDirect3D==NULL)	return;

	DD.lpDirect3D->SetFogState(bFogState);
}

void Display::SetFadeValue(UByte newValue)
{
	if (DD.lpDirect3D==NULL)	return;

 	DD.lpDirect3D->SetFadeValue(newValue);
}

Bool Display::EnableBackClip(Bool bFlag)
{
	if (DD.lpDirect3D==NULL)	return (bFlag);

	return (DD.lpDirect3D->EnableBackClip(bFlag));
}

void Display::SetFade(Colour tCol,SLong step,TwoDeeEffect tdfx)
{
	if (DD.lpDirect3D==NULL)	return;
	
	DD.lpDirect3D->SetFade(tCol,step,tdfx);
}

Bool	Display::ModeSupported(ScreenRez* lpSRez)
{
	return (DD.lpDirectDD->ModeSupported(lpSRez));
}

Bool	Display::DriverIsCapable(SWord drvno)
{
	return (DD.lpDirectDD->DriverIsCapable(drvno));
}

UByte*	Display::NameNumberedDriver(SWord driverno)
{
	if (driverno==-1)	return (NULL);

	return (DD.lpDirectDD->NameNumberedDriver(driverno));
}

SWord Display::CountDrivers()
{
 	return (DD.lpDirectDD->CountDrivers());
}

Bool Display::HardLine(LPLINETYPE lpLineType)
{
	if (DD.lpDirect3D==NULL)	return (FALSE);

	DD.lpDirect3D->AddPlainLine(&DD,lpLineType);

	return (TRUE);
}

Bool Display::HardPoint(LPPOINTTYPE lpPointType)
{
	if (DD.lpDirect3D==NULL)	return (FALSE);

	DD.lpDirect3D->AddPlainPoint(&DD,lpPointType);

	return (TRUE);
}

void Display::SetViewParams(ANGLES a,Window* w,ViewPoint*)
{
	if (DD.lpDirect3D==NULL)	return;

	DD.lpDirect3D->SetViewParams(a,w,&DD);
}

Bool Display::HardPlainRectFill(Window* win,SWord X,SWord Y,SWord W,SWord H)
{
	if (DD.lpDirect3D==NULL)	return (FALSE);

	LogicalPtr	scradr,
				scanlineaddr;

	int		i,j;

	ULong	tColour;

	if((Y+H) <= win->PhysicalMinY)					return (TRUE);
	if(Y >= win->PhysicalMinY+win->PhysicalHeight)	return (TRUE);
	if((X+W) <= win->PhysicalMinX)					return (TRUE);
	if(X >= win->PhysicalMinX+win->PhysicalWidth)	return (TRUE);

	if(Y < win->PhysicalMinY)
	{
		H -=	(win->PhysicalMinY-Y);
		Y = 	win->PhysicalMinY;
	}

	if((Y+H) > (win->PhysicalMinY+win->PhysicalHeight))
	{
		H -=	((Y+H)-(win->PhysicalMinY+win->PhysicalHeight));
	}

	if(X < win->PhysicalMinX)
	{
		W -= (win->PhysicalMinX-X);
		X = 	win->PhysicalMinX;
	}

	if((X+W) > (win->PhysicalMinX+win->PhysicalWidth))
	{
		W -= ((X+W)-(win->PhysicalMinX+win->PhysicalWidth));
	}

	scradr = win->logicalscreenptr +
			 win->BytesPerScanLine * Y +
			 win->BytesPerPixel * X;

	ULong	red,green,blue;

	red = DD.PaletteBuffer[win->colour].peRed;
	green = DD.PaletteBuffer[win->colour].peGreen;
	blue = DD.PaletteBuffer[win->colour].peBlue;

	tColour = 	(red>>(8-RedBits))		<<RedShift;
	tColour += 	(green>>(8-GreenBits))	<<GreenShift;
	tColour += 	(blue>>(8-BlueBits))	<<BlueShift;

	ULong	lcolour=((ULong)0x00010001)*tColour;

	for(i=H;i>0;i--)
	{
		scanlineaddr = scradr;
		j=W-3;
		if	((ULong )scanlineaddr &0x00000003)
		{
			*(UWord*) (scanlineaddr) = tColour;
			scanlineaddr+=2;
			j--;
			if	((ULong )scanlineaddr &0x00000003)
			{
				*(UWord*) (scanlineaddr) = tColour;
				scanlineaddr+=2;
				j--;
				if	((ULong )scanlineaddr &0x00000003)
				{
					*(UWord*) (scanlineaddr) = tColour;
					scanlineaddr+=2;
					j--;
		}	}	}
		scradr += BytesPerScanLine;
		while(j>0)
		{
			*(ULong *)scanlineaddr = lcolour;
			scanlineaddr+=4;
			j-=2;
		}
		for(j=j+3;j>0;scanlineaddr+=2,j--)
			*(UWord*) (scanlineaddr) = tColour;
	}

	return(TRUE);
}

Bool Display::SetZUpdate(Bool flag)
{
	if (DD.lpDirect3D==NULL)	return (flag);

	return (DD.lpDirect3D->SetZUpdate(&DD,flag));
}

Bool Display::SetPlayerTextures(Bool flag)
{
	if (DD.lpDirect3D==NULL)	return (flag);

	return (DD.lpDirect3D->SetPlayerTextures(&DD,flag));
}

Bool Display::Hardware3D()
{
	if (DD.lpDirect3D==NULL)	return (FALSE);

	return (TRUE);
}

Bool Display::SetMatrices(SLong viewrange,ANGLES viewang)
{
	if (DD.lpDirect3D==NULL)	return (FALSE);

	DD.lpDirect3D->SetMatrices(&DD,viewrange,viewang);

	return (TRUE);
}

void Display::SetFog(UByte r,UByte g,UByte b)
{
	if (DD.lpDirect3D==NULL)	return;

	DD.lpDirect3D->SetFog(r,g,b);
}

void	Display::SetFog(UByte r,UByte g,UByte b,SLong s,SLong e)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->SetFog(r,g,b,s,e);
}

void	Display::GetFog(UByte& r,UByte& g,UByte& b,SLong& s,SLong& e)
{
	if (DD.lpDirect3D!=NULL) DD.lpDirect3D->GetFog(r,g,b,s,e);
}

void Display::BeginScene()
{
	if (DD.lpDirect3D==NULL)	return;

	DD.lpDirect3D->BeginScene(&DD);
}

void Display::EndScene()
{
	if (DD.lpDirect3D==NULL)	return;

	DD.lpDirect3D->EndScene(&DD);
}
void Display::End3DScene()
{
	if (DD.lpDirect3D==NULL)	return;

	DD.lpDirect3D->End3DScene(&DD);
}

void Display::HCls(Bool bFlag)
{
 	if (DD.lpDirect3D==NULL)	return;

	DD.lpDirect3D->ClearViewport(&DD,bFlag);
}

void Display::TestHW3D(Window* w)
{
 	if (DD.lpDirect3D==NULL)	return;

	DD.lpDirect3D->TestHW3D(&DD,w);
}







