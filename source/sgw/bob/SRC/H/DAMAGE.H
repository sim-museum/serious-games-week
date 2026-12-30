#if !defined(AFX_DAMAGE_H__FF688EC2_CA28_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_DAMAGE_H__FF688EC2_CA28_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

struct	DamageDef;
class CDamage : public RowanDialog
{
public:
	CDamage(int sgt,int uid,CWnd* pParent = NULL);
	~CDamage();
	template<class C> int BobFillCombo(C* combo);
	template<class L> void BobFillListT(L* l);
#if defined(BOB_LINUX)
	template<class L> void BobFillList(L* l);
	int BobGroup() const { return groupnum; }
	void BobSetGroup(int g) { groupnum = g; }
#endif
	enum { IDD = IDD_DAMAGE };
	CRListBox	m_IDC_LIST_ELEMENTS;
	CRCombo	m_IDC_COMBO_ELEMENTS;
	UniqueID internalUIDList[32];
	int	internalUIDmax;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

	enum	{IGNOREDAMAGEBELOWTHIS=20};
	void		FillList();
protected:
	DamageDef	*damagedelements;
	int			numdamagedelts;
	enum		Mode {M_DAMAGED,M_ALL,M_SPECIFIC}	mode;
	UniqueID	specificelt;
	int			specificeltdamage;
	ShapeNum	specificeltshape;

	afx_msg void OnTextChangedComboElements(LPCTSTR text, short index);
	afx_msg void OnSelectListElements(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif
