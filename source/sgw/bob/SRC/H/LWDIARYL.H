#if !defined(AFX_LWDIARYL_H__59BE6903_9C3F_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWDIARYL_H__59BE6903_9C3F_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class	SquadronBase;

class LWDiaryList : public RowanDialog
{
public:
	static RDialog* Make(SquadNum* grupnumptr, int* currentryptr, SquadronBase**	grdetailsptr);

	LWDiaryList(SquadNum* grupnumptr, int* currentryptr, SquadronBase**	grdetailsptr,CWnd* pParent = NULL);
	void	RefreshData(int gruppen);


	int* currentptr;
	SquadNum* grnumptr;
	SquadronBase** grdtlsptr;
#if defined(BOB_LINUX)
	template<class LB> void BobFillList(LB* rlistbox);
	void BobRec(struct BobLBRec* r);
#endif

	enum { IDD = IDD_LWDIARYLIST };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRRadio	m_IDC_RRADIODISPLAY;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void Refresh();

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectedRradiosize(long ButtonNum);
	afx_msg void OnSelectedRradiodisplay(long ButtonNum);
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
