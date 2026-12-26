#ifndef	GAMESET_Included
#define	GAMESET_Included

#define	DEFAULT_GAMESET 0

struct GameSettings
{
	bool	m_bBorder;
 	bool 	m_bUse16;
	bool 	m_bBypassMemCheck;
	bool 	m_bFullScreenMode;
	bool	m_bDoTimerDiags;
	ULong 	m_dwWidth;
	ULong 	m_dwHeight;
	SLong	m_dwTimerBufferSize;
	GameSettings()
	{
		m_bDoTimerDiags=false;
		m_bBorder=false;
		m_bUse16=false;
		m_bBypassMemCheck=false;
		m_bFullScreenMode=true;
		m_dwWidth=640;
		m_dwHeight=480;
		m_dwTimerBufferSize=1;
	}
};

extern struct GameSettings gameSettings;

#endif
