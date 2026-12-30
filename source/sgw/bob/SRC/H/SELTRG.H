#if !defined(AFX_SELTRG_H__4E2C6BE1_A186_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_SELTRG_H__4E2C6BE1_A186_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class SelectTarget : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobMapTools;
#endif
public:
	static RDialog* Make(int squad, int tab, int unitdisplaylevel, SelectTargetMode selecttargetmode);

	SelectTarget(int squad, int tab,int unitdisplaylevel,SelectTargetMode selecttargetmode,CWnd* pParent = NULL);

	int currtab, currsquad;
	int currindex;
		void	RefreshData(int targetid);
	int udl;
	enum { IDD = IDD_SELTRG };
	CRCombo	m_IDC_RCOMBOTARGET;
	CRButton	m_IDC_RBUTTONRESET;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void	SetTargetIndex(int trgindex);

	afx_msg void OnClickedRbuttoncancel();
	afx_msg void OnClickedRbuttonreset();
	afx_msg void OnOK();
	afx_msg void OnClose();
	afx_msg void OnTextChangedRcombotarget(LPCTSTR Caption, short index);
	virtual BOOL OnInitDialog();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
