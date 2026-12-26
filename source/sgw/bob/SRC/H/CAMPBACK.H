#if !defined(AFX_CAMPBACK_H__C6FA28C2_3E98_11D2_A5A3_0040052179B6__INCLUDED_)
#define AFX_CAMPBACK_H__C6FA28C2_3E98_11D2_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CCampBack : public RowanDialog
{
public:
	CCampBack(int thestring, int the_idd = IDD, CWnd* pParent = NULL);
	int strnum;
	enum { IDD = IDDX_CAMPAIGNBACKGROUND };
	CRStatic	m_IDC_SDETAIL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg long OnGetXYOffset();
	MSG2_0(OnGetXYOffset);
	DECLARE_MESSAGE_MAP()
};

#endif
