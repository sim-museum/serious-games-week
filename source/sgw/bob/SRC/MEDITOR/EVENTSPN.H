#ifndef EventSpinH
#define EventSpinH
#include <vcl/Classes.hpp>
#include <vcl/Controls.hpp>
#include <vcl/StdCtrls.hpp>
#include <vcl/Forms.hpp>
#include "sampreg.h"
class TSpinEvent : public TForm
{
__published:
	TSpinEdit *Edit;
	void __fastcall EditDblClick(TObject *Sender);
	void __fastcall EditKeyPress(TObject *Sender, char &Key);
	void __fastcall EditChange(TObject *Sender);
private:
public:
	__fastcall TSpinEvent(TComponent* Owner);
};
extern TSpinEvent *SpinEvent;
#endif
 