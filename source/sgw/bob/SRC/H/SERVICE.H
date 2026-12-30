#if !defined(AFX_SERVICE_H__7F632941_0F49_11D2_A5A3_0040052179B6__INCLUDED_)
#define AFX_SERVICE_H__7F632941_0F49_11D2_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CSelectService : public RowanDialog
{
public:
	CSelectService(CWnd* pParent = NULL);

	enum { IDD = IDDX_SELECTSERVICE };
	CRListBox	m_IDC_RLIST_SELECTSERVICE;
	CRStatic	m_IDC_RSTATICCTRL24;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistSelectservice(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
