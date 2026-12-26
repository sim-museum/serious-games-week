#if !defined(AFX_NOTES_H__FF688EC3_CA28_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_NOTES_H__FF688EC3_CA28_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CNotes : public RowanDialog
{
public:
	CNotes(int sgt,int uid,CWnd* pParent = NULL);

	enum { IDD = IDDX_NOTES };
	CRStatic	m_IDC_RSTATICCTRL1;
	CRStatic	m_IDC_TARGET_TITLE;
	CRStatic	m_IDC_NOTES;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif
