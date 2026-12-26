#if !defined(AFX_SYSTEMBOX_H__72355DC1_3997_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_SYSTEMBOX_H__72355DC1_3997_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif
class CMainFrame;

class CSystemBox : public RowanDialog
{
public:
	bool	once;
	void Init(UINT nIDTemplate, CWnd * pParentWnd);
	CSystemBox(CMainFrame* mainf,CWnd* pParent = NULL);
	~CSystemBox();
	void	OnOK();
	void	OnCancel();
	CMainFrame* m_pParent;
	enum { IDD = IDDT_SYSTEM };
	CRButton	m_IDC_THUMBNAIL;
	CRButton	m_IDC_ZOOMIN;
	CRButton	m_IDC_FILES;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnClickedFiles();
	afx_msg void OnClickedThumbnail();
	afx_msg void OnClickedZoomin();
	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	afx_msg void OnEnable(BOOL bEnable);
	afx_msg void OnContextMenu(CWnd* pWnd, CPoint point);
	afx_msg void OnMove(int x, int y);
	afx_msg void OnSize(UINT nType, int cx, int cy);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
