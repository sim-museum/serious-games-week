#if !defined(AFX_AFDOSSR_H__27AE24C0_8E23_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_AFDOSSR_H__27AE24C0_8E23_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class AirfieldDossier : public RowanDialog
{
public:
	static RDialog* Make(int afuid, int gruppe);

	AirfieldDossier(UniqueID afuid, int gruppe, CWnd* pParent = NULL);
	UniqueID uid;
	int sqgruppe;
	enum { IDD = IDD_AC_DOSSIER };
	CRButton	m_IDJ_TITLE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif
