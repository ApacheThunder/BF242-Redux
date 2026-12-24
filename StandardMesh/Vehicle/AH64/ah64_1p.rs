subshader "ah64_1p_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Ah64/ah64_1p";
}
subshader "ah64_1p_Material1" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular true;
	materialSpecular 0.156863 0.156863 0.156863;
	materialSpecularPower 13;
	envmap true;
	texture "texture/Vehicle/Ah64/ah64_1p";
}

subshader "ah64_1p_Material2" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Ah64/ah64_1p";
}