#if !defined(AFX_RAFTASKT_H__FEDF9600_9EA3_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFTASKT_H__FEDF9600_9EA3_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFTaskTop : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobTask;
#endif
public:
	static RDialog* Make();

	RAFTaskTop(CWnd* pParent = NULL);

	enum { IDD = IDD_RAFTASKTOP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
void RefreshData(int childnum);

	afx_msg void OnOK();
	DECLARE_MESSAGE_MAP()
};

#endif
