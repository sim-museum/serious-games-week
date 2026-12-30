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

#define VC_EXTRALEAN
#include <afxctl.h>
#include <afxwin.h>
#include <afxext.h>
#include <afxole.h>
#include <afxodlgs.h>
#include <afxdisp.h>
#ifndef _AFX_NO_AFXCMN_SUPPORT
#include <afxcmn.h>
#endif

#include	"DOSDEFS.H"
#define		F_GRAFIX
#include 	<stdio.h>
#include    <string.h>
#include    <direct.h>
#include	"MINFILE.H"

#ifdef __MSVC__

#include <windows.h>

#include <winbase.h>
#endif

char	namedirdir[32]={'D','I','R','.','D','I','R',0,	 		0,0,0,0,0,0,0,0,
						'R','O','O','T','S','.','D','I','R',	0,0,0,0,0,0,0};



fileman	FILEMAN;
int	(*fileman::MemFailPFU) (unsigned)=NULL;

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
}

DES	fileman::~fileman()
{
	delete []dirrootblock;
	fileblocklink::deletelink(0x7fffffff);

}
string	dupandrepointtxt(string&	srcandtrg)
{
string
	newtrg=new char [strlen(srcandtrg)+1];
	strcpy(newtrg,srcandtrg);
	return(srcandtrg=newtrg);
}

void	nochange(void*	&,ULong&)	{};

void	fileman::makerootdirlist()
{

static char	worker[200];
		dirfakeblock=worker;
const	int HERE=0,EXE=2,CD=70,PARAM=135;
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
			ASSERT(FALSE);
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
	CDSetup(cddir);
}

void	fileman::GetParamDir(string		paramdir)
{
	paramdir[0]=0;
}

void	translatedirlist(void*	&dataarea,ULong&	datalengthin)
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

		mathret=FILEMAN.a2iend(datascan,datalength);
		if (mathret>255)
			ASSERT(FALSE);
		dirnum=(dirindex) mathret;
		while (*datascan<=' ')
		{
			datascan++;
			datalength--;
		}
		if ((*datascan<='9')&&(*datascan>='0'))
		{
			mathret=FILEMAN.a2iend(datascan,datalength);
			if (mathret>255)
				ASSERT(FALSE);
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
		while (	(*datascan<'0') &&	(datalength>0))
		{
			datascan++;
			datalength--;
		}

		if (parentnum==RAMCACHEHANDLEDIR)
		{
			if (dirnum>16)
				ASSERT(FALSE);
		} 
		else
		{
			if (FILEMAN.direntries[parentnum].driverfile==INVALIDFILENUM)
				ASSERT(FALSE);
			if (	(outptr[pathstart]=='\\')
				||	(outptr[pathstart+1]==':'))
				ASSERT(FALSE);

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
		while (	(*datascan<'0') &&	(datalength>0))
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

const	int PATHSTEPCHARS	=	20;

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
						ASSERT(FALSE);


fileblock		fbp(direntries[reqdir].driverfile,retranslatedirlist);
string			srcpos=&((string) getdata(fbp))[direntries[reqdir].dirnameind];
				{
					int	strsize=1;
					string	cmppos=srcpos;
					while (*(cmppos++))	strsize++;
					if (strsize>=PATHSTEPCHARS)
						ASSERT(FALSE);
				}

				while ((*(trgpos++)=*(srcpos++))!=0)	strsize++;
				}
				pathend=pathend-strsize;
				makedirectoryname(direntries[reqdir].parentdir,pathend);
string			srcpos=tmpstr;
				trgpos=&pathname[pathend];
				while (--strsize)	*(trgpos++)=*(srcpos++);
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
					while (--strsize)	*(trgpos++)=*(srcpos++);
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
int			strsize = filenameindex- pathnameindex;
			pathend-=strsize;
string		trgpos=pathnameptr=&pathname[pathend];
			pathnameindex=pathend;
			while (strsize--)	*(trgpos++)=*(srcpos++);
	}
}

void	fixmanualdirnum(void*	&srcdata,ULong& srcsize)
{
string	srcchar=(string)	srcdata;
	ASSERT 	((srcsize) && ("=0=wildcard - not implemented"));
	if (srcchar[0]==0)
	{
		INT3;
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

		ASSERT((indexer<=srcsize)&&("Storing back at present!"));
string	outchar=srcchar;
void*		outstart=srcdata;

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
	if (nestcount==0)
		{
		nestcount++;
		dfblock=new fileblock
					(dirnum(reqdir),fixmanualdirnum,16L*256,0L);
		nestcount--;
		}
	else
		dfblock=new fileblock (namedirdir);
	return (dfblock);
}

string	fileman::namenumberedfile(FileNum	MyFile)
{
	fileblock	fb=readfilelist(dirnum(MyFile));
	currfilenum=MyFile;
	string		dirlister=(string)	fb.getdata();

	if (dirlister[0]==0)
		return("//");
	ASSERT(  (dirlister[0]) && ("Not expecting concatenated directory here!") );
	ASSERT(  (dirlister[12]==0)
		  &&("Not expecting hand built file-list here!")
		 );						
	currfilenum=MyFile;

	int		fnum=(MyFile & FILENUMMASK)<<4;

	if (fb.getsize() && (fnum>fb.getsize()))
		ASSERT(FALSE);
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
};

file	fileman::easyopennumberedfile(FileNum	MyFile)
{
string	name=namenumberedfile(MyFile);
		return(fopen(name,"rb"));
}
file	fileman::opennumberedfile(FileNum	MyFile)
{
file	retval=easyopennumberedfile(MyFile);
	while (!retval)
	{
		ASSERT(FALSE);
		exit(0);
	}
		return(retval);
}

Bool	fileman::IsConcatinatedFile(FileNum	MyFile)
{
	Bool	retval=FALSE;
	if (!strcmp(namenumberedfile(MyFile),"//"))
		retval=TRUE;
	return(retval);
}

Bool	fileman::existnumberedfile(FileNum	MyFile)
{
file	retval=easyopennumberedfile(MyFile);
		if (retval==NULL)
			return(FALSE);
			closefile(retval);
			return(TRUE);
}

ULong	fileman::getfilesize(file	filehandle)
{
ULong 	oldpos=(ULong)	ftell(filehandle);
		fseek(filehandle,0,SEEK_END);
ULong 	returnval=(ULong)	ftell(filehandle);
		fseek(filehandle,oldpos,SEEK_SET);
		return(returnval);
};
ULong	fileman::seekfilepos(file	filehandle,ULong	offset)
{
	fseek(filehandle,offset,SEEK_SET);
	return((ULong) ftell(filehandle));
};
ULong	fileman::readfileblock(
				file	filehandle,
				void*	fileblockdata,
				ULong	datasize
						)
{
	return(fread(fileblockdata,1,datasize,filehandle));
}
void	fileman::closefile(file	filehandle)
{
	fclose(filehandle);	
}

static	Bool	gotnewfix=FALSE;

	extern	SLong eip();
#ifdef __WATCOMC__
	#pragma aux eip="call next" "next: pop eax" value [eax]
#else
#ifdef __MSVC__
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
	extern	SLong* esp();
#ifdef __WATCOMC__
	#pragma aux esp="mov eax,esp" value [eax]
#else
#ifdef __MSVC__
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

	fileblock::fileblock
		(FileNum	MyFile,

		filetrans*	MyTrans,
		ULong blocksize,
		ULong offset)

{

FILE*	filehandle;
	if ((fileblockdata=link->makelink(MyFile,offset,blocksize,link))==NULL)
	{
		dirindex di=dirnum(MyFile);

		if (di==RAMCACHEHANDLEDIR)
		{
			link->datasize=blocksize;
			ASSERT(blocksize&&"Must provide data size for RAMBUFFER");
			ASSERT(MyTrans&&"Must provide translate fn for RAMBUFFER");
			fileblockdata = new voidbigblock [blocksize];
		}
		else
		{
			if (FILEMAN.direntries[di].openfile.number==MyFile)
			{
				filehandle=FILEMAN.direntries[di].openfile.handle;
				link->datasize=blocksize;
				FILEMAN.seekfilepos(filehandle,offset);
				FILEMAN.direntries[di].openfile.currfileindex=offset+blocksize;
				ASSERT(FILEMAN.direntries[di].openfile.currfileindex<=FILEMAN.direntries[di].openfile.maxfilesize);
			}
			else
			{
				if (FILEMAN.IsConcatinatedFile(MyFile)==TRUE)
				{
#ifdef __WATCOMC__
	INT3();
#endif
#ifdef __MSVC__
	INT3;
#endif
				}
				else
				{
					filehandle=	FILEMAN.opennumberedfile(MyFile);
					FILEMAN.fileloadedthisframe=TRUE;
					link->datasize=		FILEMAN.getfilesize(filehandle);
					if (link->datasize>blocksize)
					{
						if (FILEMAN.direntries[di].openfile.number!=INVALIDFILENUM)
							FILEMAN.closefile(FILEMAN.direntries[di].openfile.handle);
						FILEMAN.direntries[di].openfile.number=MyFile;
						FILEMAN.direntries[di].openfile.handle=filehandle;
						FILEMAN.direntries[di].openfile.maxfilesize=link->datasize;
						FILEMAN.direntries[di].openfile.currfileindex=offset+blocksize;
	
						if (offset>link->datasize)
							ASSERT(FALSE);
						link->datasize=blocksize;
						if (offset)
								FILEMAN.seekfilepos(filehandle,offset);
					}
					else
						ASSERT((offset==0)&&"Can only use offset if buffer smaller than file!");
				}
			}
#ifndef NDEBUG
	SLong b4=eip();
 
    if (link->datasize==259)
		b4=b4;
#endif
			if ((fileblockdata = new voidbigblock [link->datasize])==NULL)
				ASSERT(FALSE);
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
			FILEMAN.readfileblock(filehandle,fileblockdata,link->datasize);
			if (FILEMAN.direntries[di].openfile.number!=MyFile)
				FILEMAN.closefile(filehandle);
		}

		if (MyTrans)
			{
			voidbigblock*	oldfbd=(voidbigblock*) fileblockdata;
			ULong	oldds=link->datasize;
			MyTrans(fileblockdata,link->datasize);
			if (oldfbd!=(voidbigblock*) fileblockdata)
				delete [] oldfbd;
			}
		link->fileblockdata=fileblockdata;
	}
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

	fileblock::~fileblock()
{
	if (link)
		link->breaklink();

	{

	}
}

Bool	fileman::loadednumberedfile(FileNum filenum,int offset)
{
int	filehandle=-1;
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
				ASSERT(	(fileoffset==0 || search _->datasize==size)
						&&"Indexed part of file with different size!");
				link=s2=*search;
				fileblocklink **tmp = &FILEMAN.allfreedfiles;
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
			ASSERT(FALSE);
		s2=s2->dir.next;
	}
	link=s2=new fileblocklink;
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

			fileblocklink **tmp = &FILEMAN.allfreedfiles;
			search = & FILEMAN.allfreedfiles;
			while (*search && search _->datasize<=datasize+500)
				search=& search _->heap.next;
			heap.insert(this,*search);
			return(TRUE);
		}
		elser
			delete this;
	}
	return(FALSE);
}

void	fileblocklink::deletedirchain(FileNum fnum)
{
dirindex reqdir=dirnum(filenum);
fileblocklink	*s2;
fileblocklink	*search=FILEMAN.direntries[reqdir].freedfiles;
	while (search)
	{
		s2=search;
		s2->dir.remove(s2);
		s2->heap.remove(s2);
		delete [] (voidbigblock*) s2->fileblockdata;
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
		delete s2;
		return(TRUE);
	}

	if (!FILEMAN.allfreedfiles)
	{
	}

	if (!FILEMAN.allfreedfiles)
	{
	}
	if (FILEMAN.allfreedfiles)
	{
		s2 = FILEMAN.allfreedfiles;
		while (s2)
		{
			s2->dir.remove(s2);
 			FILEMAN.allfreedfiles=s2->heap.next;
			delete [] (voidbigblock*) s2->fileblockdata;
			delete s2;
			s2=FILEMAN.allfreedfiles;
		}
		return(TRUE);
	}
	elser
		return(FALSE);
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
		ASSERT(FALSE);
	return(FALSE);
}

CON	dirlist::dirlist(FileNum d):
	dirnum(d)
{
	ownfilelist=FALSE;
	pathname=NULL;
	FILEMAN.makedirectoryname(::dirnum(d),FILEMAN.filenameindex);
	FILEMAN.pathname[FILEMAN.filenameindex]=0;

	makedirlist(FILEMAN.pathnameptr,"*.*");

}

