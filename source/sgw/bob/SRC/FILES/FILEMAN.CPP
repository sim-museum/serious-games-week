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

#define		F_GRAFIX

#include	<windows.h>
#if defined(BOB_LINUX)
#include	<execinfo.h>
#include	<stdlib.h>
#endif
#include	"DOSDEFS.H"
#include	"HARDPASM.H"
#include	"MYERROR.H"
#include 	<stdio.h>
#include    <string.h>
#include    <direct.h>	
#include	"MYMATH.H"
#include	"FILEMAN.H"
#include	"WORLDINC.H"
#include	"WORLD.H"
#include	"MYTIME.H"
#include 	"IMAGEMAP.H"
#include	"SHAPES.H"
#include	"LSTREAM.H"
#include "MONOTXT.H"
#include "../MFC/RESOURCE.H"
#ifndef __BCPLUSPLUS__
#include "CSTRING.H"
#endif

#define _WINBASE_

#include "WINFILE.H"

#include	"STUB3D.H"
#ifdef __MSVC__

#include <windows.h>

#include <winbase.h>
#endif

UByte	stuffed=0;


extern Error _Error;
extern class MathLib	Math_Lib;
char	namedirdir[2048]={'D','I','R','.','D','I','R',0,	 		0,0,0,0,0,0,0,0,
						'R','O','O','T','S','.','D','I','R',	0,0,0,0,0,0,0};



int	(*fileman::MemFailPFU) (unsigned)=NULL;
int	interlocker=0;
#ifdef	__MSVC__	
#else
#endif
FileMan	File_Man;

#ifndef	NDEBUG
	static int robtotalfilememused = 0;
#endif

struct	CDOpenFile	
{int i;};
CON	fileman::fileman()
{
	currdirnum=RAMCACHEHANDLEDIR;
	currfilenum=INVALIDFILENUM;
	currfileblock=NULL;
	currfilesize=0;
	currfilehandle=NULL;
	nestcount=0;
	allfreedfiles=NULL;
	pathnameindex=0;
	pathnameptr=pathname;
	filrootblock=NULL;
	dirrootblock=NULL;
#if defined(__MSVC__) && !defined(BOB_LINUX)
	MemFailPFU=_set_new_handler(MyMemFailPFU);
#endif

	cdfiles=new CDOpenFile[MAXCDFILEENTRIES];
	cdfile=new CDCurrOpenFile;

}

DES	fileman::~fileman()
{
#if defined(__MSVC__) && !defined(BOB_LINUX)
	MemFailPFU=_set_new_handler(MemFailPFU);
#endif
	delete []dirrootblock;
	fileblocklink::deletelink(0x7fffffff);
	delete[]cdfiles;
	delete cdfile;
}
string	dupandrepointtxt(string&	srcandtrg)
{
string
	newtrg=new char [strlen(srcandtrg)+1];
	strcpy(newtrg,srcandtrg);
	return(srcandtrg=newtrg);
}

#define RUNTIME 200
void	fileman::fakedir(FileNum thisdir,char* dirname)
{
	strncpy((string)dirfakeblock+RUNTIME,dirname,1000);
	direntries[dirnum(thisdir)].driverfile=RCH_DIRBASE;
	direntries[dirnum(thisdir)].parentdir=RAMCACHEHANDLEDIR;
	direntries[dirnum(thisdir)].dirnameind=(DirNameInd) RUNTIME;
	currdirnum=
		assumefakedir=255;
	fileblocklink::deletedirchain(thisdir);
}

FileNum	fileman::fakefile(FileNum thisdir,const char* filename)
{
	strncpy(namedirdir+fakefileoffset,filename,80);
	assumefakedir=dirnum(thisdir);
	fileblocklink::deletedirchain(thisdir);
	return FileNum(+dirnum(dirnum(thisdir))+ +fakefileindex);
}

void	nochange(void*	&,ULong&)	{};

void	fileman::makerootdirlist()
{
	assumefakedir=255;

static char	worker[1250];
		dirfakeblock=worker;
const	int	HERE=0,EXE=2,CD=70,PARAM=135;
		worker[0]='.';worker[1]=0;
		Getexedirectory(&worker[EXE]);
		GetCDdirectory(&worker[CD]);
		GetParamDir(&worker[PARAM]);

		direntries[0].driverfile=RCH_DIRBASE;
		direntries[0].parentdir=RAMCACHEHANDLEDIR;
		direntries[0].dirnameind=(DirNameInd) HERE;

		direntries[1].driverfile=RCH_DIRBASE;
		direntries[1].parentdir=RAMCACHEHANDLEDIR;
		direntries[1].dirnameind=(DirNameInd) EXE;

		direntries[2].driverfile=RCH_DIRBASE;
		direntries[2].parentdir=RAMCACHEHANDLEDIR;
		direntries[2].dirnameind=(DirNameInd) CD;

		direntries[3].driverfile=RCH_DIRBASE;
		direntries[3].parentdir=RAMCACHEHANDLEDIR;
		direntries[3].dirnameind=(DirNameInd) PARAM;

		fileblockptr filrootblock=NULL;
		nestcount++;
		if	(existnumberedfile(FIL_HEREROOTDIR))
			filrootblock=loaddirlist(FIL_HEREROOTDIR);
		else
		if	(	(worker[EXE])
			&&	(existnumberedfile(FIL_EXEROOTDIR)))
			filrootblock=loaddirlist(FIL_EXEROOTDIR);
		else
		if	(	(worker[CD])
			&&	(existnumberedfile(FIL_CDROMROOTDIR)))
			filrootblock=loaddirlist(FIL_CDROMROOTDIR);
		else
		if	(	(worker[PARAM])
			&&	(existnumberedfile(FIL_PARAMROOTDIR)))
			filrootblock=loaddirlist(FIL_PARAMROOTDIR);
		else
			_Error.ReallyEmitSysErr("Can't find ROOTS.DIR");
		nestcount--;

		filrootblock->link->datasize=0;
		filrootblock->link->fileblockdata=NULL;
		dirrootblock=filrootblock->fileblockdata;
		delete filrootblock;

		if ((direntries[1].driverfile==RCH_DIRBASE)	&& (worker[EXE]==0))
			direntries[1].driverfile=INVALIDFILENUM;
		if ((direntries[2].driverfile==RCH_DIRBASE)	&& (worker[CD]==0))
			direntries[2].driverfile=INVALIDFILENUM;
		if ((direntries[3].driverfile==RCH_DIRBASE)	&& (worker[PARAM]==0))
			direntries[3].driverfile=INVALIDFILENUM;
}

void	fileman::Getexedirectory(string	exedir)
{
	exedir[0]=0;
}

void	fileman::GetCDdirectory(string	cddir)
{
}

void	fileman::GetParamDir(string		paramdir)
{
	paramdir[0]=0;
}

void	fileman::translatedirlist(void*	&dataarea,ULong&	datalengthin)
{
string	datascan=	(string)dataarea,
		outptr=		(string)dataarea;
int		outind=0;
ULong	datalength=datalengthin;

dirindex	dirnum,parentnum;
ULong	mathret;
	while (	(*datascan<'0')	  ||	(*datascan>'9'))
	{
		datascan++;
		datalength--;
	}

	while (datalength>0)
	{

		mathret=Math_Lib.a2iend(datascan,datalength);
		if (mathret>255)
			_Error.EmitSysErr("Dir num %i too high!",mathret);
		dirnum=(dirindex) mathret;
		while (*datascan<=' ')
		{
			datascan++;
			datalength--;
		}
		if ((*datascan<='9')&&(*datascan>='0'))
		{
			mathret=Math_Lib.a2iend(datascan,datalength);
			if (mathret>255)
				_Error.EmitSysErr("Dir num %i too high!",mathret);
			parentnum=(dirindex) mathret;
			if (parentnum==dirnum)
				parentnum=RAMCACHEHANDLEDIR;
			while (*datascan<=' ')
			{
				datascan++;
				datalength--;
			}
		}
		else
			parentnum=RAMCACHEHANDLEDIR;
int		pathstart=outind;
		if (datascan[0]=='"')
			do{
				outptr[outind++]=*++datascan;
				datalength--;
			}while (datascan[1]!='"');
		else
			while (*datascan>' ')
			{
				outptr[outind++]=*(datascan++);
				datalength--;
			}
		outptr[outind++]=0;
		while (*datascan!='\n')
		{
			datascan++;
			datalength--;
		}
#if defined(BOB_LINUX)
		while (	(datalength>0) &&	(*datascan<'0'))
#else
		while (	(*datascan<'0') &&	(datalength>0))
#endif
		{
			datascan++;
			datalength--;
		}

		if (parentnum==RAMCACHEHANDLEDIR)
		{
			if (dirnum>16)
				_Error.EmitSysErr("Base directory over 16");
		} 
		else
		{
			if (FILEMAN.direntries[parentnum].driverfile==INVALIDFILENUM)
				_Error.EmitSysErr("parent directory number not yet loaded");
			if (	(outptr[pathstart]=='\\')
				||	(outptr[pathstart+1]==':'))
				_Error.EmitSysErr("Non-base directory starts with root path");

		}
		if 	(	(outptr[pathstart]=='.')  &&	(outptr[pathstart+1]==0))
		{
			pathstart=fileman::ALIASDIRIND;
		}

		FILEMAN.direntries[dirnum].driverfile=FILEMAN.currfilenum;
		FILEMAN.direntries[dirnum].dirnameind=(fileman::DirNameInd) pathstart;
		FILEMAN.direntries[dirnum].parentdir=parentnum;

	}

}

void	retranslatedirlist(void*	&dataarea,ULong&	datalengthin)
{
string	datascan=	(char*)dataarea,
		outptr=		(char*)dataarea;
int		outind=0,
		datalength=datalengthin;

	while (	(*datascan<'0')	  ||	(*datascan>'9'))
	{
		datascan++;
		datalength--;
	}
	while (datalength>0)
	{

		while (	(*datascan>='0') &&	(*datascan<='9'))
		{
			datascan++;
			datalength--;
		}
		while (	(*datascan<=' '))
		{
			datascan++;
			datalength--;
		}

		if ((*datascan<='9')&&(*datascan>='0'))
		{
			while (	(*datascan>='0') &&	(*datascan<='9'))
			{
				datascan++;
				datalength--;
			}
			while (*datascan<=' ')
			{
				datascan++;
				datalength--;
			}
		}
		if (datascan[0]=='"')
			do{
				outptr[outind++]=*++datascan;
				datalength--;
			}while (datascan[1]!='"');
		else
			while (*datascan>' ')
			{
				outptr[outind++]=*(datascan++);
				datalength--;
			}
		outptr[outind++]=0;
		while (*datascan!='\n')
		{
			datascan++;
			datalength--;
		}
#if defined(BOB_LINUX)
		while (	(datalength>0) &&	(*datascan<'0'))
#else
		while (	(*datascan<'0') &&	(datalength>0))
#endif
		{
			datascan++;
			datalength--;
		}

		}

}

fileblockptr	fileman::loaddirlist(FileNum	filenum)
{
	return(new fileblock (filenum,translatedirlist));
}

const	int	PATHSTEPCHARS	=	128;

void	fileman::makedirectoryname(dirindex	reqdir,int	pathend)
{
	if (reqdir!=currdirnum)
	{

		if	(direntries[reqdir].parentdir!=RAMCACHEHANDLEDIR)
			if (direntries[reqdir].dirnameind!=ALIASDIRIND)
			{
char			tmpstr[PATHSTEPCHARS];
string			trgpos=tmpstr;
int				strsize=1;
				{
					if (direntries[reqdir].driverfile==INVALIDFILENUM)
						_Error.EmitSysErr("Directory %02x not known!",reqdir);


fileblock		fbp(direntries[reqdir].driverfile,retranslatedirlist,2048,0,false);
string			srcpos=&((string) getdata(fbp))[direntries[reqdir].dirnameind];
				{
					int	strsize=1;
					string	cmppos=srcpos;
					while (*(cmppos++))	strsize++;
					if (strsize>=PATHSTEPCHARS)
						_Error.EmitSysErr("Path step too big: (%s)> %i",
										srcpos,PATHSTEPCHARS);
				}

				while ((*(trgpos++)=*(srcpos++))!=0)	strsize++;
				}
				pathend=pathend-strsize;
				if (pathend<0)
					_Error.ReallyEmitSysErr("Pathname limit exceeded!");
				makedirectoryname(direntries[reqdir].parentdir,pathend);
string			srcpos=tmpstr;
				trgpos=&pathname[pathend];
				while (--strsize!=0)	*(trgpos++)=*(srcpos++);
				*trgpos='\\';
			}
			else
				makedirectoryname(direntries[reqdir].parentdir,pathend);
		else
		{
fileblock	tmp((direntries[reqdir].driverfile==RCH_DIRBASE)
								?	dirfakeblock
								:	dirrootblock);

string		srcpos=&((string) getdata(tmp))[direntries[reqdir].dirnameind];
int			strsize=strlen(srcpos);
			if ((direntries[reqdir].dirnameind!=ALIASDIRIND))
			{
				if (	(strsize!=0)
		   		&&(srcpos[strsize-1]!='\\')
		   		&&(srcpos[strsize-1]!=':')
		   		)
				{
					pathnameindex=pathend-(strsize+1);
	string			trgpos=&pathname[pathnameindex];
					pathnameptr=trgpos;
					while (strsize--)	*(trgpos++)=*(srcpos++);
					*trgpos='\\';
				}
				else
				{
					pathnameindex=pathend-(strsize);
	string			trgpos=&pathname[pathnameindex];
					pathnameptr=trgpos;
					while (strsize--)	*(trgpos++)=*(srcpos++);
				}
			}
			else
			{
				pathnameindex=pathend;
			 	pathnameptr=&pathname[pathnameindex];
			}
		}
		currdirnum=reqdir;
	}
	else
	{
string		srcpos=&pathname[pathnameindex];
int			strsize = int(filenameindex)- int(pathnameindex);
			pathend-=strsize;
string		trgpos=pathnameptr=&pathname[pathend];
			pathnameindex=pathend;
			while (strsize--)	*(trgpos++)=*(srcpos++);
	}
}

void	fixmanualdirnum(void*	&srcdata,ULong& srcsize)
{
string	srcchar=(string)	srcdata;
	assert 	((srcsize) , "=0=wildcard - not implemented");
	if (srcchar[0]==0)
	{
	}
	if	(srcchar[12])
	{
int		entries=0;
ULong	indexer=0;
		while (srcchar[indexer]<=' ')	indexer++;
		while (indexer<srcsize)
		{
			entries++;
			while 	(srcchar[indexer]>' ')	indexer++;
			while 	(	(srcchar[indexer]<=' ')
					 &&	(indexer<srcsize)
					)
				indexer++;
		}
		indexer=entries*16;

		assert((indexer<=srcsize),"Storing back at present!");
string	outchar=srcchar;

		indexer=0;
		while(entries--)
		{
			while (srcchar[indexer]<=' ')	indexer++;
int			count=16;
			while 	(srcchar[indexer]>' ')
			{
				*(outchar++)=srcchar[indexer++];
				count--;
			}
			while (count--)
				*(outchar++)=0;
		}
	}
}

fileblockptr	fileman::readfilelist(dirindex	reqdir)
{
fileblockptr	dfblock;
	makedirectoryname(reqdir,filenameindex);
	if (nestcount==0 && reqdir!=assumefakedir)
		{
		nestcount++;
		dfblock=new fileblock
					(dirnum(reqdir),fixmanualdirnum,16L*256,0L,false);
		nestcount--;
		}
	else
		dfblock=new fileblock (namedirdir);
	return (dfblock);
}

string	fileman::namenumberedfilelessfail(FileNum	MyFile)
{
    if (direntries[dirnum(MyFile)].driverfile==INVALIDFILENUM)
    	return NULL;
	int		fnum=((int)MyFile & (int)FILENUMMASK)<<4;
	fileblockptr	fbp=NULL;
	if (fnum==0)
	{
		makedirectoryname(dirnum(MyFile),filenameindex);
		fbp= new fileblock (namedirdir);
	}
	else
		fbp=readfilelist(dirnum(MyFile));
	fileblock fb=fbp;
	currfilenum=MyFile;
	string		dirlister=(string)	fb.getdata();

	if (dirlister[0]==0)
		return("//");
	assert(  (dirlister[0]) , "Not expecting concatenated directory here!" );
	assert(  (dirlister[12]==0),
		  "Not expecting hand built file-list here!"
		 );

	if (fb.getsize() && (fnum>fb.getsize()))
    {
    	pathname[filenameindex]=0;
    }
    else
    {
		if (dirnum(MyFile)==assumefakedir && (int(MyFile)&255)==fakefileindex)
		{
			memcpy(namedirdir+fakefileoffset-filenameindex,pathname,filenameindex);
			return	namedirdir+fakefileoffset-filenameindex+(pathnameptr-pathname);
		}
		else
		{
			((ULong*) (&pathname[filenameindex]))[0]=((ULong*) (&dirlister[fnum]))[0];
			((ULong*) (&pathname[filenameindex]))[1]=((ULong*) (&dirlister[fnum]))[1];
			((ULong*) (&pathname[filenameindex]))[2]=((ULong*) (&dirlister[fnum]))[2];
			((ULong*) (&pathname[filenameindex]))[3]=0L;
			return	pathnameptr;
		}
    }


	return	pathnameptr;

}

void fileman::flushcachedfiles()
{
	fileblocklink::deletelink(-1);
}

string	fileman::namenumberedfile(FileNum	MyFile)
{
	fileblock	fb=readfilelist(dirnum(MyFile));
	currfilenum=MyFile;
	string		dirlister=(string)	fb.getdata();

	if (dirlister[0]==0)
		return("//");
	assert(  (dirlister[0]) ,"Not expecting concatenated directory here!" );
	assert(  (dirlister[12]==0),"Not expecting hand built file-list here!");
	currfilenum=MyFile;

	int		fnum=((int)MyFile & (int)FILENUMMASK)<<4;

	if (fb.getsize() && (fnum>fb.getsize()))
		_Error.EmitSysErr("File number (%04X) past end of Dir.Dir file!",MyFile);
	if (dirnum(MyFile)==assumefakedir && (int(MyFile)&255)==fakefileindex)
	{
		memcpy(namedirdir+fakefileoffset-filenameindex,pathname,filenameindex);
		if (errhandle)
		{
			fputs(namedirdir+fakefileoffset-filenameindex+(pathnameptr-pathname),errhandle);
			fputc('\n',errhandle);
		}
		return	namedirdir+fakefileoffset-filenameindex+(pathnameptr-pathname);
	}
	else
	{
		((ULong*) (&pathname[filenameindex]))[0]=((ULong*) (&dirlister[fnum]))[0];
		((ULong*) (&pathname[filenameindex]))[1]=((ULong*) (&dirlister[fnum]))[1];
		((ULong*) (&pathname[filenameindex]))[2]=((ULong*) (&dirlister[fnum]))[2];
		((ULong*) (&pathname[filenameindex]))[3]=0L;

		if (errhandle)
		{
			fputs(pathnameptr,errhandle);
			fputc('\n',errhandle);
		}

	
		return(pathnameptr);
	}
}

