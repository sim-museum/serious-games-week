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

#define F_BATTLE

#include "DOSDEFS.H"
#include "STDAFX.H"
#include "RBUTTON.H"
#include "RBUTTONC.H"
#include "RBUTTONP.H"
#include "MESSAGES.H"
#include "../MFC/RESOURCE.H"
#include	"UIICONS.H"

#ifdef _DEBUG
#undef THIS_FILE
#ifndef THIS_FILE_DEFINED
static char THIS_FILE[] = __FILE__;
#endif
#endif

BOOL CRButtonCtrl::m_bDrawing = FALSE;
#define ICONWIDTH  26

IMPLEMENT_DYNCREATE(CRButtonCtrl, COleControl)
extern int GetResourceNumberFromID(const char* text);
extern BOOL ConvertResourceID(const char* text, char* output);
extern int GetFileNum(const char* text);
extern int GetShadow1XOffset(int fontheight);
extern int GetShadow1YOffset(int fontheight);
extern int GetShadow2XOffset(int fontheight);
extern int GetShadow2YOffset(int fontheight);

BEGIN_MESSAGE_MAP(CRButtonCtrl, COleControl)
	ON_WM_LBUTTONDOWN()
	ON_WM_LBUTTONUP()
	ON_WM_MOUSEMOVE()
	ON_WM_SETCURSOR()
	ON_WM_ERASEBKGND()
	ON_WM_CLOSE()
	ON_WM_TIMER()
	ON_WM_HELPINFO()
	ON_WM_KEYDOWN()
	ON_WM_CAPTURECHANGED()
	ON_OLEVERB(AFX_IDS_VERB_PROPERTIES, OnProperties)
END_MESSAGE_MAP()

BEGIN_DISPATCH_MAP(CRButtonCtrl, COleControl)
	DISP_PROPERTY_NOTIFY(CRButtonCtrl, "UpdateCaption", m_updateCaption, OnUpdateCaptionChanged, VT_BOOL)
	DISP_PROPERTY_EX(CRButtonCtrl, "MovesParent", GetMovesParent, SetMovesParent, VT_BOOL)
	DISP_PROPERTY_EX(CRButtonCtrl, "FontNum", GetFontNum, SetFontNum, VT_I4)
	DISP_PROPERTY_EX(CRButtonCtrl, "CloseButton", GetCloseButton, SetCloseButton, VT_BOOL)
	DISP_PROPERTY_EX(CRButtonCtrl, "TickButton", GetTickButton, SetTickButton, VT_BOOL)
	DISP_PROPERTY_EX(CRButtonCtrl, "ShowShadow", GetShowShadow, SetShowShadow, VT_BOOL)
	DISP_PROPERTY_EX(CRButtonCtrl, "ShadowColor", GetShadowColor, SetShadowColor, VT_COLOR)
	DISP_PROPERTY_EX(CRButtonCtrl, "String", GetString, SetString, VT_BSTR)
	DISP_PROPERTY_EX(CRButtonCtrl, "ResourceNumber", GetResourceNumber, SetResourceNumber, VT_I4)
	DISP_PROPERTY_EX(CRButtonCtrl, "NormalFileNum", GetNormalFileNum, SetNormalFileNum, VT_I4)
	DISP_PROPERTY_EX(CRButtonCtrl, "PressedFileNum", GetPressedFileNum, SetPressedFileNum, VT_I4)
	DISP_PROPERTY_EX(CRButtonCtrl, "NormalFileNumString", GetNormalFileNumString, SetNormalFileNumString, VT_BSTR)
	DISP_PROPERTY_EX(CRButtonCtrl, "PressedFileNumString", GetPressedFileNumString, SetPressedFileNumString, VT_BSTR)
	DISP_PROPERTY_EX(CRButtonCtrl, "Pressed", GetPressed, SetPressed, VT_BOOL)
	DISP_PROPERTY_EX(CRButtonCtrl, "Disabled", GetDisabled, SetDisabled, VT_BOOL)
	DISP_PROPERTY_EX(CRButtonCtrl, "HintStringID", GetHintStringID, SetHintStringID, VT_BSTR)
	DISP_PROPERTY_EX(CRButtonCtrl, "HintResourceNumber", GetHintResourceNumber, SetHintResourceNumber, VT_I4)
	DISP_PROPERTY_EX(CRButtonCtrl, "Transparency", GetTransparency, SetTransparency, VT_BOOL)
	DISP_PROPERTY_EX(CRButtonCtrl, "TransparentFileNum", GetTransparentBitMap, SetTransparentBitMap, VT_I4)
	DISP_PROPERTY_EX(CRButtonCtrl, "HelpButton", GetHelpButton, SetHelpButton, VT_BOOL)
	DISP_PROPERTY_EX(CRButtonCtrl, "HintString", GetHintString, SetHintString, VT_BSTR)
	DISP_STOCKPROP_FORECOLOR()
	DISP_STOCKPROP_CAPTION()
	DISP_STOCKPROP_BACKCOLOR()
END_DISPATCH_MAP()

BEGIN_EVENT_MAP(CRButtonCtrl, COleControl)
	EVENT_CUSTOM("Clicked", FireClicked, VTS_NONE)
	EVENT_CUSTOM("Cancel", FireCancel, VTS_NONE)
	EVENT_CUSTOM("OK", FireOK, VTS_NONE)
END_EVENT_MAP()

BEGIN_PROPPAGEIDS(CRButtonCtrl, 2)
	PROPPAGEID(CRButtonPropPage::guid)
    PROPPAGEID(CLSID_CColorPropPage)
END_PROPPAGEIDS(CRButtonCtrl)

