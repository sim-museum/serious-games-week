#if !defined(AFX_RDEMPTYP_H__505728C1_2797_11D2_83A5_00004760763D__INCLUDED_)
#define AFX_RDEMPTYP_H__505728C1_2797_11D2_83A5_00004760763D__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class RDEmptyP : public RowanDialog
{
public:
	RDEmptyP(CWnd* pParent = NULL);

	enum { IDD = IDDS_EMPTYPAGE };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnSelectTabTabctrl(long tab);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
