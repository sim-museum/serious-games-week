#ifndef	KEYMAPS_Included
#define	KEYMAPS_Included
struct	KeyMapping
{
	UWord	scancode:10,
			shiftstate:6;
	UWord	bitflag;
};
#ifndef __BCPLUSPLUS__
enum	KeyVal3D : int {keyVal3D_MAX=TOTALKEYBITFLAGS};
enum	KeyShift_BN : int {	KEYSH_BN_norm=0,
						KEYSH_BN_extsh=1,
						KEYSH_BN_AltL=2,
						KEYSH_BN_CtrlL=3,
						KEYSH_BN_ShiftL=4,
						KEYSH_BN_Msg=5,
						KEYSH_BN_ShMsg=6,
						KEYSH_BN_Overlay=7
					};
#endif
#define	KeyName(keynum,keyname)				\
KeyVal3D	const	keyname=(KeyVal3D)(keynum*2);

KeyName(00,ReservedKeyMapping)

KeyName(01,KeySrc_BN_extsh)
KeyName(02,KeySrc_BN_AltL)
KeyName(03,KeySrc_BN_CtrlL)
KeyName(04,KeySrc_BN_ShiftL)
KeyName(05,KeySrc_BN_Msg)
KeyName(06,KeySrc_BN_ShMsg)
KeyName(07,KeySrc_BN_Overlay)

KeyName(8,KeySrc_BN_NormLock)		
KeyName(9,KeySrc_BN_SpareLock)
KeyName(10,KeySrc_BN_AltLock)		
KeyName(11,KeySrc_BN_CtrlLock)		
KeyName(12,KeySrc_BN_ShiftLock)		
KeyName(13,KeySrc_BN_MsgLock)		
KeyName(14,KeySrc_BN_ShMsgLock)		
KeyName(15,KeySrc_BN_OverlayLock)


KeyName(16,RPM_10)
KeyName(17,RPM_20)
KeyName(18,RPM_30)
KeyName(19,RPM_40)
KeyName(20,RPM_50)
KeyName(21,RPM_60)
KeyName(22,RPM_70)
KeyName(23,RPM_80)
KeyName(24,RPM_90)
KeyName(25,RPM_00)

KeyName(26,RPM_UP)
KeyName(27,RPM_DOWN)
KeyName(28,RPM_BIG_UP)
KeyName(29,RPM_BIG_DOWN)

KeyName(30,MAXPROPPITCH)
KeyName(31,MINPROPPITCH)
KeyName(32,PROPPITCHUP)
KeyName(33,PROPPITCHDOWN)

KeyName(34,BIGROTDOWN)
KeyName(35,BIGROTUP)
KeyName(36,BIGROTRIGHT)
KeyName(37,BIGROTLEFT)

KeyName(38,BIGROTDNLEFT)
KeyName(39,BIGROTDNRIGHT)
KeyName(40,BIGROTUPLEFT)
KeyName(41,BIGROTUPRIGHT)

KeyName(42,BIGZOOMIN)
KeyName(43,BIGZOOMOUT)

KeyName(44,ROTDOWN)
KeyName(45,ROTUP)
KeyName(46,ROTRIGHT)
KeyName(47,ROTLEFT)

KeyName(48,ROTDNLEFT)
KeyName(49,ROTDNRIGHT)
KeyName(50,ROTUPLEFT)
KeyName(51,ROTUPRIGHT)

KeyName(52,ZOOMIN)
KeyName(53,ZOOMOUT)

KeyName(54,ROTRESET)
KeyName(55,SCREENSHOT)

KeyName(56,SHOOT)
KeyName(57,PAUSEKEY)
KeyName(58,INFOPANEL)
KeyName(59,DETAILUP)

KeyName(65,RESETVIEW)
KeyName(66,ENEMYVIEW)
KeyName(67,FRNDVIEW)
KeyName(68,GRNDTVIEW)
KeyName(69,WAYPTVIEW)

KeyName(72,INSIDETOG)
KeyName(74,INOUTTOG)

KeyName(80,OUTSIDETOG)
KeyName(82,PADLOCKTOG)

KeyName(88,SATELLITOG)
KeyName(96,CHASETOG)
KeyName(104,NOPITTOG)
KeyName(112,OUTREVLOCKTOG)

KeyName(114,RESETENEMYVIEW)
KeyName(115,RESETFRNDVIEW)
KeyName(116,RESETGRNDTVIEW)
KeyName(117,RESETWAYPTVIEW)




KeyName(128,KEY_JOYSTICKCONFIG)
KeyName(129,KEY_CONFIGMENU)
KeyName(130,ACCELKEY)
KeyName(131,AUTOKEY)
KeyName(132,CHEATLIFTKEY)

KeyName(133,MSGVIEW)


KeyName(140,DROPBOMB)
KeyName(142,GOTOMAPKEY)

KeyName(143,SHAPECHEATTOG)
KeyName(144,NEXTSHAPEUP)
KeyName(145,NEXTSHAPEDN)


KeyName(146,ELEVTRIMUP)
KeyName(147,ELEVTRIMDOWN)
KeyName(148,AILTRIMUP)
KeyName(149,AILTRIMDOWN)
KeyName(150,RUDTRIMUP)
KeyName(151,RUDTRIMDOWN)

KeyName(152,FLAPSUP)
KeyName(153,FLAPSDOWN)
KeyName(154,GEARUPDOWN)
KeyName(155,CANOPYEJECT)
KeyName(156,SPEEDBRAKE)
KeyName(157,LEFTWHEELBRAKE)
KeyName(158,RIGHTWHEELBRAKE)
KeyName(159,CYCLEENGINES)
KeyName(160,FUELGUAGESELECTOR)

KeyName(161,LASTWEAPON)
KeyName(162,NEXTWEAPON)

KeyName(163,RELOADWEAPON)
KeyName(164,DUMPWEAPONS)

KeyName(165,RESURRECTKEY)

KeyName(166,LOOKNE)
KeyName(167,LOOKE)
KeyName(168,LOOKSE)
KeyName(169,LOOKS)
KeyName(170,LOOKSW)
KeyName(171,LOOKW)
KeyName(172,LOOKNW)
KeyName(173,LOOKN)
KeyName(174,LOOKUPNE)
KeyName(175,LOOKUPE)
KeyName(176,LOOKUPSE)
KeyName(177,LOOKUPS)
KeyName(178,LOOKUPSW)
KeyName(179,LOOKUPW)
KeyName(180,LOOKUPNW)
KeyName(181,LOOKUPN)

KeyName(182,LOOKUPTOG)
KeyName(183,VIEWMODETOG)
KeyName(184,PANLEFT)
KeyName(185,PANRIGHT)
KeyName(186,SUICIDE)