#if defined(BOB_LINUX)
static FILE* bob_open_marker_x(const char* name)
{
	if (!name) return NULL;
	const char* base = name;
	for (const char* q = name; *q; q++) if (*q=='/' || *q=='\\') base = q+1;
	char buf[1024];
	size_t len = strlen(name);
	if (len >= sizeof buf) return NULL;
	static const char* kFamily[] = { "button1", "button2", "titleb", "grip", "b_all1", "b_all2" };
	for (size_t i = (size_t)(base-name); i < len; i++) {
		if (name[i] != 'x' && name[i] != 'X') continue;
		memcpy(buf, name, i);
		memcpy(buf+i, name+i+1, len-i-1);
		buf[len-1] = 0;
		if (!getenv("BOB_MARKERX_ANY")) {
			const char* sb = buf; for (const char* q = buf; *q; q++) if (*q=='/'||*q=='\\') sb = q+1;
			bool ok = false;
			for (size_t k = 0; k < sizeof(kFamily)/sizeof(kFamily[0]); k++)
				if (strncasecmp(sb, kFamily[k], strlen(kFamily[k])) == 0) { ok = true; break; }
			if (!ok) continue;
		}
		FILE* f = fopen(buf, "rb");
		if (f) {
			fprintf(stderr, "[fileman] marker-x: '%s' -> '%s' (FIL_x placeholder substituted)\n",
				base, buf + (base-name));
			return f;
		}
	}
	return NULL;
}
#endif

#if defined(BOB_LINUX)
static FILE* bob_open_dds_as_x8(const char* name)
{
	if (!name || getenv("BOB_DDS_NO_X8")) return NULL;
	size_t len = strlen(name);
	if (len < 5 || len >= 1020 || strcasecmp(name + len - 4, ".dds") != 0) return NULL;
	char buf[1024];
	static const char* kExt[] = { ".X8", ".x8" };
	for (int k = 0; k < 2; k++) {
		memcpy(buf, name, len - 4); strcpy(buf + len - 4, kExt[k]);
		FILE* f = fopen(buf, "rb");
		if (f) {
			static char s_logged[16][64]; static int s_n = 0; int seen = 0;
			for (int i = 0; i < s_n; i++) if (!strncmp(s_logged[i], buf + (len > 60 ? len - 60 : 0), 63)) seen = 1;
			if (!seen) {
				if (s_n < 16) { strncpy(s_logged[s_n], buf + (len > 60 ? len - 60 : 0), 63); s_logged[s_n][63] = 0; s_n++; }
				fprintf(stderr, "[fileman] dds->x8: '%s' -> '%s' (this engine reads IFF maps only)\n", name, buf);
			}
			return f;
		}
	}
	return NULL;
}
#endif

FILE*	fileman::easyopennumberedfile(FileNum	MyFile)
{
string	name=namenumberedfile(MyFile);
#if defined(BOB_LINUX)
		{ FILE* x8 = bob_open_dds_as_x8((const char*)name); if (x8) return x8; }
#endif
		FILE* rv=fopen(name,"rb");
#if defined(BOB_LINUX)
		if (!rv && !getenv("BOB_NO_MARKER_X")) rv = bob_open_marker_x((const char*)name);
#endif
		return(rv);

}
bool	BLOCKCHILD=false;
FILE*	fileman::opennumberedfile(FileNum	MyFile)
{
FILE*	retval=easyopennumberedfile(MyFile);
	while (!retval)
	{
    char* path=pathnameptr;
    if (dirnum(MyFile)==assumefakedir && ((int)MyFile&255)==fakefileindex)
    	path=namedirdir+fakefileoffset-filenameindex+(pathnameptr-pathname);
    #if defined(BOB_LINUX)
		{
			enum { FM_WARN_MAX = 128 };
			static FileNum warned[FM_WARN_MAX];
			static int nwarned = 0;
			static int warn_full = 0;
			int seen = 0;
			for (int wi = 0; wi < nwarned; wi++)
				if (warned[wi] == MyFile) { seen = 1; break; }
			if (!seen)
			{
				if (nwarned < FM_WARN_MAX)
					warned[nwarned++] = MyFile;
				else if (!warn_full)
				{
					warn_full = 1;
					fprintf(stderr, "[fileman] missing-file table full -- further misses NOT listed\n");
				}
				if (!warn_full)
					fprintf(stderr, "[fileman] missing file %04x=%s -- returning NULL\n",
							(unsigned)MyFile, path);
			}
			return(NULL);
		}
    #endif
    #ifdef __MSVC__
    	CString string;
		char* n=pathnameptr;
		char buffer[1000];
		strcpy(buffer,pathnameptr);
		char* fname=buffer;
		if (dirnum(MyFile)==assumefakedir && (MyFile&255)==fakefileindex)
			fname=namedirdir+fakefileoffset-filenameindex+(pathnameptr-pathname);

		BLOCKCHILD=true;
		string.LoadString(IDS_INSERTCD);

		if(MessageBox(NULL,string,fname,MB_RETRYCANCEL|MB_SYSTEMMODAL|MB_TOPMOST|MB_SETFOREGROUND|MB_ICONHAND)
			==IDCANCEL)
		{
				string.LoadString(IDS_FILENOTEXIST);

				_Error.ReallyEmitSysErr(string,
							 MyFile,pathnameptr);
		}
		pathnameptr=n;
		strcpy(pathnameptr,buffer);
    #else

				_Error.ReallyEmitSysErr("File not found: %04x=%s",
							 MyFile,path);

	#endif
		BLOCKCHILD=false;
		retval=easyopennumberedfile(MyFile);
		if (retval)
			InvalidateRect(NULL,NULL,NULL);
	}
		return(retval);
}

Bool	fileman::IsConcatinatedFile(FileNum	MyFile)
{
	Bool	retval=FALSE;
	return(retval);
}

Bool	fileman::existnumberedfile(FileNum	MyFile)
{
	for (fileblocklink	**search=&FILEMAN.direntries[dirnum(MyFile)].freedfiles;
		*search;
		search=&search _->dir.next
		)
		if (search _->filenum==MyFile)
			return TRUE;
		string	name=namenumberedfilelessfail(MyFile);
		if (name==NULL || name[0]==0 || name[1]==0)
			return(FALSE);
			FILE* retval=fopen(name,"rb");
		if (retval==NULL)
			return(FALSE);
			closefile(retval);
			return(TRUE);
}

