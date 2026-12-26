#if !defined(AFX_RDIALOG_H__19CD38F4_A868_11D1_9B68_444553540000__INCLUDED_)
#define AFX_RDIALOG_H__19CD38F4_A868_11D1_9B68_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif
#include "GLOBDEFS.H"

#define F_BATTLE
#include "FILES.G"

#ifdef NDEBUG
#define	WindowProc	DisableTheWindowProc
#endif

enum	{MAXFONTS=14};
extern CFont* (g_AllFonts[][4]);
#define GETDLGITEM(name)	(&m_##name)
class	RDialog;
class   fileblock;
class	CMIGView;
class	RMdlDlg;
class	CHintBox;
class	CListBx;
class	CRScrlBar;
typedef RDialog * RDialogPtr;
enum	PosnControl {POSN_ABS,POSN_MIN,POSN_CENTRE,POSN_MAX,POSN_CALLER};
CRect	Place(PosnControl px,PosnControl py,int x=0,int y=0,RDialog* parent=NULL);
struct	HideEdgeControl
{
	enum	EdgeCtrl {	
		ALIGN_MIN=		0,
		ALIGN_MAX=		1,
		ALIGN_SPLIT=	2,
		ALIGN_STRETCH=	4,
		ALIGN_MASK=		0x0f,	

		OCCLUDE_SCROLL=		0x00,
		OCCLUDE_INSIDE=		0x10,
		OCCLUDE_EXACT=		0x20,
		OCCLUDE_OUTSIDE=	0x40,
		OCCLUDE_MASK=		0xf0,

		ACTIONS_ARTDIAL=	0x000,
		ACTIONS_ARTCHILD=	0x100,
		ACTIONS_SPLITTER=	0x200,
		ACTIONS_TABBED=		0x400,
		ACTIONS_MASK=		0xf00,
	};
};
inline HideEdgeControl::EdgeCtrl operator | 
(HideEdgeControl::EdgeCtrl a,HideEdgeControl::EdgeCtrl b)
{return HideEdgeControl::EdgeCtrl(int(a)|int(b));}
inline HideEdgeControl::EdgeCtrl operator + 
(HideEdgeControl::EdgeCtrl a,HideEdgeControl::EdgeCtrl b)
{return (a|b);}

#define EDGES_NOSCROLLBARS_NODRAGGING	Edges(EDGE::ACTIONS_ARTCHILD,	EDGE::ALIGN_MIN,EDGE::ALIGN_MIN + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MIN + EDGE::OCCLUDE_INSIDE)
#define EDGES_NOSCROLLBARS				Edges(EDGE::ALIGN_MIN,			EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)
#define EDGES_ALIGN_MAX					Edges(EDGE::ALIGN_MIN,			EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX)
class Edges
{
public:
	typedef	HideEdgeControl::EdgeCtrl	Edge;
	typedef	HideEdgeControl	EDGE;


	Edge	l,t,r,b;

	Edges	(Edge ll=EDGE::ALIGN_MIN,Edge tt=EDGE::ALIGN_MIN,Edge rr=EDGE::ALIGN_MIN,Edge bb=EDGE::ALIGN_MIN)
	{l=ll;t=tt;r=rr;b=bb;}
};

struct	DialMake
{
	const	Edges* edges;
	FileNum	art;
	enum	ChildType {NONE,CLUMP,SPLITH,SPLITV,TABT,TABR}	childtype;
protected:
	DialMake(const Edges *e,FileNum artnum)
	{	art=artnum;childtype=NONE;edges=e;	}
	DialMake()	{}

};

struct DialBox:DialMake
{
	RDialog*	dial;
	const	DialBox*	diallist[10];
	DialBox(FileNum artnum,RDialog*	newdial,const Edges& e=*(Edges*)NULL):
	DialMake(&e,artnum)
	{dial=newdial;diallist[0]=NULL;diallist[1]=(DialBox*)0x12345678;}
#if BOB_LINUX
	DialBox(const DialBox& d)
	: DialMake((&d==NULL) ? (const Edges*)NULL : d.edges, (&d==NULL) ? FIL_NULL : d.art)
	{
		if (&d==NULL) { dial=NULL; diallist[0]=NULL; }
		else { dial=d.dial; for (int i=0;i<10;i++) diallist[i]=d.diallist[i]; }
	}
#else
	DialBox(const DialBox& d):DialMake(d.edges,d.art){dial=d.dial;}
#endif
protected:
	DialBox()	{dial=NULL; edges=NULL; art=FIL_NULL;}
};

struct DialList:DialBox
{
   
	DialList(const DialBox& d,const DialBox& d0,
			const DialBox& d1=*(DialBox*)NULL,
			const DialBox& d2=*(DialBox*)NULL,
			const DialBox& d3=*(DialBox*)NULL,
			const DialBox& d4=*(DialBox*)NULL,
			const DialBox& d5=*(DialBox*)NULL,
			const DialBox& d6=*(DialBox*)NULL,
			const DialBox& d7=*(DialBox*)NULL):
	DialBox(d)
	{
		diallist[0]=&d0;
		diallist[1]=&d1;
		diallist[2]=&d2;
		diallist[3]=&d3;
		diallist[4]=&d4;
		diallist[5]=&d5;
		diallist[6]=&d6;
		diallist[7]=&d7;
		diallist[8]=NULL;
		diallist[9]=NULL;
		childtype=CLUMP;
	}
protected:
	enum ChildrenTag { CHILDREN };
	DialList(ChildrenTag,const DialBox& d0,
			const DialBox& d1,
			const DialBox& d2,
			const DialBox& d3,
			const DialBox& d4,
			const DialBox& d5,
			const DialBox& d6,
			const DialBox& d7)
	{
		diallist[0]=&d0;
		diallist[1]=&d1;
		diallist[2]=&d2;
		diallist[3]=&d3;
		diallist[4]=&d4;
		diallist[5]=&d5;
		diallist[6]=&d6;
		diallist[7]=&d7;
		diallist[8]=NULL;
		diallist[9]=NULL;
		childtype=CLUMP;
	}
};


struct	IdEntry
{
	enum	IdType {T_IDT,T_CHAR,T_GAP}
	idtype;
	union
	{
		const int textnum;
		const char* textstr;
	};
	IdEntry(const int i):	textnum(i)
					{if (i==0)
						{idtype=T_GAP;}
						{idtype=T_IDT;}
					}
	IdEntry(const char* s) :	textnum(0) 
			{idtype=T_CHAR;textstr=s;}

	IdEntry(CString s)		:	textnum(0) 
			{idtype=T_CHAR;textstr=s;}

};
struct	IdList
{
	const IdEntry*	list[10];
	IdList(	const IdEntry& e0,
			const IdEntry& e1=*(IdEntry*)NULL,
			const IdEntry& e2=*(IdEntry*)NULL,
			const IdEntry& e3=*(IdEntry*)NULL,
			const IdEntry& e4=*(IdEntry*)NULL,
			const IdEntry& e5=*(IdEntry*)NULL,
			const IdEntry& e6=*(IdEntry*)NULL,
			const IdEntry& e7=*(IdEntry*)NULL,
			const IdEntry& e8=*(IdEntry*)NULL,
			const IdEntry& e9=*(IdEntry*)NULL)
	{
		list[0]=&e0;list[1]=&e1;list[2]=&e2;list[3]=&e3;list[4]=&e4;
		list[5]=&e5;list[6]=&e6;list[7]=&e7;list[8]=&e8;list[9]=&e9;
	}
};


struct HTabBox:DialList
{
	const IdList* titles;
	HTabBox(FileNum artnum,const IdList&idlist,const Edges& e,
			const DialBox& d0,
			const DialBox& d1=*(DialBox*)NULL,
			const DialBox& d2=*(DialBox*)NULL,
			const DialBox& d3=*(DialBox*)NULL,
			const DialBox& d4=*(DialBox*)NULL,
			const DialBox& d5=*(DialBox*)NULL,
			const DialBox& d6=*(DialBox*)NULL,
			const DialBox& d7=*(DialBox*)NULL):
	DialList(CHILDREN,d0,d1,d2,d3,d4,d5,d6,d7)
	{
		titles=&idlist;
		art=artnum;
		edges=&e;
		childtype=TABT;
	}
	HTabBox(FileNum artnum,const Edges &e,
			const DialBox& d0,
			const DialBox& d1=*(DialBox*)NULL,
			const DialBox& d2=*(DialBox*)NULL,
			const DialBox& d3=*(DialBox*)NULL,
			const DialBox& d4=*(DialBox*)NULL,
			const DialBox& d5=*(DialBox*)NULL,
			const DialBox& d6=*(DialBox*)NULL,
			const DialBox& d7=*(DialBox*)NULL):
	DialList(CHILDREN,d0,d1,d2,d3,d4,d5,d6,d7)
	{
		edges=&e;
		titles=NULL;
		art=artnum;
		childtype=TABT;
	}
};