CON	dirlist::dirlist(FileNum d,char* w):
	dirnum(d)
{
	pathname=NULL;
	ownfilelist=FALSE;
	FILEMAN.makedirectoryname(::dirnum(d),FILEMAN.filenameindex);
	FILEMAN.pathname[FILEMAN.filenameindex]=0;

	makedirlist(FILEMAN.pathnameptr,w);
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
	pathname=new char [pathlen+FNAMESIZE+2];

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
		for (int i=FNAMESIZE;--i;)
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
	makerootdirlist();
	delete loaddirlist(FIL_CommonDIR);
	delete loaddirlist(FIL_640resDIR);
	delete loaddirlist(FIL_soundsDIR);
	delete loaddirlist(FIL_battleDIR);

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
			ASSERT(  (dirlister[0]) && ("Not expecting concatenated directory here!") );
			ASSERT(  (dirlister[12]==0)
				  &&("Not expecting hand built file-list here!")
				 );
return	(fb.getsize()>>4);
}

void fileman::CDSetup(string)
{
	driveletter='D'-'A';
}

ULong	fileman::a2iend
			(	string&	source,
				ULong& lengthdec)
{
	ULong	retval=0;
	while ((*source>='0') && (*source<='9'))
	{
		retval=retval*10+(*(source++)&0x0f);
		lengthdec--;
	}
	return(retval);
}
string	fileman::namenumberedfilelessfail(FileNum	MyFile)
{
    if (direntries[dirnum(MyFile)].driverfile==INVALIDFILENUM)
    	return NULL;
	fileblock	fb=readfilelist(dirnum(MyFile));
	currfilenum=MyFile;
	string		dirlister=(string)	fb.getdata();

	if (dirlister[0]==0)
		return("//");
	ASSERT(  (dirlister[0]) && ("Not expecting concatenated directory here!") );
	ASSERT(  (dirlister[12]==0)
		  &&("Not expecting hand built file-list here!")
		 );
	currfilenum=MyFile;

	int		fnum=((int)MyFile & (int)FILENUMMASK)<<4;

	if (fb.getsize() && (fnum>fb.getsize()))
    {
    	pathname[filenameindex]=0;
    }
    else
    {
		((ULong*) (&pathname[filenameindex]))[0]=((ULong*) (&dirlister[fnum]))[0];
		((ULong*) (&pathname[filenameindex]))[1]=((ULong*) (&dirlister[fnum]))[1];
		((ULong*) (&pathname[filenameindex]))[2]=((ULong*) (&dirlister[fnum]))[2];
		((ULong*) (&pathname[filenameindex]))[3]=0L;
    }

	return	pathnameptr;

}
