#if !defined(AFX_ENDDAYRV_H__BF10BF00_F997_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_ENDDAYRV_H__BF10BF00_F997_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class EndOfDayReviewText : public RowanDialog
{
public:
	static RDialog* Make(int review);

	EndOfDayReviewText(int review,CWnd* pParent = NULL);
	int msgnum;
	enum { IDD = IDD_ENDOFDAYTEXT };
	CRStatic	m_IDC_RSTATICREVIEWTEXT;
	CRButton	m_IDC_RBUTTONTITLE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif
