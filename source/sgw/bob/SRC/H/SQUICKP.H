#if !defined(AFX_SQUICKP_H__DF9A48A1_69F5_11D2_A5A3_0040052179B6__INCLUDED_)
#define AFX_SQUICKP_H__DF9A48A1_69F5_11D2_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class QuickMissionPanel : public RowanDialog
{
public:
	QuickMissionPanel(CWnd* pParent = NULL);

	enum { IDD = IDDX_SQUICKBACK };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif
