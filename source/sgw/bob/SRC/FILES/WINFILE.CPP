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
#if defined(BOB_LINUX)
#include	<windows.h>
#endif
#include 	<stdio.h>
#include    <string.h>
#include    <direct.h>

#define		F_GRAFIX

#include	"HARDPASM.H"
#include	"MYERROR.H"
#include	"MYMATH.H"
#include	"FILEMAN.H"
#include	"MSCDEX.H"
#include	"MYANGLES.H"
#include	"WORLDINC.H"
#include	"WORLD.H"
#include	"MYTIME.H"
#include	"STUB3D.H"
#include "SAVEGAME.H"
const	int	DOSFILE_SEEKSTEP = 8*2048;

#define WIN32_LEAN_AND_MEAN

#include	<process.h>
#include 	<windows.h>
#include 	<windowsx.h>
#include 	<mmsystem.h>

#include	"FILES.G"
#include	"FILEMAN.H"

#define _WINBASE_

static int pingcount=0;

extern ULong CDCode;
extern char* CDData;

const	int	DOSFILE_SECTSIZE = 2048;

char 	readblockbufferbase[65536];
char* 	readblockbuffer=(char*)(((intptr_t)readblockbufferbase+2047)&-2048);

UWord fileman::CDSeek(ULong seekpos)
{
	int fileindex; for (fileindex=0;cdfile->number!=cdfiles[fileindex].number;fileindex++)
	{
		if (fileindex>=MAXCDFILEENTRIES)
			_Error.EmitSysErr("Invalid CD filenumber");
	}

	switch (fileindex)
	{
		case 0:	fileindex=0;	break;
		case 1:	fileindex=1;	break;
		case 2:	fileindex=2;	break;
		case 3:	fileindex=3;	break;
	}

	return(0);
}

void fileman::SetupAreaFiles(FileNum* areafiles)
{
	FILE*	filehandle;
	FileNum	myfile;

  	for (int fileindex=0;fileindex<MAXCDFILEENTRIES;fileindex++)
	{
		myfile = areafiles[fileindex];

		if (cdfiles[fileindex].number!=myfile)
		{
			char* name=namenumberedfile(myfile);
			HANDLE h=CreateFile(name,GENERIC_READ,FILE_SHARE_READ,NULL,
				OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL+FILE_FLAG_RANDOM_ACCESS ,NULL);

			if (cdfiles[fileindex].winhandle!=INVALID_HANDLE_VALUE)
				CloseHandle(cdfiles[fileindex].winhandle);

			cdfiles[fileindex].number=myfile;
			cdfiles[fileindex].winhandle=h;
			cdfiles[fileindex].maxfilesize=0x7FFFFFFF;
		}
	}
	cdfile->number = INVALIDFILENUM;
	cdfile->handle = NULL;
	cdfile->winhandle = INVALID_HANDLE_VALUE;
	cdfile->maxfilesize = 0;
	cdfile->currindex = 0;
	cdfile->actualindex = -1;
}

void fileman::CloseAreaFiles()
{
	int	fileindex;
	for (fileindex=0;fileindex<MAXCDFILEENTRIES;fileindex++)
	{
		if (cdfiles[fileindex].number!=INVALIDFILENUM)
		{
			CloseHandle(cdfiles[fileindex].winhandle);
			cdfiles[fileindex].number = INVALIDFILENUM;
			cdfiles[fileindex].handle = NULL;
			cdfiles[fileindex].winhandle = INVALID_HANDLE_VALUE;
			cdfiles[fileindex].maxfilesize = 0;
		}
	}
	cdfile->number = INVALIDFILENUM;
	cdfile->handle = NULL;
	cdfile->winhandle = INVALID_HANDLE_VALUE;
	cdfile->maxfilesize = 0;
	cdfile->currindex = 0;
	cdfile->actualindex = -1;
}

void fileman::resetCDfile(FileNum myfile)
{
	if (cdfile->number!=myfile)
	{

		int fileindex; for (fileindex=0;;fileindex++)
		{
			if (fileindex==MAXCDFILEENTRIES)
				_Error.EmitSysErr("Requested CD file is not in the current area");

			if (cdfiles[fileindex].number==myfile)	break;
		}

		cdfile->number = cdfiles[fileindex].number;
		cdfile->handle = cdfiles[fileindex].handle;
		cdfile->winhandle = cdfiles[fileindex].winhandle;
		cdfile->maxfilesize = cdfiles[fileindex].maxfilesize;
	}
	cdfile->currindex = 0;
	cdfile->actualindex = -1;
	cdfile->seekingtoposition=0;
}

void* fileman::loadCDfile(FileNum myfile,SLong length,SLong offset,Bool skipread)
{
	if (length>uintptr_t(readblockbufferbase+65536)-uintptr_t(readblockbuffer))
#if defined(BOB_LINUX)
		((void)0);
#else
		_asm {int 3}
#endif

	pingcount=0;
	void*	retval = NULL;

	if (myfile!=cdfile->number || (skipread && cdfile->actualindex>offset))
	{

		if (driveletter!=0)
		{
			resetCDfile(myfile);

			if (skipread==TRUE)
			{
				UWord	cmdstatus=CDSeek(offset);
				cdfile->currindex = offset;
				cdfile->actualindex = offset;
				cdfile->seekingtoposition = Save_Data.SeekingDelay;
				return	(retval);
			}
		}
		else
			cdfile->actualindex = -1;
	}

	if (cdfile->seekingtoposition!=0)
	{
		cdfile->seekingtoposition--;
		return (retval);
	}

	if (skipread==FALSE)
	{
		retval = (void*)readblockbuffer;
		if (retval==NULL)
			_Error.EmitSysErr("Failed to allocate memory for file load");
		CDseekreadfilepos(cdfile->winhandle,offset,retval,length);
		cdfile->currindex = cdfile->actualindex = offset+length;
		cdfile->seekingtoposition=0;
	}
	else
	{
		int	realindex = cdfile->currindex;

		if (realindex & 0x80000000)
		{

			realindex &= 0x7FFFFFFF;
			int	deltaseekpos;

			if (realindex!=offset)
			{

				deltaseekpos=0;
			}
			else
				deltaseekpos=realindex-cdfile->actualindex;

			if (deltaseekpos<=Save_Data.SeekStep)
			{
				retval = (void*)readblockbuffer;
				if (retval==NULL)
					_Error.EmitSysErr("Failed to allocate memory for file load");
				CDseekreadfilepos(cdfile->winhandle,realindex,retval,length);
				cdfile->currindex = cdfile->actualindex = realindex;
			}
			else
			{

				cdfile->actualindex += Save_Data.SeekStep;
				retval = (void*)readblockbuffer;
				CDseekreadfilepos(cdfile->winhandle,cdfile->actualindex,retval,2048);
				retval = NULL;
			}
		}
		else
		{

			cdfile->currindex = offset | 0x80000000;
			if (cdfile->actualindex==-1)
			{
				cdfile->actualindex = offset;
			}
		}
	}
	return (retval);
}

void fileman::pingCD()
{

	if (cdfile->seekingtoposition)
		cdfile->seekingtoposition--;
	else
		if (pingcount++>=Save_Data.PingDelay)
			if (cdfile->actualindex<cdfile->maxfilesize)
			{
				pingcount=0;
				cdfile->actualindex += Save_Data.PingStep;
				char buffer[10];
				void*	retval = buffer;

				LARGE_INTEGER	t1;
				QueryPerformanceCounter(&t1);
				CDseekreadfilepos(cdfile->winhandle,cdfile->actualindex,retval,4);
				LARGE_INTEGER	t2;
				QueryPerformanceCounter(&t2);
				int t=t2.LowPart-t1.LowPart;
				t>>=4;
				if(t && QueryPerformanceFrequency(&t2))
				{
					t=t2.LowPart/t;
					if (t<12)
						Save_Data.PingDelay--;
				}

			}
			else
			{
				cdfile->actualindex-=1024*1024;
				CDSeek(cdfile->actualindex);
 				cdfile->seekingtoposition = Save_Data.SeekingDelay;
			}
}

void	fileman::CDseekreadfilepos(HANDLE winhandle,int index,void* buffer,int sizecopy)
{
	static UWord	pos=0;

	int	size=(sizecopy+2047)&-2048;

	ULong retsize;
	SetFilePointer(winhandle,index,NULL,FILE_BEGIN);
	ReadFile(winhandle,readblockbuffer,size,&retsize,NULL);
	retsize=GetLastError();
}

void fileman::setcdsavedata()
{
	Save_Data.SeekStep=7*2*1024;
	Save_Data.PingStep=2*1024;
	Save_Data.PingDelay=13;
	Save_Data.SeekingDelay=300;
}

