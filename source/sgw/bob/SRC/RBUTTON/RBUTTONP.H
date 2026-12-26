#if !defined(AFX_RBUTTONPPG_H__78918655_A917_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RBUTTONPPG_H__78918655_A917_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRButtonPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRButtonPropPage)
	DECLARE_OLECREATE_EX(CRButtonPropPage)

public:
	CRButtonPropPage();

	enum { IDD = IDD_PROPPAGE_RBUTTON };
	CComboBox	m_FileList;
	CComboBox	m_PressedChanged;
	CComboBox	m_FontNumCtrl;
	BOOL	m_bMovesParent;
	BOOL	m_bCloseButton;
	BOOL	m_bTickButton;
	BOOL	m_bToggle;
	BOOL	m_bShowShadow;
	CString	m_NormalFileNumString;
	CString	m_PressedFileNumString;
	CString	m_hintStringID;
	int		m_FontNum;
	int		m_PressedFileNum;
	int		m_NormalFileNum;
	BOOL	m_left;
	BOOL	m_right;
	BOOL	m_cap;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	afx_msg void OnSelchangeCombo2();
	DECLARE_MESSAGE_MAP()

};

#endif
