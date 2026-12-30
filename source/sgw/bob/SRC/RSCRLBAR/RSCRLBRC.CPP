/*
	 Battle of Britain
	 Copyright (C) 2000, 2001 Empire Interactive (Europe) Ltd,
	 677 High Road, North Finchley, London N12 0DA

	 Please see the document licence.doc for the full licence agreement

2. LICENCE
 2.1 	
 	Subject to the provisions of this Agreement we now grant to you the 
 	following rights in respect of the Source Code:
  2.1.1 
  	the non-exclusive right to Exploit  the Source Code and Executable 
  	Code on any medium; and 
  2.1.2 
  	the non-exclusive right to create and distribute Derivative Works.
 2.2 	
 	Subject to the provisions of this Agreement we now grant you the
	following rights in respect of the Object Code:
  2.2.1 
	the non-exclusive right to Exploit the Object Code on the same
	terms and conditions set out in clause 3, provided that any
	distribution is done so on the terms of this Agreement and is
	accompanied by the Source Code and Executable Code (as
	applicable).

3. GENERAL OBLIGATIONS
 3.1 
 	In consideration of the licence granted in clause 2.1 you now agree:
  3.1.1 
	that when you distribute the Source Code or Executable Code or
	any Derivative Works to Recipients you will also include the
	terms of this Agreement;
  3.1.2 
	that when you make the Source Code, Executable Code or any
	Derivative Works ("Materials") available to download, you will
	ensure that Recipients must accept the terms of this Agreement
	before being allowed to download such Materials;
  3.1.3 
	that by Exploiting the Source Code or Executable Code you may
	not impose any further restrictions on a Recipient's subsequent
	Exploitation of the Source Code or Executable Code other than
	those contained in the terms and conditions of this Agreement;
  3.1.4 
	not (and not to allow any third party) to profit or make any
	charge for the Source Code, or Executable Code, any
	Exploitation of the Source Code or Executable Code, or for any
	Derivative Works;
  3.1.5 
	not to place any restrictions on the operability of the Source 
	Code;
  3.1.6 
	to attach prominent notices to any Derivative Works stating
	that you have changed the Source Code or Executable Code and to
	include the details anddate of such change; and
  3.1.7 
  	not to Exploit the Source Code or Executable Code otherwise than
	as expressly permitted by  this Agreement.

questions about this file may be asked at bob@rowansoftware.com a
better place to ask is http://www.simhq.com/ or even :-
http://www.simhq.com/cgi-bin/boards/cgi-bin/forumdisplay.cgi?action=topics&forum=Battle+of+Britain&number=40&DaysPrune=20&LastLogin=
*/

#define F_COMMON
#define F_SOUNDS
#define F_BATTLE
#include "STDAFX.H"
#include "RSCRLBAR.H"
#include "RSCRLBRC.H"
#include "RSCRLBRP.H"
#include "MESSAGES.H"
#include "FILEMAN.H"
#include "UIICONS.H"
#ifdef _DEBUG
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif

#if defined(BOB_ONEDEF)
extern LARGE_INTEGER	drawtime,spptime;
#else
LARGE_INTEGER	drawtime,spptime;
#endif

BOOL CRScrlBarCtrl::m_bDrawing = FALSE;

IMPLEMENT_DYNCREATE(CRScrlBarCtrl, COleControl)

BEGIN_MESSAGE_MAP(CRScrlBarCtrl, COleControl)
	ON_WM_LBUTTONDOWN()
	ON_WM_LBUTTONDBLCLK()
	ON_WM_MOUSEMOVE()
	ON_WM_LBUTTONUP()
	ON_WM_SETCURSOR()
	ON_WM_TIMER()
	ON_OLEVERB(AFX_IDS_VERB_PROPERTIES, OnProperties)
END_MESSAGE_MAP()

BEGIN_DISPATCH_MAP(CRScrlBarCtrl, COleControl)
	DISP_PROPERTY_EX(CRScrlBarCtrl, "MinValue", GetMinValue, SetMinValue, VT_I4)
	DISP_PROPERTY_EX(CRScrlBarCtrl, "MaxValue", GetMaxValue, SetMaxValue, VT_I4)
	DISP_PROPERTY_EX(CRScrlBarCtrl, "StepSize", GetStepSize, SetStepSize, VT_I4)
	DISP_PROPERTY_EX(CRScrlBarCtrl, "HorzAlign", GetHorzAlign, SetHorzAlign, VT_BOOL)
	DISP_PROPERTY_EX(CRScrlBarCtrl, "parentPointer", GetParentPointer, SetParentPointer, VT_I4)
	DISP_PROPERTY_EX(CRScrlBarCtrl, "PageSize", GetPageSize, SetPageSize, VT_I4)
	DISP_PROPERTY_EX(CRScrlBarCtrl, "ScrollPos", GetScrollPos, SetScrollPos, VT_I4)
	DISP_PROPERTY_EX(CRScrlBarCtrl, "UseMessagesInsteadOfEvents", GetUseMessagesInsteadOfEvents, SetUseMessagesInsteadOfEvents, VT_BOOL)
	DISP_PROPERTY_EX(CRScrlBarCtrl, "FileNumOffset", GetFileNumOffset, SetFileNumOffset, VT_I4)
	DISP_FUNCTION(CRScrlBarCtrl, "Move", Move, VT_EMPTY, VTS_I4 VTS_I4 VTS_I4 VTS_I4)
END_DISPATCH_MAP()

BEGIN_EVENT_MAP(CRScrlBarCtrl, COleControl)
	EVENT_CUSTOM("Scroll", FireScroll, VTS_I4)
END_EVENT_MAP()

BEGIN_PROPPAGEIDS(CRScrlBarCtrl, 1)
	PROPPAGEID(CRScrlBarPropPage::guid)
END_PROPPAGEIDS(CRScrlBarCtrl)

IMPLEMENT_OLECREATE_EX(CRScrlBarCtrl, "RSCRLBAR.RScrlBarCtrl.1",
	0x505aee46, 0x6a66, 0x11d6, 0xa1, 0xf0, 0x44, 0x45, 0x53, 0x54, 0, 0)

IMPLEMENT_OLETYPELIB(CRScrlBarCtrl, _tlid, _wVerMajor, _wVerMinor)

const IID BASED_CODE IID_DRScrlBar =
		{ 0x505aee44, 0x6a66, 0x11d6, { 0xa1, 0xf0, 0x44, 0x45, 0x53, 0x54, 0, 0 } };
const IID BASED_CODE IID_DRScrlBarEvents =
		{ 0x505aee45, 0x6a66, 0x11d6, { 0xa1, 0xf0, 0x44, 0x45, 0x53, 0x54, 0, 0 } };

static const DWORD BASED_CODE _dwRScrlBarOleMisc =
	OLEMISC_ACTIVATEWHENVISIBLE |
	OLEMISC_SETCLIENTSITEFIRST |
	OLEMISC_INSIDEOUT |
	OLEMISC_CANTLINKINSIDE |
	OLEMISC_RECOMPOSEONRESIZE;

IMPLEMENT_OLECTLTYPE(CRScrlBarCtrl, IDS_RSCRLBAR, _dwRScrlBarOleMisc)

BOOL CRScrlBarCtrl::CRScrlBarCtrlFactory::UpdateRegistry(BOOL bRegister)
{

	if (bRegister)
		return AfxOleRegisterControlClass(
			AfxGetInstanceHandle(),
			m_clsid,
			m_lpszProgID,
			IDS_RSCRLBAR,
			IDB_RSCRLBAR,
			afxRegApartmentThreading,
			_dwRScrlBarOleMisc,
			_tlid,
			_wVerMajor,
			_wVerMinor);
	else
		return AfxOleUnregisterClass(m_clsid, m_lpszProgID);
}

static const TCHAR BASED_CODE _szLicFileName[] = _T("RScrlBar.lic");

static const WCHAR BASED_CODE _szLicString[] =
	L"Copyright (c) 1997 RowanSoftware";

BOOL CRScrlBarCtrl::CRScrlBarCtrlFactory::VerifyUserLicense()
{
	return TRUE;
}

BOOL CRScrlBarCtrl::CRScrlBarCtrlFactory::GetLicenseKey(DWORD dwReserved,
	BSTR FAR* pbstrKey)
{
	if (pbstrKey == NULL)
		return FALSE;

	*pbstrKey = SysAllocString(_szLicString);
	return (*pbstrKey != NULL);
}

CRScrlBarCtrl::CRScrlBarCtrl()
{
	InitializeIIDs(&IID_DRScrlBar, &IID_DRScrlBarEvents);
	m_lStepSize=15;
	m_lMaxValue=100;
	m_lMinValue=0;
	m_bHorzAlign=FALSE;
	m_iScrollPos=0;
	m_parenthWnd=NULL;
	m_pagesize=0;
	m_offset=-1;
	m_timerID=0;
	m_button=0;
	m_FileNumOffset=0;
	m_bUseMessagesInsteadOfEvents=FALSE;
}

CRScrlBarCtrl::~CRScrlBarCtrl()
{
}

#define SBWIDTH 16
#define PUCKEND 12
#define PUCKWIDTH 10
#define PUCKGAP 3

void CRScrlBarCtrl::OnDraw(
			CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid)
{
	CWnd* parent;
	if (m_bDrawing || !m_hWnd) return;
	m_bDrawing=TRUE;

	if (m_parenthWnd)
	{
		parent=FromHandle(m_parenthWnd);
	}
	else
	{
		parent=GetParent()->GetParent();
	}
	CDC* pOffScreenDC=(CDC*)parent->SendMessage(WM_GETOFFSCREENDC,NULL,NULL);
	if (pOffScreenDC==NULL)
		return;
	ASSERT(pOffScreenDC);
#if BOB_LINUX
	const bool bobDirect = !getenv("BOB_SCRLBAR_OFFSCREEN");
	if (bobDirect) { pdc->FillSolidRect(0, 0, rcBounds.right-rcBounds.left, rcBounds.bottom-rcBounds.top, RGB(0,0,0)); pOffScreenDC = pdc; }
#endif
	CBitmap bitmap;
	bitmap.CreateCompatibleBitmap(pdc,rcBounds.right,rcBounds.bottom);
	CBitmap* pOldBitmap;
#if BOB_LINUX
	if (!bobDirect)
#endif
	pOldBitmap=pOffScreenDC->SelectObject(&bitmap);
	if (m_bHorzAlign)
	{
		DrawTiledBitmap(FileNum(FIL_HORZ_SCROLLBAR+m_FileNumOffset),pOffScreenDC,SBWIDTH,0,rcBounds.right-rcBounds.left-SBWIDTH-SBWIDTH);
	}
	else
	{
		DrawTiledBitmap(FileNum(FIL_VERT_SCROLLBAR+m_FileNumOffset),pOffScreenDC,0,SBWIDTH,rcBounds.bottom-rcBounds.top-SBWIDTH-SBWIDTH);
	}
	if (m_bHorzAlign)
	{
		int divisor=m_pagesize+m_lMaxValue-m_lMinValue;
		int puckwidth=0;
		if (divisor>0)
			puckwidth=(m_pagesize*(rcBounds.right-rcBounds.left-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND))/divisor;
		int puckpos=(m_iScrollPos*(rcBounds.right-rcBounds.left-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND-puckwidth))/(m_lMaxValue-m_lMinValue);
		DrawTransparentBitmap(ICON_SCROLLPUCKL,pOffScreenDC,SBWIDTH+puckpos,PUCKGAP);
		DrawTransparentBitmap(ICON_SCROLLPUCKR,pOffScreenDC,SBWIDTH+PUCKEND+puckpos+puckwidth,PUCKGAP);
		DrawTiledBitmap(FileNum(FIL_PUCK_MIDDLE_HORZ+m_FileNumOffset),pOffScreenDC,SBWIDTH+PUCKEND+puckpos,PUCKGAP,puckwidth);
	}
	else
	{
		int divisor=m_pagesize+m_lMaxValue-m_lMinValue;
		int puckwidth=0;
		if (divisor>0)
			puckwidth=(m_pagesize*(rcBounds.bottom-rcBounds.top-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND))/divisor;
		int puckpos=(m_iScrollPos*(rcBounds.bottom-rcBounds.top-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND-puckwidth))/(m_lMaxValue-m_lMinValue);
		DrawTransparentBitmap(ICON_SCROLLPUCKU,pOffScreenDC,PUCKGAP,SBWIDTH+puckpos);
		DrawTransparentBitmap(ICON_SCROLLPUCKD,pOffScreenDC,PUCKGAP,SBWIDTH+PUCKEND+puckpos+puckwidth);
		DrawTiledBitmap(FileNum(FIL_PUCK_MIDDLE_VERT+m_FileNumOffset),pOffScreenDC,PUCKGAP,SBWIDTH+PUCKEND+puckpos,puckwidth);
	}

	FileNum filenum;
	if (m_button==1)
		filenum=FileNum(FIL_SCROLLBAR_BUTTON_DOWN+m_FileNumOffset);
	else
		filenum=FileNum(FIL_SCROLLBAR_BUTTON_UP+m_FileNumOffset);
	DrawBitmap(filenum,pOffScreenDC,0,0);
	if (m_button==2)
		filenum=FileNum(FIL_SCROLLBAR_BUTTON_DOWN+m_FileNumOffset);
	else
		filenum=FileNum(FIL_SCROLLBAR_BUTTON_UP+m_FileNumOffset);
	if (m_bHorzAlign)
		DrawBitmap(filenum,pOffScreenDC,rcBounds.right-SBWIDTH,0);
	else
		DrawBitmap(filenum,pOffScreenDC,0,rcBounds.bottom-SBWIDTH);
#if BOB_LINUX
	if (!bobDirect) {
#endif
	pdc->BitBlt(0,0,rcBounds.right-rcBounds.left,rcBounds.bottom-rcBounds.top,pOffScreenDC,
					0,0,SRCCOPY);
    pOffScreenDC->SelectObject(pOldBitmap);
#if BOB_LINUX
	}
#endif
	m_bDrawing=FALSE;
}

void CRScrlBarCtrl::DoPropExchange(CPropExchange* pPX)
{
	ExchangeVersion(pPX, MAKELONG(_wVerMinor, _wVerMajor));
	COleControl::DoPropExchange(pPX);
}

void CRScrlBarCtrl::OnResetState()
{
	COleControl::OnResetState();
}

void CRScrlBarCtrl::DrawBitmap(FileNum filenum,CDC* pdc,int x,int y)
{
	if (m_hWnd)
	{
		CWnd* parent;
		if (m_parenthWnd)
			parent=FromHandle(m_parenthWnd);
		else
			parent=GetParent()->GetParent();
		BYTE* pData;
		pData = (BYTE*)parent->SendMessage(WM_GETFILE,filenum,NULL);
#if BOB_LINUX
		if (getenv("BOB_TRACE_SCROLL")) { static int nt=0; if (nt++<12) fprintf(stderr,"[scroll] DrawBitmap file=%d at (%d,%d) parent=%p data=%s\n",(int)filenum,x,y,(void*)parent,(pData&&pData[0]=='B'&&pData[1]=='M')?"BM":"none"); }
#endif
		if (pData && pData[0]=='B' && pData[1]=='M')
		{
			BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
			BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
			pData+=pFile->bfOffBits;
			SetDIBitsToDevice(pdc->m_hDC,x,y,pInfo->bmiHeader.biWidth, pInfo->bmiHeader.biHeight,
				0,0,0,pInfo->bmiHeader.biHeight,pData,pInfo,DIB_RGB_COLORS);
		}
		parent->SendMessage(WM_RELEASELASTFILE,NULL,NULL);
	}
}

void CRScrlBarCtrl::DrawTiledBitmap(FileNum filenum,CDC* pdc,int x,int y,int length)
{
	if (m_hWnd)
	{
		CWnd* parent;
		if (m_parenthWnd)
			parent=FromHandle(m_parenthWnd);
		else
			parent=GetParent()->GetParent();
		BYTE* pData;
		pData = (BYTE*)parent->SendMessage(WM_GETFILE,filenum,NULL);
		if (pData && pData[0]=='B' && pData[1]=='M')
		{
			BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
			BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
			pData+=pFile->bfOffBits;
			int z,width;
			if (m_bHorzAlign)
			{
				for (z=x;z<x+length;z+=pInfo->bmiHeader.biWidth)
				{
					width=min(x+length-z,pInfo->bmiHeader.biWidth);
					SetDIBitsToDevice(pdc->m_hDC,z,y,width, pInfo->bmiHeader.biHeight,
						0,0,0,pInfo->bmiHeader.biHeight,pData,pInfo,DIB_RGB_COLORS);
				}
			}
			else
			{
				for (z=y;z<y+length;z+=pInfo->bmiHeader.biHeight)
				{
					width=min(y+length-z,pInfo->bmiHeader.biHeight);
					SetDIBitsToDevice(pdc->m_hDC,x,z, pInfo->bmiHeader.biWidth, width,
						0,0,0,pInfo->bmiHeader.biHeight,pData,pInfo,DIB_RGB_COLORS);
				}
			}
		}
		parent->SendMessage(WM_RELEASELASTFILE,NULL,NULL);
	}
}

void CRScrlBarCtrl::MergeDCs(CDC* sourceDC, CDC* destDC)
{
}


void CRScrlBarCtrl::DrawTransparentBitmap(int filenum,CDC * pDC, int x, int y)
{
	BYTE* pData;
	CWnd* parent;
	if (m_parenthWnd)
		parent=FromHandle(m_parenthWnd);
	else
		parent=GetParent()->GetParent();
	pData = (BYTE*)parent->SendMessage(WM_GETFILE,filenum,NULL);
	if (filenum>=ICON_PAGE_BASE)
	{
			IconDescUI* icon=(IconDescUI*)pData;
#if BOB_LINUX
			{ CPoint pt(x,y); icon->MaskIcon(pDC,pt); }
#else
			icon->MaskIcon(pDC,CPoint(x,y));
#endif
	}
	else
	if (pData && pData[0]=='B' && pData[1]=='M')
	{
		BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
		BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
		pData+=pFile->bfOffBits;
		BYTE* pData2=pData;
		BYTE code;
		int Width=pInfo->bmiHeader.biWidth;
		if (Width%4) Width+=4-Width%4;
		int Height=pInfo->bmiHeader.biHeight;
		int x2,y2;
		RGBQUAD color;
		for (y2=Height-1;y2>=0;y2--)
		{
			for (x2=0;x2<Width;x2++)
			{
				code=*pData2++;
				if (code!=254 && x2<pInfo->bmiHeader.biWidth)
				{
					color=pInfo->bmiColors[code];
					pDC->SetPixel(x+x2,y+y2,RGB(color.rgbRed,color.rgbGreen,color.rgbBlue));
				}
			}
		}
	}
	parent->SendMessage(WM_RELEASELASTFILE,NULL,NULL);
}


void CRScrlBarCtrl::OnLButtonDown(UINT nFlags, CPoint point) 
{
	m_button=0;
	SetCapture();
	m_point=point;
	CRect rect;
	GetClientRect(rect);
	m_offset=-1;
	if (m_timerID) 
	{
		KillTimer(m_timerID);
		m_timerID=0;
	}
	m_timerID=SetTimer(2374,100,NULL);
	if (m_bHorzAlign)
	{
	    if (point.x<SBWIDTH)
		{
			m_iScrollPos-=m_lStepSize;
			m_button=1;
		}
		else if (point.x>rect.right-SBWIDTH)
		{
			m_iScrollPos+=m_lStepSize;
			m_button=2;
		}
		else
		{
			int divisor=m_pagesize+m_lMaxValue-m_lMinValue;
			int puckwidth=0;
			if (divisor>0)
				puckwidth=(m_pagesize*(rect.right-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND))/divisor;
			int puckpos=(m_iScrollPos*(rect.right-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND-puckwidth))/(m_lMaxValue-m_lMinValue)+SBWIDTH;
			if (CRect(puckpos,0,puckpos+puckwidth+PUCKEND+PUCKEND,SBWIDTH).PtInRect(point))
			{
				m_offset=point.x-puckpos;
				if (m_timerID) 
				{
					KillTimer(m_timerID);
					m_timerID=0;
				}
			}
			else
			{
				if (point.x<puckpos)
				{
					m_iScrollPos-=m_pagesize;
				}
				else
				{
					m_iScrollPos+=m_pagesize;
				}
			}
		}
	}
	else
	{
	    if (point.y<SBWIDTH)
		{
			m_iScrollPos-=m_lStepSize;
			m_button=1;
		}
		else if (point.y>rect.bottom-SBWIDTH)
		{
			m_iScrollPos+=m_lStepSize;
			m_button=2;
		}
		else
		{
			int divisor=m_pagesize+m_lMaxValue-m_lMinValue;
			int puckwidth=0;
			if (divisor>0)
				puckwidth=(m_pagesize*(rect.bottom-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND))/divisor;
			int puckpos=(m_iScrollPos*(rect.bottom-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND-puckwidth))/(m_lMaxValue-m_lMinValue)+SBWIDTH;
			if (CRect(0,puckpos,SBWIDTH,puckpos+puckwidth+PUCKEND+PUCKEND).PtInRect(point))
			{
				m_offset=point.y-puckpos;
				if (m_timerID) 
				{
					KillTimer(m_timerID);
					m_timerID=0;
				}
			}
			else
			{
				if (point.y<puckpos)
				{
					m_iScrollPos-=m_pagesize;
				}
				else
				{
					m_iScrollPos+=m_pagesize;
				}
			}
		}
	}
	DoFireScroll();
	COleControl::OnLButtonDown(nFlags, point);
}

void CRScrlBarCtrl::OnMouseMove(UINT nFlags, CPoint point) 
{
	m_point=point;
	if (m_bDrawing) return;
	if (m_offset>=0)
	{
		CRect rect;
		GetClientRect(rect);
		if (m_bHorzAlign)
		{
			int divisor=m_pagesize+m_lMaxValue-m_lMinValue;
			int puckwidth=0;
			if (divisor>0)
				puckwidth=(m_pagesize*(rect.right-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND))/(divisor);
			m_iScrollPos=(point.x-m_offset-SBWIDTH)*(m_lMaxValue-m_lMinValue)/(rect.right-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND-puckwidth);
			DoFireScroll();
		}
		else
		{
			int divisor=m_pagesize+m_lMaxValue-m_lMinValue;
			int puckwidth=0;
			if (divisor>0)
				puckwidth=(m_pagesize*(rect.bottom-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND))/divisor;
			m_iScrollPos=(point.y-m_offset-SBWIDTH)*(m_lMaxValue-m_lMinValue)/(rect.bottom-SBWIDTH-SBWIDTH-PUCKEND-PUCKEND-puckwidth);
			DoFireScroll();
		}
	}
	COleControl::OnMouseMove(nFlags, point);
}

void CRScrlBarCtrl::OnLButtonUp(UINT nFlags, CPoint point) 
{
	m_offset=-1;
	if (m_timerID) 
	{
		KillTimer(m_timerID);
		m_timerID=0;
	}
	if (m_button)
	{
		m_button=0;
		InvalidateControl();
	}
	ReleaseCapture();
	COleControl::OnLButtonUp(nFlags, point);
}

void CRScrlBarCtrl::Move(long left, long top, long right, long bottom) 
{
	SetRectInContainer(CRect(left,top,right,bottom));
}

void CRScrlBarCtrl::OnLButtonDblClk(UINT nFlags, CPoint point) 
{
	this->OnLButtonDown(nFlags,point);
}

long CRScrlBarCtrl::GetMinValue() 
{
	return m_lMinValue;
}

void CRScrlBarCtrl::SetMinValue(long nNewValue) 
{
	m_lMinValue=nNewValue;
	SetModifiedFlag();
}

long CRScrlBarCtrl::GetMaxValue() 
{
	return m_lMaxValue;
}

void CRScrlBarCtrl::SetMaxValue(long nNewValue) 
{
	if (nNewValue<=0)
	{
		nNewValue=1;
		ASSERT(FALSE);
	}
	m_lMaxValue=nNewValue;
	SetModifiedFlag();
}

long CRScrlBarCtrl::GetStepSize() 
{
	return m_lStepSize;
}

void CRScrlBarCtrl::SetStepSize(long nNewValue) 
{
	m_lStepSize=nNewValue;
	SetModifiedFlag();
}

BOOL CRScrlBarCtrl::GetHorzAlign() 
{
	return m_bHorzAlign;
}

void CRScrlBarCtrl::SetHorzAlign(BOOL bNewValue) 
{
	m_bHorzAlign=bNewValue;
	InvalidateControl();
	SetModifiedFlag();
}

long CRScrlBarCtrl::GetParentPointer() 
{
	return (long)m_parenthWnd;
}

void CRScrlBarCtrl::SetParentPointer(long nNewValue) 
{

	m_parenthWnd=(HWND)nNewValue;
	SetModifiedFlag();
}

long CRScrlBarCtrl::GetPageSize() 
{
	return m_pagesize;
}

void CRScrlBarCtrl::SetPageSize(long nNewValue) 
{
	m_pagesize=nNewValue;
	InvalidateControl();
	SetModifiedFlag();
}

void CRScrlBarCtrl::DoFireScroll()
{
	if (m_iScrollPos>m_lMaxValue) m_iScrollPos=m_lMaxValue;
	if (m_iScrollPos<m_lMinValue) m_iScrollPos=m_lMinValue;
	if (m_bUseMessagesInsteadOfEvents && m_parenthWnd)
#if BOB_LINUX
		;
#else
		::SendMessage(m_parenthWnd,WM_ACTIVEXSCROLL,m_iScrollPos,m_bHorzAlign);
#endif
	else
		FireScroll(m_iScrollPos);
	RedrawWindow();
}

long CRScrlBarCtrl::GetScrollPos() 
{
	return m_iScrollPos;
}

void CRScrlBarCtrl::SetScrollPos(long nNewValue) 
{
	m_iScrollPos=nNewValue;
	InvalidateControl();
	SetModifiedFlag();
}

BOOL CRScrlBarCtrl::OnSetCursor(CWnd* pWnd, UINT nHitTest, UINT message) 
{
	::SetCursor(AfxGetApp()->LoadStandardCursor(IDC_ARROW));
	return TRUE;
}

void CRScrlBarCtrl::OnTimer(UINT nIDEvent) 
{
	if (nIDEvent && nIDEvent==m_timerID)
	{
		OnLButtonDown(NULL,m_point);
	}
	COleControl::OnTimer(nIDEvent);
}

BOOL CRScrlBarCtrl::GetUseMessagesInsteadOfEvents() 
{
	return m_bUseMessagesInsteadOfEvents;
}

void CRScrlBarCtrl::SetUseMessagesInsteadOfEvents(BOOL bNewValue) 
{
	m_bUseMessagesInsteadOfEvents=bNewValue;
	SetModifiedFlag();
}

long CRScrlBarCtrl::GetFileNumOffset() 
{
	return m_FileNumOffset;
}

void CRScrlBarCtrl::SetFileNumOffset(long nNewValue) 
{
	m_FileNumOffset=nNewValue;
	SetModifiedFlag();
}
