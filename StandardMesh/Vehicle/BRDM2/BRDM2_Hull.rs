subshader "BRDM2_Hull_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 0.588235 0.588235 0.588235;
	lightingSpecular true;
	materialSpecular 0.8 0.8 0.8;
	materialSpecularPower 15.0;
	texture "texture/Vehicle/BRDM2/BRDM2";
}

subshader "BRDM2_Hull_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialDiffuse 0.588235 0.588235 0.588235;
	materialSpecularPower 25.0;
	transparent true;
	depthWrite false;
	twosided true;
	texture "texture/Vehicle/BRDM2/BRDM2_Glass";
}