struct VTabBox:HTabBox
{
	VTabBox(FileNum artnum,const IdList&idlist,const Edges &e,
			const DialBox& d0,
			const DialBox& d1=*(DialBox*)NULL,
			const DialBox& d2=*(DialBox*)NULL,
			const DialBox& d3=*(DialBox*)NULL,
			const DialBox& d4=*(DialBox*)NULL,
			const DialBox& d5=*(DialBox*)NULL,
			const DialBox& d6=*(DialBox*)NULL,
			const DialBox& d7=*(DialBox*)NULL):
	HTabBox(artnum,idlist,e,d0,d1,d2,d3,d4,d5,d6,d7)
	{childtype=TABR;}
	VTabBox(FileNum artnum,const Edges &e,
			const DialBox& d0,
			const DialBox& d1=*(DialBox*)NULL,
			const DialBox& d2=*(DialBox*)NULL,
			const DialBox& d3=*(DialBox*)NULL,
			const DialBox& d4=*(DialBox*)NULL,
			const DialBox& d5=*(DialBox*)NULL,
			const DialBox& d6=*(DialBox*)NULL,
			const DialBox& d7=*(DialBox*)NULL):
	HTabBox(artnum,e,d0,d1,d2,d3,d4,d5,d6,d7)
	{childtype=TABR;}
};

const CRect RECT_MIN = CRect(0,0,50,20);
const CRect RECT_MAX = CRect(0,0,0x7FFF,0x7FFF);


inline	CString	LoadResString(int resnum)
{
	CString s;
	s.LoadString(resnum);
	return s;
};

struct	RString
{
	int	resnum;
	RString(int res)	{resnum=res;}
	operator CString()	{return LoadResString(resnum);}
};

#define	RESSTRING(name)	LoadResString(IDS_##name)
#define	RESLIST(name,val)	LoadResString(IDS_L_##name+val)
#define	 RESTABLESUM(wid,name,val)		IDS_L##wid##_##name+val*wid
#define	RESTABLE(wid,name,val)	LoadResString(IDS_L##wid##_##name+val*wid)
#define	RESCOL(wid,name,col,row)	LoadResString(IDS_L##wid##_##name##_##col+val*wid)

class	RDialog;
class	CRToolBar;
struct	DialogLinks
{
	enum	{MAX_CHILD_DIALS=16};
	RDialog*	*loggedchild;
	RDialog*	*loggedchildlauncher;
	CRToolBar	*loggedparenttool;	
	RDialog*	loggedparent;
	RDialog*	loggedparentlauncher;
	DialogLinks()	{loggedchild=loggedchildlauncher=NULL;loggedparent=loggedparentlauncher=NULL;loggedparenttool=NULL;}
};
struct PolyOutLine
{
	typedef		CWnd	(*MyControl);
	MyControl	button;
	int			event;
	POINT		points[10];
	PolyOutLine*	next;
	HRGN		regionid;
};

struct	PolyList
{
	PolyOutLine::MyControl list;
	PolyOutLine*	first;
	PolyOutLine*	current; 
	float		scale;
	PolyList()	{list=NULL;current=first=NULL;scale=1;}
	~PolyList();
	void	Clear();
	void	Add(PolyOutLine*,int howmany=1);
	void	operator = (PolyOutLine::MyControl w)	{list=w;}
	void	operator += (PolyOutLine&p)	{Add(&p,1);}
	void	operator += (PolyOutLine*p)	{Add(p,1);}
	void	Scale(int source,int target);
};
class	IconDescUI;
class RDialog: public CDialog
{

public:

