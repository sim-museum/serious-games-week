#ifndef	FILEMAN_Included
#define	FILEMAN_Included


#include	"MYERROR.H"
#include	"FILES.G"

struct RequestHeader; struct CDComm; struct dir_entry;

#define	DEFAULT_FILEMAN 0
extern class	FileMan File_Man;
#define FILEMAN	File_Man
typedef class	fileblock *fileblockptr;

typedef	char	voidbigblock;

typedef  void	filetrans
					(void* &dataarea,ULong& datasize);

class	fileblocklink;

struct	bilist
{
	fileblocklink
			*next,
			**back;
	void insert(fileblocklink *me,fileblocklink *&to);
	void remove(fileblocklink *me);
};


class	fileblocklink
{
	friend	struct	bilist;
	friend	class	fileman;

	FileNum	filenum;
	ULong	fileoffset;
	bilist	dir,heap;
public:
	ULong	datasize;
	void	*fileblockdata;
	int		filehandle;
	static	void*	makelink(FileNum,ULong fileoffset,ULong datasize,fileblocklink*&link);
#if defined(BOB_LINUX)
	static	void*	BOB_GetOpenFileData(FileNum filenum);
#endif
	Bool	breaklink();
	static Bool	deletelink(ULong size);
	static Bool	purgelink(FileNum);
	static void	deletedirchain(FileNum fnum);

};

inline	void bilist::insert(fileblocklink *me,fileblocklink *&to)
	{
		next=to;
		back=&to;
		to=me;
		if (next)
			(&next->dir)[this-&me->dir].back=&next;
	}
inline	void bilist::remove(fileblocklink *me)
	{
		*back=next;
		if (next)
			(&next->dir)[this-&me->dir].back=back;
	}

class	fileblock
{
private:
	fileblocklink	*link;
	void	*fileblockdata;
public:

public:
	CON	fileblock(	FileNum MyFile,
				filetrans* MyTrans=NULL,
				ULong blocksize=0x7fffffffL,
				ULong offset=0L
				)
 {	assert(MyFile,"is zero!");makefileblock(MyFile,MyTrans,blocksize,offset,true);	}


private:
	CON	fileblock(	FileNum MyFile,
				filetrans* MyTrans,
				ULong blocksize,
				ULong offset,
				bool	processlock
			)
 {	makefileblock(MyFile,MyTrans,blocksize,offset,processlock);	}

	void makefileblock(	FileNum MyFile,
				filetrans* MyTrans,
				ULong blocksize,
				ULong offset,
				bool	processlock
			);

protected:

	friend	class	fileman;
 fileblock( const	fileblockptr srcblockptr);

 fileblock(	void*	MyData);



public:
 ~fileblock();

 ULong	getsize() {if (link==0) return (0); else return (link->datasize);}
 void*	getdata() {return fileblockdata;}

};

inline	ULong	getsize(fileblock&		fb)	{return(fb.getsize());};
inline  void*	getdata(fileblock&		fb)	{return(fb.getdata());};
inline	ULong	getsize(fileblockptr	fb)	{return(fb->getsize());};
inline  void*	getdata(fileblockptr	fb)	{return(fb->getdata());};

const	int MAXDIRENTRIES		=	256;
const	int MAXCDFILEENTRIES 	=	2;

struct CDOpenFile;
struct CDCurrOpenFile;

class	fileman
{
	friend class FileMan;
	friend class fileman;
	friend	class	fileblock;
	friend  class	fileblocklink;

	fileblocklink	*allfreedfiles,
					*allactivefiles;
	enum	DirNameInd {FIRSTdirnameind=0,MAXDIRIND=254,ALIASDIRIND=255};

	#ifdef	_WINBASE_
void	fileman::CDseekreadfilepos(HANDLE winhandle,int index,void* buffer,int sizecopy);
	#endif
public:
enum		{filenameindex=240,pathnamesize=256,fakefileoffset=800,fakefileindex=50};

private:
dirindex	currdirnum;
FileNum		currfilenum;
fileblockptr
			currfileblock;
fileblock*	filrootblock;
void		*dirfakeblock,
			*dirrootblock;
ULong		currfilesize;
FILE*		currfilehandle;
int			nestcount;
char		pathname[pathnamesize];
int			pathnameindex;
string		pathnameptr;

