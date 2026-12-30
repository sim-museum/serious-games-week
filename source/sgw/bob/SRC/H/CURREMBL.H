#if !defined(AFX_CURREMBL_H__79CD4BA1_59D1_11D2_9FD5_D0EC00C10000__INCLUDED_)
#define AFX_CURREMBL_H__79CD4BA1_59D1_11D2_9FD5_D0EC00C10000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CCurrEmblem : public RowanDialog
{
public:
	CCurrEmblem(CWnd* pParent = NULL);

	enum { IDD = IDDX_CURREMBLEM };
	CRButton	m_IDC_NOSEART0;
	CRStatic	m_IDC_RSTATICCTRL24;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif
