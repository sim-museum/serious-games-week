#ifndef	error_Included
#define	error_Included

class	 Error  
{
		FILE	*logfile;

	public:
		char* exitmsg;
		Error(void );
		~Error(void );

		Error& Error::ExitMode();
		Error& Error::Say(char *, ...);
		Error& Error::SayAndQuit(const char *, ...);
		void Error::Quit();
#ifdef __WATCOMC__
#endif
		#if	DEBUGGING
			void OpenLog(void );
			void WriteToLog(char *,...);
			void CloseLog(void );
			void KeyTrap(void );
			static	void	dummyproc(char*)	{;}
			static	void	dummyproc(char*,int)	{;}
			static	void	dummyproc(char*,int,int)	{;}
			static	void	dummyproc(char*,int,int,const char*)	{;}
			static	void	dummyproc(char*,int,int,int)	{;}
			static	void	dummyproc(char*,int,int,int,int)	{;}
			static	void	dummyproc(char*,int,int,int,const char*,int)	{;}
			static	void	dummyproc(char*,char*)	{;}
			static	void	dummyproc(char*,char*,char*)	{;}
			static	void	dummyproc(char*,char*,int,int)	{;}
			static	void	dummyproc(char*,char*,int)	{;}
			static	void	dummyproc(char*,int,char*)	{;}
		#endif

	private:

	protected:

};
extern	Error	_Error;

#ifdef NDEBUG
 #define EmitSysErr ExitMode().SayAndQuit(__FILE__ "%i ",__LINE__),Error::dummyproc
#else
 #define EmitSysErr ExitMode().Say(__HERE__ ": \n").SayAndQuit
#endif
 #define ReallyEmitSysErr ExitMode().Say(__HERE__ ": \n").SayAndQuit

#ifdef	assert
#pragma warnmsg("assert redefined")
#undef assert
#undef nassert
#endif

#if defined(BOB_LINUX)
	#ifdef assert
	#undef assert
	#endif
	#define assert(...)
	#define nassert(...)
#else
	#ifdef NDEBUG
		#define assert(expr,str) 	  {}
		#define nassert(__ignore,str) {}
	#else
		#define	GOTASSERT ROWAN
		#define assert(expr,str) {if (expr) {} else {(void)_Error.EmitSysErr(#expr str);}}
 		#define nassert(expr,str) ((expr)?(void)_Error.EmitSysErr(#expr str):(void)0)
	#endif
#endif

#endif
