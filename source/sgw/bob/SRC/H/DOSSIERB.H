#if !defined(AFX_DOSSIERB_H__FB17C760_9686_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_DOSSIERB_H__FB17C760_9686_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class Dossier : public RowanDialog
{
public:
	static RDialog* Make(UniqueID item);

	Dossier(UniqueID item, CWnd* pParent = NULL);
	UniqueID uid;
	enum { IDD = IDD_DOSSIER };
	CRButton	m_IDJ_TITLE;
	CRButton	m_IDC_AUTHORISE;
	CRButton	m_IDC_PHOTO;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	bool ReconnRequired();

	virtual BOOL OnInitDialog();
	afx_msg void OnClickedCentre();
	afx_msg void OnClickedAuthorise();
	afx_msg void OnClickedPhoto();
	afx_msg void OnClickedZoomin();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
