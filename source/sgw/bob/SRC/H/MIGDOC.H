#if !defined(AFX_MIGDOC_H__19CD38CB_A868_11D1_9B68_444553540000__INCLUDED_)
#define AFX_MIGDOC_H__19CD38CB_A868_11D1_9B68_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif


class CMIGDoc : public COleDocument
{
protected:
	CMIGDoc();
	DECLARE_DYNCREATE(CMIGDoc)

public:

public:

	public:
	virtual BOOL OnNewDocument();
	virtual void Serialize(CArchive& ar);

public:
	virtual ~CMIGDoc();
#ifdef _DEBUG
	virtual void AssertValid() const;
	virtual void Dump(CDumpContext& dc) const;
#endif

protected:

protected:
	DECLARE_MESSAGE_MAP()
};

#endif
