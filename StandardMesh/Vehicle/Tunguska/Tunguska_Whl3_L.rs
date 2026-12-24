subshader "Tunguska_Whl3_L_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/PoE/Vehicles/Tunguska/Tunguska_Wheels";
}

subshader "Tunguska_Whl3_L_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	transparent true;
	twosided true;
	sortedblend true;
	texture "texture/PoE/Vehicles/Tunguska/Tunguska_Wheels";
}

