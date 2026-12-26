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

#include	<dos.h>

#define	F_GRAFIX
#include	"DOSDEFS.H"
#include "PALETTE.H"
#define	F_BATTLE
#define	F_GRAFIX
#include	"DISPLAY.H"
#include	"MYERROR.H"
#include	"HARDPASM.H"
#include	"POLYGON.H"
extern	"C"	void		ASM_SetPalette(char *);
extern	"C"	void		ASM_WaitVBL(void );

ULong marker = 0;

short Display::GetDOSRAM(long& buffer, short size)
{

#ifndef WIN95

	DPMIregs regs;
	if(size & 0x000F) size = (short) ((size >> 4) + 1);
	else size = (short)(size >> 4);

	regs.w.ax=0x0100;
	regs.w.bx=size;
	ASM_DEXint31(&regs);

	buffer = regs.w.ax<<4;
	return(regs.w.dx);

#else

	buffer = (int)new char [size];

	return TRUE;

#endif

}

Bool Display::GetDOSRAM(DPMIMem&	dpmimem,
						ULong	size,
						UWord	off
						)
{

#ifndef WIN95
	
	DPMIregs	regs;
	if	(size)
		dpmimem.size=size;
	if	(off!=-1)
		dpmimem.off=off;
	size=(dpmimem.size+0x0f)>>4;
	regs.w.ax=0x0100;
	regs.w.bx=(UWord)size;
	ASM_DEXint31(&regs);
	if (regs.flags & regs.CF)
		_Error.EmitSysErr("DOS mem request failed for %d",dpmimem.size);
	dpmimem.desc=regs.w.dx;
	dpmimem.seg=regs.w.ax;
	dpmimem.flat=(void*) (((ULong) regs.w.ax)<<4+off);

#else

	dpmimem.flat = new char [size];
	dpmimem.desc = TRUE;
	dpmimem.seg = TRUE;

#endif

	return(TRUE);
}
void Display::FreeDOSRAM(short handle)
{
#ifndef WIN95

	DPMIregs	regs;
	regs.w.ax=0x0101;
	regs.w.dx=handle;
	ASM_DEXint31(&regs);

#endif

}

void Display::FreeDOSRAM(DPMIMem& handle)
{

#ifndef WIN95
		FreeDOSRAM(handle.desc);
#else

		delete [] handle.flat;

#endif
}
	
void	Display::MemScreen(ScreenPages dpg)
{

#ifndef WIN95

	int	rpg=dpg+ScreenNumOnLogical;
	if (rpg<0)	rpg+=NumberOfScreens;
	if (rpg>=NumberOfScreens) rpg-=NumberOfScreens;
	logicalscreenptr=(LogicalPtr) VFLAT.screen + VFLAT.scrsize * rpg;

#else

	DirectDraw_MemScreen(dpg);

#endif

}

Bool	Display::FindModeWin(InitDisplayDef&)
{

#ifndef WIN95
	return FALSE;
#else
	ScreenNumOnLogical=0;
	prevmodeAX=0xffff;
	return TRUE;
#endif

}

FileNum	Display::SelectLibWin()
{
	return (INVALIDFILENUM);
}
enum	{	VESA_1=31,
			VESA_support=1,VESA_info=2,VESA_bios=4,VESA_colour=8,VESA_graphics=16,
		 	VESA_2=255,
			VESA_nonvga=32,VESA_NoBank=64,VESA_Linear=128};
enum	{VWIN_avail=1,VWIN_read=2,VWIN_write=4};

struct	VesaModeInfo
{
 	UWord	flags;
	UByte	WinAFlags;
	UByte	WinBFlags;
	UWord	Granularity;
	UWord	WinSize;
	UWord	WinASeg;
	UWord	WinBSeg;
	ULong	DirectCall;
	UWord	BytesPerScanLine;
	UWord	HoriRes;
	UWord	VertRes;
	UByte	XXCharWid;
	UByte	XXCharHeight;
	UByte	XXBitPlanes;
	UByte	BitPerPixel;
	UByte	XXMemBanks;
	UByte	MemModel;
	UByte	XXMemBanksize;
	UByte	DisplayPages;
	UByte	ResByte1;
	UByte	rgbmsp[4][2];
	enum	{V12FLAG_pal68=1,V12FLAG_pl4avail};
	UByte	v12flag;
	ULong	linscr1;
	ULong	linscr2;
	ULong	linmemk;
};

void	Window::ListVesaModes(ScreenRez* modelist)
{
	((Display*)master)->ListVesaModes(modelist);
}

void	Display::ListVesaModes(ScreenRez* modelist)
{
	for (int i=0;i<20;i++)
	{
		modelist[i].width=0;
		modelist[i].colourdepth=8;
		modelist[i].driver=-1;
	}
	DPMIregs	regs;

	regs.w.ax=0x4f00;
 	regs.w.di=0;

	*((ULong*) real_mode_stack)=*((ULong*) "VBE2");
	ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
	if (	(regs.w.ax!=0x004f)
		||	(*((ULong*) real_mode_stack)!=*((ULong*) "VESA"))	)
	{

		modelist->width=-320;
		modelist++;
		return;
	}
	Bool	done320=FALSE;

	int	Modeflagmask=VESA_1;
	if (((UWord*) real_mode_stack)[2]>=0x0200)
		Modeflagmask=VESA_2;

	int	videomem=((UWord*) real_mode_stack)[9]*65536;
	
	UWord*	tablesrc=(UWord*)
						(		((UWord*) real_mode_stack)[7]
							+16*((UWord*) real_mode_stack)[8]	);
	int	tableentries=0;
	while(tablesrc[tableentries++]!=0xffff)	{}

	VesaModeInfo	&vesainfo=*((VesaModeInfo*) real_mode_stack);
	{
		UWord tablecopy[100];
		tablecopy[tableentries-1]=0xffff;
		while (tableentries--)
			tablecopy[tableentries]=tablesrc[tableentries];
		for (tablesrc=tablecopy;*tablesrc!=0xffff;tablesrc++)
		{
			regs.w.ax=0x4f01;
			regs.w.cx=*tablesrc;
			regs.w.bx=*tablesrc;
		 	regs.w.di=0;
			ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
		 	if (	(regs.w.ax==0x004f)
				&& (vesainfo.flags&(VESA_support+VESA_graphics))
				)
			{
				if (!(vesainfo.flags&VESA_info))
				{
					vesainfo.BitPerPixel=8;
					vesainfo.MemModel=5;
					switch (*tablesrc)
					{
					case 0x100: vesainfo.HoriRes=640; vesainfo.VertRes=400;	break;
					case 0x101: vesainfo.HoriRes=640; vesainfo.VertRes=480;	break;
					case 0x103: vesainfo.HoriRes=800; vesainfo.VertRes=600;	break;
					case 0x105: vesainfo.HoriRes=1024;vesainfo.VertRes=768;	break;
					case 0x107: vesainfo.HoriRes=1280;vesainfo.VertRes=1024;break;
					default:	vesainfo.HoriRes=-1;vesainfo.VertRes=-1;
					}
				}
			
				int	h=vesainfo.HoriRes;
				if (
						(vesainfo.flags&VESA_graphics)
					&&	vesainfo.BitPerPixel==8
					&&	vesainfo.BitPerPixel==8
					&&	(25600%h)==0 && (h&3)==0
					&& (vesainfo.VertRes*4)/h==3)
				{
					modelist->width=-h;
					modelist++;

					if (h==320)
						done320=TRUE;
					if (	(vesainfo.flags&Modeflagmask&VESA_Linear)
						&&	videomem>=2*vesainfo.VertRes*h	)
						{
							modelist->width=h;
							modelist++;
						}
				}
			}
		}
	}
	if (done320==FALSE)
	{
		modelist->width=-320;
		modelist++;
	}
}