ULong	fileman::getfilesize(FILE*	filehandle)
{
ULong 	oldpos=(ULong)	ftell(filehandle);
		fseek(filehandle,0,SEEK_END);
ULong 	returnval=(ULong)	ftell(filehandle);
		fseek(filehandle,oldpos,SEEK_SET);
		return(returnval);
};
ULong	fileman::seekfilepos(FILE*	filehandle,ULong	offset)
{
	fseek(filehandle,offset,SEEK_SET);
	return((ULong) ftell(filehandle));
};
ULong	fileman::readfileblock(
				FILE*	filehandle,
				void*	fileblockdata,
				ULong	datasize
						)
{
	ULong rv=(fread(fileblockdata,1,datasize,filehandle));

	return rv;
}
void	fileman::closefile(FILE*	filehandle)
{
	fclose(filehandle);	

}

static	Bool	gotnewfix=FALSE;

#ifdef __WATCOMC__
	extern	SLong eip();
	#pragma aux eip="call next" "next: pop eax" value [eax]
#else
#if defined(BOB_LINUX)
inline SLong eip()	{ return (SLong)(intptr_t)__builtin_return_address(0); }
#elif defined(__MSVC__)
inline SLong eip()
{
	SLong	retval;
    __asm
    {
		call next;
		next: pop eax;
		mov retval,eax;
    }
    return retval;
}

#endif
#endif
#ifdef __WATCOMC__
	extern	SLong* esp();
	#pragma aux esp="mov eax,esp" value [eax]
#else
#if defined(BOB_LINUX)
inline SLong* esp()	{ return (SLong*)__builtin_frame_address(0); }
#elif defined(__MSVC__)
inline SLong* esp()
{
	SLong*	retval;
    __asm
    {
		mov eax,esp;
		mov retval,eax;
    }
    return retval;
}

#endif
#endif

void	fileblock::makefileblock
		(FileNum	MyFile,
		filetrans*	MyTrans,
		ULong	blocksize,
		ULong	offset,
		bool	processlock)
{

FILE*	filehandle;
	link=NULL;
	fileblockdata=NULL;
	if (BLOCKCHILD)
		return;

	if (processlock)
	{
		while(LockExchange(&interlocker,1))
			Sleep(20);
	}

	if ((fileblockdata=link->makelink(MyFile,offset,blocksize,link))==NULL)
	{
		dirindex di=dirnum(MyFile);

		if (di==RAMCACHEHANDLEDIR)
		{
			assert(blocksize!=0 && blocksize!=0x7fffffff,": Must set a size for RAM blocks");
			if (processlock)
			{
				LockExchange(&interlocker,0);
			}
			link->datasize=blocksize;
			assert(blocksize,"Must provide data size for RAMBUFFER");
			assert(MyTrans,"Must provide translate fn for RAMBUFFER");
			FILEMAN.MakeRoomFor(blocksize);
			fileblockdata = new voidbigblock [blocksize];
		}
		else
		{
			if (FILEMAN.direntries[di].openfile.number==MyFile)
			{
				if (processlock)
				{
					LockExchange(&interlocker,0);
				}
				filehandle=FILEMAN.direntries[di].openfile.handle;
				link->datasize=blocksize;
				FILEMAN.seekfilepos(filehandle,offset);
				FILEMAN.direntries[di].openfile.currfileindex=offset+blocksize;
				assert(FILEMAN.direntries[di].openfile.currfileindex<=FILEMAN.direntries[di].openfile.maxfilesize,"Past end of file");
			}
			else
			{
				if (FILEMAN.IsConcatinatedFile(MyFile)==TRUE)
				{
				   filehandle=NULL;
#ifdef __WATCOMC__
	INT3();
#endif
#ifdef __MSVC__
	INT3;
#endif
				}
				else
				{
					filehandle=	FILEMAN.fileman::opennumberedfile(MyFile);
					if (processlock)
					{
						LockExchange(&interlocker,0);
					}
					FILEMAN.fileloadedthisframe=TRUE;
#if defined(BOB_LINUX)
					if (!filehandle)
					{
						link->datasize=0;
						link->fileblockdata=NULL;
						fileblockdata=NULL;
						return;
					}
#endif
					link->datasize=		FILEMAN.getfilesize(filehandle);
					if (!link->datasize)
						filehandle=filehandle;
					if (!blocksize)
						filehandle=filehandle;

					if (link->datasize>blocksize)
					{
						if (FILEMAN.direntries[di].openfile.number!=INVALIDFILENUM)
							FILEMAN.closefile(FILEMAN.direntries[di].openfile.handle);
						FILEMAN.direntries[di].openfile.number=MyFile;
						FILEMAN.direntries[di].openfile.handle=filehandle;
						FILEMAN.direntries[di].openfile.maxfilesize=link->datasize;
						FILEMAN.direntries[di].openfile.currfileindex=offset+blocksize;
	
						if (offset>link->datasize)
							_Error.EmitSysErr("Index past end of file");
						link->datasize=blocksize;
						if (!link->datasize)
							filehandle=filehandle;
						if (offset)
								FILEMAN.seekfilepos(filehandle,offset);
					}
					else
						assert((offset==0),"Can only use offset if buffer smaller than file!");
				}
			}
            #if	defined(__WATCOMC__) || defined (__MSVC__)
			#ifndef NDEBUG
			SLong b4=eip();

			#endif
            #endif
			if (File_Man.errhandle)
				fprintf(File_Man.errhandle,"-%8i/%8i + %8i\n",File_Man.totalfilesysmemused,File_Man.totalfilesysmem,link->datasize);
			FILEMAN.MakeRoomFor(link->datasize);
#if !defined(NDEBUG) && !defined(__BCPLUSPLUS__)
#undef new
			if ((fileblockdata = new(__HERE__ ": -data for file num:",MyFile) voidbigblock [link->datasize])==NULL)
#define new DEBUG_NEW
#else
			if ((fileblockdata = new voidbigblock [link->datasize])==NULL)
#endif
				_Error.EmitSysErr("Failed to allocate memory for file load "
									"(file %x, size %d)",
									MyFile,link->datasize);
            #if	defined(__WATCOMC__) || defined (__MSVC__)
			#ifndef NDEBUG
			SLong ft=eip();
			if (	*((SLong*)fileblockdata-3) >=b4
				&&	*((SLong*)fileblockdata-3) <=ft
				)
			{
				*((SLong*)fileblockdata-3)=esp()[18];
				gotnewfix=TRUE;
			}
			#endif
            #endif
			if (!FILEMAN.readfileblock(filehandle,fileblockdata,link->datasize))
				filehandle=filehandle;
			if (FILEMAN.direntries[di].openfile.number!=MyFile)
				FILEMAN.closefile(filehandle);
		}

		if (MyTrans)
			{
			voidbigblock*	oldfbd=(voidbigblock*) fileblockdata;
			ULong	oldds=link->datasize;
			MyTrans(fileblockdata,link->datasize);
			if (oldfbd!=(voidbigblock*) fileblockdata)
			{
				FILEMAN.MakeRoomFor(-int(oldds));
				delete [] oldfbd;
			}
			}
		link->fileblockdata=fileblockdata;
	}
	else
		if (processlock)
		{
			LockExchange(&interlocker,0);
		}
#ifndef	NDEBUG
	if (link)
		robtotalfilememused += link->datasize;
#endif
}
	fileblock::fileblock(void*	dataarea)
{
	link=NULL;
	fileblockdata=dataarea;
}

	fileblock::fileblock(const fileblockptr srcblockptr)
{
	link=srcblockptr->link;
	srcblockptr->link=NULL;
	fileblockdata=srcblockptr->fileblockdata;
	srcblockptr->fileblockdata=NULL;
	delete srcblockptr;
}

