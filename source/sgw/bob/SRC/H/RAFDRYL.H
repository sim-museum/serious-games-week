#if !defined(AFX_RAFDRYL_H__03B97641_9D10_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFDRYL_H__03B97641_9D10_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFDiaryList : public RowanDialog
{
public:
	static RDialog* Make(SquadNum* squadnumptr, int* currentryptr, SquadronBase**	sqdetailsptr);

	RAFDiaryList(SquadNum* squadnumptr,int* currentryptr, SquadronBase**	sqdetailsptr,CWnd* pParent = NULL);

		int* currentptr;
	SquadNum* sqnumptr;
	SquadronBase** sqdtlsptr;
	void RefreshData(int effect);
#if defined(BOB_LINUX)
	template<class LB> void BobFillList(LB* rlistbox);
	void BobRec(struct BobLBRec* r);
#endif

	enum { IDD = IDD_RAFDIARYLIST };
	CRRadio	m_IDC_RRADIODISPLAY;
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void Refresh();
	void FindDetails();
	virtual BOOL OnInitDialog();
	afx_msg void OnSelectedRradiodisplay(long ButtonNum);
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