IMPLEMENT_OLECREATE_EX(CRButtonCtrl, "RBUTTON.RButtonCtrl.1",
	0x78918646, 0xa917, 0x11d6, 0xa1, 0xf0, 0x44, 0x45, 0x53, 0x54, 0, 0)

IMPLEMENT_OLETYPELIB(CRButtonCtrl, _tlid, _wVerMajor, _wVerMinor)

const IID BASED_CODE IID_DRButton =
		{ 0x78918644, 0xa917, 0x11d6, { 0xa1, 0xf0, 0x44, 0x45, 0x53, 0x54, 0, 0 } };
const IID BASED_CODE IID_DRButtonEvents =
		{ 0x78918645, 0xa917, 0x11d6, { 0xa1, 0xf0, 0x44, 0x45, 0x53, 0x54, 0, 0 } };

static const DWORD BASED_CODE _dwRButtonOleMisc =
	OLEMISC_ACTIVATEWHENVISIBLE |
	OLEMISC_SETCLIENTSITEFIRST |
	OLEMISC_INSIDEOUT |
	OLEMISC_CANTLINKINSIDE |
	OLEMISC_RECOMPOSEONRESIZE;

IMPLEMENT_OLECTLTYPE(CRButtonCtrl, IDS_RBUTTON, _dwRButtonOleMisc)

BOOL CRButtonCtrl::CRButtonCtrlFactory::UpdateRegistry(BOOL bRegister)
{

	if (bRegister)
		return AfxOleRegisterControlClass(
			AfxGetInstanceHandle(),
			m_clsid,
			m_lpszProgID,
			IDS_RBUTTON,
			IDB_RBUTTON,
			afxRegApartmentThreading,
			_dwRButtonOleMisc,
			_tlid,
			_wVerMajor,
			_wVerMinor);
	else
		return AfxOleUnregisterClass(m_clsid, m_lpszProgID);
}

static const TCHAR BASED_CODE _szLicFileName[] = _T("RButton.lic");

static const WCHAR BASED_CODE _szLicString[] =
	L"Copyright (c) 1998 Rowan Software";

BOOL CRButtonCtrl::CRButtonCtrlFactory::VerifyUserLicense()
{
	return AfxVerifyLicFile(AfxGetInstanceHandle(), _szLicFileName,
		_szLicString);
}

BOOL CRButtonCtrl::CRButtonCtrlFactory::GetLicenseKey(DWORD dwReserved,
	BSTR FAR* pbstrKey)
{
	if (pbstrKey == NULL)
		return FALSE;

	*pbstrKey = SysAllocString(_szLicString);
	return (*pbstrKey != NULL);
}

CRButtonCtrl::CRButtonCtrl()
{
	InitializeIIDs(&IID_DRButton, &IID_DRButtonEvents);
	m_LButtonDown=FALSE;
	m_bInit=TRUE;
	m_bDisabled=FALSE;
	m_b[Pressed]=FALSE;
	m_b[ClosePressed]=FALSE;
	m_b[HelpPressed]=FALSE;
	m_b[TickPressed]=FALSE;
	m_TransparentInnerFileNum=NULL;
	m_BitMapWithTransparencies = FALSE;
	m_FirstSweep = TRUE;
	m_bHelpButton = TRUE;
	gotparentwnd=false;
	phintbox=NULL;
	m_nTimer=0;
}

void CRButtonCtrl::DoPropExchange(CPropExchange* pPX)
{
	m_ResourceNumber&=0x00ffffff;
	m_ResourceNumber+=m_alignment<<24;

	ExchangeVersion(pPX, MAKELONG(_wVerMinor, _wVerMajor));
	COleControl::DoPropExchange(pPX);
	PX_Bool(pPX, _T("MovesParent"), m_bMovesParent, FALSE);
	PX_Long(pPX, _T("FontNum"), m_FontNum, 0);
	PX_Bool(pPX, _T("CloseButton"), m_bCloseButton, FALSE);
	PX_Bool(pPX, _T("TickButton"), m_bTickButton, FALSE);
	PX_Bool(pPX, _T("ShowShadow"), m_bShowShadow, FALSE);
	PX_Color(pPX, _T("ShadowColor"), m_ShadowColor, FALSE);
	PX_String(pPX, _T("String"), m_string, _T(""));
	PX_Long(pPX, _T("ResourceNumber"), m_ResourceNumber, 0);
	PX_Long(pPX, _T("NormalFileNum"), m_NormalFileNum, 0);
	PX_Long(pPX, _T("PressedFileNum"), m_PressedFileNum, 7);
	PX_String(pPX, _T("NormalFileNumString"), m_NormalFileNumString, _T(""));
	PX_String(pPX, _T("PressedFileNumString"), m_PressedFileNumString, _T(""));
	if (pPX->GetVersion()&0x1)
	{
		PX_String(pPX, _T("HintString"), m_hintString, _T(""));
		PX_String(pPX, _T("HintStringID"), m_hintStringID, _T(""));
		PX_Long(pPX, _T("HintResourceNumber"), m_hintResourceNumber, 0);
	}
	else
	{


	}
	if (pPX->GetVersion()&0x2)
	{


	}
	else
	{

	}
	m_alignment=m_ResourceNumber>>24;
	m_ResourceNumber&=0x00ffffff;

	if (pPX->IsLoading())
	{
		if (GetBackColor()==0)
			SetBackColor(GetForeColor());
		if (m_bCloseButton || m_bTickButton)
			m_bHelpButton=TRUE;
		else
			m_bHelpButton=FALSE;
	}
	if (m_PressedFileNum==7)
		m_PressedFileNumString="";

}
void	CRButtonCtrl::GetParentWndInfo()
{
	if (!gotparentwnd)
	{
		gotparentwnd=true;
		if (m_hWnd)
		{
			CWnd* parent = GetParent();
			if (parent)
			{
				char workspace[100];
				workspace[0]=99;
				if (m_ResourceNumber && (m_ResourceNumber&0x00ffffff)!=IDS_NONE)
				{
					int strsize=parent->SendMessage(WM_GETSTRING,m_ResourceNumber,(LPARAM)workspace);
					m_string=workspace;
				}
				else
					m_string="";
				workspace[0]=99;
				if (!m_hintStringID.IsEmpty() && m_hintStringID [0]>' ' && m_hintResourceNumber && m_hintResourceNumber!=IDS_NONE)
				{
					int strsize=parent->SendMessage(WM_GETSTRING,m_hintResourceNumber,(LPARAM)workspace);
					m_hintString=workspace;
				}
				else
					m_hintString="";
			}
		}
	}
}

