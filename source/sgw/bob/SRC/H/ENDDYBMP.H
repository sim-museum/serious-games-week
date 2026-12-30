#if !defined(AFX_ENDDYBMP_H__471309C0_11E5_11D4_943C_00A0D21BCF99__INCLUDED_)
#define AFX_ENDDYBMP_H__471309C0_11E5_11D4_943C_00A0D21BCF99__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class EndofDayReviewBmp : public RowanDialog
{
public:
	static RDialog* Make(int msgnum);

	EndofDayReviewBmp(int msgnum, CWnd* pParent = NULL);

	int msg;
	enum { IDD = IDD_ENDOFDAYREVIEWBMP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif
