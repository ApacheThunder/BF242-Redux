subshader "xp2_sprucetree_cluster01_bf2_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/tile_ncbark01de";
}

subshader "xp2_sprucetree_cluster01_bf2_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/ncpineleaf01de";
	alphaTestRef 0.45;
	twosided true;
}