CRButtonCtrl::~CRButtonCtrl()
{
}

void CRButtonCtrl::OnDraw(
			CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid)
{
	if (m_bDrawing) 
		return;
	GetParentWndInfo();
	CDC* pOffScreenDC;
	CWnd* parent ;
	CBitmap* pOldBitmap=NULL;
	CBitmap bitmap;
	m_bDrawing=TRUE;

	if (m_hWnd)
		parent = GetParent();
	else
		parent = NULL ;

	if (m_bInit)
	{
		m_bInit=FALSE;
		if (m_bCloseButton) 
		{
			m_closeUpIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_BYEUP));
			m_closeDownIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_BYEDOWN));
		}
		if (m_bTickButton) 
		{
			m_tickUpIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_TICKUP));
			m_tickDownIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_TICKDOWN));
		}
		if (m_bHelpButton) 
		{
			m_helpUpIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_HELPUP));
			m_helpDownIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_HELPDOWN));
		}
	}
	long filenum=m_NormalFileNum;
#ifdef BOB_LINUX
	if (getenv("BOB_TRACE_BTNART")) {
		static long seen[64]; static int nseen = 0; int dup = 0;
		for (int i = 0; i < nseen; i++) if (seen[i] == (long)m_NormalFileNum) { dup = 1; break; }
		if (!dup && nseen < 64) { seen[nseen++] = (long)m_NormalFileNum;
			fprintf(stderr, "[btnart] button normalFileNum=0x%lx (%ld) close=%d tick=%d\n",
			        (unsigned long)m_NormalFileNum, (long)m_NormalFileNum,
			        (int)m_bCloseButton, (int)m_bTickButton);
			fflush(stderr); }
	}
#endif
	if (filenum==FIL_NULL)
	{
		m_BitMapWithTransparencies=TRUE;
	}
	if (filenum>=ICON_PAGE_1)
	{
		m_BitMapWithTransparencies=TRUE;
		if 	(m_b[Pressed])
			filenum+=ICON_SELECT_1;
		if (m_bDisabled)
			filenum+=ICON_SELECT_4;
		else if (m_LButtonDown)
			filenum+=ICON_SELECT_2;
	}
	else
	if (m_PressedFileNum<6 && m_PressedFileNum>0)
	{
		if (m_bDisabled && m_PressedFileNum>=4 && !m_b[Pressed])
			filenum=m_NormalFileNum+3;
		else if (m_bDisabled && m_PressedFileNum>=5 && m_b[Pressed])
			filenum=m_NormalFileNum+4;
		else if (m_bDisabled && m_PressedFileNum==4)
			filenum=m_NormalFileNum+3;
		else if (m_LButtonDown && m_PressedFileNum>=2)
			filenum=m_NormalFileNum+1;
		else if (m_b[Pressed] && m_PressedFileNum>=3)
			filenum=m_NormalFileNum+2;
	}
	else if (m_PressedFileNum && m_LButtonDown)
		filenum=m_PressedFileNum;
	int	drawniconwidth=0;
	if (m_hWnd && (m_BitMapWithTransparencies || m_TransparentInnerFileNum))
	{
		if(m_FirstSweep != TRUE)
		{
			pOffScreenDC = (CDC*)parent->SendMessage(WM_GETOFFSCREENDC,NULL,NULL);
			bitmap.CreateCompatibleBitmap(pdc,rcBounds.right,rcBounds.bottom);
			pOldBitmap=pOffScreenDC->SelectObject(&bitmap);
		}
		else
		{
			pOffScreenDC = pdc;
		}

		FileNum artnum=FIL_NULL;
		if (m_hWnd)
		{
			long offsetx, offsety ;
			long offsets;
			CRect parentrect;
			CRect rect ;
			
			offsets=parent->SendMessage(WM_GETXYOFFSET,NULL,NULL);
			if(m_FirstSweep != TRUE)
				artnum = (FileNum)parent->SendMessage(WM_GETARTWORK,NULL,NULL);

			GetWindowRect(rect);
			parent->GetWindowRect(parentrect);
			offsetx=short(offsets & 0x0000FFFF)+parentrect.left-rect.left;
			offsety=short((offsets & 0xFFFF0000)>>16)+parentrect.top-rect.top;
			BYTE* pData;
			if (artnum)
			{
				pData = (BYTE*)parent->SendMessage(WM_GETFILE,artnum,NULL);
				if (pData && pData[0]=='B' && pData[1]=='M')
				{
					BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
					BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
					pData+=pFile->bfOffBits;
					VERIFY(SetDIBitsToDevice(pOffScreenDC->m_hDC,offsetx,offsety,pInfo->bmiHeader.biWidth, pInfo->bmiHeader.biHeight,
						0,0,0,pInfo->bmiHeader.biHeight,pData,pInfo,DIB_RGB_COLORS));
				}
				parent->SendMessage(WM_RELEASELASTFILE,NULL,NULL);
			}
		}
		drawniconwidth=DrawBitmapWithTransparencies((FileNum)filenum,pOffScreenDC);
	}
	else
	{
		pOffScreenDC = pdc ;
		DrawBitmap((FileNum)filenum,pOffScreenDC);
	}
    CRect rc = rcBounds;
    CFont* pOldFont;
    TEXTMETRIC tm;
    const CString& strCaption = m_string;

    pOffScreenDC->SetBkMode(TRANSPARENT);

	if (m_hWnd)
		pOldFont = pOffScreenDC->SelectObject((CFont*)parent->SendMessage(WM_GETGLOBALFONT,m_FontNum,NULL));
	else
		pOldFont = pOffScreenDC->GetCurrentFont();
    pOffScreenDC->GetTextMetrics(&tm);
	int offset=0;
	if (m_bCloseButton)
	{
		if (m_b[ClosePressed]) 
			pOffScreenDC->DrawIcon(rc.right-ICONWIDTH,rc.top+(rc.Height()/2)-16,m_closeDownIcon);
		else
			pOffScreenDC->DrawIcon(rc.right-ICONWIDTH,rc.top+(rc.Height()/2)-16,m_closeUpIcon);
		offset=ICONWIDTH;
	}
	if (m_bTickButton)
	{
		if (m_b[TickPressed])
			pOffScreenDC->DrawIcon(rc.right-ICONWIDTH-offset,rc.top+(rc.Height()/2)-16,m_tickDownIcon);
		else
			pOffScreenDC->DrawIcon(rc.right-ICONWIDTH-offset,rc.top+(rc.Height()/2)-16,m_tickUpIcon);
		offset+=ICONWIDTH;
	}
	if (m_bHelpButton)
	{
		if (m_b[HelpPressed])
			pOffScreenDC->DrawIcon(rc.right-ICONWIDTH-offset,rc.top+(rc.Height()/2)-16,m_helpDownIcon);
		else
			pOffScreenDC->DrawIcon(rc.right-ICONWIDTH-offset,rc.top+(rc.Height()/2)-16,m_helpUpIcon);
		offset+=ICONWIDTH;
	}
	int newheight=tm.tmHeight;

	if (m_bMovesParent)
	{
		newheight+=4;
	}

	CRect clipbox=rc;
	BOOL bClipped=FALSE;
	pOffScreenDC->SetTextAlign(TA_LEFT | TA_TOP);
	int width=pOffScreenDC->GetTextExtent(strCaption).cx;
	int xoffset=(rc.Width()/2)-(width/2);
	if (m_alignment==1)
		xoffset=3;
	else if (m_alignment==2)
		xoffset=(rc.Width())-(width+3);
	else if (m_alignment==3)
	{
		xoffset=drawniconwidth+3;
		width-=xoffset;
	}
	if (strCaption!="" && rc.Width()<width+5 && m_hintString=="")
		m_hintString=strCaption;
	int yoffset=rc.top + (rc.bottom/2)-(newheight/2);
	int fullstopswidth=pOffScreenDC->GetTextExtent("...").cx;
	if (m_bCloseButton || m_bTickButton)
	{
		if (width && width>rc.Width()-offset-32)
		{
			bClipped=TRUE;
			clipbox=CRect(rc.left,rc.top,rc.right-offset-fullstopswidth,rc.bottom);
		}
		if (xoffset<32 || xoffset+width>rc.Width()-offset-32) 
			xoffset=32;
	}

	if (m_bShowShadow)
	{
	    pOffScreenDC->SetTextColor(TranslateColor(GetShadowColor()));
		int shadowx=GetShadow2XOffset(tm.tmHeight);
		int shadowy=GetShadow2YOffset(tm.tmHeight);
		newheight+=shadowy;
	    pOffScreenDC->ExtTextOut(xoffset+shadowx, yoffset+shadowy,
			ETO_CLIPPED, clipbox, strCaption, strCaption.GetLength(), NULL);
		if (bClipped) 
			pOffScreenDC->TextOut(rc.right-offset-fullstopswidth+shadowx,yoffset+shadowy,"...");
		shadowx=GetShadow1XOffset(tm.tmHeight);
		shadowy=GetShadow1YOffset(tm.tmHeight);
	    pOffScreenDC->ExtTextOut(xoffset+shadowx,yoffset+shadowy,
			ETO_CLIPPED, clipbox, strCaption, strCaption.GetLength(), NULL);
		if (bClipped) 
			pOffScreenDC->TextOut(rc.right-offset-fullstopswidth+shadowx,yoffset+shadowy,"...");
	}
	if (m_b[Pressed]) 
	    pOffScreenDC->SetTextColor(TranslateColor(GetBackColor()));
	else
		pOffScreenDC->SetTextColor(TranslateColor(GetForeColor()));
    pOffScreenDC->ExtTextOut(xoffset, yoffset,
		ETO_CLIPPED, clipbox, strCaption, strCaption.GetLength(), NULL);
	if (bClipped) 
		pOffScreenDC->TextOut(rc.right-offset-fullstopswidth,yoffset,"...");
	pOffScreenDC->SelectObject(pOldFont);
	if (m_hWnd && (m_BitMapWithTransparencies || m_TransparentInnerFileNum)
		&& m_FirstSweep != TRUE)
	{
		pdc->BitBlt(0,0,rcBounds.right-rcBounds.left,rcBounds.bottom-rcBounds.top,pOffScreenDC,
						0,0,SRCCOPY);
		if (pOldBitmap)
			pOffScreenDC->SelectObject(pOldBitmap);
	}    
	m_FirstSweep = FALSE;    
	m_bDrawing=FALSE;
}

void CRButtonCtrl::OnResetState()
{
	COleControl::OnResetState();
}

CRButtonCtrl::ButtonPos	CRButtonCtrl::GetPressMouseOver(CPoint point)
{
	CRect clientrect;
	GetClientRect(clientrect);
	if (	point.x<clientrect.left
		||	point.x>clientrect.right
		||	point.y<clientrect.top
		||	point.y>clientrect.bottom
		)
		return	NotPressed;

	if (point.x>clientrect.right-ICONWIDTH)
	{
		if (m_bCloseButton) 
		{
			return 	ClosePressed;
		}
		else if (m_bTickButton) 
		{
			return	TickPressed;
		}
		else if (m_bHelpButton) 
		{
			return HelpPressed;
		}
	}
	else if (point.x>clientrect.right-ICONWIDTH*2)
	{
		if (m_bTickButton && m_bCloseButton)
		{
			return	TickPressed;
		}
		if (m_bHelpButton && (m_bCloseButton || m_bTickButton))
		{
			return HelpPressed;
		}
	}
	else if (point.x>clientrect.right-ICONWIDTH*3) 
	{
		if (m_bHelpButton && m_bTickButton && m_bCloseButton)
		{
			return HelpPressed;
		}
	}
	return Pressed;

}

void CRButtonCtrl::OnLButtonDown(UINT nFlags, CPoint point) 
{
	COleControl::OnLButtonDown(nFlags, point);
	m_point=point;
	GetParentWndInfo();
	if (m_bDisabled) return;
	m_LButtonDown=TRUE;
	InvalidateControl();
	ButtonPos buttonpresspos=GetPressMouseOver(point);
	m_b[ClosePressed]=FALSE;
	m_b[TickPressed]=FALSE;
	m_b[HelpPressed]=FALSE;
	m_buttonpos=buttonpresspos;
	CRect clientrect;
	GetClientRect(clientrect);
	SetCapture();
	if (buttonpresspos!=Pressed && buttonpresspos!=NotPressed)
	{
		m_b[buttonpresspos]=TRUE;
		return;
	}

	if (m_bMovesParent && buttonpresspos==Pressed)
	{
		CRect rect;
		GetWindowRect(rect);
		CRect parentrect;
		GetParent()->GetClientRect(parentrect);
		GetParent()->ClientToScreen(parentrect);
		point+=rect.TopLeft()-parentrect.TopLeft();
		LPARAM lparam;
		lparam = point.x+(point.y<<16);
		ReleaseCapture();
		GetParent()->SendMessage(WM_LBUTTONDOWN,nFlags,lparam);
		m_LButtonDown=FALSE;
		return;
	}
}

void CRButtonCtrl::OnLButtonUp(UINT nFlags, CPoint point) 
{
	COleControl::OnLButtonUp(nFlags, point);
	ReleaseCapture();
	InvalidateControl();
	if (phintbox)
	{
		phintbox=(CDialog*)GetParent()->SendMessage(WM_GETHINTBOX,NULL,NULL);
		if (phintbox) phintbox->ShowWindow(SW_HIDE);
		phintbox=NULL;
	}
	CRect clientrect;
	GetClientRect(clientrect);

	if (m_LButtonDown && m_buttonpos!=NotPressed && m_buttonpos==GetPressMouseOver(point))
	{

		m_b[Pressed]=!m_b[Pressed];
		FileNum reqsfx=FIL_SFX_OFFICE_BUTTON1;
		if (m_b[ClosePressed])
			reqsfx=FIL_SFX_OFFICE_BOOKCLOSE1;
		else if (m_b[TickPressed])
			reqsfx=FIL_SFX_OFFICE_DRAWER1;
		else if (m_b[HelpPressed])
			reqsfx=FIL_SFX_OFFICE_BOOKCLOSE3;
		else if (m_bMovesParent)
			reqsfx=FIL_NULL;
		else if (m_NormalFileNum==ICON_TICKBOX1)
			reqsfx=FIL_SFX_OFFICE_TICK;
		else
			if (m_bDisabled)
			{
				if (clientrect.Width()<30)		
					reqsfx=FIL_SFX_OFFICE_BUTTON1;
				else if (clientrect.Height()>30)
					reqsfx=FIL_SFX_OFFICE_BUTTON3;
				else 
					reqsfx=FIL_SFX_OFFICE_BUTTON2;
			}
			else
			{
				if (clientrect.Width()<30)		
					reqsfx=FIL_SFX_OFFICE_BUTTON1;
				else if (clientrect.Height()>30)
					reqsfx=FIL_SFX_OFFICE_BUTTON3;
				else 
					reqsfx=FIL_SFX_OFFICE_BUTTON2;
			}

		if (reqsfx)
			GetParent()->SendMessage(WM_PLAYSOUND,reqsfx,NULL);
	
		if (m_bDisabled) 
			return;

		if (m_b[ClosePressed]) 
		{
			FireCancel();
		}
		else
		if (m_b[TickPressed]) 
		{
			FireOK();
		}
		else
		if (m_b[HelpPressed]) 
		{
			CWnd* oldfocus;
			oldfocus=GetParent()->SetFocus();
			GetParent()->SendMessage(WM_COMMAND,ID_HELP);
			oldfocus->SetFocus();
		}
		else
			FireClicked();
	}
	m_LButtonDown=FALSE;
	m_b[ClosePressed]=FALSE;
	m_b[TickPressed]=FALSE;
	m_b[HelpPressed]=FALSE;
	m_buttonpos=NotPressed;
}