Bool	Display::FindModeVESA(InitDisplayDef& mode)
{
	DPMIregs	regs;
	regs.w.ax=0x0f00;
	ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
	if (prevmodeAX==0)
		prevmodeAX=(UWord) (regs.w.ax&0x007f);
	regs.w.ax=0x4f00;
 	regs.w.di=0;
	Bool	debugmode=FALSE;
	svgalibmodefix=SVGA_VESAc;
	if (mode.colourdepth<0)
	{
		svgalibmodefix=SVGA_VESAd;
		mode.colourdepth=-mode.colourdepth;
	 	debugmode=TRUE;
	}
	*((ULong*) real_mode_stack)=*((ULong*) "VBE2");
	ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
	if (	(regs.w.ax!=0x004f)
		||	(*((ULong*) real_mode_stack)!=*((ULong*) "VESA"))	)
		return(FALSE);

	int	Modeflagmask=VESA_1;
	if (((UWord*) real_mode_stack)[2]>=0x0200)
		Modeflagmask=VESA_2;
	if (mode.width<0)
	{
		Modeflagmask=VESA_1;
		mode.width=-mode.width;
		if (mode.height<0)
			mode.height=-mode.height;
	}

	VESA.videomem=((UWord*) real_mode_stack)[9];
	UWord*	tablesrc=(UWord*)
						(		((UWord*) real_mode_stack)[7]
							+16*((UWord*) real_mode_stack)[8]	);
	int	tableentries=0;
	while(tablesrc[tableentries++]!=0xffff);

	UWord	perfectmodematch=-1;
	UWord	goodmodematch=-1;
	UWord	medmodematch=-1;
	UWord	poormodematch=-1;
	UWord	badmodematch=-1;
	VesaModeInfo	&vesainfo=*((VesaModeInfo*) real_mode_stack);
	{
		UWord tablecopy[100];
		tablecopy[tableentries-1]=0xffff;
		while (tableentries--)
			tablecopy[tableentries]=tablesrc[tableentries];
		for (tablesrc=tablecopy;*tablesrc!=0xffff;tablesrc++)
		{
			regs.w.ax=0x4f01;
			regs.w.cx=*tablesrc;
			regs.w.bx=*tablesrc;
		 	regs.w.di=0;
			ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
		 	if (	(regs.w.ax==0x004f)
				&& (vesainfo.flags&(VESA_support+VESA_graphics))
				)
			{
				if (!(vesainfo.flags&VESA_info))
				{
					vesainfo.BitPerPixel=8;
					vesainfo.MemModel=5;
					switch (*tablesrc)
					{
					case 0x100: vesainfo.HoriRes=640; vesainfo.VertRes=400;	break;
					case 0x101: vesainfo.HoriRes=640; vesainfo.VertRes=480;	break;
					case 0x103: vesainfo.HoriRes=800; vesainfo.VertRes=600;	break;
					case 0x105: vesainfo.HoriRes=1024;vesainfo.VertRes=768;	break;
					case 0x107: vesainfo.HoriRes=1280;vesainfo.VertRes=1024;break;
					default:	vesainfo.HoriRes=-1;vesainfo.VertRes=-1;
					}
				}
				if (	(vesainfo.HoriRes==mode.width)
				  	&&	(vesainfo.VertRes==mode.height)
					&&	(vesainfo.BitPerPixel==mode.colourdepth)
					)
					perfectmodematch=*tablesrc;
				else
				if (	(	(vesainfo.HoriRes>=mode.width)
						&&	(vesainfo.VertRes==mode.height)
						)
					|| 	(	(vesainfo.HoriRes==mode.width)
						&&	(vesainfo.VertRes>=mode.height)
						)
					&&	(vesainfo.BitPerPixel==mode.colourdepth)
					)
					goodmodematch=*tablesrc;
				else
				if (	(	(vesainfo.HoriRes>=mode.width)
						&&	(vesainfo.VertRes>=mode.height)
						)
					&&	(vesainfo.BitPerPixel==mode.colourdepth)
					)
					medmodematch=*tablesrc;
			}
		}

		if (prevmodeBX==0)
		{
			regs.w.ax=0x4f03;
			ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
			if (regs.w.bx>=0x0100)
			{
				prevmodeAX=0x4f02;
				prevmodeBX=(UWord)(regs.w.bx&0x7fff);
			}
			else
				prevmodeBX=-1;
		}
		
		if (perfectmodematch==0xFFFF)
			if (goodmodematch!=0xFFFF)
				perfectmodematch=goodmodematch;

		if (perfectmodematch!=0xFFFF)
		{
			regs.w.ax=0x4f01;
			regs.w.cx=perfectmodematch;
			regs.w.bx=perfectmodematch;
		 	regs.w.di=0;
			ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
			
			BytesPerPixel=(mode.colourdepth+7)>>3;
			BytesPerScanLine=mode.width*BytesPerPixel;
			PhysicalMinX=0;PhysicalMinY=0;
			PhysicalWidth=mode.width;
			PhysicalHeight=mode.height;
	PhysicalMaxX=PhysicalMinX+PhysicalWidth-1;
	PhysicalMaxY=PhysicalMinY+PhysicalHeight-1;
			ScreenNumOnLogical=0;
			VirtualMinX=0;VirtualMinY=0;
			VirtualWidth=V_MAXX;
			VirtualHeight=V_MAXY;
			virtualXscale=V_MAXX/mode.width;
			if (V_MAXX%mode.width)
				_Error.EmitSysErr("Input width is not divisible by virtual resolution!");
			virtualYscale=V_MAXY/mode.height;

			if (	vesainfo.flags&Modeflagmask&VESA_Linear
				&&	VESA.videomem*65536>=mode.width*BytesPerPixel*mode.height*2
				)
			{

				if (VESA.videomem*65536>=mode.width*BytesPerPixel*mode.height*3)
					NumberOfScreens=3;
				else
					NumberOfScreens=2;
				if (svgalibmodefix==SVGA_VESAc)
					svgalibmodefix=SVGA_VESAf;
				VFLAT.mode=perfectmodematch+0x4000;
				VFLAT.screen=vesainfo.linscr1;
				VFLAT.lineshift=PhysicalHeight;
				VFLAT.colshift=0;
				VFLAT.extrarama=vesainfo.linscr2;
				VFLAT.extrarams=vesainfo.linmemk*1024;
			}
			else
			{
				svgalibmodefix=SVGA_VESAc;
				VESA.mode=perfectmodematch;
				logicalscreenptr=NULL;
			 	NumberOfScreens=1;
				if (vesainfo.DisplayPages>1)
					VESA.Screens=2;
				else
					VESA.Screens=1;
				VESA.BytesPerScanLine=vesainfo.BytesPerScanLine;
				VESA.ScanLines=mode.height;
				VESA.BytesPerPixel=BytesPerPixel;
				VESA.BitsPerPixel=vesainfo.BitPerPixel;
				VESA.ScreenNum=0;
				VESA.PageNum=-1;
				VESA.pagetop=0;
				VESA.pageoff=0;
				VESA.PageSize=vesainfo.WinSize*1024;
				VESA.PageShift=VESA.PageSize/(vesainfo.Granularity*1024);

				VESA.readaddr=vesainfo.WinASeg*16;
				VESA.writeaddr=vesainfo.WinASeg*16;
				VESA.readwin=0;
				VESA.writewin=0;
			}
			return(TRUE);

		}
	if (debugmode)
		mode.colourdepth=-mode.colourdepth;
	return(FALSE);
	}
}

FileNum	Display::SelectLibVESA()
{
 	
	if (svgalibmodefix==SVGA_VESAc)
		return (LIB_VBE_COPY);
	elser
	if (svgalibmodefix==SVGA_VESAf)
		return (LIB_VBE_SWAP2);
	elser
		return (LIB_VBE_DEBUG);
}

Bool	Display::FindModeDirty(InitDisplayDef& mode)
{
	if (mode.width!=320)
		return(FALSE);
	if (mode.colourdepth==-8)
		svgalibmodefix=SVGA_CUSTOM_1d;
	if (mode.colourdepth==8)
		svgalibmodefix=SVGA_CUSTOM_1c;
	logicalscreenptr=NULL;
	BytesPerPixel=1;
	BytesPerScanLine=320;
	PhysicalMinX=0;PhysicalMinY=0;
	PhysicalWidth=mode.width;
	PhysicalHeight=mode.height;
	PhysicalMaxX=PhysicalMinX+PhysicalWidth-1;
	PhysicalMaxY=PhysicalMinY+PhysicalHeight-1;
	ScreenNumOnLogical=0;
	NumberOfScreens=1;
	VirtualMinX=0;VirtualMinY=0;
	VirtualWidth=V_MAXX;
	VirtualHeight=V_MAXY;
	virtualXscale=V_MAXX/mode.width;
	if (V_MAXX%mode.width)
		_Error.EmitSysErr("Input width is not divisible by virtual resolution!");
	virtualYscale=V_MAXY/mode.height;
	return(TRUE);
}

