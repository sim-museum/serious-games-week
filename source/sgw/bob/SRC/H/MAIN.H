#ifndef	main_Included
#define	main_Included

#include	"getset.h"

class	Main : public	GetSet
{
	public:
		void	Main::MainInit(void);
		void	Main::QuitGame(void );
		void	Main::RowanMessage();
		void	Main::DoScreen(Window *);

 		Bool	Main::InitFileSystem(InitDisplayDef&);

	private:

	protected:

};

	extern Main _Main;

#endif
