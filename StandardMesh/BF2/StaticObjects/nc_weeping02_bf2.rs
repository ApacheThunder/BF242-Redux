subshader "nc_weeping02_bf2_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/tile_ncbark01de";
}

subshader "nc_weeping02_bf2_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/leaf_ncweeping02de";
	alphaTestRef 0.45;
	twosided true;
}