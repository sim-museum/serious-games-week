#pragma once
#ifndef Globdefs_DEFINED_4_2_2000
#define Globdefs_DEFINED_4_2_2000

#undef	ON_MESSAGE
#if defined(BOB_LINUX)
#include <typeinfo>
extern "C" void bob_msgmap_add(const void* tinfo, unsigned msg, long (*fn)(void*, intptr_t, intptr_t));
extern "C" void bob_msgmap_probe(const void* tinfo, int (*fn)(void*));
#define ON_MESSAGE(message, memberFxn) \
	bob_msgmap_add(&typeid(BobMsgThisClass), (unsigned)(message), \
		[](void* w, intptr_t a, intptr_t b) -> long { \
			return (long)((BobMsgThisClass*)w)->MSG2_##memberFxn(a, b); });
#define ON_MESSAGE_CLASS(msg,type,routine) \
	bob_msgmap_add(&typeid(type), (unsigned)(msg), \
		[](void* w, intptr_t a, intptr_t b) -> long { \
			return (long)((type*)w)->MSG2_##routine(a, b); });
#else
#define ON_MESSAGE(message, memberFxn) \
	{ message, 0, 0, 0, AfxSig_lwl, \
		(AFX_PMSG)(AFX_PMSGW)(LRESULT (AFX_MSG_CALL CWnd::*)(WPARAM, LPARAM))&MSG2_##memberFxn },
#define ON_MESSAGE_CLASS(msg,type,routine)\
	{ msg, 0, 0, 0, AfxSig_lwl, \
		(AFX_PMSG)(AFX_PMSGW)(LRESULT (AFX_MSG_CALL CWnd::*)(WPARAM, LPARAM))(LRESULT (AFX_MSG_CALL type::*)(WPARAM, LPARAM))&MSG2_##routine },
#endif
#define MSG2_0(memberFxn)	LRESULT MSG2_##memberFxn(intptr_t,intptr_t) {return (LRESULT)memberFxn();}
#define MSG2_1(memberFxn)	LRESULT MSG2_##memberFxn(intptr_t a,intptr_t) {return (LRESULT)memberFxn(a);}
#define MSG2_2(memberFxn)	LRESULT MSG2_##memberFxn(intptr_t a,intptr_t b) {return (LRESULT)memberFxn(a,b);}
#define MSG2_0v(memberFxn)	LRESULT MSG2_##memberFxn(intptr_t,intptr_t) {memberFxn();return 0;}
#define MSG2_1v(memberFxn)	LRESULT MSG2_##memberFxn(intptr_t a,intptr_t) {memberFxn(a);return 0;}
#define MSG2_2v(memberFxn)	LRESULT MSG2_##memberFxn(intptr_t a,intptr_t b) {memberFxn(a,b);return 0;}
#define MSG2(memberFxn)		LRESULT MSG2_##memberFxn(intptr_t a,intptr_t b)

#endif define Globdefs_DEFINED_4_2_2000
