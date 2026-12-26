#if !defined(AFX_SUPPLY_H__7CC731A1_CA3D_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_SUPPLY_H__7CC731A1_CA3D_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CSupply : public RowanDialog
{
public:
	CSupply(int index,CWnd* pParent = NULL);
	~CSupply();
 	int sortindex;
	int currrow;

	int panel;
	enum { IDD = IDD_TRG_ASSET_LIST };
	CRStatic	m_IDC_RSTATICCTRL2;
	CRCombo	m_IDC_SORTCOMBO;
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRButton	m_IDC_RBUTTONAUTHORISE;
	CRButton	m_IDC_RBUTTONDETAILS;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	LWDirectivesResults*		dr;
	int	 FillPanel(int panel);

	void ReDraw(int	numoftargets);

	void ReDrawButtons();

	virtual BOOL OnInitDialog();
	afx_msg void OnClickedDossier();
	afx_msg void OnTextChangedSortcombo(LPCTSTR text, short index);
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	afx_msg void OnClickedAuthorise();
	afx_msg void OnClose();
	afx_msg void OnClickedRbuttondetails();
	afx_msg void OnClickedRbuttonauthorise();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
