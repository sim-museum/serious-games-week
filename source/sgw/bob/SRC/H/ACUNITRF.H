#if !defined(AFX_ACUNITRF_H__1AC01FE0_CD9B_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_ACUNITRF_H__1AC01FE0_CD9B_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class AcUnitRAF : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobMapTools;
#endif
public:
	static RDialog* Make(int unit, bool spitfire, int tab,  int am);

	AcUnitRAF(int unit, bool spitfire,  int tab, int am,CWnd* pParent = NULL);
	int oldunit;
	bool acisspitfire;
	int newunit;
	int currtab;
	int attackmethod;
	enum { IDD = IDD_UNIT_RAF };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	MakeField<SquadNum,0,255> sqlist;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
  
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	afx_msg void OnOK();
	virtual BOOL OnInitDialog();
	afx_msg void OnDoubleSelectRlistboxctrl1(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