KeyName(187,AROTUPRIGHT)
KeyName(188,AROTRIGHT)
KeyName(189,AROTDNRIGHT)
KeyName(190,AROTDOWN)
KeyName(191,AROTDNLEFT)
KeyName(192,AROTLEFT)
KeyName(193,AROTUPLEFT)
KeyName(194,AROTUP)
KeyName(195,AZOOMOUT)
KeyName(196,APANLEFT)
KeyName(197,APANRIGHT)
KeyName(198,ALOOKNE)
KeyName(199,ALOOKSE)
KeyName(200,ALOOKS)
KeyName(201,ALOOKSW)
KeyName(202,ALOOKNW)
KeyName(203,ALOOKN)
KeyName(204,ALOOKUPNE)
KeyName(205,ALOOKUPSE)
KeyName(206,ALOOKUPSW)
KeyName(207,ALOOKUPNW)
KeyName(208,ROTRESET2)
KeyName(209,TOGGLEWOBBLEVIEW)
KeyName(210,PREVENEMYVIEW)
KeyName(211,PREVFRNDVIEW)
KeyName(212,PREVGRNDTVIEW)
KeyName(213,PREVWAYPTVIEW)

KeyName(214,FLOORVIEW)
KeyName(215,HEADOUTVIEWL)
KeyName(216,HEADOUTVIEWR)

KeyName(217,EJECTPILOT)
KeyName(218,DETAILDIALS)
KeyName(219,DETAILCANOPY)
KeyName(220,DETAILPANEL)
KeyName(221,DETAILSIDES)
KeyName(222,DETAILSIGHT)

KeyName(223,IMPACTTOG)
KeyName(224,CHEATTOG)
KeyName(225,EXITKEY)
KeyName(226,SPINRECOVERY)

KeyName(227,MENUMINUS)
KeyName(228,MENUPLUS)
KeyName(229,MENUBACK)
KeyName(230,BOXTARGET)
KeyName(231,RESTARTENGINE)
KeyName(232,RECORDTOGGLE)
KeyName(233,RESETRECORD)

KeyName(234,ACCELKEY2)
KeyName(235,RADIOCOMMS)
KeyName(236,HUDTOGGLE)
KeyName(237,ANYBANDITS)
KeyName(238,CLEAR)
KeyName(239,BREAK)
KeyName(240,GROUPINFOMSG)
KeyName(241,PRECOMBATMSG)
KeyName(242,COMBATMSG)
KeyName(243,POSTCOMBATMSG)
KeyName(244,TOWERMSG)
KeyName(245,FACMSG)
KeyName(246,CYCLETHROUGHWEAPONS)
KeyName(247,ESCORTEEVIEW)
KeyName(248,AIUNFRIENDLYVIEW)
KeyName(249,SEEMIGS)
KeyName(250,TOGGLEMESSAGES)
KeyName(251,AROTRESET)
KeyName(252,ALOOKE)
KeyName(253,ALOOKW)
KeyName(254,ALOOKUP)
KeyName(255,DETAILDN)
KeyName(256,VOICETOGGLE)
KeyName(257,MENUSELECT)

KeyName(258,NOSEGUNNER)
KeyName(259,DORSALGUNNER)
KeyName(260,VENTRALGUNNER)
KeyName(261,EMERGENCYGEAR)
KeyName(262,RESETALLTRIM)
KeyName(263,ELEVATOR_BACK)
KeyName(264,ELEVATOR_FORWARD)
KeyName(265,AILERON_RIGHT)
KeyName(266,AILERON_LEFT)
KeyName(267,RUDDER_LEFT)
KeyName(268,RUDDER_RIGHT)
KeyName(269,SENS_UP)
KeyName(270,SENS_DOWN)
KeyName(271,MOUSEMODETOGGLE)

KeyName(300,FK_THROTTLE0)
KeyName(301,FK_THROTTLE1)
KeyName(302,FK_PROPPITCH0)
KeyName(303,FK_PROPPITCH1)
KeyName(304,FK_ELEVATORTRIM)
KeyName(305,FK_RUDDERTRIM)
KeyName(306,FK_EMERGENCYUC)
KeyName(308,FK_ARMED)
KeyName(309,FK_LANDING)
KeyName(310,FK_GUNCAM)

KeyName(311,FK_PRIMER0)
KeyName(312,FK_PRIMER1)
KeyName(313,FK_FUELCOCK1)
KeyName(314,FK_FUELCOCK2)
KeyName(315,FK_FUELCOCK3)
KeyName(316,FK_FUELCOCK4)
KeyName(317,FK_ENGINESTARTER0)
KeyName(318,FK_ENGINESTARTER1)
KeyName(319,FK_BOOSTCUTOUT)
KeyName(320,FK_MAG01)
KeyName(321,FK_MAG02)
KeyName(322,FK_MAGS1)
KeyName(323,FK_MAGS2)

KeyName(324,RPM_ZERO)

KeyName(325,KEY_TOGGLE_DESC_TEXT)

KeyName(511,NULLKEY)
KeyName(512,ASCII_NULL)
KeyName(513,ASCII_F1)
KeyName(514,ASCII_F2)
KeyName(515,ASCII_F3)
KeyName(516,ASCII_F4)
KeyName(517,ASCII_F5)
KeyName(518,ASCII_F6)
KeyName(519,ASCII_F7)
KeyName(520,ASCII_F8)
KeyName(521,ASCII_F9)
KeyName(522,ASCII_F10)
KeyName(523,ASCII_F11)
KeyName(524,ASCII_F12)
KeyName(525,ASCII_ESC)
KeyName(526,ASCII_ENTER)
KeyName(527,ASCII_RETURN)

KeyName(512+'A',ASCII_A)
KeyName(512+'B',ASCII_B)
KeyName(512+'C',ASCII_C)
KeyName(512+'D',ASCII_D)
KeyName(512+'E',ASCII_E)
KeyName(512+'F',ASCII_F)
KeyName(512+'G',ASCII_G)
KeyName(512+'H',ASCII_H)
KeyName(512+'I',ASCII_I)
KeyName(512+'J',ASCII_J)
KeyName(512+'K',ASCII_K)
KeyName(512+'L',ASCII_L)
KeyName(512+'M',ASCII_M)
KeyName(512+'N',ASCII_N)
KeyName(512+'O',ASCII_O)
KeyName(512+'P',ASCII_P)
KeyName(512+'Q',ASCII_Q)
KeyName(512+'R',ASCII_R)
KeyName(512+'S',ASCII_S)
KeyName(512+'T',ASCII_T)
KeyName(512+'U',ASCII_U)
KeyName(512+'V',ASCII_V)
KeyName(512+'W',ASCII_W)
KeyName(512+'X',ASCII_X)
KeyName(512+'Y',ASCII_Y)
KeyName(512+'Z',ASCII_Z)

