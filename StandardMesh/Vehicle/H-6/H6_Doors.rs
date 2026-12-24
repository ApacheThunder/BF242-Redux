subshader "H6_Doors_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	twosided true;
	texture "texture/Vehicle/H-6/MD500_Main";
}

subshader "H6_Doors_Material1" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular true;
	materialSpecular 0.0627451 0.0627451 0.0627451;
	materialSpecularPower 50;
	transparent true;
	envmap true;
	twosided true;
	texture "texture/Vehicle/H-6/H6_Glass";
}