	struct	OpenFileBase
	{
		FileNum	number;
		SWord	dummy;
		FILE*	handle;
		int		maxfilesize;
	};

	struct	OpenFile : public OpenFileBase
	{
		int		currfileindex;
		int		actualfileindex;
		CON	OpenFile()	{number=INVALIDFILENUM;}
	};

#ifdef _WINBASE_
	struct CDOpenFile : public OpenFileBase
	{
		CDOpenFile() {number=INVALIDFILENUM;handle=NULL;maxfilesize=0;winhandle=INVALID_HANDLE_VALUE;}
		int	filebase;
		HANDLE winhandle;
	};

	struct CDCurrOpenFile : public CDOpenFile
	{
		int	currindex,
			actualindex,
			seekingtoposition;
		CDCurrOpenFile() {currindex=0;actualindex=-1;}
	};
#endif

	struct	dirfileentry
	{
	FileNum			driverfile;
	DirNameInd		dirnameind;
	dirindex		parentdir;
	fileblocklink	*freedfiles,
					*openfiles;
	
	OpenFile		openfile;
	dirfileentry();
	};

	dirfileentry	direntries[MAXDIRENTRIES];
	CDOpenFile* 	cdfiles;
	CDCurrOpenFile*	cdfile;

		UWord	driveletter;
		UWord	noofdrives;
		UWord	sectorsize;
		UWord	real_mode_seg;
		UWord	old_int18h_seg;
		UWord	old_int18h_off;
		UWord	CDGetDirectoryEntry(struct dir_entry*,string);
		UWord	CDSeek(ULong);
		UWord	CDReadFileBlock(ULong,void*,ULong);

public:
void		InitFileSystem();
void		makerootdirlist();
void		CDCloseDown();
private:
fileblockptr
			readfilelist(dirindex);
FILE*		easyopennumberedfile(FileNum filenum);
void		Getexedirectory(string	exedir);
void		GetCDdirectory (string	cddir);
void		GetParamDir(string		paramdir);
void		discarddirlist(FileNum	filenum)	{fileblocklink::deletedirchain(filenum);}
void		makedirectoryname(dirindex	reqdir,int	pathend=filenameindex);
friend void	translatedirlist(void*	&dataarea,ULong&	datalength);
friend void	retranslatedirlist(void*	&dataarea,ULong&	datalength);

static  int		(*MemFailPFU) (unsigned);

public:
static	int	MyMemFailPFU(unsigned);
	int	totalmem;
	int	totalfilesysmem;
	int	totalmemused;
	int	totalfilesysmemused;
void	MakeRoomFor(int delta);

CON	fileman();

DES	~fileman();

fileblockptr	loaddirlist(FileNum filenum);

string	namenumberedfile(FileNum);
string	namenumberedfilelessfail(FileNum);
int		filesindir(FileNum dirnum);
void	flushcachedfiles();

FILE*	opennamedfile();
FILE*	opennumberedfile(FileNum filenum);

void	setcdsavedata();

void		SetupAreaFiles(FileNum*);
void		CloseAreaFiles();
void		resetCDfile(FileNum);
void*		loadCDfile(FileNum,SLong,SLong,Bool skipread=TRUE);
void		pingCD();

Bool	existnumberedfile(FileNum filenum);
Bool	loadednumberedfile(FileNum filenum,int offset=0);
Bool	IsConcatinatedFile(FileNum filenum);

ULong	getfilesize(FILE* openhandle);
ULong	readfileblock(FILE* openhandle,void* dataarea,ULong areasize);
ULong	writefileblock(FILE* openhandle,void* dataarea,ULong areasize);
ULong	seekfilepos(FILE* openhandle,ULong offset);
void	closefile(FILE* openhandle);
dirindex	getbasedir(dirindex	d);
void	preload();
FILE*	errhandle;
static	Bool	quitonfailalloc;
		Bool	fileloadedthisframe;
void	fakedir(FileNum thisdir,char* dirname);
FileNum	fakefile(FileNum thisdir,const char* filename);
int	assumefakedir;
	static	void	translatedirlist(void*	&dataarea,ULong&	datalengthin);
};

