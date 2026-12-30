#ifndef	AGGRGTOR_Included
#define	AGGRGTOR_Included

#define	DEFAULT_AGGRGTOR 0

#include	"DOSDEFS.H"	
#include	"MYTIME.H"
#include	"MYERROR.H"
#include	"DPLAY.H"
#include	"WINMOVE.H"
#include	"COMMS.H"
#include	"CBUFFER.H"

class Aggregator {

public:
	Aggregator::Aggregator();
	Aggregator::~Aggregator();

	void 	AggregatorGetPackets(); 
	Bool	Running;
	void	StopResetAggregator();
 	UByte	GetAggFrameCount();

private:
	bool	ResetFlag;
	UByte	AggFrameCount;
	void	SetAcks();

	CBuffer<AGGBUFF,BUFFERLENGTH> AggBuffer;

	CBuffer<ACPACKET, BUFFERLENGTH> ReservePackets[MAXPLAYERS];

	void	InitAggArrayBuffer();
	void	InitAggregator();
 	ULong	RecBits;
	void	ResetAcks();
	void	CheckAck(UByte val, UByte pos);
	void	InitReservePackets();
	void	UpdateAckBuffer();

	char*	AggPacketPtr;
	ULong	AggPacketLength;

	HRESULT	ReceiveMessage(char*&buf, ULong& buflen,ULong& from);

	bool	MakeAndSendPacket(LPAGGSENDPACKET, Bool);
	bool	ResendAggPacket(SLong);

	SLong	RequireResend();
	bool	AllowResendOrBurstCatchUp();

	void	Resend(SLong);
	void	BurstCatchup();
	void	ClearMessageQueue();
	void	Log(const char *, ...);

	Bool	buffer;
	UByte time;
	UByte clearbuffertime;;
	AGGSENDPACKET allpackets;

	void	GetAllMessages();
	void	MakeAndSendAggPacket();
	bool	BurstInBuffer();
};

extern Aggregator _Agg;


#endif