FileNum	Display::SelectLibDirty()
{
	if(svgalibmodefix==SVGA_CUSTOM_1d)
		return (LIB_320_DEBUG);
	else
		return (LIB_320_COPY);
}

void	Display::LoadGraphicsLib(FileNum f)
{

	if (f == INVALIDFILENUM) return;

	STUBLOAD(Display::,f);
}

void	Display::ChangeRes(ScreenRez& srez)
{
	UseNewPal = TRUE;
	InitDisplayDef	idd=
	{
		srez.width,
		srez.width*3/4,
		8,-1
	};
	LogicalPtr	oldscreenaddr=logicalscreenptr;
	int			oldbytesperscanline=BytesPerScanLine;
	int			oldscalex=virtualXscale;
	int			oldscaley=virtualYscale;
	POLYGON.DeleteYList();

	Whole_Screen->Exit();
	Whole_Screen->Init(idd);
	Window*	window=(Window*)	windowlink;
	while (window)
	{
		if (window->logicalscreenptr!=oldscreenaddr)
		{
			int	oldx=window->logicalscreenptr-oldscreenaddr;
			int	oldy=oldx/oldbytesperscanline;
			oldx=oldx%oldbytesperscanline;

			oldx*=oldscalex;
			oldy*=oldscaley;
			oldx/=virtualXscale;
			oldy/=virtualYscale;

			oldx=oldx+oldy*BytesPerScanLine;
			window->logicalscreenptr=logicalscreenptr+oldx;
		}
		else
			window->logicalscreenptr=logicalscreenptr;

		window->NumberOfScreens=NumberOfScreens;
		window->virtualXscale*=virtualXscale;
		window->virtualXscale/=oldscalex;
		window->virtualYscale*=virtualYscale;
		window->virtualYscale/=oldscaley;

		window->BytesPerScanLine=BytesPerScanLine;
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

		window=(Window*)window->windowlink;
	}
}

void	Display::Exit()
{
	ResetGraphicsMode();
	LogicalPtr lp=logicalscreenptr;
	logicalscreenptr=NULL;
	if (lp)
	{
		if (_Error.exitmsg==NULL)
		{
			int	i;
			for (i=0;i<500;i++)
				if (lp[(int)PhysicalWidth * PhysicalHeight+i]!=0xfa)
					_Error.EmitSysErr("Off screen write after screen at %i",i);

			lp-=500;
			for (i=0;i<500;i++)
				if (lp[i]!=0xb4)
					_Error.EmitSysErr("Off screen write before screen at %i",i);
		}
		delete [] lp;
	}
}

void	Display::SetTextMode()
{
	if (prevmodeAX)
	{

		DPMIregs	regs;
		regs.flags=DPMIregs::CLEAR;
	 	regs.w.ax=prevmodeAX;
	 	regs.w.bx=prevmodeBX;
		ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);

	}
	Exit();
}
