#if !defined(AFX_LWDIARY_H__59BE6901_9C3F_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWDIARY_H__59BE6901_9C3F_11D3_8ADC_00A0D21BD395__INCLUDED_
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

class LWDiary : public RowanDialog
{
public:
	static RDialog* Make(SquadNum squad);

	LWDiary(CWnd* pParent = NULL);


		enum	{MAX_SQDETAILS = 256};
	int currentry;
	int* currentryptr;
	SquadNum* grnumptr;
	SquadNum grnum;
	SquadronBase*	grdetails[MAX_SQDETAILS];
	SquadronBase**	grdetailsptr;	
	int geschwadertype;
	enum	{MAX_GRUPPE = 100};
	int		Gruppe[MAX_GRUPPE];
	int maxsquads;
  	void	FillList();
#if defined(BOB_LINUX)
	std::string BobScrJson();
	void BobScrEvent();
#endif

	enum { IDD = IDD_LWDIARY };
	CRCombo	m_IDC_RCOMBOGROUP;
	CRCombo	m_IDC_RCOMBOGESCHWADER;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

	void	RefreshData(int effect);
	void	FindGeschwader();
	void	Refresh();
public:
	static  void	FillGruppeDetails(SquadNum SquadNum,SquadronBase* currrecord,SquadronBase** table,int& currentry);
protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnTextChangedRcombogroup(LPCTSTR text, short index);
	afx_msg void OnTextChangedRcombogeschwader(LPCTSTR Caption, short index);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
