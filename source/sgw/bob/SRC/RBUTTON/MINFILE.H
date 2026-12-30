#ifndef	FILEMAN_Included
#define	FILEMAN_Included

#define F_SOUNDS
#include	"FILES.G"

struct RequestHeader; struct CDComm; struct dir_entry;

#define	DEFAULT_FILEMAN 0
extern class	fileman FILEMAN;
#define File_Man	FILEMAN
typedef class	fileblock *fileblockptr;

typedef	char	voidbigblock;

typedef 	FILE	*file;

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
	Bool	breaklink();
	static Bool	deletelink(ULong size);
	static Bool	purgelink(FileNum);
	void	deletedirchain(FileNum fnum);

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
 fileblock(	FileNum MyFile,
				filetrans* MyTrans=NULL,
				ULong blocksize=0x7fffffffL,
				ULong offset=0L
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
const	int MAXCDFILEENTRIES 	=	4;

class	fileman
{
	friend	class	fileblock;
	friend	class	fileblocklink;
	friend	class	dirlist;

	fileblocklink	*allfreedfiles,
					*allactivefiles;
	enum	DirNameInd {FIRSTdirnameind=0,MAXDIRIND=254,ALIASDIRIND=255};
private:
dirindex	currdirnum;
FileNum		currfilenum;
fileblockptr
			currfileblock;
fileblock*	filrootblock;
void		*dirfakeblock,
			*dirrootblock;
ULong		currfilesize;
file		currfilehandle;
int			nestcount;
char		pathname[86];
enum		{filenameindex=70};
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

	struct CDOpenFile : public OpenFileBase
	{
		CDOpenFile() {number=INVALIDFILENUM;handle=NULL;maxfilesize=0;}
		int	filebase;
	};

	struct CDCurrOpenFile : public CDOpenFile
	{
		int	currindex,
			actualindex,
			seekingtoposition;
		CDCurrOpenFile() {currindex=0;actualindex=-1;}
	};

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
	CDOpenFile 		cdfiles[MAXCDFILEENTRIES];
	CDCurrOpenFile	cdfile;

		UWord	driveletter;
		UWord	noofdrives;
		UWord	sectorsize;
		UWord	real_mode_seg;
		UWord	old_int18h_seg;
		UWord	old_int18h_off;
		UWord	CDCommand(RequestHeader*,CDComm*,int);
		UWord	CDGetDirectoryEntry(struct dir_entry*,string);
		UWord	CDSeek(ULong);
		UWord	CDReadFileBlock(ULong,void*,ULong);
		void	SendCDCommand(UByteP);

public:
void		InitFileSystem();
ULong	a2iend(string&	srctxt,ULong& datalength);
void		makerootdirlist();
void		CDSetup(string);
void		CDCloseDown();
void		SetupAreaFiles(FileNum*);
void		CloseAreaFiles();
void		resetCDfile(FileNum);
private:
fileblockptr
			readfilelist(dirindex);
file		easyopennumberedfile(FileNum filenum);
void		Getexedirectory(string	exedir);
void		GetCDdirectory(string	cddir);
void		GetParamDir(string		paramdir);
void		discarddirlist(FileNum	filenum);
void		makedirectoryname(dirindex	reqdir,int	pathend=filenameindex);
friend void	translatedirlist(void*	&dataarea,ULong&	datalength);
friend void	retranslatedirlist(void*	&dataarea,ULong&	datalength);

static  int		(*MemFailPFU) (unsigned);

public:
static	int	MyMemFailPFU(unsigned);
CON	fileman();

DES	~fileman();

fileblockptr	loaddirlist(FileNum filenum);

string	namenumberedfile(FileNum);
int		filesindir(FileNum dirnum);

file	opennamedfile();
file	opennumberedfile(FileNum filenum);
Bool	existnumberedfile(FileNum filenum);
Bool	loadednumberedfile(FileNum filenum,int offset=0);
Bool	IsConcatinatedFile(FileNum filenum);
string	namenumberedfilelessfail(FileNum);

ULong	getfilesize(file openhandle);
ULong	readfileblock(file openhandle,void* dataarea,ULong areasize);
ULong	writefileblock(file openhandle,void* dataarea,ULong areasize);
ULong	seekfilepos(file openhandle,ULong offset);
void	closefile(file openhandle);
dirindex	getbasedir(dirindex	d);
void	preload();
FILE*	errhandle;
static	Bool	quitonfailalloc;
		Bool	fileloadedthisframe;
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
			assert(i<=numfiles&&"wild enum too high");
		#endif
			return &filelist[i*FNAMESIZE];
		}
	char*	operator+(char *);
	void operator	-=(int i);
	void operator	-=(char *);
};


#endif

