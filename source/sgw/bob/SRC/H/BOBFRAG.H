#if !defined(AFX_BOBFRAG_H__CBD16D80_A964_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_BOBFRAG_H__CBD16D80_A964_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

struct FragScreenBody
{
	enum	{FE_MAX_PILOTS = 16};
	struct	FragEntry
	{
		CString	playerslotname;
		bool	playerallowed;
		bool	playerinslot;
		bool	remoteplayerinslot;
	};
	struct	SquadOptions
	{
		UWord		PilotDead;
		bool		playerallowed;
		UByte		startingcolour;		
		ONLYFIELD(UByte,SquadNum,squadnum);
		UByte		acperflight:3;
		UByte		totalac:5;
		UWord		somesortofduty;
	};
	struct	FragSide
	{
		int	currsquadoption;
		int	maxsquadoption;
		FragEntry		pilotentries[FE_MAX_PILOTS];
		SquadOptions	squadoptions[1];
	};
	struct	EngSide:FragSide
	{
		enum {MAX=20};
		SquadOptions	moresquadoptions[MAX];
	};
	struct	GerSide:EngSide
	{
		enum {MAX=100,EXTRA=80};
		SquadOptions	moresquadoptions[EXTRA];
	};
	GerSide		germanfrag;
	EngSide		britfrag;
	FragSide*	currfrag;
	int		acnuminsquad;

	struct ButtonPos
	{
		enum	CommandPosition {CP_LEADER, CP_SECOND, CP_OTHER};

		POINT	coords;
		int		callsign;
		CommandPosition	commandposition;
	};
	enum	FormationTypes {FT_RAF, FT_LWESCORT, FT_LWSTRIKEVIC3, FT_LWSTRIKEVIC5, FT_MAX};
	static	ButtonPos	buttonpos[FT_MAX][16];
	
};

class BoBFrag : public RowanDialog
{
public:
	UINT bobfrag_timer;
	static RDialog* Make();

	BoBFrag(CWnd* pParent = NULL);
	~BoBFrag();
	enum { IDD = IDD_BOBFRAG };
	CRListBox	m_IDC_RLIST_UNITDETAILS;
	CREdit	m_IDC_PLAYERCHAT;
	CRListBox	m_IDC_RLIST_INCOMING_CHAT;
	CRCombo	m_IDC_COMBO_UNIT;
	CRButton	m_IDC_UNASSIGNFLAG;
	CRStatic	m_IDC_UNASSIGN;

	CREdtBt	m_IDC_PILOT_[15];

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);
	void	RefreshData(int targetid);
protected:
	 void PositionPilots();
	 void ResetPlayerEntry(int plyrpos);
	 void ResetRemotePlayerEntry();
	 void SetPlayersPosition(int);
	 void SetPlayersPositionCamp(int);
	 void SetPlayersPositionQM(int);
	 int GetSideAndSetFrag();
	int GetPreviousSquadronNumber(int);

	void	GetSquadronAndPos(SLong&, SLong&, ULong);
	SLong	GetSelectedPosition(SLong, SLong);
	 FragScreenBody&	squadinfo;

	 void	FillSquadronsFromQM();
	 void	FillSquadronsFromCamp();
	 void	FillSquadronsFromComms();
	 void	FillPilotFromSquad(int squadline);
	 void	SetSelectedSquadron();
	 void	SetMissSelSquadron(int sel);
	 bool	IsControlledByGroup();
	 int	GetSide();
public:
	void BobScrOpen();
	void BobScrReply(const char* action);
	bool BobScrSlotName(int opt, int slot, std::string& out);
	int BobMpTakeSeat();
	int BobMpSeatTake(int id, const char* why);
	void BobMpRefill();
	void BobFillUnitList();
	void BobMpSeatsOpen();
	void BobMpLeaveSeat();
	void BobMpReturn() { OnClickedReturntoplayer(); }
protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnReturnPressedPlayerchat(LPCTSTR text);
	afx_msg void OnSelectRlistUnitdetails(long row, long column);
	afx_msg void OnClickedPilot0(int id);
	afx_msg void OnClickedUnassignflag();
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnDestroy();
	afx_msg void OnClickedReturntoplayer();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
