#if !defined(AFX_RAFREVAS_H__CDABD340_A197_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFREVAS_H__CDABD340_A197_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFReviewAsset : public RowanDialog
{
public:
	static RDialog* Make();
	template<class LB> void BobFill(LB* rlistbox);

	RAFReviewAsset(CWnd* pParent = NULL);
	~RAFReviewAsset();
	enum	{CHAINHOME, CHAINLOW, KEYINDUSTRY, SUPPORTINDUSTRY, DOCKS,LONDON,
				GR10AF, GR11AF, GR12AF, TOTALAF, MAXTARGETTYPES};
	struct	TrgInfo
	{
		int ok;
		int damaged;
		int destroyed;
		int unknown;
	};

	TrgInfo	trginfo[MAXTARGETTYPES];
	enum { IDD = IDD_RAFREVIEWASSETS };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void FillTrgInfoArray();
	LWDirectivesResults*		dr;
	void FillTrgInfo(int out, int in, int cnt);

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif
