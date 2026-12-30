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

#include "STDAFX.H"
#include "MIG.H"
#include "THUMNAIL.H"
#include "MIGVIEW.H"
#include "winuser.h"

#ifdef _DEBUG
#ifndef	THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif
 static const CPoint offsetfix(2,8);

CThumbnail::CThumbnail(CWnd* pParent )
	: RowanDialog(CThumbnail::IDD, pParent)
{
	m_LButtonDown=FALSE;
}


void CThumbnail::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDJ_TITLE, m_IDJ_TITLE);
}


BEGIN_MESSAGE_MAP(CThumbnail, CDialog)
	ON_WM_CLOSE()
	ON_WM_SIZE()
	ON_WM_LBUTTONDOWN()
	ON_WM_LBUTTONUP()
	ON_WM_MOUSEMOVE()
	ON_WM_ERASEBKGND()
	ON_WM_PAINT()
END_MESSAGE_MAP()

void CThumbnail::OnClose() 
{
	CDialog::OnClose();
}

void CThumbnail::OnSize(UINT nType, int cx, int cy) 
{
	CDialog::OnSize(nType, cx, cy);
	Invalidate();
}


void CThumbnail::OnLButtonDown(UINT nFlags, CPoint point) 
{
	CRButton* button;
	button=GETDLGITEM(IDJ_TITLE);
	CRect buttonrect;
	button->GetClientRect(buttonrect);
	if (point.y<=buttonrect.bottom)
		CDialog::OnLButtonDown(nFlags, point);
	else
	{
		m_LButtonDown=TRUE;
		SetCapture();
		m_point=point;
		InvalidateMapOnly();
	}
}

void CThumbnail::OnLButtonUp(UINT nFlags, CPoint point) 
{
	ReleaseCapture(); 
	if (m_LButtonDown) 
	{
		m_point=m_point-offsetfix;
		UpdateView();	
	}
	m_LButtonDown=FALSE;
	CDialog::OnLButtonUp(nFlags, point);

}

void CThumbnail::OnMouseMove(UINT nFlags, CPoint point) 
{
	if (m_LButtonDown)
	{
		m_point=point;
		InvalidateMapOnly();
	}
	else
		CDialog::OnMouseMove(nFlags, point);
}

BOOL CThumbnail::OnEraseBkgnd(CDC* pDC) 
{
	return TRUE;
}

void CThumbnail::DrawScaledBitmap(CDC * pDC, FileNum filenum, int left,int top,int width,int height)
{
	fileblock picture(filenum);
	BYTE* pData=(BYTE*)getdata(picture);
	if (pData[0]=='B' && pData[1]=='M')
	{
		BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
		BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
		pData+=pFile->bfOffBits;
		StretchDIBits(pDC->m_hDC,
			left,top,width,height,
			0,0,pInfo->bmiHeader.biWidth, pInfo->bmiHeader.biHeight,
			pData,pInfo,DIB_RGB_COLORS,SRCCOPY);
	}	

}

