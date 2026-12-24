subshader "GhillieSuitBottom_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	twosided true;
	texture "texture/soldier/us_ghilliesuit";
}

subshader "GhillieSuitBottom_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0 0 0;
	materialSpecularPower 0.5;
	alphaTestRef 0.7;
	twosided true;
	texture "texture/scoutcover01_o";
}

