#if !defined(AFX_SQVIEW_H__9F450AC1_56E4_11D2_9FD5_D0EC00C10000__INCLUDED_)
#define AFX_SQVIEW_H__9F450AC1_56E4_11D2_9FD5_D0EC00C10000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CQuickView : public RowanDialog
{
public:
	CQuickView(CWnd* pParent = NULL);
	int	targtype,targentry;
	enum { IDD = IDD_QUICKVIEW };
	CRStatic	m_IDC_SDETAIL1;
	CRStatic	m_IDC_SDETAIL2;
	CRStatic	m_IDC_RSTATICCTRL24;
	CRStatic	m_IDC_RSTATICCTRL7;
	CRStatic	m_IDC_RSTATICCTRL26;
	CRStatic	m_IDC_RSTATICCTRL36;
	CRStatic	m_IDC_RSTATICCTRL38;
	CRStatic	m_IDC_RSTATICCTRL39;
	CRStatic	m_IDC_RSTATICCTRL41;
	CRStatic	m_IDC_RSTATICCTRL42;
	CRStatic	m_IDC_RSTATICCTRL40;
	CRStatic	m_IDC_RSTATICCTRL43;
	CRStatic	m_IDC_RSTATICCTRL44;
	CRStatic	m_IDC_RSTATICCTRL45;
	CRStatic	m_IDC_CURRMISS;
	CRStatic	m_IDC_CLOUD;
	CRStatic	m_IDC_WEATHER;
	CRStatic	m_IDC_TARGTYPE;
	CRStatic	m_IDC_TARGNAME;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