DES	fileblock::~fileblock()
{
	if (link)
		link->breaklink();
#ifdef	NO_EXTRA_BUFFERING
	fileblocklink::deletelink(-2);

#endif
	{

	}
}

Bool	fileman::loadednumberedfile(FileNum filenum,int offset)
{
dirindex reqdir=dirnum(filenum);
fileblocklink	**search=&direntries[reqdir].freedfiles;
fileblocklink	*s2;
	while (*search)
	{
		if (search _->filenum==filenum)
			if (search _->fileoffset==offset)
				return(TRUE);
		search=&search _->dir.next;
	}
	return	FALSE;
}
#if defined(BOB_LINUX)
void*	fileblocklink::BOB_GetOpenFileData(FileNum filenum)
{
	dirindex reqdir=dirnum(filenum);
	for (fileblocklink* s=FILEMAN.direntries[reqdir].openfiles; s; s=s->dir.next)
		if (s->filenum==filenum && s->fileoffset==0)
			return s->fileblockdata;
	return 0;
}
#endif

void*	fileblocklink::makelink(FileNum filenum,ULong fileoffset,ULong size,fileblocklink*&link)
{
int	filehandle=-1;
dirindex reqdir=dirnum(filenum);
fileblocklink	**search=&FILEMAN.direntries[reqdir].freedfiles;
fileblocklink	*s2;
	while (*search)
	{
		if (search _->filenum==filenum)
			if (search _->fileoffset==fileoffset)
			{
				assert(	(fileoffset==0 || search _->datasize==size)
						,"Indexed part of file with different size!");
				link=s2=*search;
				s2->dir.remove(s2);
				s2->heap.remove(s2);
				s2->dir.insert(s2,FILEMAN.direntries[reqdir].openfiles);
				s2->heap.insert(s2,FILEMAN.allactivefiles);
				#ifndef NDEBUG
					if (gotnewfix)
						*((ULong*)s2->fileblockdata-3)&=0x0fffffff;
				#endif
				return(s2->fileblockdata);
			}
			else
			{
				filehandle=search _->filehandle;
			}
		search=&search _->dir.next;
	}
	s2=FILEMAN.direntries[reqdir].openfiles;
	while (s2)
	{
		if (s2->filenum==filenum)
		{
#if defined(BOB_LINUX)
			if (getenv("BOB_TRACE_FILEBLK"))
			{
				void* bt[32]; int n=backtrace(bt,32);
				fprintf(stderr,"[fileblk] FATAL: filenum %x already open -- chain:\n",(unsigned)filenum);
				fflush(stderr);
				backtrace_symbols_fd(bt,n,2);
			}
#endif
			_Error.ReallyEmitSysErr("Opened file block (%x) again without closing!",filenum);
		}
		s2=s2->dir.next;
	}

#if !defined(NDEBUG) && !defined(__BCPLUSPLUS__)
#undef new
	link=s2=new(__HERE__ ": -fileblock",filenum) fileblocklink;
#define new DEBUG_NEW
#else
	link=s2=new fileblocklink;
#endif
	link->filenum=filenum;
	link->fileoffset=fileoffset;
	link->fileblockdata=NULL;
	link->filehandle=filehandle;
	s2->dir.insert(s2,FILEMAN.direntries[reqdir].openfiles);
	s2->heap.insert(s2,FILEMAN.allactivefiles);
	return(NULL);

}

Bool	fileblocklink::breaklink()
{
	if (this)
	{
		dir.remove(this);
		heap.remove(this);

		if (fileblockdata)
		{
			#ifndef NDEBUG
				if (gotnewfix)
					*((ULong*)fileblockdata-3)|=0x80000000;
			#endif
			fileblocklink	**search=&FILEMAN.direntries[dirnum(filenum)].freedfiles;
			while (*search && search _->filenum<=filenum)
				search=& search _->dir.next;
			dir.insert(this,*search);

			search = & FILEMAN.allfreedfiles;
			while (*search && search _->datasize<=datasize+500)
				search=& search _->heap.next;
			heap.insert(this,*search);
			return(TRUE);
		}
		else
			delete this;
	}
	return(FALSE);
}

void	fileblocklink::deletedirchain(FileNum fnum)
{
dirindex reqdir=dirnum(fnum);
fileblocklink	*s2;
fileblocklink	*search=FILEMAN.direntries[reqdir].freedfiles;
	while (search)
	{
		s2=search;
		s2->dir.remove(s2);
		s2->heap.remove(s2);
		delete [] (voidbigblock*) s2->fileblockdata;
		FILEMAN.MakeRoomFor(-int(s2->datasize));
		delete s2;
		search=FILEMAN.direntries[reqdir].freedfiles;
	};
}

Bool	fileblocklink::deletelink(ULong size)
{
	fileblocklink	*s2 = FILEMAN.allfreedfiles;
		while (s2 && s2->datasize<size)
			s2=s2->heap.next;

	if (s2)
	{
		s2->dir.remove(s2);
		s2->heap.remove(s2);
		delete [] (voidbigblock*) s2->fileblockdata;
		FILEMAN.MakeRoomFor(-int(s2->datasize));
		delete s2;
		return(TRUE);
	}

	if (size!=(ULong)-2)
	{
		if (!FILEMAN.allfreedfiles)
		{
			SHAPESTUFF.UnLoadRequiredShapes();
		}

		if (!FILEMAN.allfreedfiles)
		{
 			Image_Map.UnLoadImageMapPtrs();
		}
	}
	if (FILEMAN.allfreedfiles)
	{
		s2 = FILEMAN.allfreedfiles;
		while (s2)
		{
			s2->dir.remove(s2);
 			FILEMAN.allfreedfiles=s2->heap.next;
			delete [] (voidbigblock*) s2->fileblockdata;
			FILEMAN.MakeRoomFor(-int(s2->datasize));
			delete s2;
			s2=FILEMAN.allfreedfiles;
		}
		return(TRUE);
	}
	else
		return(FALSE);
}
void	fileman::MakeRoomFor(int delta)
{
	if (totalfilesysmemused>totalfilesysmem)
    	totalfilesysmemused+=delta;
    else
    {
    	totalfilesysmemused+=delta;
	    #ifndef	__BCPLUSPLUS__
		if (totalfilesysmemused>totalfilesysmem)
		{
			if (File_Man.errhandle)
				fprintf(File_Man.errhandle,"#%8i/%8i + %8i\n",File_Man.totalfilesysmemused,File_Man.totalfilesysmem,delta);

			if (totalfilesysmem==5000000)
				fileblocklink::deletelink(totalfilesysmem);
			else
				fileblocklink::deletelink(delta);

			if (File_Man.errhandle)
				fprintf(File_Man.errhandle,"@%8i/%8i + %8i\n",File_Man.totalfilesysmemused,File_Man.totalfilesysmem,delta);
		}
	    #endif
    }
}

	fileman::dirfileentry::dirfileentry()
{
	driverfile=INVALIDFILENUM;
	freedfiles=NULL;
	openfiles=NULL;

}

Bool	fileman::quitonfailalloc=TRUE;
int	fileman::MyMemFailPFU(unsigned s)
{
	if (MemFailPFU)
		if (MemFailPFU(s))
			return(TRUE);

	if (fileblocklink::deletelink(s))
		return(TRUE);
	if (quitonfailalloc)
		_Error.ReallyEmitSysErr("Memory request failed for %ibytes (%2iM%4iK%4iB)",
			s,s/(1024*1024),(s/1024)%1024,s%1024);
	return(FALSE);
}

CON	dirlist::dirlist(FileNum d):
	dirnum(d)
{
	ownfilelist=FALSE;
	pathname=NULL;

	while(LockExchange(&interlocker,1))
		Sleep(20);
	makedirlist(FILEMAN.makedirectoryname(::dirnum(d)),"*.*");
	LockExchange(&interlocker,0);
}

CON	dirlist::dirlist(FileNum d,char* w):
	dirnum(d)
{
	pathname=NULL;
	ownfilelist=FALSE;

	while(LockExchange(&interlocker,1))
		Sleep(20);
	makedirlist(FILEMAN.makedirectoryname(::dirnum(d)),w);
	LockExchange(&interlocker,0);
}

CON	dirlist::dirlist(char* d,char* w):
	dirnum(INVALIDFILENUM)
{
	pathname=NULL;
	ownfilelist=FALSE;
	makedirlist(d,w);
}


void	dirlist::makedirlist(char* p,char* w)
{

	pathlen=strlen(p);
	pathname=new char [pathlen+(int)FNAMESIZE+2];

	wildname=w;
	ownfilelist=TRUE;
	w=pathname;
	if (*p)
	{
		while (*p) *w++=*p++;
		if (*(p-1)!='\\')
		{
			*w++='\\';
			pathlen++;
		}
	}
	p=wildname;
	while ((*w++=*p++)!=0);
	char*	tmpflist= new char [FNAMESIZE*MAXFLIST];
	int i=0;
	p=wildname;
	w=&tmpflist[i*FNAMESIZE];
	while ((*w++=*p++)!=0);
	i++;
#ifdef __WATCOMC__

	dirent* dir=opendir(pathname);
	dirent* dent=dir;
	if (dir)
	{
		dent=readdir(dir);
		while (i<MAXFLIST&&dent)
		{
			if ((dent->d_attr&_A_SUBDIR)==0)
			{
				p=dent->d_name;

				if (strlen (p) > 15)
					p = " Bad Long Name";

				w=&tmpflist[i*FNAMESIZE];
				while ((*w++=*p++)!=0);
				i++;
			}
			dent=readdir(dir);
		}
		closedir(dir);
	}
#endif
#ifdef __MSVC__

	WIN32_FIND_DATA results;
	HANDLE h=FindFirstFile(pathname,&results);
	while (i<MAXFLIST && h!=INVALID_HANDLE_VALUE)
	{
		p=results.cAlternateFileName;
		w=&tmpflist[i*FNAMESIZE];
		while ((*w++=*p++)!=0);
		i++;
		if (!FindNextFile(h,&results)) break;
	}

#endif
	numfiles=i;
	filelist=new char [i*FNAMESIZE];
	while (i--)
	{
	 	p=&tmpflist[i*FNAMESIZE];
		w=&filelist[i*FNAMESIZE];
	 	while ((*w++=*p++)!=0);
	}
	delete [] tmpflist;
}


char*	dirlist::operator+(char *c)
{
		char* pn;
		pn=&pathname[pathlen];
		for (int i=FNAMESIZE;--i!=0;)
			*pn++=*c++;
		return(pathname);
}

void dirlist::operator -= (int i)
{
	operator -= (operator [] (i));
}

void dirlist::operator -= (char* s)
{
	char* pname = operator	+ (s);
	remove(pname);
}


DES	dirlist::~dirlist()
{
	if (ownfilelist)
 		delete [] filelist;
	filelist=NULL;
	delete pathname;
	pathname=NULL;
	pathlen=0;
}

void fileman::InitFileSystem()
{

#ifdef	_MSC_VER
#endif
	MEMORYSTATUS	memstats={sizeof(MEMORYSTATUS)};
	GlobalMemoryStatus(&memstats);
	const int blocksize=4096;
	typedef	char k4[blocksize];
	const ULong MEMBLOCKSsize=(memstats.dwTotalPhys>20000000)?(memstats.dwTotalPhys/2):5000000;
	if (MEMBLOCKSsize>memstats.dwAvailPhys+memstats.dwAvailPageFile)
		_Error.ReallyEmitSysErr("Not Enough Virtual memory.\nWanted %iK, Got %iK phys and %iK virtual",
								MEMBLOCKSsize/1024,memstats.dwAvailPhys/1024,memstats.dwAvailPageFile/1024);
	int totalscore=0;
#ifdef NOMEMTEST
	const int MEMBLOCKS= MEMBLOCKSsize/blocksize-1;
	k4* lump=new k4[MEMBLOCKS];
	Mono_Text.Print((UByte*)"Before mem test pass 0");
	int	i;
	for (i=0;i<MEMBLOCKS;i++)
		totalscore+=lump[i][0]+lump[i][blocksize-1];
	Mono_Text.Print((UByte*)"After pass 1 ");
	for (i=0;i<MEMBLOCKS;i++)
		totalscore+=lump[i][0]+lump[i][blocksize-1];
	Mono_Text.Print((UByte*)"After pass 2 ");
	for (i=0;i<MEMBLOCKS;i++)
		totalscore+=lump[i][0]+lump[i][blocksize-1];
	Mono_Text.Print((UByte*)"After pass 3 ");
	delete []lump;
#else
#ifdef	_MSC_VER
#endif
#endif

	GlobalMemoryStatus(&memstats);
	if (MEMBLOCKSsize>memstats.dwAvailPhys+memstats.dwAvailPageFile)
		_Error.ReallyEmitSysErr("Not Enough Virtual memory.\nWanted %iK, Got %iK phys and %iK virtual",
								MEMBLOCKSsize/1024,memstats.dwAvailPhys/1024,memstats.dwAvailPageFile/1024,totalscore);
#ifdef	_MSC_VER
#endif

	totalmem=memstats.dwTotalPhys;
	totalfilesysmem=MEMBLOCKSsize;
	totalmemused=4000000;
	totalfilesysmemused=0;

#ifdef	DUMP_USED_FILES
	errhandle = fopen(DUMP_USED_FILES,"wt");
#endif

	makerootdirlist();
	delete loaddirlist(FIL_CommonDIR);
	delete loaddirlist(FIL_640resDIR);
	delete loaddirlist(FIL_soundsDIR);
	delete loaddirlist(FIL_battleDIR);

	driveletter='F';

}

dirindex fileman::getbasedir(dirindex	d)
{
	dirindex	n=d;

	while (direntries[n].driverfile!= INVALIDFILENUM
		&& direntries[n].parentdir != RAMCACHEHANDLEDIR)
		n=direntries[n].parentdir;
	if (direntries[n].driverfile==INVALIDFILENUM)
		return(RAMCACHEHANDLEDIR);
	return(n);
}

int	fileman::filesindir(FileNum MyFile)
{
fileblock	fb=readfilelist(dirnum(MyFile));
string		dirlister=(string)	fb.getdata();
			assert(  (dirlister[0]) ,"Not expecting concatenated directory here!" );
			assert(  (dirlister[12]==0),"Not expecting hand built file-list here!");
return	(fb.getsize()>>4);
}

int		FileMan::filesindir(FileNum dirnum)
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	int rv=fileman::filesindir(dirnum);
	LockExchange(&interlocker,0);
	return rv;
}
Bool	FileMan::existnumberedfile(FileNum filenum)
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	Bool rv=fileman::existnumberedfile(filenum);
	LockExchange(&interlocker,0);
	return rv;
}
ULong	FileMan::readfileblock(FILE* openhandle,void* dataarea,ULong areasize)
{
	return	fileman::readfileblock(openhandle,dataarea,areasize);
}

ULong	FileMan::seekfilepos(FILE* openhandle,ULong offset)
{
	return	fileman::seekfilepos(openhandle,offset);
}
FILE*	FileMan::opennumberedfile(FileNum filenum)
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	FILE*	rv=fileman::opennumberedfile(filenum);
	LockExchange(&interlocker,0);
	return rv;
}

void	FileMan::setcdsavedata()
{
	fileman::setcdsavedata();
}

void	FileMan::closefile(FILE* openhandle)
{
	fileman::closefile(openhandle);
}
char*	FileMan::makedirectoryname(dirindex	reqdir)
{
	fileman::makedirectoryname(reqdir);
	pathname[filenameindex]=0;
	return	pathnameptr;
}
string	FileMan::namenumberedfile(FileNum f)
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	string rv=fileman::namenumberedfile(f);
	LockExchange(&interlocker,0);
	return rv;
}

void FileMan::flushcachedfiles()
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	fileman::flushcachedfiles();
	LockExchange(&interlocker,0);
}

string	FileMan::namenumberedfile(FileNum f, string sss)
{

	while(LockExchange(&interlocker,1))
		Sleep(20);
	string rv=fileman::namenumberedfile(f);
	strcpy(sss,rv);
	LockExchange(&interlocker,0);
	return sss;
}
string	FileMan::namenumberedfilelessfail(FileNum f)
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	string rv=fileman::namenumberedfilelessfail(f);
	LockExchange(&interlocker,0);
	return rv;
}
void	FileMan::InitFileSystem()
{	
	fileman::InitFileSystem();
}

void FileMan::SetupAreaFiles(FileNum* fn)
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	fileman::SetupAreaFiles(fn);
	LockExchange(&interlocker,0);
}

void FileMan::CloseAreaFiles()
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	fileman::CloseAreaFiles();
	LockExchange(&interlocker,0);
}

void* FileMan::loadCDfile(FileNum a,SLong b,SLong c,Bool skipread)
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	void* retval=fileman::loadCDfile(a,b,c,skipread);
	LockExchange(&interlocker,0);
	return retval;
}

void FileMan::pingCD()
{
	while(LockExchange(&interlocker,1))
		Sleep(20);
	fileman::pingCD();
	LockExchange(&interlocker,0);
}

SLong	FileMan::getTotalMem()
{
#ifndef NDEBUG
	if (totalmem>60*1024*1024 && totalmem<256*1024*1024)
		return 60*1024*1024;
#endif
	return totalmem;
}

SLong	FileMan::getTotalFileMemUsed()
{
#ifndef	NDEBUG
	return robtotalfilememused;
#else
	return 0;
#endif
}

void	FileMan::DebugLog(char* fst, ...)
{
#if !defined(NDEBUG) && !defined(__BCPLUSPLUS__)
	if (errhandle)
	{
		char	tmpstring[255];
		va_list	marker;

		va_start(marker,fst);

		_vsnprintf(tmpstring,255,fst,marker);

		fprintf(errhandle,"%s\n",tmpstring);
	}
#endif
}
