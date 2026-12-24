subshader "me_flowerpot01_bf2_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/tile_mebark01de";
}

subshader "me_flowerpot01_bf2_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/leaf_metropicalplant";
	alphaTestRef 0.45;
	twosided true;
}