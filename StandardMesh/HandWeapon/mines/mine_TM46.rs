subshader "mine_TM46_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	materialSpecular 0.12549 0.12549 0.12549;
	materialSpecularPower 12.5;
	envmap true;
	texture "texture/landmine_T";
}

subshader "mine_TM46_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	materialSpecular 0.0 0.0 0.0;
	materialSpecularPower 12.5;
	texture "texture/radio_m";
}

