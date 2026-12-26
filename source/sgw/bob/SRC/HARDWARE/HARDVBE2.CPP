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

#include	"Wrapper.h"
#include	"HARDPASM.H"
#define MK_FP(__s,__o) (((unsigned short)(__s)):>((void __near *)(__o)))

void	Display::XX_SetGraphicsMode()
{
	DPMIregs	regs;
	regs.l.eax=regs.l.ebx=regs.l.ecx=regs.l.edx=0;
	regs.l.edi=regs.l.ebp=regs.l.esi=regs.l.esp=0;
	regs.s.ds=regs.s.es=regs.s.cs=regs.s.ss=regs.s.fs=regs.s.gs=0;
	regs.l.eax=0x4f02;
	regs.l.ecx=VFLAT.mode;
	regs.l.ebx=VFLAT.mode;
	regs.l.edi=0;
	ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);

	VFLAT.scrsize=BytesPerScanLine;
	BytesPerScanLine+=63;
	BytesPerScanLine&=-64;
	BytesPerScanLine*=3;

	if (NumberOfScreens!=2)
	{
		regs.l.eax=0x4f06;
		regs.l.ebx=2;
		regs.l.ecx=(UWord)BytesPerScanLine;
		ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
		if (	regs.l.eax!=0x004f || regs.l.ecx!=BytesPerScanLine)
			NumberOfScreens=2;
	}
	if (NumberOfScreens==2)
	{
		VFLAT.mode=0;
 		BytesPerScanLine=PhysicalWidth*BytesPerPixel;
		VFLAT.lineshift=PhysicalHeight;
		VFLAT.colshift=0;
		VFLAT.scrsize=BytesPerScanLine*PhysicalHeight;
		regs.s.ds=regs.s.es=regs.s.cs=regs.s.ss=regs.s.fs=regs.s.gs=0;
		regs.l.eax=0x4f06;
		regs.l.ebx=2;
		regs.l.ecx=(UWord)BytesPerScanLine;
		ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
	}
	else
	{
		VFLAT.mode=1;
		VFLAT.scrsize+=63;
		VFLAT.scrsize&=-64;
		VFLAT.scrsize*=4;
		while (VFLAT.scrsize&1023) VFLAT.scrsize+=BytesPerScanLine;
		VFLAT.colshift=VFLAT.scrsize;
		VFLAT.colshift/=BytesPerPixel;
		VFLAT.lineshift=0;
	}

	int	tickBX0=10;
	int	tickBX1=0;
	int	th18=*(volatile ULong*)0x46C;
	while (th18==*(volatile ULong*)0x46C)	{}
	th18+=4;				
	while (th18!=*(volatile ULong*)0x46C)
	{
		tickBX0+=8;
		regs.l.eax=0x4f07;
		regs.l.ebx=0x0000;
		regs.l.edx=tickBX0 & 255;
		regs.l.ecx=tickBX0 & 255;
		ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
	}

	th18=*(volatile ULong*)0x46C;
	while (th18==*(volatile ULong*)0x46C)	{}
	th18+=4;
	while (th18!=*(volatile ULong*)0x46C)
	{
		tickBX1+=8;
		regs.l.eax=0x4f07;
		regs.l.ebx=0x0080;
		regs.l.edx=tickBX1 & 255;
		regs.w.cx=tickBX1 & 255;
		ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
	}
	th18=VFLAT.mode;
	if (!!(tickBX1>tickBX0) == !!(VFLAT.mode==1))
		VFLAT.mode=0x80;
	else
		VFLAT.mode=0x00;

	if (th18==1)
	{
		VFLAT.lineshift+=VFLAT.colshift/BytesPerScanLine;
		VFLAT.colshift%=BytesPerScanLine;
		if (tickBX1<80 && tickBX0<80)
		{
			th18=0x80-VFLAT.mode;
			regs.l.eax=0x4f07;
			regs.l.ebx=th18;
			regs.l.edx=0;
			regs.w.cx=0;
			ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
	  		while (!ASM_TestVBL());
			if (	(ASM_OutDxAl(0x03d4,0x0c),ASM_InDxAl(0x03d5)==0)
				&&	(ASM_OutDxAl(0x03d4,0x0d),ASM_InDxAl(0x03d5)==0)	)
			{
				regs.l.eax=0x4f07;
				regs.l.ebx=th18;
				regs.l.edx=VFLAT.lineshift;
				regs.l.ecx=VFLAT.colshift;
				ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
	  			while (!ASM_TestVBL());
				if (	(ASM_OutDxAl(0x03d4,0x0d),ASM_InDxAl(0x03d5)==0)	)
				{
					ASM_OutDxAl(0x03d4,0x0c);
					tickBX0=ASM_InDxAl(0x03d5);
					if (tickBX0)
					{
						regs.l.eax=0x4f07;
						regs.l.ebx=th18;
						regs.l.edx=VFLAT.lineshift*2;
						regs.l.ecx=VFLAT.colshift*2;
						ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
			  			while (!ASM_TestVBL());
						if (	(ASM_OutDxAl(0x03d4,0x0d),ASM_InDxAl(0x03d5)==0)	)
						{
							ASM_OutDxAl(0x03d4,0x0c);
							if (tickBX0+tickBX0==ASM_InDxAl(0x03d5))
							{
								ASM_OutDxAl(0x03d4,0x0d);
								ASM_OutDxAl(0x03d5,0);
								ASM_OutDxAl(0x03d4,0x0c);
								ASM_OutDxAl(0x03d5,tickBX0);
								regs.l.eax=0x4f07;
								regs.l.ebx=1;
					  			while (!ASM_TestVBL());
								ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
								if (regs.w.dx==VFLAT.lineshift && regs.w.cx==VFLAT.colshift)
								{
									VFLAT.colshift=tickBX0<<8;
									VFLAT.lineshift=0;
	}	}	}	}	}	}	}	}
	else
	{
		if (tickBX1>50 && tickBX0>50)
			VFLAT.mode=0x100;
	}
	regs.l.eax=0x4f07;
	regs.l.ebx=0;
	regs.l.edx=0;
	regs.l.ecx=0;
	ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);

	regs.l.eax=0x0800;
	regs.l.ecx=(UWord) VFLAT.screen;
	regs.l.ebx=(UWord) (VFLAT.screen>>16);
	if (NumberOfScreens==2)
	{
		regs.l.edi=(UWord) ((BytesPerScanLine*(PhysicalHeight+5)*2));
		regs.l.esi=(UWord) ((BytesPerScanLine*(PhysicalHeight+5)*2)>>16);
	}
	else
	{
		regs.l.edi=(UWord) ((BytesPerScanLine*PhysicalHeight+VFLAT.scrsize*2));
		regs.l.esi=(UWord) ((BytesPerScanLine*PhysicalHeight+VFLAT.scrsize*2)>>16);
	}
	ASM_DEXint31(&regs);
	VFLAT.screen=(regs.l.ebx<<16)+regs.l.ecx;
	ScreenNumOnLogical=1;
	logicalscreenptr=(LogicalPtr) VFLAT.screen+VFLAT.scrsize;

}

void	Display::XX_ScreenFlip()
{
	int	newps=ScreenNumOnLogical;
	logicalscreenptr+=VFLAT.scrsize;
	if (++ScreenNumOnLogical==NumberOfScreens)
	{
		ScreenNumOnLogical=0;
		logicalscreenptr=(LogicalPtr)VFLAT.screen;
	}
	if (VFLAT.lineshift==0)
	{
		UWord rp=VFLAT.colshift;
		rp*=newps;
		ASM_OutDxAx(0x03d4,0x0C+rp);
		ASM_OutDxAx(0x03D4,0x0D);
	}
	else
	{
		DPMIregs	regs;
		regs.l.eax=regs.l.ebx=regs.l.ecx=regs.l.edx=0;
		regs.l.edi=regs.l.ebp=regs.l.esi=0;
		regs.l.eax=0x4f07;
		regs.b.bl=VFLAT.mode;
		regs.l.edx=VFLAT.lineshift*newps;
		regs.l.ecx=VFLAT.colshift*newps;
		ASM_DOSvia31(0x10,&regs,real_mode_stack,REALMODE_STACK_SIZE,0);
		if (VFLAT.mode>0x80)
	  		while (!ASM_TestVBL());
	}
}

void	Display::XX_PalChange()
{
  		while (!ASM_TestVBL());
		ASM_OutDxAl(0x3c8,0);
		ASM_OutSB(0x3c9,Palette,768);
}

extern	void	copydata(void* src,void* trg,int longs);
#ifdef __WATCOMC__
#pragma aux copydata=	"rep movsd"	parm [esi] [edi] [ecx] 
#else
#ifdef __MSVC__
inline void	copydata(void* src,void* trg,int longs);
{
    __asm
    {
		mov esi,src;
		mov edi,trg;
		mov ecx,longs;
		rep movsd;
    }
}

#endif
#endif

Bool	Display::XX_CopyP2L(LogicalPtr	T,int W,int H)
{

	LogicalPtr	S;
	if (ScreenNumOnLogical)
		S=logicalscreenptr-VFLAT.scrsize;
	else
		S=logicalscreenptr+VFLAT.scrsize*(NumberOfScreens-1);
	S+=(T-logicalscreenptr);
	ULong	bps=BytesPerScanLine;
	W>>=2;
	do
	{
		copydata(S,T,W);
		S+=bps;
		T+=bps;
	}
	while (--H);
	return(TRUE);
}

ULong	Display::XX_PlotPixelNoClip(UWord	x, UWord	y, ULong	thecol)
{
	ULong		old_col;
	LogicalPtr	screenaddr;
	SLong		yoffset, xoffset;


	screenaddr=logicalscreenptr-VFLAT.scrsize;
	if (ScreenNumOnLogical==0)
		screenaddr+=VFLAT.scrsize*NumberOfScreens;


	yoffset = BytesPerScanLine * y;
	xoffset = BytesPerPixel * x;

	screenaddr += xoffset + yoffset;

	old_col = (ULong)	(*screenaddr);
	*screenaddr = thecol;
	

	return(old_col);
}

void	Display::XX_ResetGraphicsMode()
{
	DPMIregs	regs;
	regs.l.eax=0x0801;
	regs.l.ecx=(UWord) VFLAT.screen;
	regs.l.ebx=(UWord) (VFLAT.screen>>16);
	ASM_DEXint31(&regs);
	logicalscreenptr=NULL;
}

STUBEND(Display);
