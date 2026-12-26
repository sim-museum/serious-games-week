#if !defined(AFX_ACUNIT_H__4E2C6BE0_A186_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_ACUNIT_H__4E2C6BE0_A186_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class AircraftUnit : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobMapTools;
#endif
public:
	enum	TypesToList {TTL_JU87,TTL_110,TTL_FIGHTER,TTL_BOMBER,TTL_SPITFIRE,TTL_HURRICANE,TTL_RECONN1,TTL_RECONN2,TTL_RECONN3};
	static RDialog* Make(int oldunit, TypesToList typestolist, int tab, int am, int unitdisplaylevel);

	AircraftUnit(int oldunit, TypesToList typestolist, int tab, int am, int unitdisplaylevel, CWnd* pParent = NULL);
	int oldunit;
	TypesToList	typestolist	;
	int newunit;
	int currtab;
	int attackmethod;
	int udisplayl;
	enum { IDD = IDD_UNIT };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnOK();
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	afx_msg void OnDoubleSelectRlistboxctrl1(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
