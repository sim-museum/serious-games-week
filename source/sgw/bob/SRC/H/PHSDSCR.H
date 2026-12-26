#if !defined(AFX_PHSDSCR_H__FF8B6060_92B0_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_PHSDSCR_H__FF8B6060_92B0_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class PhaseDescription : public RowanDialog
{
public:
	static RDialog* Make();

	PhaseDescription(int p, CWnd* pParent = NULL);

	int phase;
	enum { IDD = IDD_PHASEDESCRIPTION };
	CRStatic	m_IDC_RSTATICPHASEDESCRIP;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif
