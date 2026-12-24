subshader "BRDM2_Hull_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.588235 0.588235 0.588235;
	materialSpecular 0.8 0.8 0.8;
	materialSpecularPower 15.0;
	texture "texture/vehicle/GAZ/GAZ";
}

subshader "BRDM2_Hull_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.588235 0.588235 0.588235;
	materialSpecular 1.0 1.0 1.0;
	materialSpecularPower 25.0;
	transparent true;
	twosided true;
	texture "texture/vehicle/GAZ/GAZ_Glass";
}