#if defined(BOB_LINUX)
class	FileMan:public fileman
#else
class	FileMan:protected fileman
#endif
{
	friend	class	dirlist;
public:
int		filesindir(FileNum dirnum);
Bool	existnumberedfile(FileNum filenum);
ULong	readfileblock(FILE* openhandle,void* dataarea,ULong areasize);
ULong	seekfilepos(FILE* openhandle,ULong offset);
FILE*	opennumberedfile(FileNum filenum);
void	setcdsavedata();
void	closefile(FILE* openhandle);
char*	makedirectoryname(dirindex	reqdir);
string	namenumberedfile(FileNum);
string	namenumberedfilelessfail(FileNum);
string	namenumberedfile(FileNum, string s);
void		InitFileSystem();
void	flushcachedfiles();
void		DiscardDirList(FileNum	filenum)	{discarddirlist(filenum);}


void		SetupAreaFiles(FileNum*);
void		CloseAreaFiles();
void		resetCDfile(FileNum);
void*		loadCDfile(FileNum,SLong,SLong,Bool skipread=TRUE);
void		pingCD();
void	MakeRoomFor(int delta)	{fileman::MakeRoomFor(delta);}

Bool	LoadedNumberedFile(FileNum filenum,int offset=0)	{return loadednumberedfile(filenum,offset);}

int		FilesInDir(FileNum dirnum)			{return	filesindir(dirnum);}
Bool	ExistNumberedFile(FileNum filenum)	{return existnumberedfile(filenum);}
ULong	ReadBlock(FILE* openhandle,void* dataarea,ULong areasize)
											{return readfileblock(openhandle,dataarea,areasize);}
ULong	SeekPos(FILE* openhandle,ULong offset)
											{return	seekfilepos(openhandle,offset);}
FILE*	OpenNumberedFile(FileNum filenum)	{return opennumberedfile(filenum);}
void	SetCDSaveData()						{setcdsavedata();}
void	CloseFile(FILE* openhandle)			{		closefile(openhandle);}
char*	MakeDirectoryName(dirindex	reqdir)	{return makedirectoryname(reqdir);}
string	NameNumberedFile(FileNum f)			{return namenumberedfile(f);}
string	NameNumberedFile(FileNum f,char* b)			{return namenumberedfile(f,b);}
string	NameNumberedFileLessFail(FileNum f)	{return namenumberedfilelessfail(f);}
void	FlushCachedFiles()					{flushcachedfiles();}

void	fakedir(FileNum thisdir,char* dirname)		{		fileman::fakedir(thisdir,dirname);}
FileNum	fakefile(FileNum thisdir,const char* filename)	{return	fileman::fakefile(thisdir,filename);}

SLong	getTotalMem();
SLong	getTotalFileMemUsed();

void	DebugLog(char*,...);

};



class	dirlist
{
public:
	enum	{FNAMESIZE = 16,MAXFLIST=100};
private:
	void	makedirlist(char* path,char* wild);
	FileNum		dirnum;
	char*		pathname;
	int			pathlen;
	char*		wildname;
	Bool		ownfilelist;
	char*		filelist;
	SLong		numfiles;
public:
	~dirlist();
	
	dirlist(FileNum d);
	dirlist(FileNum d,char* wild);
	dirlist(char* path,char* wild);
	operator	int		()		{return (int)numfiles;}
	char* operator	[](int i)
		{
		#ifdef	assert
			assert(i<=numfiles,"wild enum too high");
		#endif
			return &filelist[i*(int)FNAMESIZE];
		}
	char*	operator+(char *);
	void operator	-=(int i);
	void operator	-=(char *);
};


#endif

