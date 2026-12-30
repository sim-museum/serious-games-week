#if !defined(AFX_QUICKPAR_H__8D9853C0_CDC8_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_QUICKPAR_H__8D9853C0_CDC8_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class QuickParameters : public RowanDialog
{
public:
	static RDialog* Make();

	QuickParameters(CWnd* pParent = NULL);
	int targtype;
	int targentry;

	enum { IDD = IDD_QUICKPARAS };
	CRCombo	m_IDC_TARGNAME;
	CRCombo	m_IDC_TARGTYPE;
	CRCombo	m_IDC_TIME;
	CRCombo	m_IDC_CLOUD;
	CREdit	m_IDC_NAME;

	static	void	SetWeather(int index);
	static	void	SetTime(int index);

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void	ReinitCombo();
	void	TargNameCombo();

	virtual BOOL OnInitDialog();
	afx_msg void OnTextChangedTargname(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedTargtype(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedCloud(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedTime(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedName(LPTSTR text);
	afx_msg void OnDestroy();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