 	typedef	HideEdgeControl::EdgeCtrl	Edge;
	typedef	HideEdgeControl	EDGE;
	static	int actscrw,actscrh,borderwidth,fontdpi;
	static RDialog* skip;
	static CMIGView* m_pView;
	int		currscrw,currscrh;
	const int MY_IID;
	float m_scalingfactor;

	static bool m_moving;
	BOOL m_ReallyDestroyed;
	fileblock* m_pfileblock;

	LPCTSTR cursor;
	BOOL m_bChangeCursor;
	BOOL m_bDrawBackground;
	CRScrlBar* m_pVertScrollBar;
	CRScrlBar* m_pHorzScrollBar;
	CRect	homesize;
	CRect	viewsize;
	CRect	viewsize2;
	CRect	maxsize;
	CRect	minsize;
	Edges	edges;
	CPoint	lastdown;
	FileNum	artnum;
	enum	DragSide {DRAG_NO=0,DRAG_INIT=-2,DRAG_DIALOG=-1,
						DRAG_LEFT=1,DRAG_RIGHT=2,DRAG_TOP=4,DRAG_BOT=8,
						DRAG_MOVE=16,DRAG_SCROLL=32,DRAG_SHUTDOWN=64}
			dragstate;

	RDialogPtr	dchild,fchild,sibling,parent;

	public:
	virtual int DoModal();
	protected:
	virtual void DoDataExchange(CDataExchange* pDX);
	virtual void PostNcDestroy();
	virtual BOOL PreCreateWindow(CREATESTRUCT& cs);
	virtual LRESULT WindowProc(UINT message, WPARAM wParam, LPARAM lParam);

protected:
	RDialog(int i,CWnd* w);
	bool	OnSizeAxis(int oldw,int neww,LONG& curr,Edge act);
	CRect	Place(PosnControl px,PosnControl py,int x=0,int y=0)
	{	return	::Place(px,py,x,y,this);	}
public:
	virtual void	EndDialog( int nResult );
	virtual void	PreDestroyPanel();
	virtual	void	DoPaint(CDC* pDC);
	void	OnOK( );
	void	OnCancel( );
	void	DDX_Control(CDataExchange* pDX,int	dialid,CWnd&	m_dial);		
	PolyList	polylist;
	static 	IconDescUI	AXicondesc;

	DialogLinks	dialoglinks;
	int		LogChild(RDialog*);
	bool	LogChild(int,RDialog*);
	int		LoggedChild();
	RDialog*	LoggedChild(int);
	bool	CloseLoggedChild(int);
	void	CloseLoggedChildren(RDialog* skipthis=NULL);
	void	DialExitFix(int rv);
	void	RefreshChild(int rv);
	void	RefreshParent();
	virtual void ChildDialClosed(int dialnum,RDialog*,int rv);
	virtual void ParentDialClosed(RDialog*,int rv);
	virtual void RefreshData(int childnum);
	void	GlobalRefreshData();
	void	MakeChildrenVisible(bool);
private:
	