KeyName(512+'a',ASCII_a)
KeyName(512+'b',ASCII_b)
KeyName(512+'c',ASCII_c)
KeyName(512+'d',ASCII_d)
KeyName(512+'e',ASCII_e)
KeyName(512+'f',ASCII_f)
KeyName(512+'g',ASCII_g)
KeyName(512+'h',ASCII_h)
KeyName(512+'i',ASCII_i)
KeyName(512+'j',ASCII_j)
KeyName(512+'k',ASCII_k)
KeyName(512+'l',ASCII_l)
KeyName(512+'m',ASCII_m)
KeyName(512+'n',ASCII_n)
KeyName(512+'o',ASCII_o)
KeyName(512+'p',ASCII_p)
KeyName(512+'q',ASCII_q)
KeyName(512+'r',ASCII_r)
KeyName(512+'s',ASCII_s)
KeyName(512+'t',ASCII_t)
KeyName(512+'u',ASCII_u)
KeyName(512+'v',ASCII_v)
KeyName(512+'w',ASCII_w)
KeyName(512+'x',ASCII_x)
KeyName(512+'y',ASCII_y)
KeyName(512+'z',ASCII_z)

KeyName(512+'1',ASCII_1)
KeyName(512+'2',ASCII_2)
KeyName(512+'3',ASCII_3)
KeyName(512+'4',ASCII_4)
KeyName(512+'5',ASCII_5)
KeyName(512+'6',ASCII_6)
KeyName(512+'7',ASCII_7)
KeyName(512+'8',ASCII_8)
KeyName(512+'9',ASCII_9)
KeyName(512+'0',ASCII_0)

KeyName(512+' ',ASCII_SPACE)
KeyName(512+'!',ASCII_EXCLAIM)
KeyName(512+'"',ASCII_DBLEQUOTE)
KeyName(512+'%',ASCII_PERCENT)
KeyName(512+'^',ASCII_HAT)
KeyName(512+'&',ASCII_APERSAND)
KeyName(512+'*',ASCII_MULTIPLY)
KeyName(512+'(',ASCII_OPENBRACKET)
KeyName(512+')',ASCII_CLOSEBRACKET)

KeyName(512+'-',ASCII_MINUS)
KeyName(512+'_',ASCII_UNDERLINE)
KeyName(512+'+',ASCII_PLUS)
KeyName(512+'=',ASCII_EQUAL)
KeyName(512+'[',ASCII_OPENSQUARE)
KeyName(512+']',ASCII_CLOSESQUARE)
KeyName(512+'{',ASCII_OPENCURLY)
KeyName(512+'}',ASCII_CLOSECURLY)
KeyName(512+';',ASCII_SEMICOLON)
KeyName(512+':',ASCII_COLON)
KeyName(512+'\'',ASCII_APOS)
KeyName(512+'@',ASCII_AT)
KeyName(512+'~',ASCII_TILDE)
KeyName(512+',',ASCII_COMMA)
KeyName(512+'.',ASCII_FULLSTOP)
KeyName(512+'<',ASCII_LESS)
KeyName(512+'>',ASCII_GREATER)
KeyName(512+'?',ASCII_QUESTION)
KeyName(512+'/',ASCII_FORWARDSLASH)
KeyName(512+'\\',ASCII_BACKSLASH)
KeyName(512+'|',ASCII_PIPE)


KeyName(640,OVERLAY_NULL)
KeyName(641,OVERLAY_OPT1)
KeyName(642,OVERLAY_OPT2)
KeyName(643,OVERLAY_OPT3)
KeyName(644,OVERLAY_OPT4)
KeyName(645,OVERLAY_OPT5)
KeyName(646,OVERLAY_OPT6)
KeyName(647,OVERLAY_OPT7)
KeyName(648,OVERLAY_OPT8)
KeyName(649,OVERLAY_OPT9)
KeyName(650,OVERLAY_OPT0)
KeyName(651,OVERLAY_ESC)
KeyName(652,OVERLAY_UPARROW)
KeyName(653,OVERLAY_DOWNARROW)
KeyName(653,OVERLAY_LEFTARROW)
KeyName(653,OVERLAY_RIGHTARROW)
KeyName(654,OVERLAY_MINUS)
KeyName(655,OVERLAY_PLUS)
KeyName(655,OVERLAY_SPACE)








KeyName(768,TOTALKEYBITFLAGS2)
#undef	KeyName
#endif

#ifdef	SPECIAL_KEYMAPS
#include	<dinput.h>
enum	{KEYS_PER_STICK=40};

enum Raw_Keys {
		Raw_esc		=DIK_ESCAPE   	,
		Raw_n1		=DIK_1        	,
		Raw_n2		=DIK_2        	,
		Raw_n3		=DIK_3        	,
		Raw_n4		=DIK_4        	,
		Raw_n5		=DIK_5        	,
		Raw_n6		=DIK_6        	,
		Raw_n7		=DIK_7        	,
		Raw_n8		=DIK_8        	,
		Raw_n9		=DIK_9        	,
		Raw_n0		=DIK_0        	,
		Raw_minus	=DIK_MINUS    	,
		Raw_equal	=DIK_EQUALS   	,
		Raw_backspc	=DIK_BACK     	,
		Raw_tab		=DIK_TAB      	,
		Raw_q		=DIK_Q        	,
		Raw_w		=DIK_W        	,
		Raw_e		=DIK_E        	,
		Raw_r		=DIK_R        	,
		Raw_t		=DIK_T        	,
		Raw_y		=DIK_Y        	,
		Raw_u		=DIK_U        	,
		Raw_i		=DIK_I        	,
		Raw_o		=DIK_O        	,
		Raw_p		=DIK_P        	,
		Raw_open	=DIK_LBRACKET 	,
		Raw_close	=DIK_RBRACKET 	,
		Raw_enter	=DIK_RETURN   	,
		Raw_shiftctl=DIK_LCONTROL 	,
		Raw_a		=DIK_A        	,
		Raw_s		=DIK_S        	,
		Raw_d		=DIK_D        	,
		Raw_f		=DIK_F        	,
		Raw_g		=DIK_G        	,
		Raw_h		=DIK_H        	,
		Raw_j		=DIK_J        	,
		Raw_k		=DIK_K        	,
		Raw_l		=DIK_L        	,
		Raw_semi	=DIK_SEMICOLON	,
		Raw_quote	=DIK_APOSTROPHE	,
		Raw_hash	=DIK_GRAVE    	,
		Raw_shiftlef=DIK_LSHIFT   	,
		Raw_bslash	=DIK_BACKSLASH	,
		Raw_z		=DIK_Z        	,
		Raw_x		=DIK_X        	,
		Raw_c		=DIK_C        	,
		Raw_v		=DIK_V        	,
		Raw_b		=DIK_B        	,
		Raw_n		=DIK_N        	,
		Raw_m		=DIK_M        	,
		Raw_comma	=DIK_COMMA    	,
		Raw_stop	=DIK_PERIOD   	,
		Raw_slash	=DIK_SLASH    	,
		Raw_shiftrig=DIK_RSHIFT   	,
		Raw_print	=DIK_MULTIPLY 	,
		Raw_shiftalt=DIK_LMENU    	,
		Raw_space	=DIK_SPACE    	,
		Raw_lockcap	=DIK_CAPITAL  	,
		Raw_f1		=DIK_F1       	,
		Raw_f2		=DIK_F2       	,
		Raw_f3		=DIK_F3       	,
		Raw_f4		=DIK_F4       	,
		Raw_f5		=DIK_F5       	,
		Raw_f6		=DIK_F6       	,
		Raw_f7		=DIK_F7       	,
		Raw_f8		=DIK_F8       	,
		Raw_f9		=DIK_F9       	,
		Raw_f10		=DIK_F10      	,
		Raw_locknum	=DIK_NUMLOCK 	,
		Raw_lockscr	=DIK_SCROLL  	,
		Raw_movehome=DIK_NUMPAD7 	,
		Raw_moveup	=DIK_NUMPAD8 	,
		Raw_pageup	=DIK_NUMPAD9 	,
		Raw_numminus=DIK_SUBTRACT	,
		Raw_moveleft=DIK_NUMPAD4 	,
		Raw_movefive=DIK_NUMPAD5 	,
		Raw_moveright=DIK_NUMPAD6 	,
		Raw_numplus	=DIK_ADD     	,
		Raw_moveend	=DIK_NUMPAD1 	,
		Raw_movedown=DIK_NUMPAD2 	,
		Raw_pagedown=DIK_NUMPAD3 	,
		Raw_insert	=DIK_NUMPAD0 	,
		Raw_delete	=DIK_DECIMAL 	,
		Raw_DISABLED=DIK_F11+1	,

