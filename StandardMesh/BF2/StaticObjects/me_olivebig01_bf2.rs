subshader "me_olivebig01_bf2_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/tile_mebark01de";
}

subshader "me_olivebig01_bf2_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/leaf_meolive01de";
	alphaTestRef 0.45;
	twosided true;
}