	int		ModScroll(UINT id,UINT nSBCode, UINT nPos, CScrollBar* pScrollBar);
	static RDialog*	MakeParentDialog(CRect& e,RDialog* parent,DialBox* tree);
public:
	int		bob_click_tree(int x,int y);
	int		bob_ctrl_point_tree(int id,int col,int row,int* px,int* py);
private:
	RDialog*	AddChildren(const DialBox*const* diallist,int X2flag=0,CRect& rect=*(CRect*)NULL);
	void	AddChildren(const DialBox*const* diallist,DialMake::ChildType childtype,const IdList* titles);
public:
	static int RMessageBox(UINT TitleID, UINT MessageID, UINT Button0ID=NULL,UINT Button1ID=NULL, UINT Button2ID=NULL, FileNum art=FIL_NULL);
	static int RMessageBox(CString TitleID, CString MessageID, UINT Button0ID=NULL,UINT Button1ID=NULL, UINT Button2ID=NULL, FileNum art=FIL_NULL);
	static RMdlDlg* m_pMessageBox;
	static bool	messageboxopen;
	static CHintBox* m_pHintBox;
	static CListBx* m_pListBox;
	CRect	RelCoords(const CRect& delta)	{return delta;}
	CRect	RelCoords(int x,int y,int x2=0,int y2=0)	{return CRect(x,y,x2,y2);}
	void ScaleDialog(float factor);
	void DestroyPanel();
	RDialog* AddPanel(RDialog* dial,int X2flag,CRect rect,FileNum artnum=FIL_NULL, const Edges& e=Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX));
	RDialog* AddPanel(const DialBox* diallist,int X2flag,CRect rect);
	void UpdateTitle();
	RDialog* InDialAncestor()	
	{
		if (parent)
			return parent->InDialAncestor();
		else
			return this;
	}
	CRect	RECT_NORMAL;
	void SetMaxSize(CRect rect);
	void SetMinSize(CRect rect);
	void AttachTabToTabControl(const struct IdEntry *const list);
	void AttachRelevantSplitterBars();
	static	RDialog*	MakeTopDialog(CRect e,DialList tree)
		{return MakeParentDialog(e,NULL,&tree);}
	static	RDialog*	MakeTopDialog(CRect e,DialBox tree)
		{return MakeParentDialog(e,NULL,&tree);}
	RDialog*	MakeDialog(CRect e,DialList tree)
		{return MakeParentDialog(e,this,&tree);}
	RDialog*	MakeDialog(CRect e,DialBox tree)
		{return MakeParentDialog(e,this,&tree);}
public:
protected:
	afx_msg void OnMouseMove(UINT nFlags, CPoint point);
	afx_msg void OnPaint();
	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	afx_msg BOOL OnSetCursor(CWnd* pWnd, UINT nHitTest, UINT message);
	afx_msg void OnSize(UINT nType, int cx, int cy);
	afx_msg void OnMove(int x, int y);
	afx_msg int OnCreate(LPCREATESTRUCT lpCreateStruct);
	afx_msg void OnNcMouseMove(UINT nHitTest, CPoint point);
	afx_msg void OnNcLButtonDown(UINT nHitTest, CPoint point);
	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	afx_msg void OnDestroy();
	afx_msg void OnGetMinMaxInfo(MINMAXINFO FAR* lpMMI);
	afx_msg void OnRButtonDown(UINT nFlags, CPoint point);
	DECLARE_EVENTSINK_MAP()
	#include  "RDIALMSG.H"

	DECLARE_MESSAGE_MAP()
};

struct	Rowan
{

class	CDialog;
typedef	CDialog *CDialogPtr;
class	CDialog:public RDialog
{
protected:
	CDialog(int i,CWnd* w):RDialog(i,w){};
};

};
class	CRComboExtra;
class	CRSpinButExtra;
class	DlgItem;
class	RFullPanelDial;
inline RFullPanelDial*	GetFullPanel(CMIGView* view);
class	RowanDialog:public Rowan::CDialog
{
private:
protected:
	RowanDialog(int i,CWnd* w): Rowan::CDialog(i,w){SetProjSpecific();}
public:
	int		packnum;
	int		wavenum;
	int		groupnum;
	int		acnum;
	void	SetProjSpecific(int pack=-1,int wave=-1,int group=-1,int ac=-1)
	{packnum=pack;wavenum=wave;groupnum=group;acnum=ac;}

	typedef	CRComboExtra	CRCombo,*CRComboPtr;
	typedef	CRSpinButExtra	CRSpinBut,*CRSpinButPtr;
	DlgItem&	GetDlgItem(int ID)	{return *(DlgItem*)CDialog::GetDlgItem(ID);}
	RFullPanelDial* FullPanel()	{ASSERT(GetFullPanel(m_pView));return GetFullPanel(m_pView);}
};

#define	RowanClass(name)	\
	class	name:public	RowanDialog

#define	RowanCon(name)				\
	RDialog*	Make##name(CWnd* w)  \
	{return	new name(w);}			  \
	name::name(CWnd* w):			   \
		RowanDialog(name::IDD,w)

#define	cloakref(realname,localname)	\
	struct	localname;					\
	typedef	localname	*localname##Ptr;

#define cloakdef(realname,localname)							\
	struct	localname: public realname	{};						\
localname*	operator +(realname*p)	{return localname##Ptr(p);}	\
localname&	operator +(realname&p)	{return (localname&)(p);}

#endif
