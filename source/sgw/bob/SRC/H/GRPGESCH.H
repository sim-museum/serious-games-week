#include "bob_screens.h"
#if !defined(AFX_GRPGESCH_H__354A1BA1_8ECF_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_GRPGESCH_H__354A1BA1_8ECF_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class GroupGeschwader : public RowanDialog
{
public:
	void BobScrTab(BobScrTbl& t, const char* name);
	bool BobScrRowAction(long afuid, const char* key);
	static RDialog* Make();

	GroupGeschwader(int groupgeschwader, CWnd* pParent = NULL);
	int group;
	enum { IDD = IDD_GROUP_GESCHWADER };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRStatic	m_IDC_RSTATICCTRL7;
	CRStatic	m_IDC_RSTATICCTRL23;
	CRListBox	m_IDC_RLISTBOXCTRL2;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	enum	{MAX_SEC=15,MAX_AF = 10};
	UniqueID Airfields[MAX_SEC][MAX_AF];
	void FindAirfields();
	int FindSatellites(int afindex, int sectorindex);
	void PrintAirFieldInfo(int j, int i);
	void RefreshRAF();
	void RefreshGr13();

	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistboxctrl2(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