BOOL CRButtonCtrl::GetMovesParent() 
{
	return m_bMovesParent;
}

void CRButtonCtrl::SetMovesParent(BOOL bNewValue) 
{
	m_bMovesParent=bNewValue;
	SetModifiedFlag();
}

void  CRButtonCtrl::DisplayHint()
{
	SetCapture();
	if (!phintbox)
	{
		phintbox=(CDialog*)GetParent()->SendMessage(WM_GETHINTBOX,NULL,NULL);
		if (phintbox) {
		CString realhint=" "+m_hintString+" ";
		phintbox->SetWindowText(realhint);
		CDC* pDC=phintbox->GetDC();
		CSize textsize=pDC->GetTextExtent(realhint);
		CRect rect;
		GetWindowRect(rect);
		CRect deskrect;
		GetDesktopWindow()->GetWindowRect(deskrect);
		CPoint hinttopleft=CPoint(rect.left,rect.bottom+5);
		if (hinttopleft.x+textsize.cx>deskrect.right) 
			hinttopleft.x=rect.right-textsize.cx-3;
		if (hinttopleft.y+textsize.cy>deskrect.bottom) 
			hinttopleft.y=rect.top-8-textsize.cy;
		phintbox->MoveWindow(hinttopleft.x,hinttopleft.y,textsize.cx+2,textsize.cy+2);
		phintbox->ShowWindow(SW_SHOW);
		phintbox->ReleaseDC(pDC);
		}
	}
}

void CRButtonCtrl::OnMouseMove(UINT nFlags, CPoint point) 
{
	GetParentWndInfo();
	
	if (m_hintString!="")
	{
		CRect rect;
		GetClientRect(rect);
		if (rect.PtInRect(point))
		{  
			bool fasthint=true;
			if (m_string!="")
			{
				if (m_string!=m_hintString)
					fasthint=false;
			}
			else
			{
				CRect rect ;
				GetWindowRect(rect);
				if (rect.Width()<=20 && rect.Height()<=20)
					fasthint=false;

			}

			if (!phintbox && !fasthint)
			{
				if (m_nTimer) KillTimer(m_nTimer);
				m_nTimer=SetTimer(12345,500,NULL);
			}
			else
				DisplayHint();
		}
		else
		{
			ReleaseCapture();
			phintbox=(CDialog*)GetParent()->SendMessage(WM_GETHINTBOX,NULL,NULL);
			if (phintbox) phintbox->ShowWindow(SW_HIDE);
			if (m_LButtonDown)
			{
				m_LButtonDown=false;
				InvalidateControl();
			}
			phintbox=NULL;
		}
	}
	else
		if (m_LButtonDown)
		{
			ButtonPos buttonpresspos=GetPressMouseOver(point);
			if (buttonpresspos!=NotPressed && m_buttonpos!=GetPressMouseOver(point))
			{
				buttonpresspos=NotPressed;
				m_LButtonDown=false;
			}


		}
	COleControl::OnMouseMove(nFlags, point);
}

BOOL CRButtonCtrl::OnSetCursor(CWnd* pWnd, UINT nHitTest, UINT message) 
{
	::SetCursor(AfxGetApp()->LoadStandardCursor(IDC_ARROW));
	return TRUE;
}

BOOL CRButtonCtrl::OnEraseBkgnd(CDC* pDC) 
{	
	return TRUE;
}

long CRButtonCtrl::GetFontNum() 
{
	if (m_FontNum<0)
		return -m_FontNum;
	else
		return m_FontNum;
}

void CRButtonCtrl::SetFontNum(long nNewValue) 
{
	m_FontNum=nNewValue;
	InvalidateControl();
	SetModifiedFlag();
}
void CRButtonCtrl::SetShowShadow(BOOL bNewValue) 
{
	m_bShowShadow=bNewValue;
	InvalidateControl();
	SetModifiedFlag();
}

OLE_COLOR CRButtonCtrl::GetShadowColor() 
{
	return m_ShadowColor;
}

void CRButtonCtrl::SetShadowColor(OLE_COLOR nNewValue) 
{
	m_ShadowColor=nNewValue;
	InvalidateControl();
	SetModifiedFlag();
}

void CRButtonCtrl::OnTextChanged() 
{
	InvalidateControl();
	SetModifiedFlag();	
	COleControl::OnTextChanged();
}

BOOL CRButtonCtrl::GetCloseButton() 
{
	return m_bCloseButton;
}

void CRButtonCtrl::SetCloseButton(BOOL bNewValue) 
{
	m_bCloseButton=bNewValue;
	if (m_bCloseButton) 
	{
		m_closeUpIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_BYEUP));
		m_closeDownIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_BYEDOWN));
	}
	InvalidateControl();
	SetModifiedFlag();
}

BOOL CRButtonCtrl::GetTickButton() 
{
	return m_bTickButton;
}

void CRButtonCtrl::SetTickButton(BOOL bNewValue) 
{
	m_bTickButton=bNewValue;
	if (m_bTickButton) 
	{
		m_tickUpIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_TICKUP));
		m_tickDownIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_TICKDOWN));
	}
	InvalidateControl();
	SetModifiedFlag();
}

BOOL CRButtonCtrl::GetHelpButton() 
{
	return m_bHelpButton;
}

void CRButtonCtrl::SetHelpButton(BOOL bNewValue) 
{
	m_bHelpButton=bNewValue;
	if (m_bHelpButton) 
	{
		m_helpUpIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_HELPUP));
		m_helpDownIcon=LoadIcon(AfxGetInstanceHandle(),MAKEINTRESOURCE(IDI_HELPDOWN));
	}
	InvalidateControl();
	SetModifiedFlag();
}

