# 3D pieces

`pieces.npz`: the Staunton pieces as triangle meshes (positions and normals, one square = 1.0), modelled from
scratch by `tools/model_3d_set.py`, except the knight: Riley Queen's Staunton knight from Poly Haven's
"Chess Set" (CC0, https://polyhaven.com/a/chess_set), scaled to this set (Blender 5: `blender -b --python tools/model_3d_set.py`). The board, the wood
and the light are drawn by the shaders in `kramnikchess/boardgl.py`.
