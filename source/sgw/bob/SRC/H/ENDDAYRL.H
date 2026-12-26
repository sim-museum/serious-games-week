#if !defined(AFX_ENDDAYRL_H__BF10BF01_F997_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_ENDDAYRL_H__BF10BF01_F997_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class EndOfDayReviewList : public RowanDialog
{
public:
	static RDialog* Make();

	EndOfDayReviewList(CWnd* pParent = NULL);
		int currmsg, maxmsg;
	enum {MAXMESSAGES = 20};

	int msglist[MAXMESSAGES];

	enum { IDD = IDD_ENDOFDAYREVIEWLIST };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
 	void Refresh();
	void FillList();

	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	virtual BOOL OnInitDialog();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