		Raw_F11		=DIK_F11	,
		Raw_F12		=DIK_F12	,
		Raw_F13		=DIK_F13	,
		Raw_F14		=DIK_F14	 ,
		Raw_F15		=DIK_F15	  ,
		Raw_J_kana		=DIK_KANA,
		Raw_J_convert	=DIK_CONVERT,
		Raw_J_noconv	=DIK_NOCONVERT,
		Raw_J_yen		=DIK_YEN,
		Raw_J_equal		=DIK_NUMPADEQUALS,
		Raw_J_circum	=DIK_CIRCUMFLEX,
		Raw_J_at		=DIK_AT,
		Raw_J_colon		=DIK_COLON,
		Raw_J_under		=DIK_UNDERLINE,
		Raw_J_kanji		=DIK_KANJI,
		Raw_J_stop		=DIK_STOP,
		Raw_J_ax		=DIK_AX,
		Raw_J_blank		=DIK_UNLABELED,

		Raw_J_enter		=DIK_NUMPADENTER,
		Raw_shiftctr		=DIK_RCONTROL,
		Raw_J_comma		=DIK_NUMPADCOMMA,
		Raw_J_lockscr	=DIK_DIVIDE,
		Raw_J_sysreq	=DIK_SYSRQ,
		Raw_shiftagr	=DIK_RMENU,
		Raw_J_movehome	=DIK_HOME       ,
		Raw_J_moveup	=DIK_UP         ,
		Raw_J_pageup	=DIK_PRIOR      ,
		Raw_J_moveleft	=DIK_LEFT       ,
		Raw_J_moveright	=DIK_RIGHT		,
		Raw_J_moveend	=DIK_END        ,
		Raw_J_movedown	=DIK_DOWN       ,
		Raw_J_pagedown	=DIK_NEXT       ,
		Raw_J_insert	=DIK_INSERT     ,
		Raw_J_delete	=DIK_DELETE     ,

		Raw_WinL	=DIK_LWIN	,
		Raw_WinR	=DIK_RWIN	,
		Raw_WinM	=DIK_APPS	,


		Raw_A1_Fire		=260,
		Raw_A1_b1		=261,
		Raw_A1_b2		=262,
		Raw_A1_b3		=263,
		Raw_A1_b4		=264,
		Raw_A1_b5		=265,
		Raw_A1_b6		=266,
		Raw_A1_b7		=267,
		Raw_A1_b8		=268,
		Raw_A1_b9		=269,
		Raw_A1_b10		=270,
		Raw_A1_b11		=271,
		Raw_A1_b12		=272,
		Raw_A1_b13		=273,
		Raw_A1_b14		=274,
		Raw_A1_b15		=275,
		Raw_A1_b16		=276,
		Raw_A1_b17		=277,
		Raw_A1_b18		=278,
		Raw_A1_b19		=279,
		Raw_A1_b20		=280,
		Raw_A1_b21		=281,
		Raw_A1_b22		=282,
		Raw_A1_b23		=283,
		Raw_A1_b24		=284,
		Raw_A1_b25		=285,
		Raw_A1_b26		=286,
		Raw_A1_b27		=287,
		Raw_A1_b28		=288,
		Raw_A1_b29		=289,
		Raw_A1_b30		=290,
		Raw_A1_b31		=291,
		Raw_A1_b32		=292,
		Raw_A1_b33		=293,
		Raw_A1_b34		=294,
		Raw_A1_b35		=295,
		Raw_A1_b36		=296,
		Raw_A1_b37		=297,
		Raw_A1_b38		=298,
		Raw_A1_b39		=299,

		Raw_A2_Fire		=300,
		Raw_A2_b1		=301,
		Raw_A2_b2		=302,
		Raw_A2_b3		=303,
		Raw_A2_b4		=304,
		Raw_A2_b5		=305,
		Raw_A2_b6		=306,
		Raw_A2_b7		=307,
		Raw_A2_b8		=308,
		Raw_A2_b9		=309,
		Raw_A2_b10		=310,
		Raw_A2_b11		=311,
		Raw_A2_b12		=312,
		Raw_A2_b13		=313,
		Raw_A2_b14		=314,
		Raw_A2_b15		=315,
		Raw_A2_b16		=316,
		Raw_A2_b17		=317,
		Raw_A2_b18		=318,
		Raw_A2_b19		=319,
		Raw_A2_b20		=320,
		Raw_A2_b21		=321,
		Raw_A2_b22		=322,
		Raw_A2_b23		=323,
		Raw_A2_b24		=324,
		Raw_A2_b25		=325,
		Raw_A2_b26		=326,
		Raw_A2_b27		=327,
		Raw_A2_b28		=328,
		Raw_A2_b29		=329,

		Raw_A3_Fire		=340,
		Raw_A3_b1		=341,
		Raw_A3_b2		=342,
		Raw_A3_b3		=343,
		Raw_A3_b4		=344,
		Raw_A3_b5		=345,
		Raw_A3_b6		=346,
		Raw_A3_b7		=347,
		Raw_A3_b8		=348,
		Raw_A3_b9		=349,

		Raw_A4_Fire		=380,
		Raw_A4_b1		=381,
		Raw_A4_b2		=382,
		Raw_A4_b3		=383,
		Raw_A4_b4		=384,
		Raw_A4_b5		=385,
		Raw_A4_b6		=386,
		Raw_A4_b7		=387,
		Raw_A4_b8		=388,
		Raw_A4_b9		=389,

		Raw_A5_Fire		=420,
		Raw_A5_b1		=421,
		Raw_A5_b2		=422,
		Raw_A5_b3		=423,
		Raw_A5_b4		=424,
		Raw_A5_b5		=425,
		Raw_A5_b6		=426,
		Raw_A5_b7		=427,
		Raw_A5_b8		=428,
		Raw_A5_b9		=429,

