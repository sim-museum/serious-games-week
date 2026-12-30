#if !defined(AFX_RAFDIARY_H__92B1C000_9D0B_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFDIARY_H__92B1C000_9D0B_11D3_8ADC_00A0D21BD395__INCLUDED_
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

class	SquadronBase;

class RAFDiary : public RowanDialog
{
public:
	static RDialog* Make(SquadNum squad);

	RAFDiary(CWnd* pParent = NULL);

		enum	{MAX_SQDETAILS = 100};
	int currentry;
	int* currentryptr;
	SquadNum* sqnumptr;
	SquadNum sqnum;
	SquadronBase*	sqdetails[MAX_SQDETAILS];
	SquadronBase**	sqdetailsptr;	
	int group;
	enum	{MAX_SQUAD = 100};
	int		Squadron[MAX_SQUAD];
	int maxsquads;
  	void	FillList();
#if defined(BOB_LINUX)
	std::string BobScrJson();
	void BobScrEvent();
#endif

	enum { IDD = IDD_RAFDIARY };
	CRCombo	m_IDC_RCOMBOSQUAD;
	CRCombo	m_IDC_RCOMBOGROUP;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);
   	void	RefreshData(int effect);
	void	FindGroup();
public:
	static void	FillSquadronDetails(SquadNum sqnum,SquadronBase* indexer,SquadronBase** sqdetails,int& currentry);

protected:
	void Refresh();
	virtual BOOL OnInitDialog();
	afx_msg void OnTextChangedRcombogroup(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedRcombosquad(LPCTSTR Caption, short index);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
