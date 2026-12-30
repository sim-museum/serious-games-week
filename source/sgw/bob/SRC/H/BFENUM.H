#ifndef	BFENUM_Included
#define	BFENUM_Included

#define	DEFAULT_BFENUM 0

enum	EnumListNames
	{
		ENUM_RealInt=-1,
		ENUM_Angle=0,ENUM_UIDBand,ENUM_Shape,ENUM_Action,ENUM_Side,
		ENUM_Type,ENUM_Duty,ENUM_MoveCode,ENUM_Skill,ENUM_Morale,
		ENUM_Character,ENUM_Int,ENUM_PaintScheme,ENUM_Squadron,ENUM_Formation,
		ENUM_UniqueID,ENUM_Files,
                ENUM_UIDtitle,ENUM_UIDdesc,ENUM_ShapeTitle,
	};


enum	EnableComplexVal
	{	ENABLE_COMPLEX_VAL=(SLong)0x80000000,
		GOT_COMPLEX_VAL=(SLong)0x80000000,
		GOT_UNDEFINED_VAL=(SLong)0x80000000,
	};


#endif