void CThumbnail::OnPaint() 
{
	PAINTSTRUCT paintstruct;
	CDC* pDC;
	pDC=BeginPaint(&paintstruct);
	paintstruct.fErase=TRUE;
	CRect rect;
	GetClientRect(rect);
	CRButton* button;
	button=GETDLGITEM(IDJ_TITLE);
	CRect buttonrect;
	button->GetClientRect(buttonrect);
	rect.top+=buttonrect.bottom;
	if (rect.Width()<400)
	{
		DrawScaledBitmap(pDC,FIL_MAP512_11,rect.left,rect.top,rect.Width(),rect.Height());

	}
	else
	{
		DrawScaledBitmap(pDC,FIL_MAP256_15,rect.left,				rect.top,					rect.Width()/2+1,rect.Height()/2+1);
		DrawScaledBitmap(pDC,FIL_MAP256_55,rect.left+rect.Width()/2,rect.top,					rect.Width()/2+1,rect.Height()/2+1);
		DrawScaledBitmap(pDC,FIL_MAP256_11,rect.left,				rect.top+rect.Height()/2,	rect.Width()/2+1,rect.Height()/2+1);
		DrawScaledBitmap(pDC,FIL_MAP256_51,rect.left+rect.Width()/2,rect.top+rect.Height()/2,	rect.Width()/2+1,rect.Height()/2+1);
	}
	CRect rect2;
	m_pView->GetClientRect(rect2);
	m_boxSize=CSize((rect.right*rect2.right)/m_pView->m_size.cx,
					(rect.Height()*rect2.bottom)/m_pView->m_size.cy);
	if(m_LButtonDown==FALSE)
	{
		m_point=CPoint(((m_pView->m_scrollpoint.x*rect.right)/m_pView->m_size.cx)+(m_boxSize.cx/2),
					   ((m_pView->m_scrollpoint.y*rect.Height())/m_pView->m_size.cy)+(m_boxSize.cy/2)+rect.top);
		m_point=m_point+offsetfix;
	}
	m_point.x=max(m_boxSize.cx/2,m_point.x);
	m_point.y=max((m_boxSize.cy/2)+rect.top,m_point.y);
	m_point.x=min(rect.right-(m_boxSize.cx/2),m_point.x);
	m_point.y=min(rect.bottom-(m_boxSize.cy/2),m_point.y);
	CPen pen;
	pen.CreatePen(PS_SOLID,2,RGB(255,0,0));
	pDC->SelectObject(&pen);

	if (m_boxSize.cx<20) 
	{
		pDC->MoveTo(m_point.x-10,m_point.y);
		pDC->LineTo(m_point.x-m_boxSize.cx/2,m_point.y);
		pDC->MoveTo(m_point.x+10,m_point.y);
		pDC->LineTo(m_point.x+m_boxSize.cx/2,m_point.y);
	}
	if (m_boxSize.cy<20)
	{
		pDC->MoveTo(m_point.x,m_point.y-10);
		pDC->LineTo(m_point.x,m_point.y-m_boxSize.cy/2);
		pDC->MoveTo(m_point.x,m_point.y+10);
		pDC->LineTo(m_point.x,m_point.y+m_boxSize.cy/2);
	}
	pDC->MoveTo(m_point.x-(m_boxSize.cx/2),m_point.y-(m_boxSize.cy/2));
	pDC->LineTo(m_point.x+(m_boxSize.cx/2),m_point.y-(m_boxSize.cy/2));
	pDC->LineTo(m_point.x+(m_boxSize.cx/2),m_point.y+(m_boxSize.cy/2));
	pDC->LineTo(m_point.x-(m_boxSize.cx/2),m_point.y+(m_boxSize.cy/2));
	pDC->LineTo(m_point.x-(m_boxSize.cx/2),m_point.y-(m_boxSize.cy/2));
	EndPaint(&paintstruct);
}

void CThumbnail::InvalidateMapOnly()
{
	CRect rect;
	GetClientRect(rect);
	CRButton* button;
	button=GETDLGITEM(IDJ_TITLE);
	CRect buttonrect;
	button->GetClientRect(buttonrect);
	rect.top=buttonrect.bottom;
	InvalidateRect(rect);
}

void CThumbnail::UpdateView()
{
	CRect rect;
	GetClientRect(rect);
	CRButton* button;
	button=GETDLGITEM(IDJ_TITLE);
	CRect buttonrect;
	button->GetClientRect(buttonrect);
	rect.top=buttonrect.bottom;
	m_pView->m_scrollpoint=CPoint((((m_point.x-(m_boxSize.cx/2))*m_pView->m_size.cx)/rect.right)+1,
								  (((m_point.y-(m_boxSize.cy/2)-rect.top)*m_pView->m_size.cy)/(rect.Height()))+1);
	if (m_pView->m_scrollpoint.x<0) m_pView->m_scrollpoint.x=0;
	if (m_pView->m_scrollpoint.y<0) m_pView->m_scrollpoint.y=0;
	m_pView->m_mapdlg.Invalidate();
	m_pView->UpdateScrollbars();
}

