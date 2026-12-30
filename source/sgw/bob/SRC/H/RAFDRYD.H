#if !defined(AFX_RAFDRYD_H__03B97640_9D10_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFDRYD_H__03B97640_9D10_11D3_8ADC_00A0D21BD395__INCLUDED_
#if defined(BOB_LINUX)
#pragma pack(push)
#pragma pack()
#include <string>
#include <vector>
#pragma pack(pop)
#endif

#if _MSC_VER > 1000
#pragma once
#endif

class RAFDiaryDetails : public RowanDialog
{
public:
	UINT rafdiary_timer;
	static RDialog* Make(SquadNum* squadnumptr, int* currentryptr, SquadronBase**	sqdetailsptr, bool quickmsn);

	RAFDiaryDetails(SquadNum* squadnumptr, int* currentryptr, SquadronBase**	sqdetailsptr, bool quickmsn, CWnd* pParent = NULL);

	int* currentptr;
	SquadNum* sqnumptr;
	SquadronBase** sqdtlsptr;
#if defined(BOB_LINUX)
	void BobDetail(int entry, std::vector<std::string>& out);
#endif
	void RefreshData(int effect);
	bool	quickmission;

	enum {PT_LWTOTAL = (int)PT_HE59 - (int)PT_GER_FLYABLE, MAXTYPES = PT_LWTOTAL+1};
	struct	EnemyAc
	{
		int seen;
		int killed;
		int localkilled;
	};

	EnemyAc	enemyac[MAXTYPES];
	enum { IDD = IDD_RAFDIARYDETAILS };
	CRButton	m_IDC_RBUTTON_NEXT;
	CRButton	m_IDC_RBUTTON_PREV;
	CRRadio	m_IDC_RRADIODISPLAY;
	CRStatic	m_IDC_RSTATICDIARYDATE;
	CRStatic	m_IDC_RSTATICPERSONNEL;
	CRStatic	m_IDC_RSTATICSTRIKEFORCE;
	CRStatic	m_IDC_RSTATICTASK;
	CRStatic	m_IDC_RSTATICTIME;
	CRStatic	m_IDC_RSTATICDETACHEDFORCE;
	CRStatic	m_IDC_RSTATICDESTROYED;
	CRStatic	m_IDC_RSTATICDAMAGED;
	CRStatic	m_IDC_RSTATICATTACHEDFORCE;
	CRStatic	m_IDC_RSTATICAIRCREW;
	CRListBox	m_IDC_RLISTBOXOTHERS;
	CRStatic	m_IDC_RSTATICINTERCEPT1;
	CRStatic	m_IDC_RSTATICINTERCEPT2;
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRStatic	m_IDC_RSTATICCTRLHURR;
	CRStatic	m_IDC_RSTATICCTRLSPIT;
	CRStatic	m_IDC_RSTATICCTRLTOTAL;
	CRStatic	m_IDC_RSTATICDATE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void Refresh();
	void RefreshButtons();
	void TotalUpAc(int& hurr, int& spit, int& total);
	void TotalEncounteredAc();

	afx_msg void OnSelectedRradiodisplay(long ButtonNum);
	virtual BOOL OnInitDialog();
	afx_msg void OnClickedRbuttonNext();
	afx_msg void OnClickedRbuttonPrev();
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	afx_msg void OnSelectRlistboxothers(long row, long column);
	afx_msg void OnDestroy();
	afx_msg void OnTimer(UINT nIDEvent);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
