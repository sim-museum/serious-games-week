#if !defined(AFX_AFDETL_H__27AE24C2_8E23_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_AFDETL_H__27AE24C2_8E23_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class AirfieldDetails : public RowanDialog
{
public:
	static RDialog* Make(UniqueID  uid);

	AirfieldDetails(UniqueID  uid, CWnd* pParent = NULL);
	UniqueID afuid;
	enum { IDD = IDD_AIRFIELD_DETAILS };
	CRStatic	m_IDC_RSTATICFIELD;
	CRStatic	m_IDC_RSTATICHURRSQUAD;
	CRStatic	m_IDC_RSTATICMAXSQUAD;
	CRStatic	m_IDC_RSTATICREFUEL;
	CRStatic	m_IDC_RSTATICREPAIR;
	CRStatic	m_IDC_RSTATICSECTOROPS;
	CRStatic	m_IDC_RSTATICSPITSQUAD;
	CRStatic	m_IDC_DOSSNOTES;
	CRStatic	m_IDC_RSTATICSTAFF;
	CRButton	m_IDC_RBUTTONCENTRE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnClickedAuthorise();
	afx_msg void OnClickedRbuttoncentre();
	afx_msg void OnClickedPhoto();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