		Raw_A5_b39		=429,

		Raw_A6_Fire		=460,
		Raw_A6_b1		=461,
		Raw_A6_b2		=462,
		Raw_A6_b3		=463,
		Raw_A6_b4		=464,
		Raw_A6_b5		=465,
		Raw_A6_b6		=466,
		Raw_A6_b7		=467,
		Raw_A6_b8		=468,
		Raw_A6_b9		=469,

		Raw_A6_b39		=499,

		Raw_A7_fire		=500,
		Raw_A7_b11		=511,

		Raw_H10_N		=432,
		Raw_H9_N		=440,
		Raw_H8_N		=448,
		Raw_H7_N		=456,

		Raw_H6_N		=464,
		Raw_H6_NE		=465,
		Raw_H6_E		=466,
		Raw_H6_SE		=467,
		Raw_H6_S		=468,
		Raw_H6_SW		=469,
		Raw_H6_W		=470,
		Raw_H6_NW		=471,
								  		
		Raw_H5_N		=472,
		Raw_H5_NE		=473,
		Raw_H5_E		=474,
		Raw_H5_SE		=475,
		Raw_H5_S		=476,
		Raw_H5_SW		=477,
		Raw_H5_W		=478,
		Raw_H5_NW		=479,

		Raw_H4_N		=480,
		Raw_H4_NE		=481,
		Raw_H4_E		=482,
		Raw_H4_SE		=483,
		Raw_H4_S		=484,
		Raw_H4_SW		=485,
		Raw_H4_W		=486,
		Raw_H4_NW		=487,

		Raw_H3_N		=488,
		Raw_H3_NE		=489,
		Raw_H3_E		=490,
		Raw_H3_SE		=491,
		Raw_H3_S		=492,
		Raw_H3_SW		=493,
		Raw_H3_W		=494,
		Raw_H3_NW		=495,

		Raw_H2_N		=496,
		Raw_H2_NE		=497,
		Raw_H2_E		=498,
		Raw_H2_SE		=499,
		Raw_H2_S		=500,
		Raw_H2_SW		=501,
		Raw_H2_W		=502,
		Raw_H2_NW		=503,

		Raw_H1_N		=504,
		Raw_H1_NE		=505,
		Raw_H1_E		=506,
		Raw_H1_SE		=507,
		Raw_H1_S		=508,
		Raw_H1_SW		=509,
		Raw_H1_W		=510,
		Raw_H1_NW		=511,

		Raw_NOMORE	=0,
		};

#if	SPECIAL_KEYMAPS

#define	KeyMap(keyname,rawname,rawshift)	\
		{Raw_##rawname,KEYSH_BN_##rawshift,keyname},

#define	KeyAll(keyname,rawname)	\
		{Raw_##rawname,KEYSH_BN_norm	,keyname},	\
		{Raw_##rawname,KEYSH_BN_extsh	,keyname},	\
		{Raw_##rawname,KEYSH_BN_AltL	,keyname},	\
		{Raw_##rawname,KEYSH_BN_CtrlL	,keyname},	\
		{Raw_##rawname,KEYSH_BN_ShiftL	,keyname},

static	KeyMapping	ThisKeyMapping[]	=	{

	KeyAll(KeySrc_BN_MsgLock,lockcap)

	KeyAll(KeySrc_BN_AltL,shiftalt)
 	KeyAll(KeySrc_BN_AltL,shiftagr)

	KeyAll(KeySrc_BN_CtrlL,shiftctl)
	KeyAll(KeySrc_BN_CtrlL,shiftctr)

	KeyAll(KeySrc_BN_ShiftL,shiftlef)
	KeyAll(KeySrc_BN_ShiftL,shiftrig)

	KeyMap(KeySrc_BN_MsgLock,lockcap,Msg)
	KeyMap(KeySrc_BN_MsgLock,lockcap,ShMsg)


	KeyMap(KeySrc_BN_ShMsgLock,shiftlef,Msg)
	KeyMap(KeySrc_BN_ShMsgLock,shiftrig,Msg)

		KeyMap(RESETVIEW,		esc,	norm)						

		KeyMap(ENEMYVIEW,		f1,		norm)						
		KeyMap(RESETENEMYVIEW,	f1,		CtrlL)						
		KeyMap(PREVENEMYVIEW,	f1,		ShiftL)						
		KeyMap(AIUNFRIENDLYVIEW,	f1,		AltL)						

		KeyMap(FRNDVIEW,		f2,		norm)						
		KeyMap(RESETFRNDVIEW,	f2,		CtrlL)						
		KeyMap(PREVFRNDVIEW,	f2,		ShiftL)						
		KeyMap(ESCORTEEVIEW,	f2,		AltL)						

		KeyMap(GRNDTVIEW,		f3,		norm)						
		KeyMap(RESETGRNDTVIEW,	f3,		CtrlL)						
		KeyMap(PREVGRNDTVIEW,	f3,		ShiftL)						

		KeyMap(WAYPTVIEW,		f4,		norm)						
		KeyMap(RESETWAYPTVIEW,	f4,		CtrlL)						
		KeyMap(PREVWAYPTVIEW,	f4,		ShiftL)						

		KeyMap(MSGVIEW,			f5,		norm)						

		KeyMap(OUTREVLOCKTOG,	f6,		AltL)						
		KeyMap(OUTSIDETOG,		f6,		norm)						
		KeyMap(TOGGLEWOBBLEVIEW,	f6,			ShiftL)

		KeyMap(INSIDETOG,		f7,		norm)						
		KeyMap(CHEATTOG,		f8,		norm)						
		KeyMap(CHASETOG,		f9,		norm)						
		KeyMap(SATELLITOG,		f10,	norm)						
		KeyMap(IMPACTTOG,		F11,	norm)						
		KeyMap(KEY_CONFIGMENU,	F12,	norm)						

		KeyAll(SCREENSHOT,		J_sysreq)							
		KeyAll(LOOKUPTOG,		lockscr)							
		KeyAll(VIEWMODETOG,		locknum)							
		KeyMap(PANLEFT,			J_lockscr,	norm)
		KeyMap(PANRIGHT,		print,		norm)

		KeyMap(RPM_ZERO,		bslash,		norm)
		KeyMap(RPM_ZERO,		hash,		norm)

		KeyMap(RPM_10,			n1,			norm)
		KeyMap(RPM_20,			n2,			norm)
		KeyMap(RPM_30,			n3,			norm)
		KeyMap(RPM_40,			n4,			norm)
		KeyMap(RPM_50,			n5,			norm)
		KeyMap(RPM_60,			n6,			norm)
		KeyMap(RPM_70,			n7,			norm)
		KeyMap(RPM_80,			n8,			norm)
		KeyMap(RPM_90,			n9,			norm)
		KeyMap(RPM_00,			n0,			norm)

		KeyMap(GROUPINFOMSG,	n1,			ShiftL)
		KeyMap(PRECOMBATMSG,	n2,			ShiftL)
		KeyMap(COMBATMSG,		n3,			ShiftL)
		KeyMap(POSTCOMBATMSG,	n4,			ShiftL)
		KeyMap(TOWERMSG,		n5,			ShiftL)
		KeyMap(FACMSG,			n6,			ShiftL)

		KeyMap(AROTDNLEFT,		n1,			AltL)
		KeyMap(AROTDOWN,		n2,			AltL)
		KeyMap(AROTDNRIGHT,		n3,			AltL)
		KeyMap(AROTLEFT,		n4,			AltL)
		KeyMap(AROTRESET,		n5,			AltL)
		KeyMap(AROTRIGHT,		n6,			AltL)
		KeyMap(AROTUPLEFT,		n7,			AltL)
		KeyMap(AROTUP,			n8,			AltL)
		KeyMap(AROTUPRIGHT,		n9,			AltL)

		KeyMap(AROTDNLEFT,		n1,			AltL)
		KeyMap(AROTDOWN,		n2,			AltL)
		KeyMap(AROTDNRIGHT,		n3,			AltL)
		KeyMap(AROTLEFT,		n4,			AltL)
		KeyMap(AROTRESET,		n5,			AltL)
		KeyMap(AROTRIGHT,		n6,			AltL)
		KeyMap(AROTUPLEFT,		n7,			AltL)
		KeyMap(AROTUP,			n8,			AltL)
		KeyMap(AROTUPRIGHT,		n9,			AltL)

		KeyMap(ALOOKSW,			n1,			CtrlL)
		KeyMap(ALOOKS,	 		n2,			CtrlL)
		KeyMap(ALOOKSE,			n3,			CtrlL)
		KeyMap(ALOOKW,			n4,			CtrlL)
		KeyMap(ALOOKUP,			n5,			CtrlL)
		KeyMap(ALOOKE,			n6,			CtrlL)
		KeyMap(ALOOKNW,			n7,			CtrlL)
		KeyMap(ALOOKN,	 		n8,			CtrlL)
		KeyMap(ALOOKNE,			n9,			CtrlL)

		KeyMap(ALOOKSW,			n1,			CtrlL)
		KeyMap(ALOOKS,	 		n2,			CtrlL)
		KeyMap(ALOOKSE,			n3,			CtrlL)
		KeyMap(ALOOKW,			n4,			CtrlL)
		KeyMap(ALOOKUP,			n5,			CtrlL)
		KeyMap(ALOOKE,			n6,			CtrlL)
		KeyMap(ALOOKNW,			n7,			CtrlL)
		KeyMap(ALOOKN,	 		n8,			CtrlL)
		KeyMap(ALOOKNE,			n9,			CtrlL)

		KeyMap(MAXPROPPITCH,	n9,			ShiftL)
		KeyMap(MINPROPPITCH,	n0,			ShiftL)

		KeyAll(ANYBANDITS,			a)

		KeyMap(DROPBOMB,			b,			norm)

		KeyMap(RECORDTOGGLE,		c,			norm)
		KeyMap(SHAPECHEATTOG,		c,			CtrlL)

		KeyMap(SPEEDBRAKE,		 	d,			norm)
		KeyMap(DETAILDN,		 	d,			ShiftL)
		KeyMap(DETAILUP,			d,			CtrlL)

		KeyMap(CYCLEENGINES,		e,			norm)
		KeyMap(EJECTPILOT,			e,			CtrlL)

		KeyMap(FLAPSUP,				f,			norm)
		KeyMap(FUELGUAGESELECTOR,	f,			CtrlL)

		KeyMap(GEARUPDOWN,			g,			norm)
		KeyMap(EMERGENCYGEAR,		g,			CtrlL)

		KeyMap(HUDTOGGLE,			h,			norm)

		KeyMap(INFOPANEL,			i,			norm)

		KeyMap(RESURRECTKEY,		j,			norm)

		KeyMap(SENS_UP,				k,			norm)
		KeyMap(SENS_DOWN,			k,			ShiftL)

		KeyMap(FLOORVIEW,			l,			norm)

		KeyMap(GOTOMAPKEY,			m,			norm)
		KeyMap(TOGGLEMESSAGES,		m,			ShiftL)
		KeyMap(SEEMIGS,				m,			CtrlL)

		KeyMap(CYCLETHROUGHWEAPONS,	n,			norm)

		KeyMap(CANOPYEJECT,			o,			norm)

		KeyAll(PAUSEKEY,			p)
		KeyMap(SCREENSHOT,			p,			CtrlL)

		KeyMap(HEADOUTVIEWL,		q,			norm)

		KeyMap(RADIOCOMMS,			r,			norm)
		KeyMap(RELOADWEAPON,		r,			CtrlL)

		KeyMap(SUICIDE,				s,			norm)
		KeyMap(SPINRECOVERY,		s,			ShiftL)

		KeyMap(BOXTARGET,			t,			ShiftL)
		KeyMap(KEY_TOGGLE_DESC_TEXT,t,			norm)

		KeyAll(CHEATLIFTKEY,		u)

		KeyMap(FLAPSDOWN,			v,			norm)
		KeyMap(VOICETOGGLE,			v,			CtrlL)

		KeyMap(HEADOUTVIEWR,		w,			norm)
		KeyMap(DUMPWEAPONS,			w,			CtrlL)
		KeyMap(RESETRECORD,			x,			norm)
		KeyMap(EXITKEY,				x,			AltL)

		KeyMap(BREAK,				z,			norm)

		KeyMap(ACCELKEY,			tab,		norm)
		KeyMap(ACCELKEY2,			tab,		ShiftL)

		KeyMap(RPM_DOWN,			minus,		norm)
		KeyMap(PROPPITCHUP,			minus,		ShiftL)
		KeyMap(APANLEFT,			minus,		AltL)

		KeyMap(RPM_UP,				equal,		norm)
		KeyMap(PROPPITCHDOWN,		equal,		ShiftL)
		KeyMap(APANRIGHT,			equal,		AltL)

		KeyMap(INOUTTOG,			backspc,	norm)

		KeyMap(LASTWEAPON,			open,		norm)

		KeyMap(NEXTWEAPON,			close,		norm)

		KeyMap(PADLOCKTOG,			enter,		norm)

		KeyMap(LEFTWHEELBRAKE,		comma,		norm)
		KeyMap(RIGHTWHEELBRAKE,		stop,		norm)


		KeyMap(CLEAR,  				slash,		norm)

		KeyAll(SHOOT,				space)

		KeyMap(ROTDOWN,				movedown,		norm)
		KeyMap(ROTUP,				moveup,			norm)
		KeyMap(ROTRIGHT,			moveright,		norm)
		KeyMap(ROTLEFT,				moveleft,		norm)
		KeyMap(ROTDNLEFT,			moveend,		norm)
		KeyMap(ROTDNRIGHT,			pagedown,		norm)
		KeyMap(ROTUPLEFT,			movehome,		norm)
		KeyMap(ROTUPRIGHT,			pageup,			norm)
		KeyMap(ZOOMOUT,				numplus,		norm)
		KeyMap(ZOOMIN,				numminus,		norm)
		KeyMap(ROTRESET,			movefive, 		norm)
		KeyMap(RUDDER_LEFT,			insert,			norm)
		KeyMap(RUDDER_RIGHT,		delete,			norm)

		KeyMap(BIGROTDOWN,			movedown,	 	ShiftL)
		KeyMap(BIGROTUP,			moveup,		 	ShiftL)
		KeyMap(BIGROTRIGHT,			moveright,	 	ShiftL)
		KeyMap(BIGROTLEFT,			moveleft,	 	ShiftL)
		KeyMap(BIGROTDNLEFT,		moveend, 		ShiftL)
		KeyMap(BIGROTDNRIGHT,		pagedown,		ShiftL)
		KeyMap(BIGROTUPLEFT, 		movehome,		ShiftL)
		KeyMap(BIGROTUPRIGHT,		pageup,	 		ShiftL)
		KeyMap(BIGZOOMOUT,	 		numplus, 		ShiftL)
		KeyMap(BIGZOOMIN,	 		numminus,		ShiftL)
		KeyMap(ROTRESET,			movefive,		ShiftL)

		KeyMap(NEXTSHAPEUP,			numplus,		CtrlL)
		KeyMap(NEXTSHAPEDN,			numminus,		CtrlL)

		KeyAll(AILERON_LEFT,		J_moveleft)
		KeyAll(AILERON_RIGHT,		J_moveright)
		KeyAll(ELEVATOR_FORWARD,	J_moveup)
		KeyAll(ELEVATOR_BACK,		J_movedown)

		KeyMap(LOOKNE,			J_pageup,			norm)
		KeyMap(LOOKSE,			J_pagedown,			norm)
		KeyMap(LOOKS,			J_moveend,			norm)
		KeyMap(LOOKSW,			J_delete,			norm)
		KeyMap(LOOKNW,			J_insert,			norm)
		KeyMap(LOOKN,			J_movehome,			norm)

		KeyMap(ELEVTRIMDOWN,	J_moveend,			CtrlL)
		KeyMap(ELEVTRIMUP,		J_movehome,			CtrlL)
		KeyMap(AILTRIMDOWN,		J_insert,			CtrlL)
		KeyMap(AILTRIMUP,		J_pageup,			CtrlL)
		KeyMap(RUDTRIMDOWN,		J_delete,			CtrlL)
		KeyMap(RUDTRIMUP,		J_pagedown,			CtrlL)

		KeyMap(RESETALLTRIM,	J_moveend,			AltL)

		KeyMap(LOOKE,			moveright,			AltL)
		KeyMap(LOOKW,			moveleft,			AltL)

		KeyMap(LOOKUPNE,		pageup,				CtrlL)
		KeyMap(LOOKUPE,			moveright,			CtrlL)
		KeyMap(LOOKUPSE,		pagedown,		 	CtrlL)
		KeyMap(LOOKUPS,			movedown,		  	CtrlL)
		KeyMap(LOOKUPSW,		moveend,			CtrlL)
		KeyMap(LOOKUPW,			moveleft,			CtrlL)
		KeyMap(LOOKUPNW,		movehome,			CtrlL)
		KeyMap(LOOKUPN,			moveup,				CtrlL)

		KeyMap(ASCII_ESC, 		esc, 				Msg)
		KeyMap(ASCII_ESC, 		esc, 				ShMsg)
		KeyMap(ASCII_RETURN, 	enter,				Msg)
		KeyMap(ASCII_RETURN, 	enter,				ShMsg)
		KeyMap(ASCII_a,			a,					Msg)
		KeyMap(ASCII_A,			a,					ShMsg)
		KeyMap(ASCII_b,			b,					Msg)
		KeyMap(ASCII_B,			b,					ShMsg)
		KeyMap(ASCII_c,			c,					Msg)
		KeyMap(ASCII_C,			c,					ShMsg)
		KeyMap(ASCII_d,			d,					Msg)
		KeyMap(ASCII_D,			d,					ShMsg)
		KeyMap(ASCII_e,			e,					Msg)
		KeyMap(ASCII_E,			e,					ShMsg)
		KeyMap(ASCII_f,			f,					Msg)
		KeyMap(ASCII_F,			f,					ShMsg)
		KeyMap(ASCII_g,			g,					Msg)
		KeyMap(ASCII_G,			g,					ShMsg)
		KeyMap(ASCII_h,			h,					Msg)
		KeyMap(ASCII_H,			h,					ShMsg)
		KeyMap(ASCII_i,			i,					Msg)
		KeyMap(ASCII_I,			i,					ShMsg)
		KeyMap(ASCII_j,			j,					Msg)
		KeyMap(ASCII_J,			j,					ShMsg)
		KeyMap(ASCII_k,			k,					Msg)
		KeyMap(ASCII_K,			k,					ShMsg)
		KeyMap(ASCII_l,			l,					Msg)
		KeyMap(ASCII_L,			l,					ShMsg)
		KeyMap(ASCII_m,			m,					Msg)
		KeyMap(ASCII_M,			m,					ShMsg)
		KeyMap(ASCII_n,			n,					Msg)
		KeyMap(ASCII_N,			n,					ShMsg)
		KeyMap(ASCII_o,			o,					Msg)
		KeyMap(ASCII_O,			o,					ShMsg)
		KeyMap(ASCII_p,			p,					Msg)
		KeyMap(ASCII_P,			p,					ShMsg)
		KeyMap(ASCII_q,			q,					Msg)
		KeyMap(ASCII_Q,			q,					ShMsg)
		KeyMap(ASCII_r,			r,					Msg)
		KeyMap(ASCII_R,			r,					ShMsg)
		KeyMap(ASCII_s,			s,					Msg)
		KeyMap(ASCII_S,			s,					ShMsg)
		KeyMap(ASCII_t,			t,					Msg)
		KeyMap(ASCII_T,			t,					ShMsg)
		KeyMap(ASCII_u,			u,					Msg)
		KeyMap(ASCII_U,			u,					ShMsg)
		KeyMap(ASCII_v,			v,					Msg)
		KeyMap(ASCII_V,			v,					ShMsg)
		KeyMap(ASCII_w,			w,					Msg)
		KeyMap(ASCII_W,			w,					ShMsg)
		KeyMap(ASCII_x,			x,					Msg)
		KeyMap(ASCII_X,			x,					ShMsg)
		KeyMap(ASCII_y,			y,					Msg)
		KeyMap(ASCII_Y,			y,					ShMsg)
		KeyMap(ASCII_z,			z,					Msg)
		KeyMap(ASCII_Z,			z,					ShMsg)

		KeyMap(ASCII_1,			n1,					Msg)
		KeyMap(ASCII_2,			n2,					Msg)
		KeyMap(ASCII_3,			n3,					Msg)
		KeyMap(ASCII_4,			n4,					Msg)
		KeyMap(ASCII_5,			n5,					Msg)
		KeyMap(ASCII_6,			n6,					Msg)
		KeyMap(ASCII_7,			n7,					Msg)
		KeyMap(ASCII_8,			n8,					Msg)
		KeyMap(ASCII_9,			n9,					Msg)
		KeyMap(ASCII_0,			n0,					Msg)

		KeyMap(ASCII_EXCLAIM,	n1,					ShMsg)
		KeyMap(ASCII_DBLEQUOTE,	n2,					ShMsg)
		KeyMap(ASCII_PERCENT,	n5,					ShMsg)
		KeyMap(ASCII_HAT,		n6,					ShMsg)
		KeyMap(ASCII_APERSAND,	n7,					ShMsg)
		KeyMap(ASCII_MULTIPLY,	n8,					ShMsg)
		KeyMap(ASCII_OPENBRACKET,	n9,				ShMsg)
		KeyMap(ASCII_CLOSEBRACKET,	n0,				ShMsg)

		KeyMap(ASCII_MINUS,		minus,				Msg)
		KeyMap(ASCII_EQUAL,		equal,				Msg)
		KeyMap(ASCII_UNDERLINE,	minus,				ShMsg)
		KeyMap(ASCII_PLUS,		equal,				ShMsg)
		KeyMap(ASCII_OPENSQUARE,open,				Msg)
		KeyMap(ASCII_OPENCURLY,	open,				ShMsg)
		KeyMap(ASCII_CLOSESQUARE,	close,				Msg)
		KeyMap(ASCII_CLOSECURLY,	close,				ShMsg)
		KeyMap(ASCII_SEMICOLON,		semi,				Msg)
		KeyMap(ASCII_COLON,			semi,				ShMsg)
		KeyMap(ASCII_APOS,			quote,				Msg)
		KeyMap(ASCII_AT,			quote,				ShMsg)
		KeyMap(ASCII_TILDE,			hash,				ShMsg)
		KeyMap(ASCII_COMMA,			comma,				Msg)
		KeyMap(ASCII_LESS,			comma,				ShMsg)
		KeyMap(ASCII_FULLSTOP,		stop,				Msg)
		KeyMap(ASCII_GREATER,		stop,				ShMsg)
		KeyMap(ASCII_FORWARDSLASH,	slash,				Msg)
		KeyMap(ASCII_QUESTION,		slash,				ShMsg)
		KeyMap(ASCII_BACKSLASH,		bslash,				Msg)
		KeyMap(ASCII_PIPE,			bslash,				ShMsg)

		KeyMap(ASCII_SPACE,		space,				ShMsg)

		KeyMap(OVERLAY_OPT1,		n1,				Overlay)
		KeyMap(OVERLAY_OPT2,		n2,				Overlay)
		KeyMap(OVERLAY_OPT3,		n3,				Overlay)
		KeyMap(OVERLAY_OPT4,		n4,				Overlay)
		KeyMap(OVERLAY_OPT5,		n5,				Overlay)
		KeyMap(OVERLAY_OPT6,		n6,				Overlay)
		KeyMap(OVERLAY_OPT7,		n7,				Overlay)
		KeyMap(OVERLAY_OPT8,		n8,				Overlay)
		KeyMap(OVERLAY_OPT9,		n9,				Overlay)
		KeyMap(OVERLAY_OPT0,		n0,				Overlay)
		KeyMap(OVERLAY_ESC,			esc,			Overlay)
		KeyMap(OVERLAY_UPARROW,		moveup,			Overlay)
		KeyMap(OVERLAY_DOWNARROW,	movedown,		Overlay)
		KeyMap(OVERLAY_LEFTARROW,	moveleft,		Overlay)
		KeyMap(OVERLAY_RIGHTARROW,	moveright,		Overlay)
		KeyMap(OVERLAY_MINUS,	 	minus,			Overlay)
		KeyMap(OVERLAY_PLUS,	 	equal,			Overlay)
		KeyMap(OVERLAY_SPACE,	 	space,			Overlay)

		KeyAll(SHOOT,			A1_Fire)
		KeyAll(ROTRESET2,		A1_b1)
		KeyAll(PADLOCKTOG,		A1_b2)
		KeyAll(INOUTTOG,		A1_b3)
		KeyAll(ELEVTRIMUP,		A1_b4)
 		KeyAll(FLOORVIEW,		A1_b5)
		KeyAll(ELEVTRIMDOWN,	A1_b6)
		KeyAll(DROPBOMB,		A1_b7)
		KeyAll(SPEEDBRAKE,		A1_b8)
		KeyAll(RESETALLTRIM,	A1_b9)

		KeyAll(ROTUP,		H1_N)
		KeyAll(ROTUPRIGHT ,	H1_NE)
		KeyAll(ROTRIGHT,	H1_E)
		KeyAll(ROTDNRIGHT ,	H1_SE)
		KeyAll(ROTDOWN,		H1_S)
		KeyAll(ROTDNLEFT ,	H1_SW)
		KeyAll(ROTLEFT,		H1_W)
		KeyAll(ROTUPLEFT ,	H1_NW)

		KeyAll(LOOKN,		H2_N)
		KeyAll(LOOKNE ,		H2_NE)
		KeyAll(LOOKE,		H2_E)
		KeyAll(LOOKSE,		H2_SE)
		KeyAll(LOOKS,		H2_S)
		KeyAll(LOOKSW,		H2_SW)
		KeyAll(LOOKW,		H2_W)
		KeyAll(LOOKNW,		H2_NW)

		KeyAll(FLAPSUP,			H3_N)
		KeyAll(NEXTWEAPON,		H3_NE)
		KeyAll(NEXTWEAPON,		H3_E)
		KeyAll(NEXTWEAPON,		H3_SE)
		KeyAll(FLAPSDOWN,		H3_S)
		KeyAll(LASTWEAPON,		H3_SW)
		KeyAll(LASTWEAPON,		H3_W)
		KeyAll(LASTWEAPON,		H3_NW)

		KeyAll(MENUSELECT,		A2_Fire)
		KeyAll(MOUSEMODETOGGLE,	A2_b1)
		KeyAll(ROTRESET2,		A2_b2)

		KeyAll(SHOOT,			A3_Fire)
		KeyAll(ROTRESET,		A3_b1)
		KeyAll(PADLOCKTOG,		A3_b2)
		KeyAll(INOUTTOG,		A3_b3)
		KeyAll(ELEVTRIMUP,		A3_b4)
 		KeyAll(FLOORVIEW,		A3_b5)
		KeyAll(ELEVTRIMDOWN,	A3_b6)
		KeyAll(DROPBOMB,		A1_b7)
		KeyAll(SPEEDBRAKE,		A3_b8)
		KeyAll(RESETALLTRIM,	A3_b9)

				{0,0,0}			};
#undef	KeyMap
#undef	KeyAll
#endif
#undef	SPECIAL_KEYMAPS
#endif

