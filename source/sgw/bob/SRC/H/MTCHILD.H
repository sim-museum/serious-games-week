#if !defined(AFX_MTCHILD_H__485C68C1_09D7_11D2_9FD6_D0EC00C10000__INCLUDED_)
#define AFX_MTCHILD_H__485C68C1_09D7_11D2_9FD6_D0EC00C10000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class EmptyChildWindow : public RowanDialog
{
public:
	EmptyChildWindow(CWnd* pParent = NULL);

	enum { IDD = IDDS_EMPTYCHILD };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif
