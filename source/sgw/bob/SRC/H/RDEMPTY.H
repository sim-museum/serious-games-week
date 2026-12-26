#if !defined(AFX_RDEMPTY_H__19CD38F5_A868_11D1_9B68_444553540000__INCLUDED_)
#define AFX_RDEMPTY_H__19CD38F5_A868_11D1_9B68_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class RPEmpty : public RowanDialog
{
public:
	RPEmpty(CWnd* pParent = NULL);

	enum { IDD = IDDS_EMPTYPAGE };
	enum IDD_IDDs {IDD2=IDDS_EMPTYDIAL};
protected:
	RPEmpty(IDD_IDDs IDD,CWnd* pParent);

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};
class	RDEmpty:public RPEmpty
{
public:
	RDEmpty(CWnd* pParent = NULL)
		:RPEmpty(IDD2,pParent)	{}
};

#endif
