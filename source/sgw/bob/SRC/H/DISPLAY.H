#ifndef	DISPLAY_Included
#define	DISPLAY_Included

#define	DEFAULT_DISPLAY 0
 
#define MAXCMODES 60
class	Window;

#include	"DOSDEFS.H"
#include	"FILES.G"
struct Vertex;
#include	"3DDEFS.H"
#include	"PALETTE.H"

#include	"MYANGLES.H"

struct	CharSizeEntry;
struct	CharTableEntry;
typedef	CharTableEntry	*CharTableEntryPtr;
struct	FontStructInfo;
typedef	struct	Font *FontPtr;;
class ViewPoint;

struct	SmackTag;
typedef	SmackTag Smack;

#define	NORMAL_RHW		0
#define	FORCE_FAR_RHW	1
#define FORCE_NEAR_RHW	2

struct	ImageMap_Desc;
typedef	UByte*	LogicalPtr;
typedef	ULong*	LogicalLPtr;

struct IFFHunkSearch
{
	ULong searchVal;
	UByte* hunkPtr;
};

struct	ImageMap_Desc;
class	Graphic;
class	Display;
class	Graphic
{
private:

	friend	struct	ImageMap_Desc;
	friend	class	Display;
	friend	class	Window;
	friend	class	ScreenResSheet;
protected:

	Graphic	*master,
			*windowlink;
	Display*	Master()	{return	(Display*) master;}

	Smack* 	currsmk;
	static UByte	Graphic::ExpandBuff[256][8];

public:
protected:

protected:
	CON		Graphic() {}

protected:

	UWord	DoSmack(Smack* smk, UWord yoff);
	UWord	SmackLoad(Smack* smk);
	void    RegisterPaletteSmk(Smack* smk);

protected:

	void	Graphic::FillExpandBuff();

private:
	UByte	*UnpackRow		(UByte *,SLong width, SLong x, SLong y, SLong minx, SLong maxx);
	UByte	*Unpack2Row		(UByte *,SLong width, SLong x, SLong y, SLong minx, SLong maxx);
	UByte	*Unpack3Row		(UByte *,SLong width, SLong x, SLong y, SLong minx, SLong maxx);
	UByte	*Unpack4Row		(UByte *,SLong width, SLong x, SLong y, SLong minx, SLong maxx);
	UByte	*Unpack8Row		(UByte *,SLong width, SLong x, SLong y, SLong minx, SLong maxx);
	UByte	*UnpackShadeRow	(UByte *,SLong width, SLong x, SLong y, SLong minx, SLong maxx);
	UByte	*UnpackSmoothRow	(UByte *,SLong width, SLong x, SLong y, SLong minx, SLong maxx);

public:
private:
static	UByte	*SearchIFFHunk	(UByte *,UByte *);
static	UByte	*ReadWord		(UByte *, SWord &);
static	UByte	*ReadLong		(UByte *, SLong &);
static	UByte	*SkipRow		(UByte *, SWord);
static	SLong	SearchIFFHunks	(SLong,IFFHunkSearch*,UByte*);
protected:
};

class	Window:public	Graphic
{
	friend	class	shape;
	friend	class	polygon;
	friend	class	matrix;
	friend	class	Land_Stream;
public:

	int	FrameTime();

public:
	CON		Window() {};
	DES		~Window();

public:

	UWord	ShowSmackSmall(Smack *);
	UWord	ShowSmack(Smack *);
	Smack*	OpenSmack(FileNum);
	void	KillSmack(Smack *);

private:

};

class	View3d;

class	Display:public	Window
{

	friend class UISheet;
	friend class ThreeDee;
	friend class btree;
	friend class Graphic;
	friend class polygon;

public:
	View3d*	view3dwin;
	int	FrameTime();

	CON	Display(View3d* view);
	DES	~Display();

private:

public:

private:

public:
private:
};

#endif

