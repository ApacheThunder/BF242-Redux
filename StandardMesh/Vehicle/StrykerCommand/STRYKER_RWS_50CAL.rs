subshader "STRYKER_RWS_50Cal_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	envmap true;
	twosided true;
	texture "texture/Vehicle/STRYKER/STRYKER_RWS";
}
subshader "STRYKER_RWS_50Cal_Material1" "StandardMesh/Default"
{
	lighting true;	
	materialDiffuse 0.588 0.588 0.588;
	lightingSpecular true;
	materialSpecular 0.9 0.9 0.9;
	materialSpecularPower 67.0;	
	texture "texture/Vehicle/STRYKER/STRYKER_RWS";
}
