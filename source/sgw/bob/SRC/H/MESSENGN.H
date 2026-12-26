#ifndef	MESSENGN_Included
#define	MESSENGN_Included

#define	DEFAULT_MESSENGN 0

class	MESSAGE_STRUC;
class	CString;
struct	PhraseBuffer;
class	Sound;


class	MessageBuffer
{
	friend class	Sound;

	enum	BufferStuffer {
		OLDBUFFERSIZE = 50,
		NEWBUFFERSIZE = 30,
		INVALIDMSG = -1,
		INNEWBUFFERFLAG = 64
	};

public:

	CString		*lateststring;

	MessageBuffer();
	~MessageBuffer();

	MESSAGE_STRUC*			SayNextMessage(SLong&);
	MESSAGE_STRUC*			CurrMessage();
	void					InitMessageWindow();
	Bool					IncMessageWindow();
	Bool					DecMessageWindow();
	CString					Callsign(SLong);
	CString					MessageBody(SLong);
	void					MessageParticipants(SLong,AirStrucPtr&,AirStrucPtr&,itemptr&);
	void					ReSpeakDispMsg();
	void					SetPlayer(AirStrucPtr,AirStrucPtr);
	void					PhraseToString(CString&,PhraseBuffer&);
	Bool					AddToBuffer(const MESSAGE_STRUC&);
	CString					GetPlaceName(Coords3D&);
	CString					GetPlaceName(UWord);
	bool					thereIsANewMessage;
	void					FakePhraseToString(CString&,PhraseBuffer&);
	void					ClearMessagesMsg(SLong);
	void					ClearMessagesPri(SLong);
	void					ExpandDirect(const MESSAGE_STRUC&);
	void					ClearMessagesMsg(SLong,ItemPtr);
	bool ShouldHearMsg(const MESSAGE_STRUC&,Bool&);
	
	bool					nothingatall;

	SLong			noBufferedMessages;

protected:

	void					ClearRadio();

private:

	MESSAGE_STRUC	*oldbuffer;
	MESSAGE_STRUC	*newbuffer;

	SLong			oldbuffertop;
	SLong			oldbufferbot;
	SLong			newbuffertop;
	SLong			newbufferbot;

	AirStrucPtr		thePlayer,theOtherOne;

	SLong			prevdisplayedmsgindex;
	SLong			displayedmsgindex;
	SLong			nextdisplayedmsgindex;


	SLong			RemoveGaps(MESSAGE_STRUC*,SLong&,SLong);
	void			BufferInit();

};

extern	MessageBuffer	_MsgBuffer;



#endif
