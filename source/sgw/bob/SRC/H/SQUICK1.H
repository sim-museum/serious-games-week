#if !defined(AFX_SQUICK1_H__CB7A5325_FA0F_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_SQUICK1_H__CB7A5325_FA0F_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class	CSQuickLine;
class	CSQuick1;
#if defined(__LP64__) || defined(_WIN64)
template<class T> struct QuickPtr32
{
	unsigned int	id;
	static T**		table()	{ static T* t[1024]; return t; }
	static unsigned int& rr()	{ static unsigned int n=0; return n; }
	QuickPtr32&	operator=(T* p)
	{
		if (!p)	{ id=0; return *this; }
		T** t=table();
		for (unsigned i=0;i<1024;i++)	if (t[i]==p)	{ id=i+1; return *this; }
		for (unsigned i=0;i<1024;i++)	if (!t[i])		{ t[i]=p; id=i+1; return *this; }
		unsigned i=rr()++%1024; t[i]=p; id=i+1; return *this;
	}
	operator T*() const	{ return (id>=1&&id<=1024)?table()[id-1]:(T*)0; }
	T*	operator->() const	{ return (T*)*this; }
};
#define QUICKPTR(T) QuickPtr32<T>
#else
#define QUICKPTR(T) T*
#endif

struct	QuickFields
{
	enum QFD {
				QFD_BRIT_FIGHTER,
				QFD_BRIT_BOMBER_PLAYER_ONLY,
				QFD_BRIT_BOMBER_AUTO_ONLY,
				QFD_BRIT_PLAYER_AUTO,
				QFD_BRIT_PLAYER_AUTO_IS_AUTO,
				QFD_BRIT_LONE,
				QFD_GERM_FIGHTER,
				QFD_GERM_BOMBER_PLAYER_ONLY,
				QFD_GERM_BOMBER_AUTO_ONLY,
				QFD_GERM_BOMBER_PLAYER_AUTO,
				QFD_GERM_BOMBER_PLAYER_AUTO_IS_AUTO,
				QFD_GERM_LONE,
				QFD_FIXED_PLAYER,
				QFD_FIXED_AUTO,
				QFD_FIXED_NUM_PLAYER,
				QFD_FIXED_NUM_AUTO,	

				QFD_MASK=0x0f,
				QFD_LAST=0x0f,
				QFD_FLAGS=0xf0,
				QFD_ALLOW_ZERO_FL=128,
			

	};
				
	UByte	actype;
	UByte	flights;
	UByte	skill;
	int alt;
	int descID;

	UByte	duty;

	QFD		Duty()	{return (QFD)(duty&QFD_MASK);}
	UByte	DutyFlags()	{return duty;}
	bool	AllowZero();
	int	ACPerFlight();
	int	MaxFlights();
	void	SetDuty(QFD v)	{duty=(duty&QFD_FLAGS)|v;}
	QUICKPTR(CSQuickLine)	dialog;
};
#ifdef	STANDALONE
typedef int	FixString;
#else
enum	FixString {};
CString LoadResString(FixString);
#endif
struct	QuickDef
{
   	FixString		titlename,missionname,missiondesc;
	QuickFields
		line[2]
			[8]
			[4];
	char	plside,plwave,plgrp,plac;
	UWord	currmissnum,altmissnum;
	char	weather,	time;
	FixString	targtypeIDs[4];
	UniqueID	targets[4][4];
	UniqueID	target;

	QUICKPTR(CSQuick1)	parent;
	int	SpareFlights(int squad);
	void	FixOtherLines(int squad);
	void	MakeDeathMatchMission(int index);
	void	MakeTeamPlayMission(int index);
#ifndef	STANDALONE
	static char** extrastrings;
	static	void	trans(void* &dataarea,ULong& datasize);
#endif

	struct	QuickMissionArray
	{
		const QuickDef	operator[](int index)const;
	};

};
static_assert(sizeof(QuickDef)==1134,"QuickDef must match the quick-mission data file layout (i386 build)");
#ifdef	QUICKQUICKQUICK
class CSQuick1
{
public:
	static	QuickDef	quickdef;
#ifdef	STANDALONE
#pragma warnmsg("Defining stand-alone quick-defs")
	static	QuickDef	quickmissions[];
#else
	static	QuickDef::QuickMissionArray	quickmissions;
#endif
	static	int			currquickmiss;
	static	int			currquickfamily;

} ;
#else
typedef MakeField<QuickFields::QFD,0,QuickFields::QFD_LAST>	QFDField;
class CSQuick1 : public RowanDialog
{
public:
	int	targtype,targentry,plflst;
	CSQuick1(CWnd* pParent = NULL);
	UINT missbrief_timer;
	int	misslistindex[40];
	int	misslistbackindex[40];
	int	missionfamily[40];
	static int	ACPerFlight(PlaneTypeSelect);
	static int	MaxFlights(PlaneTypeSelect);
	static int	MaxGrFlights(PlaneTypeSelect);
	enum { IDD = IDDX_SQUICKMISSION };
	CRStatic	m_IDC_SDETAIL1;
	CRStatic	m_IDC_RSTATICCTRL4;
	CRStatic	m_IDC_SDETAIL2;
	CRStatic	m_IDC_RSTATICCTRL24;
	CRStatic	m_IDC_RSTATICCTRL7;
	CRStatic	m_IDC_DISABLEDEMO;
	CRCombo	m_IDC_MISSLISTS;
	CRCombo	m_IDC_FLIGHTNUM;
	CRCombo	m_IDC_ELTNUM;
	CRCombo	m_IDC_WEATHER;
	CRCombo	m_IDC_TARGTYPE;
	CRCombo	m_IDC_TARGNAME;
	CRRadio	m_IDC_RRADIO;
	CRCombo	m_IDC_FAMILYLISTS;

	static	QuickDef	quickdef;

#ifdef	STANDALONE
#pragma warnmsg("Defining stand-alone quick-defs")
	static	QuickDef	quickmissions[];
#else
	static	QuickDef::QuickMissionArray	quickmissions;
#endif

	static	int			currquickmiss;
	static	int			currquickfamily;
	static	QFDField	nonplayer;
	void	MakeFlightCombo();
	void	ReinitCombo();
	char	flightlines[10][4];
	public:
	virtual BOOL DestroyWindow();
	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	bool	wassingle;
	 void	RefreshMissionCombo();
	bool	MissionAllowed(int i);
	bool	MissionsFound(int i, int	currtitle);

	afx_msg void OnTextChangedMisslists(LPCTSTR text, short index);
	afx_msg void OnTextChangedFlightnum(LPCTSTR text, short index);
	afx_msg void OnTextChangedTargtype(LPCTSTR text, short index);
	afx_msg void OnTextChangedTargname(LPCTSTR text, short index);
	virtual BOOL OnInitDialog();
	afx_msg void OnTextChangedEltnum(LPCTSTR text, short index);
	afx_msg void OnClose();
	afx_msg void OnDestroy();
	afx_msg void OnSelectedRradio(long ButtonNum);
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnTextChangedFamilylists(LPCTSTR Caption, short index);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};
#endif

#endif
