#define	set(id)	UID_BNE_##id

#undef set										 
#define	set(id)	UID_BNC_##id

NODE(0a),NODE(0b),NODE(0c),NODE(0d),NODE(0e),NODE(0f),
NODE(1a),NODE(1b),NODE(1c),NODE(1d),NODE(1e),NODE(1f),
NODE(2a),NODE(2b),NODE(2c),NODE(2d),
NODE(3a),NODE(3b),NODE(3c),
NODE(4a),

#undef set										 
#define	set(id)	UID_BNW_##id

NODE(0a),NODE(0b),NODE(0c),NODE(0d),NODE(0e),NODE(0f),
NODE(1a),NODE(1b),NODE(1c),NODE(1d),NODE(1e),NODE(1f),
NODE(2a),NODE(2b),NODE(2c),NODE(2d),
NODE(3a),NODE(3b),
NODE(4a),NODE(4b),
NODE(5a),

#undef set										 
