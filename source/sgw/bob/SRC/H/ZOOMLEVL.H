#if !defined(AFX_ZOOMLEVL_H__E807FFA0_96BD_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_ZOOMLEVL_H__E807FFA0_96BD_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class ZoomLevel : public RowanDialog
{

	static float zoomLevel[16];
public:
	static RDialog* Make();

	ZoomLevel(CWnd* pParent = NULL);
#if defined(BOB_LINUX)
	void BobScrOpen();
	void BobScrSet(const char* key, long index);
	std::string BobScrJson();
#endif

	enum { IDD = IDD_ZOOMLEVEL };
	CRSpinBut	m_IDC_RSPINBUT_DEFAULTZOOM;
	CRSpinBut	m_IDC_RSPINBUT_SECONDZOOM;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	int	 FindIndex(float zoom);
	void FillSpin(CRSpinBut* spinbut);

	virtual BOOL OnInitDialog();
	afx_msg void OnTextChangedRspinbutSecondzoom(LPCTSTR text, short index);
	afx_msg void OnTextChangedRspinbutDefaultzoom(LPCTSTR text, short index);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
