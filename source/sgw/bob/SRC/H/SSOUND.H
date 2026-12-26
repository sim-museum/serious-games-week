#if !defined(AFX_SSOUND_H__CB7A5321_FA0F_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_SSOUND_H__CB7A5321_FA0F_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CSSound
 : public RowanDialog
{
public:
	CSSound(CWnd* pParent = NULL);
	void PreDestroyPanel();
	UINT OthersPref_Timer;
	enum { IDD = IDD_SSOUND };
	CRStatic	m_IDC_SDETAIL1;
	CRStatic	m_IDC_RSTATICCTRL2;
	CRStatic	m_IDC_RSTATICCTRL3;
	CRStatic	m_IDC_RSTATICCTRL4;
	CRCombo	m_IDC_CBO_MUSIC;
	CRCombo	m_IDC_CBO_SFX;
	CRCombo	m_IDC_CBO_SFX2;
	CRCombo	m_IDC_CBO_SFX3;
	CRCombo	m_IDC_CBO_RADIOCHATTER;
	CRCombo	m_IDC_CBO_ENGINESOUND;
	CRCombo	m_IDC_CBO_AUTOVECTORING;
	CRCombo	m_IDC_CBO_RAFVOICE;
	CRCombo	m_IDC_CBO_RADIOQUALITY;
	CRCombo	m_IDC_CBO_LWVOICE;
	CRCombo	m_IDC_CBO_SOUNDDRIVER;
	CRCombo	m_IDC_CBO_MUSICDRIVER;
	CRCombo	m_IDC_CBO_SFXPROCESSING;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnDestroy();
	virtual BOOL OnInitDialog();
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnClickedRbuttonmusictest();
	afx_msg void OnTextChangedCboSounddriver(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedCboMusicdriver(LPCTSTR Caption, short index);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()

};

#endif
