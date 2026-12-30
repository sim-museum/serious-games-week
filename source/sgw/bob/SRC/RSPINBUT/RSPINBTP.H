#if !defined(AFX_RSPINBUTP_H__7EBC74F3_0F3C_11D2_A1F0_0080C8582DE4__INCLUDED_)
#define AFX_RSPINBUTP_H__7EBC74F3_0F3C_11D2_A1F0_0080C8582DE4__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRSpinButPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRSpinButPropPage)
	DECLARE_OLECREATE_EX(CRSpinButPropPage)

public:
	CRSpinButPropPage();
	long m_lRepeatDelay;

	enum { IDD = IDD_PROPPAGE_RSPINBUT };
	long	m_FontNum;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif
