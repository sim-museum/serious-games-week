#ifndef	UNIQUEIDBAND_Included
#define	UNIQUEIDBAND_Included
enum	UniqueIDBand {
		PilotedAcBAND			=	0x0000,	   NULL_BAND=0x0000,

		WayPointBAND			=	0x0100,			
		MissileBAND				=	0x0B00,		WayPointBANDEND = MissileBAND,
		LandscapeBAND			=	0x0E00,
		SagBAND					=	0x1200,
		RealAcBAND				=	0x1300,		SagBANDEND=RealAcBAND,
		BritAAASiteBAND			=	0x1700,		RealAcBANDEND=BritAAASiteBAND,
		GermAAASiteBAND			=	0x1800,
		BritAAALargeBAND		=	0x1900,
  		CivilianBAND			=	0x1A00,	
		BritBridgeBAND			=	0x2800,
		BritHistoricBAND		=	0x2880,
		GermMobileBAND			=	0x2900,
		BritMobileBAND			=	0x2980,
	  	NeutMiscBAND			=	0x2A00,
		BritBoatBAND			=	0x2A80,	
		GermBoatBAND			=	0x2B00,
		PowerStationBAND		=	0x2B80,
		OilRefineryBAND			=	0x2C00,
		IndustryBAND			=	0x2C80,
		AircraftFactoryBAND		=	0x2D00,
		DocksBAND				= 	0x2D80,
		PortBAND				=	0x2E00,
		NavalBaseBAND			=	0x2E80,
		CityBAND				=	0x2F00,
		TownBAND				= 	0x3000,
		VillageBAND				=	0x3100,
		BarrageBalloonBAND		=	0x3200,
		RAF_FighterAFBAND		=	0x3300,
		RAF_BomberAFBAND		=	0x3380,
		RAF_CoastalAFBAND		=	0x3400,
		CLRadarBAND				=	0x3460,
		CHRadarBAND				=	0x3470,
		LUF_FighterLF2BAND		=	0x3480,
		LUF_FighterLF3BAND		=	0x3500,
		LUF_BomberLF2BAND		=	0x3580,
		LUF_BomberLF3BAND		=	0x3600,		 LUF_BomberBANDEND,
		RefuellerBAND			=	0x3680,
		TaxiBAND				=	0x3880,		RefuellerBANDEND=TaxiBAND,
		SectorOpsBAND			=	0x38D0,
		AfHangarBAND			=	0x3900,
		AfStaffBAND				=	0x3910,
		AfStoresBAND			=	0x3940,
		AfFieldBAND				=	0x3970,
		AfNoScoreBAND			=	0x39A0,
		EventBAND				=	0x39B0,
		RunwaySBAND				=	0x3A80,
		RunwayEBAND				=	0x3B80,
		BlokeBAND				=	0x3C40,		RunwayEBANDEND=BlokeBAND,
		EmergencyVehicleBAND	=	0x3D40,
		NavigationBAND			= 	0x3E80,
		NextBAND				=	0x3F00,
		LastBAND				=	0x3f00,
		IllegalBAND				=	0x3fff,
	};
#endif
#ifndef	UNIQUEIDVALS_Included
#define	UNIQUEIDVALS_Included

enum	UniqueID : int {
		#include	"UIDVALS.G"
		UID_Null				=	0x000,
		UID_NULL				=	0x000,
		PilotedSepID			=	0x000,
		IllegalSepID			=	0x3fff,
		UID_BIT15				=	0x8000,
		UID_BIT14				=	0x4000,
		AbsolutingSepID			=	0xffff
	};

#endif