#if defined(BOB_LINUX)
extern "C" void* bob_dib_decode(const void* info, const void* bits);
extern "C" void  bob_bmp_free(void* h);
extern "C" int   bob_stretchdibits(int xd,int yd,int wd,int hd,int xs,int ys,int ws,int hs,const void* bits,const void* info,unsigned long rop);
extern "C" void  bob_gdi_fillrect(int x, int y, int w, int h, unsigned long rgb);
static int g_thumbX = 0, g_thumbY = 0, g_thumbW = 0, g_thumbH = 0, g_thumbSW = 0, g_thumbSH = 0;
static void bob_thumb_blit(FileNum f, int x, int y, int w, int h)
{
	fileblock picture(f);
	BYTE* p = (BYTE*)getdata(picture);
	if (!p || p[0] != 'B' || p[1] != 'M') return;
	BITMAPFILEHEADER* pf = (BITMAPFILEHEADER*)p;
	BITMAPINFO* pi = (BITMAPINFO*)(p + sizeof(BITMAPFILEHEADER));
	bob_stretchdibits(x, y, w, h, 0, 0, pi->bmiHeader.biWidth, pi->bmiHeader.biHeight, p + pf->bfOffBits, pi, 0x00CC0020);
}
static void bob_thumb_box(int w, int h, int sw, int sh, int& cx, int& cy, int& bw, int& bh)
{
	CMIGView* v = RDialog::m_pView;
	bw = v->m_size.cx ? (w * sw) / v->m_size.cx : w;
	bh = v->m_size.cy ? (h * sh) / v->m_size.cy : h;
	cx = v->m_size.cx ? (v->m_scrollpoint.x * w) / v->m_size.cx + bw / 2 : w / 2;
	cy = v->m_size.cy ? (v->m_scrollpoint.y * h) / v->m_size.cy + bh / 2 : h / 2;
	cx = max(bw / 2, min(w - bw / 2, cx));
	cy = max(bh / 2, min(h - bh / 2, cy));
}
extern "C" void bob_thumb_paint(int x, int y, int w, int h, int sw, int sh)
{
	if (getenv("BOB_THUMB_OLD") || !RDialog::m_pView || w < 8 || h < 8) { g_thumbW = 0; return; }
	g_thumbX = x; g_thumbY = y; g_thumbW = w; g_thumbH = h; g_thumbSW = sw; g_thumbSH = sh;
	if (w < 400)
		bob_thumb_blit(FIL_MAP512_11, x, y, w, h);
	else {
		bob_thumb_blit(FIL_MAP256_15, x,         y,         w / 2 + 1, h / 2 + 1);
		bob_thumb_blit(FIL_MAP256_55, x + w / 2, y,         w / 2 + 1, h / 2 + 1);
		bob_thumb_blit(FIL_MAP256_11, x,         y + h / 2, w / 2 + 1, h / 2 + 1);
		bob_thumb_blit(FIL_MAP256_51, x + w / 2, y + h / 2, w / 2 + 1, h / 2 + 1);
	}
	int cx, cy, bw, bh;
	bob_thumb_box(w, h, sw, sh, cx, cy, bw, bh);
	if (bw < 4) bw = 4;
	if (bh < 4) bh = 4;
	const unsigned long red = 0x00FF0000;
	int l = x + cx - bw / 2, t = y + cy - bh / 2;
	bob_gdi_fillrect(l, t, bw, 2, red);
	bob_gdi_fillrect(l, t + bh - 2, bw, 2, red);
	bob_gdi_fillrect(l, t, 2, bh, red);
	bob_gdi_fillrect(l + bw - 2, t, 2, bh, red);
	static int said = 0;
	if (!said) { said = 1; fprintf(stderr, "[thumb] body %dx%d at (%d,%d): map picture and the view box %dx%d at (%d,%d)\n", w, h, x, y, bw, bh, l, t); fflush(stderr); }
}
extern "C" int bob_ole_drawn_rect(CWnd*, int, int*, int*, int*, int*);
extern "C" int bob_dlg_dialog_size(int dlgId, int* w, int* h);
extern "C" void bob_thumb_paint_walk(int sw, int sh)
{
	CThumbnail* t = CMIGView::m_thumbnail;
	int tx, ty, tw, th, dw = 0, dh = 0;
	if (!t || !bob_ole_drawn_rect((CWnd*)t, IDJ_TITLE, &tx, &ty, &tw, &th) || tw <= 0 || th <= 0) { g_thumbW = 0; return; }
	if (!bob_dlg_dialog_size(CThumbnail::IDD, &dw, &dh) || dh <= 0) dh = 174;
	int bodyh = 20 + dh * 13 / 8 - (ty + th);
	if (bodyh < 40) bodyh = 40;
	bob_thumb_paint(tx, ty + th, tw, bodyh, sw, sh);
}
extern "C" int bob_plain_only(void);
extern "C" int bob_thumb_click(int px, int py)
{
	if (!g_thumbW || !CMIGView::m_thumbnail || !RDialog::m_pView) return 0;
	if (bob_plain_only()) return 0;
	if (px < g_thumbX || px >= g_thumbX + g_thumbW || py < g_thumbY || py >= g_thumbY + g_thumbH) return 0;
	CMIGView* v = RDialog::m_pView;
	int cx, cy, bw, bh;
	bob_thumb_box(g_thumbW, g_thumbH, g_thumbSW, g_thumbSH, cx, cy, bw, bh);
	int mx = max(bw / 2, min(g_thumbW - bw / 2, px - g_thumbX));
	int my = max(bh / 2, min(g_thumbH - bh / 2, py - g_thumbY));
	v->m_scrollpoint = CPoint(((mx - bw / 2) * v->m_size.cx) / g_thumbW + 1, ((my - bh / 2) * v->m_size.cy) / g_thumbH + 1);
	if (v->m_scrollpoint.x < 0) v->m_scrollpoint.x = 0;
	if (v->m_scrollpoint.y < 0) v->m_scrollpoint.y = 0;
	fprintf(stderr, "[thumb] click (%d,%d) -> map scroll (%d,%d)\n", px, py, (int)v->m_scrollpoint.x, (int)v->m_scrollpoint.y); fflush(stderr);
	v->m_mapdlg.Invalidate();
	v->UpdateScrollbars();
	return 1;
}
#endif
