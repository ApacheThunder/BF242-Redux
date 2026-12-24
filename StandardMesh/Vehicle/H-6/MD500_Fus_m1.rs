subshader "MD500_Fus_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular true;
	materialSpecular 0.0627451 0.0627451 0.0627451;
	materialSpecularPower 50;
	transparent true;
	envmap true;
	texture "texture/Vehicle/H-6/H6_Glass";}

subshader "MD500_Fus_Material1" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	twosided true;
	texture "texture/Vehicle/H-6/MD500_Main";
}

subshader "MD500_Fus_Material2" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/H-6/MD500_Main";
}

subshader "MD500_Fus_Material3" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/H-6/H6_Interior";
}

