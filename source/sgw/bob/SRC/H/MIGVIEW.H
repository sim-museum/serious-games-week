#if !defined(AFX_MIGVIEW_H__DB0342A1_1B07_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_MIGVIEW_H__DB0342A1_1B07_11D1_A1F0_444553540000__INCLUDED_

#include "DOSDEFS.H"
#include "MIGDOC.H"
#include "MAPDLG.H"
#include "FULLPANE.H"
#include "GLOBDEFS.H"

class	ItemBase;
typedef	ItemBase* ItemBasePtr;
class	CScaleBar;

#if _MSC_VER >= 1000
#pragma once
#endif

#define ZOOMMIN 0.25
#define ZOOMMAX	100
#define ZOOMTHRESHOLD1 0
#define ZOOMTHRESHOLD2 4
#define ZOOMTHRESHOLD3 6
#define ZOOMTHRESHOLDFRONTLINE 4
#define ZOOMTHRESHOLDDETAIL 16



#define currsheetname CMIGView

#define CreateWindowWithParams (childname,(paramlist)) \
static void rv1_##childname(int retcode); \
\
void currsheetname::On##childname() \
{ \
	if (##childname.m_hWnd == NULL) \
	\
		##childname.Init(C##childname::IDD,this,rv1_##childname,##paramlist); \
	 \
	else \
		##childname.SetFocus(); \
	 \
} \
\
static void rv2_##childname(int retcode); \
static void rv1_##childname(int retcode) \
{ \
	rv2_##childname(retcode); \
	##childname->DestroyWindow(); \
} \
static void rv2_##childname(int retcode)

class RDialog;
class RFullPanelDial;
class CRCustomButton;
class	UniqueIDField;
class CThumbnail;
class CMIGView : public CView
{
	enum	{m_scalingfactor=1};
protected:
	CMIGView();
	DECLARE_DYNCREATE(CMIGView)

public:
	CMIGDoc* GetDocument();

public:

	public:
	virtual void OnDraw(CDC* pDC);
	virtual BOOL PreCreateWindow(CREATESTRUCT& cs);
	virtual CScrollBar* GetScrollBarCtrl(int nBar) const;
	protected:
	virtual BOOL OnPreparePrinting(CPrintInfo* pInfo);
	virtual void OnBeginPrinting(CDC* pDC, CPrintInfo* pInfo);
	virtual void OnEndPrinting(CDC* pDC, CPrintInfo* pInfo);
	virtual void OnInitialUpdate( );
	virtual LRESULT DefWindowProc(UINT message, WPARAM wParam, LPARAM lParam);

public:
	void ScreenXY(int wx,int wz,int&px,int&py);
	void ScreenXY(int wx,int wz,int&px,int&py,int scrollx,int scrolly);
	void ScreenXY(Coords3D* w,int&px,int&py,int scrollx,int scrolly);
	void ScreenXY(ItemBasePtr p,int&px,int&py,int scrollx,int scrolly);
	void ScreenXY(ItemBasePtr p,int&px,int&py);

	int	WorldXY(int& wx,int& wz,int sx,int sy);
	int	WorldXY(Coords3D& w,int sx,int sy);

	BOOL IsIconVisible(ItemBasePtr id, int&px, int&py);
	void	DrawIcon(CDC* hDC,int px,int py,IconsUI f);
	void	DrawIconText(CDC* pDC,int px,int py,UniqueID u, bool hilight);
	void	DrawIconExtra(CDC* hDC,int px,int py,IconsUI	f,UniqueID	i, bool hilight);
	void	LollyOut(CDC* pDC,int x,int y,CString shortname);
	void ZoomToUID(UniqueID uid,double zoom);
	void LaunchFullPane(FullScreen* startscreen,SaveData::ResUI reqres=SaveData::UIR_SCRAMBLE);
	void UpdateAll();
	void LaunchMap(bool firsttime);
	void OnChangeToTitle();
	CRScrlBar m_rVertScrollBar;
	CRScrlBar m_rHorzScrollBar;
	void SetHiLightInfo(int	pack, int squadline = 0,
						UniqueID	wp=UID_NULL,bool fullredraw=false);

	CScaleBar* m_pScaleBar;
	int m_currentpage;
	RFullPanelDial* m_pfullpane;
	BOOL m_drawing;
	BOOL m_LButtonDown;
	int m_doIexist;
	void UpdateScrollbars();
	CPoint m_scrollpoint;
	int m_oldstarty;
	int m_oldstartx;
	int m_oldendy;
	int m_oldendx;
	BOOL m_isPaletteCreated;
	HDC m_hDC;
	fileblock* m_pfileblock;
	void UpdateBitmaps(CDC* pDC,CRect bounds);
	void PlotRoutes(CDC* pDC,UniqueID onlythrough=UID_NULL);
	void	DrawDraggingRoutes(CDC* pDC,UniqueID through);

	void InvalidateRoute(int	pack,bool andicons=false,bool andsquads=false);

	FileNum DrawIconTest(ItemBasePtr p, UniqueID i, bool hilight,bool refreshing);
protected:
	void InvalidateJapan();
	void	PlotMainRoute(CDC* pDC, int pack,bool drawhilight,UniqueID onlythrough=UID_NULL);
	void	PlotTakeOffRoute(CDC* pDC, int pack,int squad,bool drawhilight,UniqueID onlythrough=UID_NULL);
	void	PlotTargetRoute(CDC* pDC, int pack,int target,bool drawhilight,UniqueID onlythrough=UID_NULL);

	void PlotFrontLine(CDC* pDC);
	void PlotLine(CDC* pDC, UniqueID thiswp,UniqueID nextwp, BOOL japanwp=FALSE);
	void DrawIcons(CDC* pDC,CRect& bounds);
	void DrawTextInIcon(IconsUI	f,UniqueID	i);
	void PlotDebugInfo(CDC* pDC);
	void PlotAirfields(CDC* pDC);
	void PlotSupplyingRoutes(CDC* pDC);
	void DrawLine(CDC* pDC, int wx,int wz,int &px1, int &py1,int &px2,int &py2, 
		int scrollx,int scrolly, int red, int green, int blue, int width);
public:
	bool m_bridgesChecked;
	bool m_airstripsChecked;
	void UpdateBridges();
	void UpdateAirStrips();
	float m_zoom;
	float m_oldzoom;
	CPoint m_popupPoint;
	void Zoom(CPoint screenpoint,bool redrawscalebar=true);
	struct CSizeF
	{
		float cx,cy;
	}	m_size;
	CMapDlg		m_mapdlg;
	static const FileNum m_MapFiles[32][32];
	static const FileNum m_MapFiles32[16][16];
	static CThumbnail* m_thumbnail;
	virtual ~CMIGView();
#ifdef _DEBUG
	virtual void AssertValid() const;
	virtual void Dump(CDumpContext& dc) const;
#endif

protected:

public:
	afx_msg void OnZoomIn();
	afx_msg void OnZoomOut();
	afx_msg void OnZoom();
protected:
	afx_msg void OnContextMenu(CWnd*, CPoint point);
	afx_msg void OnVScroll(UINT nSBCode, UINT nPos, CScrollBar* pScrollBar);
	afx_msg void OnHScroll(UINT nSBCode, UINT nPos, CScrollBar* pScrollBar);
	afx_msg void OnSize(UINT nType, int cx, int cy);
	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnMouseMove(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	afx_msg void OnScrollHorzScrollbar(long nPos);
	afx_msg void OnScrollVertScrollbar(long nPos);
	afx_msg void OnMove(int x, int y);
	afx_msg BOOL OnMouseWheel(UINT nFlags, short zDelta, CPoint pt);
	afx_msg BOOL OnSetCursor(CWnd* pWnd, UINT nHitTest, UINT message);
	DECLARE_EVENTSINK_MAP()
	afx_msg void OnToolBarMenuGrid(UINT nID);

	#include  "RDIALMSG.H"
	DECLARE_MESSAGE_MAP()
};

#ifndef _DEBUG
inline CMIGDoc* CMIGView::GetDocument()
   { return (CMIGDoc*)m_pDocument; }
#endif
inline	RFullPanelDial*	GetFullPanel(CMIGView* view)
{	return	view->m_pfullpane;	}

#endif