BOOL CRButtonCtrl::GetShowShadow() 
{
	return m_bShowShadow;
}


BSTR CRButtonCtrl::GetString() 
{
	GetParentWndInfo();
	return m_string.AllocSysString();
}

void CRButtonCtrl::SetString(LPCTSTR lpszNewValue) 
{
	if (m_string==m_hintString)
		m_hintString="";
	GetParentWndInfo();
	m_string=lpszNewValue;
	InvalidateControl();
	SetModifiedFlag();
}


long CRButtonCtrl::GetResourceNumber() 
{
	return m_ResourceNumber&0x00ffffff;
}

void CRButtonCtrl::SetResourceNumber(long nNewValue) 
{
	m_ResourceNumber=nNewValue;
	SetModifiedFlag();
}

long CRButtonCtrl::GetNormalFileNum() 
{
	if (m_hWnd)
		return m_NormalFileNum;
	else
		return m_NormalFileNum&0xffff;
}

void CRButtonCtrl::SetNormalFileNum(long nNewValue) 
{
	if (m_hWnd)
		m_NormalFileNum=nNewValue;
	else
	{
		if (nNewValue!=-1)
			if (m_PressedFileNum==7)
				m_NormalFileNum=nNewValue+0x10000;
			else
				m_NormalFileNum=nNewValue;
	}
	InvalidateControl();
	SetModifiedFlag();
}

long CRButtonCtrl::GetPressedFileNum() 
{
	return m_PressedFileNum;
}

void CRButtonCtrl::SetPressedFileNum(long nNewValue) 
{
	m_PressedFileNum=nNewValue;
	m_PressedFileNumString="";
	InvalidateControl();
	SetModifiedFlag();
}

BSTR CRButtonCtrl::GetNormalFileNumString() 
{
	return m_NormalFileNumString.AllocSysString();
}

void CRButtonCtrl::SetNormalFileNumString(LPCTSTR lpszNewValue) 
{
	m_NormalFileNumString=lpszNewValue;
	m_NormalFileNum=GetFileNum(m_NormalFileNumString);
	InvalidateControl();
	SetModifiedFlag();
}

BSTR CRButtonCtrl::GetPressedFileNumString() 
{
	return m_PressedFileNumString.AllocSysString();
}

void CRButtonCtrl::SetPressedFileNumString(LPCTSTR lpszNewValue) 
{
	m_PressedFileNumString=lpszNewValue;
	m_PressedFileNum=GetFileNum(m_PressedFileNumString);
	if (atoi(m_PressedFileNumString)<6) m_PressedFileNum=atoi(m_PressedFileNumString);
	InvalidateControl();
	SetModifiedFlag();
}

void CRButtonCtrl::OnUpdateCaptionChanged() 
{

	GetParentWndInfo();
	if (InternalGetText().IsEmpty())
	{
		SetString("");
	}
	else
	{
		m_ResourceNumber=GetResourceNumberFromID(InternalGetText());
		if (m_ResourceNumber==-1)
		{
			SetString("Invalid ID!");
		}
		else
		{
			char output[100];
			if (!ConvertResourceID(InternalGetText(),output))
			{
				SetString("Invalid ID!");
			}
			else SetString(output);
		}
	

	}
	if (m_hintStringID.IsEmpty())
	{
		SetHintString("");
	}
	else
	{
		m_hintResourceNumber=GetResourceNumberFromID(m_hintStringID);
		if (m_hintResourceNumber==-1)
		{
			SetHintString("Invalid ID!");
		}
		else
		{
			char output[100];
			if (!ConvertResourceID(m_hintStringID,output))
			{
				SetHintString("Invalid ID!");
			}
			else SetHintString(output);
		}
	}
	if (m_PressedFileNumString!="" || m_PressedFileNum!=7)
	{
		SetNormalFileNumString(m_NormalFileNumString);
		SetPressedFileNumString(m_PressedFileNumString);
	}
	InvalidateControl();
	SetModifiedFlag();
}

BOOL CRButtonCtrl::GetPressed() 
{
	if (!m_hWnd)
		return	m_alignment&1;
	else
		return m_b[Pressed];
}

void CRButtonCtrl::SetPressed(BOOL bNewValue) 
{
	if (!m_hWnd)
	{
		if (bNewValue)
			m_alignment|=1;
		else
			m_alignment&=~1;
	}
	else
	{
		m_b[Pressed]=bNewValue;
	}
	InvalidateControl();
	SetModifiedFlag();
}

BOOL CRButtonCtrl::GetDisabled() 
{
	if (!m_hWnd)
		return	(m_alignment&2)>>1;
	else
		return m_bDisabled;
}

void CRButtonCtrl::SetDisabled(BOOL bNewValue) 
{
	if (!m_hWnd)
	{
		if (bNewValue)
			m_alignment|=2;
		else
			m_alignment&=~2;
	}
	else
		m_bDisabled=bNewValue;
	InvalidateControl();
	SetModifiedFlag();
}

void CRButtonCtrl::DrawBitmap(FileNum filenum,CDC* pdc)
{
	if (filenum)
		if (m_hWnd)
		{
			BYTE* pData;
			pData = (BYTE*)GetParent()->SendMessage(WM_GETFILE,filenum,NULL);
			if (pData && pData[0]=='B' && pData[1]=='M')
			{
				BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
				BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
				pData+=pFile->bfOffBits;
				SetDIBitsToDevice(pdc->m_hDC,0,0,pInfo->bmiHeader.biWidth, pInfo->bmiHeader.biHeight,
					0,0 ,0,pInfo->bmiHeader.biHeight,pData,pInfo,DIB_RGB_COLORS);
			}
			GetParent()->SendMessage(WM_RELEASELASTFILE,NULL,NULL);
		}
}

BSTR CRButtonCtrl::GetHintString() 
{
	GetParentWndInfo();
	return m_hintString.AllocSysString();
}

void CRButtonCtrl::SetHintString(LPCTSTR lpszNewValue) 
{
	GetParentWndInfo();
	m_hintString=lpszNewValue;
	SetModifiedFlag();
}

BSTR CRButtonCtrl::GetHintStringID() 
{
	GetParentWndInfo();
	return m_hintStringID.AllocSysString();
}

void CRButtonCtrl::SetHintStringID(LPCTSTR lpszNewValue) 
{
	GetParentWndInfo();
	m_hintStringID=lpszNewValue;
	m_hintResourceNumber=GetResourceNumberFromID(m_hintStringID);
	if (m_hintResourceNumber==-1)
	{
		SetHintString("Invalid ID!");
	}
	else
	{
		char output[100];
		if (!ConvertResourceID(m_hintStringID,output))
		{
			SetHintString("Invalid ID!");
		}
		else SetHintString(output);
	}
	SetModifiedFlag();
}

long CRButtonCtrl::GetHintResourceNumber() 
{
	GetParentWndInfo();
	return m_hintResourceNumber;
}

void CRButtonCtrl::SetHintResourceNumber(long nNewValue) 
{
	GetParentWndInfo();
	m_hintResourceNumber=nNewValue;
	SetModifiedFlag();
}

#if !defined(BOB_ONEDEF)
CPoint	IconDescUI::WH()  const
{
	return CPoint(iconplace->W*IconPlace::PIXELSPERUNIT,iconplace->H*IconPlace::PIXELSPERUNIT);
}
#endif

int CRButtonCtrl::DrawBitmapWithTransparencies(FileNum filenum,CDC* pDC)
{	
	int	rv=0;
	if (m_hWnd && filenum)
	{
		BYTE* pData;
		CWnd* parent;
		parent=GetParent();
		pData = (BYTE*)parent->SendMessage(WM_GETFILE,filenum,NULL);
		if (filenum>=0x10000)
		{
			IconDescUI* icondesc=(IconDescUI*)pData;
			CPoint _mip00(0,0);
			icondesc->MaskIcon(pDC,_mip00);
			rv= icondesc->WH().x;
		}
		else
		if (pData && pData[0]=='B' && pData[1]=='M')
		{
			BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
			BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
			pData+=pFile->bfOffBits;
			BYTE* pData2=pData;
			BYTE code;
			CRect rect;
			GetClientRect(rect);
		
			int x=rect.left ; 
			int y=rect.top ;
			int Width=pInfo->bmiHeader.biWidth;
			if (Width%4) Width+=4-Width%4;
			int Height=pInfo->bmiHeader.biHeight;
			int x2,y2;
			RGBQUAD color;
			for (y2=Height-1;y2>=0;y2--)
			{
				for ( x2=0 ; x2<Width ; x2++)
				{
					code=*pData2++;
					if (code!=254 && x2<pInfo->bmiHeader.biWidth)
					{
						color=pInfo->bmiColors[code] ;
						pDC->SetPixel(x+x2,y+y2,RGB(color.rgbRed,color.rgbGreen,color.rgbBlue));
					}
				}
			}
			rv=Width;

		}
		parent->SendMessage(WM_RELEASELASTFILE,NULL,NULL);
	}
	return rv;
}


BOOL CRButtonCtrl::GetTransparency() 
{
	return m_BitMapWithTransparencies ;
}

void CRButtonCtrl::SetTransparency(BOOL bNewValue) 
{
	m_BitMapWithTransparencies = bNewValue ;
	SetModifiedFlag();
}

long CRButtonCtrl::GetTransparentBitMap() 
{
	return m_TransparentInnerFileNum;
}

void CRButtonCtrl::SetTransparentBitMap(long nNewValue) 
{
	m_TransparentInnerFileNum=nNewValue;
	InvalidateControl();
	SetModifiedFlag();
}

void CRButtonCtrl::OnClose() 
{
	if (m_hintString!="" && phintbox)
	{
		phintbox=(CDialog*)GetParent()->SendMessage(WM_GETHINTBOX,NULL,NULL);
		ReleaseCapture();
		if (phintbox) phintbox->ShowWindow(SW_HIDE);
		phintbox=NULL;
	}	
	if (m_nTimer) KillTimer(m_nTimer);
	m_nTimer=0;
	CWnd::OnClose();
}

void CRButtonCtrl::OnTimer(UINT nIDEvent) 
{
	KillTimer(m_nTimer);
	m_nTimer=0;
	DisplayHint();
	COleControl::OnTimer(nIDEvent);
}

BOOL CRButtonCtrl::OnHelpInfo(HELPINFO* pHelpInfo) 
{
	
	return COleControl::OnHelpInfo(pHelpInfo);
}

void CRButtonCtrl::OnKeyDownEvent(USHORT nChar, USHORT nShiftState) 
{
	
	COleControl::OnKeyDownEvent(nChar, nShiftState);
}

void CRButtonCtrl::OnKeyDown(UINT nChar, UINT nRepCnt, UINT nFlags) 
{
	
	COleControl::OnKeyDown(nChar, nRepCnt, nFlags);
}

void CRButtonCtrl::OnCaptureChanged(CWnd *pWnd) 
{
	if (m_nTimer) KillTimer(m_nTimer);
	m_nTimer=0;
	
	COleControl::OnCaptureChanged(pWnd);
}
